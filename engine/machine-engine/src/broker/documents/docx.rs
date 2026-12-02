//! `read_docx`, `write_docx`, `edit_docx` in the broker: resolve and read what the input names,
//! check where the result will go, run the job in the child, then commit under the gate.

use super::*;
use devagotchi_documents::docx::edit::{self as docx_edit, Edit};
use devagotchi_documents::docx::read as docx_read;

impl Broker {
    pub(super) async fn docx_read(
        &self,
        input: DocxReadInput,
        granted: Option<&Granted>,
    ) -> BridgeResult<DocxContent> {
        let deadline = self.document_deadline(input.deadline_ms, granted)?;
        docx_read::check(input.length)?;
        let path = input.path.clone();
        let read = self
            .scoped(granted, move |files| document(files, &path))
            .await?;
        let sha256 = hex::encode(Sha256::digest(&read.bytes));
        let program = self.render_program()?;
        let job = Job::DocxRead {
            ask: docx_read::Ask {
                mode: input.mode,
                part: input.part,
                offset: input.offset,
                length: input.length,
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
        let Answer::DocxRead { reading } = answer else {
            return Err(failed(
                "the render child answered a read with something else",
            ));
        };
        Ok(DocxContent {
            path: read.path,
            part: reading.part,
            parts: reading.parts,
            mode: reading.mode,
            outline: reading.outline,
            lines: reading.lines,
            from: reading.from,
            total: reading.total,
            next_offset: reading.next_offset,
            truncated: reading.truncated,
            sha256,
        })
    }

    pub(super) async fn docx_write(
        &self,
        input: DocxWriteInput,
        granted: Option<&Granted>,
    ) -> BridgeResult<DocumentWritten> {
        let deadline = self.document_deadline(input.deadline_ms, granted)?;
        let asked = input.clone();
        let (markdown, images) = self
            .scoped(granted, move |files| {
                let existing = if asked.overwrite {
                    crate::files::Existing::Replace
                } else {
                    crate::files::Existing::Refuse("pass overwrite to replace it")
                };
                files.check_target(&asked.path, existing)?;
                let (markdown, base) = match (asked.markdown, asked.source_path) {
                    (Some(markdown), None) => (markdown, None),
                    (None, Some(source)) => {
                        let whole = markdown_file(files, &source)?;
                        let text = String::from_utf8(whole.bytes).map_err(|_| {
                            BridgeError::new(
                                "invalid_request",
                                format!("{source} is not UTF-8 text"),
                            )
                        })?;
                        (text, Path::new(&whole.path).parent().map(Path::to_path_buf))
                    }
                    _ => {
                        return Err(BridgeError::new(
                            "invalid_request",
                            "give markdown or source_path, not both and not neither",
                        ));
                    }
                };
                let images = images(files, &markdown, base.as_deref())?;
                Ok((markdown, images))
            })
            .await?;
        let program = self.render_program()?;
        let mut sent = vec![(MARKDOWN.to_owned(), markdown.into_bytes())];
        let mut names = Vec::new();
        for (n, (source, bytes)) in images.into_iter().enumerate() {
            names.push(source);
            sent.push((image_file(n), bytes));
        }
        let job = Job::DocxWrite {
            title: input.title,
            author: input.author,
            images: names,
            today: self.setup(&program.0).today,
        };
        let (answer, mut files) = self.render(&program, &job, &sent, &deadline).await?;
        let Answer::DocxWritten { .. } = answer else {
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
        Ok(word_written(written, None, None))
    }

    pub(super) async fn docx_edit(
        &self,
        input: DocxEditInput,
        granted: Option<&Granted>,
    ) -> BridgeResult<DocumentWritten> {
        let deadline = self.document_deadline(input.deadline_ms, granted)?;
        let edit = Edit {
            part: input.part.clone(),
            old_xml: input.old_xml.clone(),
            new_xml: input.new_xml.clone(),
            expected_replacements: input.expected_replacements,
        };
        docx_edit::check(&edit)?;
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
        let edit = serde_json::to_vec(&edit)
            .map_err(|error| failed(format!("the job's edit could not be framed: {error}")))?;
        let sent = vec![(DOCUMENT.to_owned(), read.bytes), (EDIT.to_owned(), edit)];
        let (answer, mut files) = self
            .render(&program, &Job::DocxEdit {}, &sent, &deadline)
            .await?;
        let Answer::DocxWritten { part, replacements } = answer else {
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
        Ok(word_written(written, part, replacements))
    }
}

fn word_written(
    written: FileWritten,
    part: Option<String>,
    replacements: Option<u32>,
) -> DocumentWritten {
    DocumentWritten {
        path: written.path,
        size: written.size,
        sha256: written.sha256,
        created: written.created,
        pages: None,
        sheets: None,
        cells: None,
        part,
        replacements,
    }
}
