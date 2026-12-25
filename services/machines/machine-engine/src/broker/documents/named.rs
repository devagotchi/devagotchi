//! What a document job names, read through the grant before the job starts (D2): the PDF or
//! markdown it reads whole and the images its markdown shows. For an account's grant, the
//! same images are named to the admission before it is granted (`named_images`, used by
//! `remote/files/jobs.rs`), so the grant is checked for each of them up front.

use super::*;

/// The file `name` the child's answer carries.
pub(super) fn answered(files: &mut Vec<(String, Vec<u8>)>, name: &str) -> BridgeResult<Vec<u8>> {
    let at = files
        .iter()
        .position(|(known, _)| known == name)
        .ok_or_else(|| failed(format!("the render child's answer lacks its file {name}")))?;
    Ok(files.swap_remove(at).1)
}

/// Each image a markdown text shows, as it is written and as the job reads it: resolved
/// against `base` (a markdown file's directory; the workspace for inline markdown). An image
/// named by a web address is refused: nothing is fetched.
fn image_paths(markdown: &str, base: Option<&Path>) -> BridgeResult<Vec<(String, String)>> {
    let mut found = Vec::new();
    for source in devagotchi_documents::markdown::images(markdown)? {
        if source.contains("://") || source.starts_with("data:") {
            return Err(BridgeError::new(
                "invalid_request",
                format!(
                    "the image {source} is not a file on this machine; documents show only the machine's files (read_url does not save images)"
                ),
            ));
        }
        let path = match base {
            Some(base) if !Path::new(&source).is_absolute() && !source.starts_with('~') => {
                base.join(&source).display().to_string()
            }
            _ => source.clone(),
        };
        found.push((source, path));
    }
    Ok(found)
}

/// A frame file name and the job's markdown images: a markdown text's images
/// ([`image_paths`]), each read through the grant.
pub(super) fn images(
    files: &Scope<'_>,
    markdown: &str,
    base: Option<&Path>,
) -> BridgeResult<Vec<(String, Vec<u8>)>> {
    let mut found = Vec::new();
    for (source, path) in image_paths(markdown, base)? {
        let whole = files.whole(&path, MAX_DOCUMENT_BYTES, &|size| {
            BridgeError::new(
                REFUSAL_DOCUMENT_TOO_LARGE,
                format!("the image {source} is {size} bytes; at most {MAX_DOCUMENT_BYTES} (MAX_DOCUMENT_BYTES)"),
            )
        })?;
        found.push((source, whole.bytes));
    }
    Ok(found)
}

/// The images a document request's markdown shows, as its job will read them: what an
/// account's grant must cover besides the paths the request names (`FileOperation::paths`).
/// A `write_pdf` from a markdown file reads that file here, through `files`, to find them.
pub(in crate::broker) fn named_images(
    files: &Scope<'_>,
    request: &RequestBody,
) -> BridgeResult<Vec<String>> {
    let named = match request {
        RequestBody::PdfWrite(PdfWriteInput {
            markdown,
            source_path,
            ..
        })
        | RequestBody::DocxWrite(DocxWriteInput {
            markdown,
            source_path,
            ..
        }) => match (markdown, source_path) {
            (Some(markdown), None) => image_paths(markdown, None)?,
            (None, Some(source)) => {
                let whole = markdown_file(files, source)?;
                let text = String::from_utf8(whole.bytes).map_err(|_| {
                    BridgeError::new("invalid_request", format!("{source} is not UTF-8 text"))
                })?;
                image_paths(&text, Path::new(&whole.path).parent())?
            }
            _ => {
                return Err(BridgeError::new(
                    "invalid_request",
                    "give markdown or source_path, not both and not neither",
                ));
            }
        },
        // Inserted markdown's images, as `pdf_edit` reads them: relative to the workspace.
        RequestBody::PdfEdit(input) => {
            let mut markdowns = String::new();
            for operation in &input.operations {
                if let PdfOperation::Insert {
                    markdown: Some(markdown),
                    source_path: None,
                    ..
                } = operation
                {
                    markdowns.push_str(markdown);
                    markdowns.push_str("\n\n");
                }
            }
            image_paths(&markdowns, None)?
        }
        _ => Vec::new(),
    };
    Ok(named.into_iter().map(|(_, path)| path).collect())
}

/// The document at `path`, read whole through the grant, refused past `MAX_DOCUMENT_BYTES`.
pub(super) fn document(files: &Scope<'_>, path: &str) -> BridgeResult<crate::files::Whole> {
    files.whole(path, MAX_DOCUMENT_BYTES, &|size| {
        BridgeError::new(
            REFUSAL_DOCUMENT_TOO_LARGE,
            format!("{path} is {size} bytes; at most {MAX_DOCUMENT_BYTES} (MAX_DOCUMENT_BYTES)"),
        )
    })
}

/// A markdown file, read whole through the grant, refused past `MAX_MARKDOWN_BYTES`.
pub(super) fn markdown_file(files: &Scope<'_>, path: &str) -> BridgeResult<crate::files::Whole> {
    files.whole(path, MAX_MARKDOWN_BYTES, &|size| {
        BridgeError::new(
            REFUSAL_DOCUMENT_LIMIT,
            format!("{path} is {size} bytes; markdown is at most {MAX_MARKDOWN_BYTES} (MAX_MARKDOWN_BYTES)"),
        )
    })
}

/// `expected`, compared with the SHA-256 of what was read: a file changed since is refused
/// before anything renders.
pub(super) fn unchanged(shown: &str, bytes: &[u8], expected: Option<&str>) -> BridgeResult<()> {
    match expected {
        Some(expected) if !hex::encode(Sha256::digest(bytes)).eq_ignore_ascii_case(expected) => {
            Err(BridgeError::new(
                "changed_since_read",
                format!(
                    "{shown} changed since that SHA-256 was taken; read it again before editing"
                ),
            ))
        }
        _ => Ok(()),
    }
}
