//! Each endpoint that is also an MCP tool, held to the tool the hub serves
//! (`.ai/agenticff/plans/agenticff-factory-flow.md` §3.1): the tool takes the endpoint's input minus
//! its `known` fields (the hub fills them) and its `secret` ones (only the person, on the hub's
//! own page), each field the same and required alike; and no tool's input holds a `secret`
//! field at all. Both are read from the schemas as `tools/list` sends them
//! (`devagotchi_hub::engine::api::tool_inputs`), so what is checked is what an AI is given.

use std::collections::{BTreeMap, BTreeSet};

use devagotchi_contracts::{Endpoint, FIELD_CLASS_KEY, FieldClass, field_classes};
use serde_json::{Map, Value};

use crate::domains::Schemas;

/// Each tool's input schema as `tools/list` sends it, by the tool's name.
pub(crate) type Served = BTreeMap<String, Map<String, Value>>;

/// An object schema's fields and the names of those it requires.
fn shape(schema: &Map<String, Value>) -> (Map<String, Value>, BTreeSet<String>) {
    let fields = schema
        .get("properties")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let required = schema
        .get("required")
        .and_then(Value::as_array)
        .map(|names| {
            names
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    (fields, required)
}

/// What is wrong with the tool `endpoint` also is: the hub serves no tool of that name, or the
/// tool's fields or required fields are not the endpoint's input's without its `known` and
/// `secret` ones. Nothing for an endpoint that is not a tool. `schemas` are the endpoint's
/// domain's, `served` every tool the hub serves.
pub(crate) fn problems(endpoint: &Endpoint, schemas: &Schemas, served: &Served) -> Vec<String> {
    let Some(facet) = endpoint.ai.tool() else {
        return Vec::new();
    };
    let (name, tool) = (endpoint.name, facet.tool);
    let Some(served) = served.get(tool) else {
        return vec![format!(
            "{name}: it is the MCP tool `{tool}`, which the hub does not serve"
        )];
    };
    // The endpoint's input as `tools/list` would send it, and who fills each of its fields.
    let (mut fields, mut required, classes) = match endpoint.input {
        None => (Map::new(), BTreeSet::new(), BTreeMap::new()),
        Some(input) => {
            let Some(schema) = schemas.get(input).map(|schema| schema()) else {
                return vec![format!(
                    "{name}: its input `{input}` has no JSON Schema among the types \
                     devtool/api-codegen/src/domains.rs registers for its domain"
                )];
            };
            let classes = match field_classes(&schema) {
                Ok(classes) => classes,
                Err(error) => return vec![format!("{name}: its input `{input}`: {error}")],
            };
            let mut lean = schema.as_object().cloned().unwrap_or_default();
            devagotchi_mcp::inputs::lean(&mut lean);
            let (fields, required) = shape(&lean);
            (fields, required, classes)
        }
    };
    for (field, class) in &classes {
        if matches!(class, FieldClass::Known | FieldClass::Secret) {
            fields.remove(field);
            required.remove(field);
        }
    }
    let (taken, takes_required) = shape(served);
    let mut problems = Vec::new();
    let names: BTreeSet<&String> = fields.keys().chain(taken.keys()).collect();
    for field in names {
        match (fields.get(field), taken.get(field)) {
            (Some(wanted), Some(given)) if wanted == given => {}
            (Some(wanted), Some(given)) => problems.push(format!(
                "{name}: its tool `{tool}` takes the field `{field}` as {given}, the endpoint as \
                 {wanted}"
            )),
            (Some(_), None) => problems.push(format!(
                "{name}: its tool `{tool}` does not take the field `{field}`"
            )),
            (None, _) => problems.push(match classes.get(field.as_str()) {
                Some(class @ (FieldClass::Known | FieldClass::Secret)) => format!(
                    "{name}: its tool `{tool}` takes the field `{field}`, which is `{}`, so no \
                     tool takes it",
                    class.as_str()
                ),
                _ => format!(
                    "{name}: its tool `{tool}` takes the field `{field}`, which the endpoint's \
                     input has not"
                ),
            }),
        }
    }
    if required != takes_required {
        problems.push(format!(
            "{name}: its tool `{tool}` requires {takes_required:?}, the endpoint's input \
             {required:?}"
        ));
    }
    problems
}

/// Every place a served tool's input holds a field classed `secret`, as `<tool>: <pointer>`:
/// none may.
pub(crate) fn secrets(served: &Served) -> Vec<String> {
    fn walk(value: &Value, at: &str, tool: &str, found: &mut Vec<String>) {
        match value {
            Value::Object(rules) => {
                if rules.get(FIELD_CLASS_KEY).and_then(Value::as_str)
                    == Some(FieldClass::Secret.as_str())
                {
                    found.push(format!("{tool}: {at} is a secret field"));
                }
                for (key, rule) in rules {
                    walk(rule, &format!("{at}/{key}"), tool, found);
                }
            }
            Value::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    walk(item, &format!("{at}/{i}"), tool, found);
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    for (tool, schema) in served {
        walk(&Value::Object(schema.clone()), "", tool, &mut found);
    }
    found
}
