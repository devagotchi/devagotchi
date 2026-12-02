//! `read_pdf`, `write_pdf`, `edit_pdf` in the broker: resolve and read what the input names,
//! check where the result will go, render in the child, then commit under the gate.

use super::*;
use devagotchi_documents::pdf::{edit as pdf_edit, read as pdf_read};
use devagotchi_documents::render::{EditStep, ImageAsk};

impl Broker {
    pub(super) async fn pdf_read(
        &self,
        input: PdfReadInput,
        granted: Option<&Granted>,
    ) -> BridgeResult<PdfContent> {
        let deadline = self.document_deadline(input.deadline_ms, granted)?;
        pdf_read::check(
            input.length,
            input.page_image.as_ref().map(|asked| asked.width),
        )?;
        let image_into = input.page_image.as_ref().map(|asked| asked.into.clone());
        let path = input.path.clone();
        let read = self
            .scoped(granted, move |files| {
                if let Some(into) = &image_into {
                    files.check_target(
                        into,
                        crate::files::Existing::Refuse("page_image.into must name a new file"),
                    )?;
                }
                document(files, &path)
            })
            .await?;
        let sha256 = hex::encode(Sha256::digest(&read.bytes));
        let program = self.render_program()?;
        let job = Job::PdfRead {
            ask: pdf_read::Ask {
                offset: input.offset,
                length: input.length,
                include_metadata: input.include_metadata,
            },
            page_image: input.page_image.as_ref().map(|asked| ImageAsk {
                page: asked.page,
                width: asked.width,
            }),
        };
        let (answer, mut files) = self
            .render(
                &program,
                &job,
                &[(DOCUMENT.to_owned(), read.bytes)],
                &deadline,
            )
            .await?;
        let Answer::PdfRead { reading, image } = answer else {
            return Err(failed(
                "the render child answered a read with something else",
            ));
        };
        let page_image = match (input.page_image, image) {
            (Some(asked), Some(size)) => {
                let written = self
                    .commit(
                        Owned {
                            path: asked.into,
                            bytes: answered(&mut files, IMAGE)?,
                            replace: false,
                            hint: "page_image.into must name a new file",
                            expected_sha256: None,
                        },
                        granted,
                    )
                    .await?;
                Some(PageImageWritten {
                    page: asked.page,
                    path: written.path,
                    width: size.width,
                    height: size.height,
                    size: written.size,
                })
            }
            (None, None) => None,
            _ => {
                return Err(failed(
                    "the render child drew a page it was not asked for, or not the one it was",
                ));
            }
        };
        Ok(PdfContent {
            path: read.path,
            total_pages: reading.total_pages,
            from: reading.from,
            to: reading.to,
            pages: reading.pages,
            next_offset: reading.next_offset,
            title: reading.title,
            author: reading.author,
            encrypted: reading.encrypted,
            sha256,
            page_image,
        })
    }

    pub(super) async fn pdf_write(
        &self,
        input: PdfWriteInput,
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
        let job = Job::PdfWrite {
            title: input.title,
            author: input.author,
            images: names,
            setup: self.setup(&program.0),
        };
        let (answer, mut files) = self.render(&program, &job, &sent, &deadline).await?;
        let Answer::Written { pages } = answer else {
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
        Ok(document_written(written, pages))
    }

    pub(super) async fn pdf_edit(
        &self,
        input: PdfEditInput,
        granted: Option<&Granted>,
    ) -> BridgeResult<DocumentWritten> {
        let deadline = self.document_deadline(input.deadline_ms, granted)?;
        pdf_edit::check(input.operations.len())?;
        let asked = input.clone();
        let (read, steps, sent, names) = self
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
                let mut steps = Vec::new();
                let mut sent = Vec::new();
                let mut markdowns = String::new();
                for (n, operation) in asked.operations.into_iter().enumerate() {
                    steps.push(match operation {
                        PdfOperation::Delete { pages } => EditStep::Delete { pages },
                        PdfOperation::Rotate { pages, degrees } => EditStep::Rotate { pages, degrees },
                        PdfOperation::Insert {
                            at,
                            markdown: Some(markdown),
                            source_path: None,
                        } => {
                            markdowns.push_str(&markdown);
                            markdowns.push_str("\n\n");
                            sent.push((pages_file(n), markdown.into_bytes()));
                            EditStep::Insert {
                                at,
                                file: pages_file(n),
                                markdown: true,
                            }
                        }
                        PdfOperation::Insert {
                            at,
                            markdown: None,
                            source_path: Some(source),
                        } => {
                            sent.push((pages_file(n), document(files, &source)?.bytes));
                            EditStep::Insert {
                                at,
                                file: pages_file(n),
                                markdown: false,
                            }
                        }
                        PdfOperation::Insert { .. } => {
                            return Err(BridgeError::new(
                                "invalid_request",
                                format!("operation {} inserts markdown or source_path, not both and not neither", n + 1),
                            ));
                        }
                        PdfOperation::Merge { source_path } => {
                            sent.push((pages_file(n), document(files, &source_path)?.bytes));
                            EditStep::Merge { file: pages_file(n) }
                        }
                    });
                }
                // Inserted markdown's images, as a write's: relative to the workspace.
                let mut names = Vec::new();
                for (n, (source, bytes)) in images(files, &markdowns, None)?.into_iter().enumerate() {
                    names.push(source);
                    sent.push((image_file(n), bytes));
                }
                Ok((read, steps, sent, names))
            })
            .await?;
        let program = self.render_program()?;
        let sha256 = hex::encode(Sha256::digest(&read.bytes));
        let mut files_sent = vec![(DOCUMENT.to_owned(), read.bytes)];
        files_sent.extend(sent);
        let job = Job::PdfEdit {
            steps,
            images: names,
            setup: self.setup(&program.0),
        };
        let (answer, mut files) = self.render(&program, &job, &files_sent, &deadline).await?;
        let Answer::Written { pages } = answer else {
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
        Ok(document_written(written, pages))
    }
}

fn document_written(written: FileWritten, pages: u32) -> DocumentWritten {
    DocumentWritten {
        path: written.path,
        size: written.size,
        sha256: written.sha256,
        created: written.created,
        pages: Some(pages),
        sheets: None,
        cells: None,
        part: None,
        replacements: None,
    }
}
