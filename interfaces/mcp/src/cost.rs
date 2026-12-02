//! What a call and a tool list cost an AI, measured where each surface answers, the same way
//! on both (token economy, TOK1): the answer's bytes as sent, the arguments' bytes, the time it
//! took, its text in estimated tokens and its images in exact visual tokens
//! (`devagotchi_contracts::{text_tokens, visual_tokens}`).

use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use devagotchi_contracts::{CallCost, ListCost, text_tokens, visual_tokens};
use rmcp::model::{CallToolResponse, ContentBlock, JsonObject, Tool};

fn bytes_of(value: &impl serde::Serialize) -> u64 {
    serde_json::to_vec(value).map_or(0, |bytes| bytes.len() as u64)
}

/// An image block's visual tokens, from the image's own header; 0 when it cannot be read.
fn image_tokens(data: &str) -> u64 {
    BASE64
        .decode(data)
        .ok()
        .and_then(|bytes| crate::image::dimensions(&bytes))
        .map_or(0, |(width, height)| visual_tokens(width, height))
}

/// What one call cost: `arguments` as received, `answer` as it is sent, after `took`.
pub fn call(
    arguments: Option<&JsonObject>,
    answer: &Result<CallToolResponse, rmcp::ErrorData>,
    took: Duration,
) -> CallCost {
    fn sent(value: &impl serde::Serialize) -> (u64, u64, u64) {
        let text = serde_json::to_string(value).unwrap_or_default();
        (text.len() as u64, text_tokens(&text), 0)
    }
    let (answer_bytes, tokens, visual) = match answer {
        Ok(CallToolResponse::Complete(result)) => {
            let mut tokens = result
                .structured_content
                .as_ref()
                .map_or(0, |value| text_tokens(&value.to_string()));
            let mut visual = 0;
            for block in &result.content {
                match block {
                    ContentBlock::Text(text) => tokens += text_tokens(&text.text),
                    ContentBlock::Image(image) => visual += image_tokens(&image.data),
                    // Audio, resources and any later kind: counted as the text they are sent as.
                    other => {
                        tokens += text_tokens(&serde_json::to_string(other).unwrap_or_default())
                    }
                }
            }
            (bytes_of(result), tokens, visual)
        }
        Ok(CallToolResponse::InputRequired(asked)) => sent(asked),
        Ok(CallToolResponse::Task(task)) => sent(task),
        // rmcp's response is non-exhaustive: a later kind weighs nothing until it is named.
        Ok(_) => (0, 0, 0),
        Err(error) => sent(error),
    };
    CallCost {
        answer_bytes,
        argument_bytes: arguments.map_or(0, bytes_of),
        duration_ms: u64::try_from(took.as_millis()).unwrap_or(u64::MAX),
        text_tokens: tokens,
        visual_tokens: visual,
    }
}

/// What `tools` and `instructions` cost an AI before its first call.
pub fn tool_list(tools: &[Tool], instructions: &str) -> ListCost {
    let listed = serde_json::to_string(tools).unwrap_or_default();
    ListCost {
        tools: tools.len() as u64,
        tools_bytes: listed.len() as u64,
        instructions_bytes: instructions.len() as u64,
        text_tokens: text_tokens(&listed) + text_tokens(instructions),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::model::CallToolResult;

    #[test]
    fn an_answer_is_weighed_as_sent_with_its_images_counted_exactly() {
        // A PNG's header, enough for its size: 56×30 pixels is 2×2 tiles.
        let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
        png.extend(b"IHDR");
        png.extend(56u32.to_be_bytes());
        png.extend(30u32.to_be_bytes());
        let answer: Result<CallToolResponse, rmcp::ErrorData> = Ok(CallToolResult::success(vec![
            ContentBlock::text("12345678"),
            ContentBlock::image(BASE64.encode(&png), "image/png"),
        ])
        .into());
        let arguments = serde_json::json!({"path": "/a.png"});
        let cost = call(arguments.as_object(), &answer, Duration::from_millis(12));
        assert_eq!(cost.visual_tokens, 4);
        assert_eq!(cost.text_tokens, 2);
        assert_eq!(cost.duration_ms, 12);
        assert_eq!(cost.argument_bytes, r#"{"path":"/a.png"}"#.len() as u64);
        let Ok(CallToolResponse::Complete(sent)) = &answer else {
            unreachable!()
        };
        assert_eq!(
            cost.answer_bytes,
            serde_json::to_vec(sent).unwrap().len() as u64
        );
    }

    /// What three representative answers weigh as sent, printed for the token-economy plan's
    /// receipts: a job's output page (4 frames of 1 KiB), a text file's first page and a
    /// directory of 50 entries.
    #[test]
    fn representative_answers_weigh_what_the_plan_records() {
        use devagotchi_contracts::{
            FileContent, FileEntry, FileListing, OperationState, OperationView, OutputFrame,
            OutputPage,
        };
        use rmcp::handler::server::tool::IntoCallToolResult;

        fn sent<T: serde::Serialize + schemars::JsonSchema + 'static>(answer: T) -> u64 {
            let answer = crate::outputs::one_payload(rmcp::Json(answer).into_call_tool_result());
            call(None, &answer, Duration::ZERO).answer_bytes
        }
        let line = "test result: ok. 12 passed; 0 failed; 0 ignored; finished in 0.05s
";
        let kib = line.repeat(1024 / line.len() + 1)[..1024].to_string();
        let page = OutputPage {
            operation_id: "op-1".into(),
            frames: (1..=4)
                .map(|sequence| OutputFrame {
                    sequence,
                    stream: "stdout".into(),
                    bytes_base64: BASE64.encode(&kib),
                    text: kib.clone(),
                })
                .collect(),
            next_cursor: 4,
            gap: false,
            earliest_retained_sequence: 1,
            latest_sequence: 4,
            has_more: false,
            operation: OperationView {
                operation_id: "op-1".into(),
                executable: "/bin/sh".into(),
                args: vec!["-c".into(), "cargo test".into()],
                cwd: "/home/me/project".into(),
                deadline_ms: 1_800_000_000_000,
                state: OperationState::Succeeded,
                created_at_ms: 1_790_000_000_000,
                updated_at_ms: 1_790_000_005_000,
                exit_code: Some(0),
                detail: None,
                ownership_scope: "root process and its inherited process group".into(),
                cancellation_requested: false,
                output_complete: true,
                interactive: None,
            },
        };
        // The first page a read_file without max_bytes returns.
        let text = kib.repeat(devagotchi_contracts::DEFAULT_FILE_READ_BYTES / 1024);
        let file = FileContent {
            path: "/home/me/project/src/main.rs".into(),
            size: 100_000,
            offset: 0,
            next_offset: text.len() as u64,
            text: Some(text),
            bytes_base64: None,
            eof: false,
            modified_ms: Some(1_790_000_000_000),
            identity: Some("2049:1234567".into()),
            sha256: None,
            start_line: None,
            next_line: None,
            total_lines: None,
        };
        let listing = FileListing {
            path: "/home/me/project/src".into(),
            entries: (0..50)
                .map(|n| FileEntry {
                    path: format!("module_{n}.rs"),
                    kind: "file".into(),
                    size: Some(4096 + n),
                    modified_ms: Some(1_790_000_000_000 + n),
                    error: None,
                    name_lossy: false,
                })
                .collect(),
            truncated: false,
            next_cursor: None,
            next: None,
        };
        let concise = devagotchi_contracts::AnswerDetail::Concise;
        let file = crate::shown::read_answer(devagotchi_contracts::ResponseBody::File(file))
            .map(Into::into)
            .map_err(|_| rmcp::ErrorData::internal_error("read_file", None));
        let weighed = [
            (
                "operation_read",
                sent(crate::concise::output(page, concise)),
            ),
            (
                "read_file",
                call(None, &crate::outputs::one_payload(file), Duration::ZERO).answer_bytes,
            ),
            (
                "list_directory",
                sent(crate::concise::listing(listing, concise)),
            ),
        ];
        println!("answer bytes: {weighed:?}");
        assert!(weighed.iter().all(|(_, bytes)| *bytes > 0));
    }
}
