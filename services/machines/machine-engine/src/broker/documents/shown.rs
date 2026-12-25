//! `read_file` and `get_file_info` on a `.pdf`, `.xlsx` or `.docx` in the broker (the
//! documents plan's DOC7): the document is read whole through the grant, as the document
//! tools read it, and the job runs in the render child. A PDF is shown page by page as text
//! or images (`Job::PdfShow`); a workbook is the rows `read_xlsx` reads, a Word document the
//! outline or text `read_docx` reads, each shaped here into one [`DocumentShown`] that names
//! what every part is shown as and what it costs. `get_file_info` adds the document's facts
//! (`Job::Facts`) to the file's own information; a document that cannot be read says why in
//! them, and the rest of the information stands.

use super::*;
use devagotchi_documents::docx::read as docx_read;
use devagotchi_documents::pdf::shown as pdf_shown;
use devagotchi_documents::xlsx::read as xlsx_read;

fn invalid(message: impl Into<String>) -> BridgeError {
    BridgeError::new("invalid_request", message)
}

/// `line_count`, or `default`.
fn window(input: &FileReadInput, default: u32) -> u32 {
    input.line_count.unwrap_or(default)
}

/// A Word outline, a block a line: `index kind/style: text`, a table's rows on the lines after.
fn outline(blocks: &[DocxBlock]) -> String {
    let mut out = String::new();
    for block in blocks {
        let kind = match block.kind {
            DocxBlockKind::Paragraph => "paragraph",
            DocxBlockKind::Heading => "heading",
            DocxBlockKind::ListItem => "list_item",
            DocxBlockKind::Table => "table",
            DocxBlockKind::Other => "other",
        };
        out.push_str(&block.index.to_string());
        out.push(' ');
        out.push_str(kind);
        if let Some(style) = &block.style {
            out.push('/');
            out.push_str(style);
        }
        out.push_str(": ");
        out.push_str(&block.text);
        out.push_str(&" [image]".repeat(block.images as usize));
        out.push('\n');
    }
    out
}

fn text_part(shown_as: ShownAs, text: String, truncated: bool) -> ShownPart {
    ShownPart {
        page: None,
        shown_as,
        why: None,
        tokens: text_tokens(&text),
        text: Some(text),
        image: None,
        truncated,
    }
}

impl Broker {
    pub(super) async fn file_shown(
        &self,
        input: FileReadInput,
        granted: Option<&Granted>,
    ) -> BridgeResult<DocumentShown> {
        let Some(format) = input.document() else {
            return Err(BridgeError::new("internal_error", "not a document"));
        };
        if input.start_line.is_some() {
            return Err(invalid(
                "a document is read by offset and line_count (pages, rows or blocks), not start_line",
            ));
        }
        if format != DocumentFormat::Xlsx && input.range.is_some() {
            return Err(invalid(
                "range names a workbook's cells; this is not a workbook",
            ));
        }
        if format != DocumentFormat::Pdf && input.read_as == ReadAs::Images {
            return Err(invalid(
                "as: images draws a PDF's pages; a workbook or Word document is read as auto or text",
            ));
        }
        let deadline = self.document_deadline(DEFAULT_RENDER_DEADLINE_MS, granted)?;
        let job = match format {
            DocumentFormat::Pdf => Job::PdfShow {
                ask: pdf_shown::Ask {
                    offset: input.offset,
                    length: window(&input, DEFAULT_PDF_READ_PAGES),
                    read_as: input.read_as,
                    budget: MAX_SHOWN_BYTES,
                    max_tokens: MAX_VISUAL_TOKENS,
                },
            },
            DocumentFormat::Xlsx => {
                let length = window(&input, DEFAULT_XLSX_READ_ROWS);
                xlsx_read::check(length)?;
                Job::XlsxRead {
                    ask: xlsx_read::Ask {
                        sheet: None,
                        range: input.range.clone(),
                        offset: u32::try_from(input.offset).map_err(|_| {
                            invalid("offset (the first row) must be 0 or more for a workbook")
                        })?,
                        length,
                        values: XlsxValues::Cached,
                        dates: XlsxDates::Iso,
                    },
                }
            }
            DocumentFormat::Docx => {
                let length = window(&input, DEFAULT_DOCX_READ_ITEMS);
                docx_read::check(length)?;
                Job::DocxRead {
                    ask: docx_read::Ask {
                        mode: if input.read_as == ReadAs::Text {
                            DocxMode::Text
                        } else {
                            DocxMode::Outline
                        },
                        part: default_docx_part(),
                        offset: input.offset,
                        length,
                    },
                }
            }
        };
        let path = input.path.clone();
        let read = self
            .scoped(granted, move |files| document(files, &path))
            .await?;
        let sha256 = hex::encode(Sha256::digest(&read.bytes));
        let program = self.render_program()?;
        let (answer, mut files) = self
            .render(
                &program,
                &job,
                &[(DOCUMENT.to_owned(), read.bytes)],
                &deadline,
            )
            .await?;
        let mut shown = DocumentShown {
            path: read.path,
            format,
            total: 0,
            next_offset: None,
            parts: Vec::new(),
            tokens: 0,
            notes: Vec::new(),
            sheet: None,
            range: None,
            sheets: Vec::new(),
            sha256,
        };
        match answer {
            Answer::PdfShown {} => {
                let pdf: pdf_shown::Shown = serde_json::from_slice(&answered(&mut files, SHOWN)?)
                    .map_err(|error| {
                    failed(format!(
                        "the render child's pages could not be read: {error}"
                    ))
                })?;
                let pictures = answered(&mut files, PICTURES)?;
                let mut at = 0usize;
                shown.total = pdf.total_pages;
                shown.next_offset = pdf.next_offset;
                shown.notes = pdf.notes;
                for page in pdf.pages {
                    let image = match page.image {
                        Some(image) => {
                            let bytes = pictures.get(at..at + image.bytes).ok_or_else(|| {
                                failed("the render child's page images are shorter than it says")
                            })?;
                            at += image.bytes;
                            Some(ShownImage {
                                mime_type: image.mime_type,
                                width: image.width,
                                height: image.height,
                                data: BASE64.encode(bytes),
                            })
                        }
                        None => None,
                    };
                    shown.parts.push(ShownPart {
                        page: Some(page.page),
                        shown_as: page.shown_as,
                        why: page.why,
                        text: page.text,
                        image,
                        tokens: page.tokens,
                        truncated: page.truncated,
                    });
                }
            }
            Answer::XlsxRead { reading } => {
                let rows = reading
                    .sheets
                    .iter()
                    .find(|sheet| sheet.name == reading.sheet);
                shown.total = rows.map_or(0, |sheet| sheet.rows);
                shown.next_offset = reading.next_offset.map(i64::from);
                shown
                    .parts
                    .push(text_part(ShownAs::Rows, reading.rows, reading.truncated));
                if !reading.merged.is_empty() {
                    shown.notes.push(format!(
                        "merged cells (each value is in its range's first cell): {}",
                        reading.merged.join(", ")
                    ));
                }
                shown.sheet = Some(reading.sheet);
                shown.range = Some(reading.range);
                shown.sheets = reading.sheets;
            }
            Answer::DocxRead { reading } => {
                shown.total = reading.total;
                shown.next_offset = reading.next_offset;
                let part = match reading.lines {
                    Some(lines) => text_part(ShownAs::Text, lines, reading.truncated),
                    None => text_part(
                        ShownAs::Outline,
                        outline(&reading.outline),
                        reading.truncated,
                    ),
                };
                shown.parts.push(part);
            }
            _ => {
                return Err(failed(
                    "the render child answered a read with something else",
                ));
            }
        }
        shown.tokens = shown.parts.iter().map(|part| part.tokens).sum();
        Ok(shown)
    }

    /// `get_file_info` on a document: the file's information, and what it holds.
    pub(super) async fn file_facts(
        &self,
        input: FileInfoInput,
        granted: Option<&Granted>,
    ) -> BridgeResult<FileInfo> {
        let Some(format) = input.document() else {
            return Err(BridgeError::new("internal_error", "not a document"));
        };
        let asked = input.clone();
        let mut info = self.scoped(granted, move |files| files.info(asked)).await?;
        if info.kind != "file" {
            return Ok(info);
        }
        let facts = match self.facts(&input.path, format, granted).await {
            Ok(facts) => facts,
            Err(error) => DocumentFacts {
                unreadable: Some(format!("{}: {}", error.code, error.message)),
                ..DocumentFacts::default()
            },
        };
        info.document = Some(facts);
        Ok(info)
    }

    async fn facts(
        &self,
        path: &str,
        format: DocumentFormat,
        granted: Option<&Granted>,
    ) -> BridgeResult<DocumentFacts> {
        let deadline = self.document_deadline(DEFAULT_RENDER_DEADLINE_MS, granted)?;
        let path = path.to_owned();
        let read = self
            .scoped(granted, move |files| document(files, &path))
            .await?;
        let program = self.render_program()?;
        let (answer, _) = self
            .render(
                &program,
                &Job::Facts { format },
                &[(DOCUMENT.to_owned(), read.bytes)],
                &deadline,
            )
            .await?;
        match answer {
            Answer::Facts { facts } => Ok(facts),
            _ => Err(failed(
                "the render child answered a document's facts with something else",
            )),
        }
    }
}
