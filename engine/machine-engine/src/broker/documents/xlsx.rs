//! `read_xlsx`, `write_xlsx`, `edit_xlsx` in the broker: resolve and read what the input names,
//! check where the result will go, run the job in the child, then commit under the gate.

use super::*;
use devagotchi_documents::xlsx::read as xlsx_read;
use devagotchi_documents::xlsx::write as xlsx_write;

/// The CSV a `write_xlsx` names, read whole through the grant, refused past
/// `MAX_XLSX_SOURCE_BYTES`.
fn source_file(files: &Scope<'_>, path: &str) -> BridgeResult<crate::files::Whole> {
    files.whole(path, MAX_XLSX_SOURCE_BYTES, &|size| {
        BridgeError::new(
            REFUSAL_DOCUMENT_LIMIT,
            format!(
                "{path} is {size} bytes; a CSV source is at most {MAX_XLSX_SOURCE_BYTES} (MAX_XLSX_SOURCE_BYTES)"
            ),
        )
    })
}

fn rows_file<T: serde::Serialize>(value: &T) -> BridgeResult<Vec<u8>> {
    serde_json::to_vec(value)
        .map_err(|error| failed(format!("the job's rows could not be framed: {error}")))
}

impl Broker {
    pub(super) async fn xlsx_read(
        &self,
        input: XlsxReadInput,
        granted: Option<&Granted>,
    ) -> BridgeResult<XlsxContent> {
        let deadline = self.document_deadline(input.deadline_ms, granted)?;
        xlsx_read::check(input.length)?;
        let path = input.path.clone();
        let read = self
            .scoped(granted, move |files| document(files, &path))
            .await?;
        let sha256 = hex::encode(Sha256::digest(&read.bytes));
        let program = self.render_program()?;
        let job = Job::XlsxRead {
            ask: xlsx_read::Ask {
                sheet: input.sheet,
                range: input.range,
                offset: input.offset,
                length: input.length,
                values: input.values,
                dates: input.dates,
            },
        };
        let (answer, _) = self
            .render(
                &program,
                &job,
                &[(DOCUMENT.to_owned(), read.bytes)],
                &deadline,
            )
            .await?;
        let Answer::XlsxRead { reading } = answer else {
            return Err(failed(
                "the render child answered a read with something else",
            ));
        };
        Ok(XlsxContent {
            path: read.path,
            sheet: reading.sheet,
            sheets: reading.sheets,
            range: reading.range,
            from_row: reading.from_row,
            rows: reading.rows,
            formulas: reading.formulas,
            next_offset: reading.next_offset,
            truncated: reading.truncated,
            merged: reading.merged,
            sha256,
        })
    }

    pub(super) async fn xlsx_write(
        &self,
        input: XlsxWriteInput,
        granted: Option<&Granted>,
    ) -> BridgeResult<DocumentWritten> {
        let deadline = self.document_deadline(input.deadline_ms, granted)?;
        // The sheets' names and count are checked before any file is read.
        let (sent_name, sheet) = match &input.source_path {
            None => {
                xlsx_write::check_sheets(&input.sheets)?;
                (SHEETS, None)
            }
            Some(_) => match input.sheets.as_slice() {
                [] => (SOURCE, None),
                [named] if named.rows.is_empty() => {
                    xlsx_write::check_sheets(&input.sheets)?;
                    (SOURCE, Some(named.name.clone()))
                }
                _ => {
                    return Err(BridgeError::new(
                        "invalid_request",
                        "with source_path, sheets may only name the one sheet the CSV fills (with no rows)",
                    ));
                }
            },
        };
        let asked = input.clone();
        let sent = self
            .scoped(granted, move |files| {
                let existing = if asked.overwrite {
                    crate::files::Existing::Replace
                } else {
                    crate::files::Existing::Refuse("pass overwrite to replace it")
                };
                files.check_target(&asked.path, existing)?;
                match &asked.source_path {
                    Some(source) => Ok(source_file(files, source)?.bytes),
                    None => rows_file(&asked.sheets),
                }
            })
            .await?;
        let program = self.render_program()?;
        let job = Job::XlsxWrite {
            literal_strings: input.literal_strings,
            sheet,
            today: self.setup(&program.0).today,
        };
        let (answer, mut files) = self
            .render(&program, &job, &[(sent_name.to_owned(), sent)], &deadline)
            .await?;
        let Answer::XlsxWritten { sheets, cells } = answer else {
            return Err(failed(
                "the render child answered a write with something else",
            ));
        };
        let written = self
            .commit(
                Owned {
                    path: input.path,
                    bytes: answered(&mut files, DOCUMENT)?,
                    replace: input.overwrite,
                    hint: "pass overwrite to replace it",
                    expected_sha256: input.expected_sha256,
                },
                granted,
            )
            .await?;
        Ok(workbook_written(written, sheets, cells))
    }

    pub(super) async fn xlsx_edit(
        &self,
        input: XlsxEditInput,
        granted: Option<&Granted>,
    ) -> BridgeResult<DocumentWritten> {
        let deadline = self.document_deadline(input.deadline_ms, granted)?;
        let asked = input.clone();
        let read = self
            .scoped(granted, move |files| {
                if let Some(output) = &asked.output_path {
                    let existing = if asked.overwrite {
                        crate::files::Existing::Replace
                    } else {
                        crate::files::Existing::Refuse("pass overwrite to replace it")
                    };
                    files.check_target(output, existing)?;
                }
                let read = document(files, &asked.path)?;
                unchanged(&read.path, &read.bytes, asked.expected_sha256.as_deref())?;
                Ok(read)
            })
            .await?;
        let program = self.render_program()?;
        let sha256 = hex::encode(Sha256::digest(&read.bytes));
        let job = Job::XlsxEdit {
            range: input.range.clone(),
            literal_strings: input.literal_strings,
        };
        let sent = vec![
            (DOCUMENT.to_owned(), read.bytes),
            (ROWS.to_owned(), rows_file(&input.rows)?),
        ];
        let (answer, mut files) = self.render(&program, &job, &sent, &deadline).await?;
        let Answer::XlsxWritten { sheets, cells } = answer else {
            return Err(failed(
                "the render child answered an edit with something else",
            ));
        };
        let bytes = answered(&mut files, DOCUMENT)?;
        // In place, the file must still be the one that was read; into `output_path`, the
        // caller's choice of `overwrite` decides.
        let written = match input.output_path {
            None => {
                self.commit(
                    Owned {
                        path: read.path,
                        bytes,
                        replace: true,
                        hint: "",
                        expected_sha256: Some(sha256),
                    },
                    granted,
                )
                .await?
            }
            Some(output) => {
                self.commit(
                    Owned {
                        path: output,
                        bytes,
                        replace: input.overwrite,
                        hint: "pass overwrite to replace it",
                        expected_sha256: None,
                    },
                    granted,
                )
                .await?
            }
        };
        Ok(workbook_written(written, sheets, cells))
    }
}

fn workbook_written(written: FileWritten, sheets: u32, cells: u64) -> DocumentWritten {
    DocumentWritten {
        path: written.path,
        size: written.size,
        sha256: written.sha256,
        created: written.created,
        pages: None,
        sheets: Some(sheets),
        cells: Some(cells),
        part: None,
        replacements: None,
    }
}
