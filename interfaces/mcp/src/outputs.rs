//! What a tool's answer is on the wire, on both surfaces: one compact JSON text block, and
//! nothing else (token economy, TOK2, approved 2026-12-02).
//!
//! rmcp's `Json<T>` writes an answer twice, as a text block and as `structuredContent`
//! (`CallToolResult::structured`), and advertises an `outputSchema` for it. Clients take one
//! copy or the other (Claude Code passes only `structuredContent` to the model, Codex
//! serializes it; claude-code#79944), so the second copy only cost bytes, and an advertised
//! schema could refuse an answer that gained a field while a client held an old list. So the
//! router drops every output schema ([`lean`]), and every answer leaves with its
//! `structuredContent` dropped ([`one_payload`]): the data travels once, as text, the same to
//! every client. A refusal is `isError: true` with its `{code, message}` in that same text
//! block ([`refused`]). Rust keeps its typed answers; only the MCP wrapping changes.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::model::{CallToolResponse, CallToolResult, ContentBlock};
use serde_json::Value;

/// `router` as the surface serves it: no tool declares an output schema, and each input
/// schema leaves out what a model never reads (`crate::inputs`, TOK3).
pub fn lean<S>(mut router: ToolRouter<S>) -> ToolRouter<S> {
    for route in router.map.values_mut() {
        route.attr.output_schema = None;
        let mut input = route.attr.input_schema.as_ref().clone();
        crate::inputs::lean(&mut input);
        route.attr.input_schema = std::sync::Arc::new(input);
    }
    router
}

/// `answer` with its data once: a structured answer's `structuredContent` is dropped, its text
/// block (the same JSON, compact) kept; anything else is left as it is.
pub fn one_payload(
    answer: Result<CallToolResponse, rmcp::ErrorData>,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    match answer {
        Ok(CallToolResponse::Complete(mut result)) => {
            if let Some(value) = result.structured_content.take()
                && !result
                    .content
                    .first()
                    .and_then(ContentBlock::as_text)
                    .is_some_and(|text| text.text == value.to_string())
            {
                result
                    .content
                    .insert(0, ContentBlock::text(value.to_string()));
            }
            Ok(CallToolResponse::Complete(result))
        }
        other => other,
    }
}

/// A refusal made around the tools (an API-key limit, early access, refused arguments): a
/// tool execution error whose one text block is `refusal` as compact JSON.
pub fn refused(refusal: &impl serde::Serialize) -> CallToolResult {
    let text = serde_json::to_string(refusal).expect("a refusal serializes");
    CallToolResult::error(vec![ContentBlock::text(text)])
}

/// The answer's data: its first text block read as JSON, when it is JSON.
pub fn payload(result: &CallToolResult) -> Option<Value> {
    let text = result.content.first()?.as_text()?;
    serde_json::from_str(&text.text).ok()
}

/// The answer's data, from a `tools/call` result as it travels (`{"content": [{"type":
/// "text", "text": "{...}"}], ...}`); `Value::Null` when it holds none. What a test or a client
/// of this crate reads where it read `structuredContent` before.
pub fn payload_of(result: &Value) -> Value {
    result["content"][0]["text"]
        .as_str()
        .and_then(|text| serde_json::from_str(text).ok())
        .unwrap_or(Value::Null)
}

/// Keywords whose value is one schema.
pub const ONE_SCHEMA: [&str; 11] = [
    "items",
    "additionalProperties",
    "additionalItems",
    "not",
    "if",
    "then",
    "else",
    "contains",
    "propertyNames",
    "unevaluatedItems",
    "unevaluatedProperties",
];
/// Keywords whose value is a list of schemas.
pub const SCHEMA_LISTS: [&str; 4] = ["anyOf", "allOf", "oneOf", "prefixItems"];
/// Keywords whose value maps names to schemas.
pub const NAMED_SCHEMAS: [&str; 4] = ["properties", "patternProperties", "$defs", "definitions"];

/// Where `schema` holds a boolean in a schema's place, as `/`-joined paths; empty when it
/// holds none. schemars writes `true` for a `serde_json::Value` with no doc comment, and an
/// MCP client on the TypeScript SDK refuses the whole tool list over one (B3). A boolean
/// `additionalProperties` is not counted: `false` is how an input is closed, and clients
/// take it.
pub fn boolean_schemas(schema: &Value) -> Vec<String> {
    fn walk(schema: &Value, path: &str, found: &mut Vec<String>) {
        let Value::Object(rules) = schema else { return };
        for (keyword, rule) in rules {
            let here = format!("{path}/{keyword}");
            let keyword = keyword.as_str();
            let check = |each: &Value, at: String, found: &mut Vec<String>| {
                if each.is_boolean() {
                    found.push(at);
                } else {
                    walk(each, &at, found);
                }
            };
            if NAMED_SCHEMAS.contains(&keyword) {
                if let Value::Object(named) = rule {
                    for (name, each) in named {
                        check(each, format!("{here}/{name}"), found);
                    }
                }
            } else if keyword == "additionalProperties" && rule.is_boolean() {
                // `false` closes an input (I1); every client takes a boolean here.
            } else if ONE_SCHEMA.contains(&keyword) {
                check(rule, here, found);
            } else if SCHEMA_LISTS.contains(&keyword) {
                if let Value::Array(schemas) = rule {
                    for (n, each) in schemas.iter().enumerate() {
                        check(each, format!("{here}/{n}"), found);
                    }
                }
            }
        }
    }
    let mut found = Vec::new();
    walk(schema, "", &mut found);
    found
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_structured_answer_leaves_as_one_text_block_and_a_refusal_as_an_error_with_its_code() {
        let value = json!({"path": "/a", "size": 5});
        let answer = one_payload(Ok(CallToolResult::structured(value.clone()).into()));
        let Ok(CallToolResponse::Complete(sent)) = answer else {
            panic!("a complete answer")
        };
        assert_eq!(sent.structured_content, None);
        assert_eq!(sent.content.len(), 1, "the data once");
        assert_eq!(payload(&sent), Some(value.clone()));
        assert_eq!(sent.is_error, Some(false));
        let wire = serde_json::to_value(&sent).unwrap();
        assert!(wire.get("structuredContent").is_none(), "{wire}");
        assert_eq!(payload_of(&wire), value);

        let refusal = refused(&json!({"code": "key_denied", "message": "no"}));
        assert_eq!(refusal.is_error, Some(true));
        assert_eq!(refusal.structured_content, None);
        assert_eq!(payload(&refusal).unwrap()["code"], "key_denied");
        let refusal = one_payload(Ok(CallToolResult::structured_error(
            json!({"code": "not_found"}),
        )
        .into()));
        let Ok(CallToolResponse::Complete(refusal)) = refusal else {
            panic!("a complete answer")
        };
        assert_eq!((refusal.is_error, refusal.content.len()), (Some(true), 1));
        assert_eq!(payload(&refusal).unwrap()["code"], "not_found");

        // An image answer keeps its blocks; a protocol error stays one.
        let image = CallToolResult::success(vec![ContentBlock::text("a.png: image/png")]);
        let Ok(CallToolResponse::Complete(kept)) = one_payload(Ok(image.clone().into())) else {
            panic!("a complete answer")
        };
        assert_eq!(kept, image);
        assert!(one_payload(Err(rmcp::ErrorData::invalid_params("no tool", None))).is_err());
        assert_eq!(payload_of(&json!({"content": []})), Value::Null);
    }

    #[test]
    fn a_boolean_in_a_schemas_place_is_found_and_a_closing_false_is_not() {
        let schema = json!({
            "type": "object",
            "additionalProperties": false,
            "properties": { "progress": true, "never": false, "list": { "type": "array", "items": true } },
            "anyOf": [true, { "type": "object" }],
            "uniqueItems": true,
        });
        let mut found = boolean_schemas(&schema);
        found.sort();
        assert_eq!(
            found,
            [
                "/anyOf/0",
                "/properties/list/items",
                "/properties/never",
                "/properties/progress"
            ]
        );
    }
}
