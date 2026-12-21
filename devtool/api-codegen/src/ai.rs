//! How an AI may call each endpoint, in the generated client: the `ai` of its constant and,
//! for an endpoint that is also an MCP tool, who fills each field of its input
//! (`.ai/areas/hub-agenticff/agenticff-factory-flow.md` §3.1).

use devagotchi_contracts::{Ai, AiFacet, Endpoint, field_classes};

use crate::domains::Schemas;

/// `text` as a TypeScript string literal.
pub(crate) fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A field's name as an object key: bare when it is an identifier, quoted otherwise.
fn key(field: &str) -> String {
    let mut chars = field.chars();
    let identifier = chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
    if identifier {
        field.to_string()
    } else {
        quoted(field)
    }
}

/// The endpoint's `ai`, as the TypeScript object its constant carries.
pub(crate) fn literal(ai: Ai) -> String {
    match ai {
        Ai::Tool(facet) => format!(
            "{{ kind: \"{kind}\", tool: {tool}, scope: {scope}, effect: \"{effect}\", anchor: {anchor} }}",
            kind = ai.kind(),
            tool = quoted(facet.tool),
            scope = facet.scope.map_or_else(|| "null".to_string(), quoted),
            effect = facet.effect.as_str(),
            anchor = quoted(facet.anchor),
        ),
        Ai::PersonOnly(why) | Ai::Later(why) => {
            format!("{{ kind: \"{}\", why: {} }}", ai.kind(), quoted(why))
        }
    }
}

/// The tool an endpoint also is and the input whose fields it classes, when it is a tool that
/// takes an input.
pub(crate) fn classed(endpoint: &Endpoint) -> Option<(AiFacet, &'static str)> {
    Some((endpoint.ai.tool()?, endpoint.input?))
}

/// For an endpoint that is also a tool, the constant saying who fills each field of its input
/// (`<camel>Fields`), which TypeScript holds to the input's fields; nothing for any other. It
/// refuses a tool whose input has a field with no class.
pub(crate) fn fields(
    endpoint: &Endpoint,
    camel: &str,
    schemas: &Schemas,
) -> Result<Option<String>, String> {
    let Some((facet, input)) = classed(endpoint) else {
        return Ok(None);
    };
    let schema = schemas.get(input).ok_or_else(|| {
        format!(
            "{}: its input `{input}` has no JSON Schema among the types \
             devtool/api-codegen/src/domains.rs registers for its domain",
            endpoint.name
        )
    })?;
    let classes = field_classes(&schema()).map_err(|error| {
        format!(
            "{}: it is the MCP tool `{}`, so every field of its input `{input}` needs a class, \
             and {error}",
            endpoint.name, facet.tool
        )
    })?;
    let entries = classes
        .iter()
        .map(|(field, class)| format!("{}: \"{}\"", key(field), class.as_str()))
        .collect::<Vec<_>>();
    let object = if entries.is_empty() {
        "{}".to_string()
    } else {
        format!("{{ {} }}", entries.join(", "))
    };
    Ok(Some(format!(
        "/** Who fills each field of `{camel}`'s input: the hub (`known`), the AI (`ai`), the \
         person when asked (`ask`), or the person only, on the hub's own page (`secret`). */\n\
         export const {camel}Fields = {object} as const satisfies Record<keyof {input}, FieldClass>;\n"
    )))
}
