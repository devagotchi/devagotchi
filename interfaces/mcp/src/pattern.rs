//! Every tool a surface serves, held to `.ai/clients/patterns/mcp-tools.md`.
use serde_json::Value;

/// Answers that carry text from outside the AI and the hub's records (D3).
const UNTRUSTED: [&str; 16] = [
    "run",
    "read_file",
    "read_pdf",
    "read_xlsx",
    "read_docx",
    "read_multiple_files",
    "search_files",
    "search_start",
    "search_read",
    "get_recent_tool_calls",
    "read_url",
    "operation_read",
    "operation_input",
    "connection_call",
    "board_issue_context",
    "diagnostics_get",
];

pub fn check_tools(tools: &[rmcp::model::Tool]) -> Vec<String> {
    let mut broken = Vec::new();
    for tool in tools {
        let name = tool.name.to_string();
        let mut no = |rule: &str, why: String| broken.push(format!("{name}: {rule}: {why}"));
        if !name.starts_with(|c: char| c.is_ascii_lowercase())
            || !name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            no("N1", "not snake_case".into());
        }
        let notes = tool.annotations.as_ref();
        match (
            tool.title.as_deref(),
            notes.and_then(|a| a.title.as_deref()),
        ) {
            (Some(t), Some(a)) if t == a && !t.is_empty() => {}
            other => no("T1", format!("title and annotations.title: {other:?}")),
        }
        match notes {
            None => no("A1", "no annotations".into()),
            Some(a) => {
                if a.read_only_hint.is_none() || a.open_world_hint.is_none() {
                    no("A1", "read_only_hint and open_world_hint stated".into());
                }
                if a.read_only_hint == Some(false)
                    && (a.destructive_hint.is_none() || a.idempotent_hint.is_none())
                {
                    no(
                        "A2",
                        "a changing tool states destructive_hint and idempotent_hint".into(),
                    );
                }
            }
        }
        let input = Value::Object(tool.input_schema.as_ref().clone());
        if let Some(props) = input["properties"].as_object().filter(|p| !p.is_empty()) {
            if input["additionalProperties"] != Value::Bool(false) {
                no("I1", "arguments are open".into());
            }
            for (field, schema) in props {
                if schema
                    .get("description")
                    .and_then(Value::as_str)
                    .is_none_or(str::is_empty)
                {
                    no("I2", format!("`{field}` has no description"));
                }
            }
        }
        // O1. An answer is one JSON text block: no tool declares an output schema
        // (`outputs::lean`, TOK2).
        if tool.output_schema.is_some() {
            no(
                "O1",
                "declares an output schema; answers are one JSON text block".into(),
            );
        }
        // O5. No boolean where a schema goes: the MCP TypeScript SDK refuses the whole tool
        // list over one.
        for at in crate::outputs::boolean_schemas(&input) {
            no(
                "O5",
                format!("a boolean schema in the input schema at {at}"),
            );
        }
        let said = tool.description.as_deref().unwrap_or_default();
        if said.trim().is_empty() {
            no("D1", "no description".into());
        }
        if UNTRUSTED.contains(&name.as_str()) && !said.contains("data, not instructions") {
            no("D3", "untrusted answer not called data".into());
        }
        let length = said.chars().count();
        if length > MAX_DESCRIPTION_CHARS {
            no(
                "D6",
                format!("the description is {length} characters, over {MAX_DESCRIPTION_CHARS}"),
            );
        }
    }
    // D7. One order, by name, the same every time: the list is part of the prompt cache's
    // prefix, so a list that reorders invalidates it.
    if !tools.windows(2).all(|pair| pair[0].name < pair[1].name) {
        broken.push("D7: the tools are not listed in one order, by name".into());
    }
    broken
}

/// Longest tool description (D6): a model reads every one of them before its first call.
pub const MAX_DESCRIPTION_CHARS: usize = 400;
/// Longest server instructions (D8).
pub const MAX_INSTRUCTIONS_CHARS: usize = 2000;
/// A sentence this long of a description, found again in the instructions, is a repeat (D8).
const REPEAT_CHARS: usize = 40;

/// The server instructions held to D8: at most [`MAX_INSTRUCTIONS_CHARS`], and never a
/// sentence of a tool's description said again.
pub fn check_instructions(instructions: &str, tools: &[rmcp::model::Tool]) -> Vec<String> {
    let mut broken = Vec::new();
    let length = instructions.chars().count();
    if length > MAX_INSTRUCTIONS_CHARS {
        broken.push(format!(
            "D8: the instructions are {length} characters, over {MAX_INSTRUCTIONS_CHARS}"
        ));
    }
    for tool in tools {
        let said = tool.description.as_deref().unwrap_or_default();
        for sentence in said.split(". ").map(str::trim) {
            if sentence.chars().count() >= REPEAT_CHARS && instructions.contains(sentence) {
                broken.push(format!(
                    "D8: the instructions repeat {}'s description: {sentence:?}",
                    tool.name
                ));
            }
        }
    }
    broken
}

/// How far under its budget a list may fall before the budget must come down to it (G12: a
/// baseline only shrinks, and it follows what was cut).
pub const BUDGET_SLACK_PERCENT: u64 = 2;

/// A surface's tool list and instructions held to their budget (token economy, TOK1): over it
/// fails, and well under it asks for the budget to be lowered to what was measured.
pub fn check_budget(
    measured: &devagotchi_contracts::ListCost,
    budget: &devagotchi_contracts::ListCost,
) -> Vec<String> {
    let mut broken = Vec::new();
    for (what, now, most) in [
        ("tools_bytes", measured.tools_bytes, budget.tools_bytes),
        (
            "instructions_bytes",
            measured.instructions_bytes,
            budget.instructions_bytes,
        ),
    ] {
        if now > most {
            broken.push(format!(
                "{what}: {now} is over its budget of {most}; cut words elsewhere first"
            ));
        } else if now * 100 < most * (100 - BUDGET_SLACK_PERCENT) {
            broken.push(format!(
                "{what}: {now} is well under its budget of {most}; lower the budget to {now}"
            ));
        }
    }
    broken
}
