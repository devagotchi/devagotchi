//! `read_file`'s answer on both surfaces (this machine's, a hub's). Any file but a document is
//! the file's content as one JSON text block, as every answer is (`crate::outputs`, TOK2). A
//! document (DOC7) answers its parts as one JSON text, every page image taken out of it and
//! handed to the model as image content after it, each named by its page.

use devagotchi_contracts::{BridgeError, DocumentShown, ResponseBody};
use rmcp::{
    Json,
    model::{CallToolResult, ContentBlock},
};

use crate::unexpected;

/// The tool answer for what the broker answered a `read_file`.
pub fn read_answer(answer: ResponseBody) -> Result<CallToolResult, Json<BridgeError>> {
    match answer {
        ResponseBody::File(content) => {
            // A page that is not the whole file says how much is left and how to read it.
            let next = crate::concise::file_next(&content);
            let mut value = serde_json::to_value(content)
                .map_err(|error| Json(BridgeError::new("internal_error", error.to_string())))?;
            if let (Some(next), Some(fields)) = (next, value.as_object_mut()) {
                fields.insert("next".into(), next.into());
            }
            Ok(CallToolResult::structured(value))
        }
        ResponseBody::Shown(shown) => Ok(shown_result(shown)),
        other => Err(Json(unexpected("file", &other))),
    }
}

/// A document's parts as text, then each page image as an image.
pub fn shown_result(mut shown: DocumentShown) -> CallToolResult {
    let mut images = Vec::new();
    for part in &mut shown.parts {
        if let Some(image) = &mut part.image {
            let label = match part.page {
                Some(page) => format!("page {page}"),
                None => "image".to_owned(),
            };
            images.push((
                label,
                std::mem::take(&mut image.data),
                image.mime_type.clone(),
            ));
        }
    }
    let text = serde_json::to_string(&shown)
        .unwrap_or_else(|error| format!("{{\"code\":\"internal_error\",\"message\":\"{error}\"}}"));
    let mut content = vec![ContentBlock::text(text)];
    for (label, data, mime_type) in images {
        content.push(ContentBlock::text(label));
        content.push(ContentBlock::image(data, mime_type));
    }
    CallToolResult::success(content)
}

#[cfg(test)]
mod tests {
    use devagotchi_contracts::{
        DocumentFormat, FileContent, ShownAs, ShownImage, ShownPart, visual_tokens,
    };

    use super::*;

    #[test]
    fn a_text_file_answers_exactly_as_it_did_and_a_document_hands_its_images_over() {
        let content = FileContent {
            path: "/w/notes.txt".into(),
            size: 6,
            offset: 0,
            text: Some("plain\n".into()),
            bytes_base64: None,
            next_offset: 6,
            eof: true,
            modified_ms: Some(1),
            identity: None,
            sha256: Some("a".repeat(64)),
            start_line: None,
            next_line: None,
            total_lines: None,
        };
        // What `Json<FileContent>` answered before: the value as structured content and the
        // same JSON as text.
        let before = CallToolResult::structured(serde_json::to_value(&content).unwrap());
        let now = read_answer(ResponseBody::File(content))
            .map_err(|e| e.0)
            .unwrap();
        assert_eq!(
            serde_json::to_string(&now).unwrap(),
            serde_json::to_string(&before).unwrap()
        );

        let shown = DocumentShown {
            path: "/w/a.pdf".into(),
            format: DocumentFormat::Pdf,
            total: 2,
            next_offset: None,
            parts: vec![
                ShownPart {
                    page: Some(1),
                    shown_as: ShownAs::Text,
                    why: None,
                    text: Some("Minutes".into()),
                    image: None,
                    tokens: 2,
                    truncated: false,
                },
                ShownPart {
                    page: Some(2),
                    shown_as: ShownAs::Image,
                    why: Some("no text layer (a scan or a picture)".into()),
                    text: None,
                    image: Some(ShownImage {
                        mime_type: "image/png".into(),
                        width: 924,
                        height: 1307,
                        data: "iVBORw0KGgo=".into(),
                    }),
                    tokens: visual_tokens(924, 1307),
                    truncated: false,
                },
            ],
            tokens: 2 + visual_tokens(924, 1307),
            notes: Vec::new(),
            sheet: None,
            range: None,
            sheets: Vec::new(),
            sha256: "b".repeat(64),
        };
        let answer = read_answer(ResponseBody::Shown(shown))
            .map_err(|e| e.0)
            .unwrap();
        // No structured content: a client that shows only that would drop the images.
        assert!(answer.structured_content.is_none());
        let value = serde_json::to_value(&answer).unwrap();
        let blocks = value["content"].as_array().unwrap();
        assert_eq!(blocks.len(), 3);
        let text = blocks[0]["text"].as_str().unwrap();
        assert!(!text.contains("iVBORw0KGgo"), "{text}");
        assert!(text.contains("\"as\":\"image\"") && text.contains("\"tokens\":1551"));
        assert_eq!(blocks[1]["text"], "page 2");
        assert_eq!(
            (
                &blocks[2]["type"],
                &blocks[2]["data"],
                &blocks[2]["mimeType"]
            ),
            (
                &serde_json::json!("image"),
                &serde_json::json!("iVBORw0KGgo="),
                &serde_json::json!("image/png")
            )
        );
        let other = read_answer(ResponseBody::Pdf(
            serde_json::from_value(serde_json::json!({
                "path": "/w/a.pdf", "total_pages": 0, "from": 0, "to": 0, "pages": [],
                "encrypted": false, "sha256": "c"
            }))
            .unwrap(),
        ));
        assert_eq!(other.unwrap_err().0.code, "unexpected_broker_response");
    }
}
