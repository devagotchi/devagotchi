//! A tool's input schema as `tools/list` sends it, without what a model never reads (token
//! economy, TOK3): rmcp writes each with a `$schema` key, every enum or nested struct as a
//! `$defs` entry behind a `$ref`, an integer's `format` (`uint32`) and `"default": null` on
//! an optional field. The list is part of every session's prompt, so each costs tokens every
//! time; none says anything a client validates by or a model decides with. What a schema
//! accepts is unchanged: a `$ref` used once is replaced by what it names, and a definition
//! used more than once, or by itself, stays.

use serde_json::{Map, Value};

/// Integer and number formats schemars writes; JSON Schema validates none of them.
const NUMBER_FORMATS: [&str; 12] = [
    "uint", "uint8", "uint16", "uint32", "uint64", "int", "int8", "int16", "int32", "int64",
    "float", "double",
];

const DEFS: &str = "#/$defs/";

/// `schema` without its `$schema` key, with every `$defs` entry used once inlined where it is
/// used, and without number formats and `"default": null`.
pub fn lean(schema: &mut Map<String, Value>) {
    schema.remove("$schema");
    if let Some(Value::Object(mut defs)) = schema.remove("$defs") {
        let text =
            Value::Object(schema.clone()).to_string() + &Value::Object(defs.clone()).to_string();
        let once: Vec<String> = defs
            .iter()
            .filter(|(name, body)| {
                let reference = format!("\"{DEFS}{name}\"");
                text.matches(&reference).count() == 1 && !body.to_string().contains(&reference)
            })
            .map(|(name, _)| name.clone())
            .collect();
        let inline: Map<String, Value> = once
            .iter()
            .filter_map(|name| defs.remove(name).map(|body| (name.clone(), body)))
            .collect();
        // A definition may use another that is inlined: resolve inside what is kept, too.
        for body in defs.values_mut() {
            resolve(body, &inline);
        }
        let mut root = Value::Object(std::mem::take(schema));
        resolve(&mut root, &inline);
        if let Value::Object(root) = root {
            *schema = root;
        }
        if !defs.is_empty() {
            schema.insert("$defs".into(), Value::Object(defs));
        }
    }
    let mut root = Value::Object(std::mem::take(schema));
    quiet(&mut root);
    if let Value::Object(root) = root {
        *schema = root;
    }
}

/// Every `$ref` to one of `inline` replaced by the definition, the referring schema's own
/// keywords (its field's `description`) kept over the definition's.
fn resolve(value: &mut Value, inline: &Map<String, Value>) {
    match value {
        Value::Object(rules) => {
            let target = rules
                .get("$ref")
                .and_then(Value::as_str)
                .and_then(|reference| reference.strip_prefix(DEFS))
                .and_then(|name| inline.get(name));
            if let Some(body) = target {
                let mut merged = body.clone();
                if let Value::Object(merged) = &mut merged {
                    rules.remove("$ref");
                    for (keyword, rule) in std::mem::take(rules) {
                        merged.insert(keyword, rule);
                    }
                }
                *value = merged;
                resolve(value, inline);
                return;
            }
            rules.values_mut().for_each(|rule| resolve(rule, inline));
        }
        Value::Array(items) => items.iter_mut().for_each(|item| resolve(item, inline)),
        _ => {}
    }
}

/// No number `format` and no `"default": null`, at any depth.
fn quiet(value: &mut Value) {
    match value {
        Value::Object(rules) => {
            if rules
                .get("format")
                .and_then(Value::as_str)
                .is_some_and(|format| NUMBER_FORMATS.contains(&format))
            {
                rules.remove("format");
            }
            if rules.get("default") == Some(&Value::Null) {
                rules.remove("default");
            }
            for (keyword, rule) in rules.iter_mut() {
                // Names under `properties` are not keywords; their schemas are walked all the same.
                if keyword != "enum" && keyword != "const" && keyword != "default" {
                    quiet(rule);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(quiet),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::lean;

    #[test]
    fn a_lean_schema_accepts_what_it_did_and_says_less() {
        let mut schema = json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "type": "object",
            "additionalProperties": false,
            "properties": {
                "mode": { "$ref": "#/$defs/Mode", "description": "How to write it." },
                "keys": { "type": "array", "items": { "$ref": "#/$defs/Key" } },
                "also": { "type": "array", "items": { "$ref": "#/$defs/Key" } },
                "tree": { "$ref": "#/$defs/Tree" },
                "count": { "type": "integer", "format": "uint32", "minimum": 0, "default": 5 },
                "note": { "type": ["string", "null"], "default": null },
                "when": { "type": "string", "format": "date-time" }
            },
            "$defs": {
                "Mode": { "type": "string", "enum": ["overwrite", "append"], "description": "A mode." },
                "Key": { "type": "string", "enum": ["enter", "tab"] },
                "Tree": { "type": "object", "properties": { "child": { "$ref": "#/$defs/Tree" } } }
            }
        });
        let Some(object) = schema.as_object_mut() else {
            unreachable!()
        };
        lean(object);
        assert_eq!(
            schema,
            json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "mode": { "type": "string", "enum": ["overwrite", "append"], "description": "How to write it." },
                    "keys": { "type": "array", "items": { "$ref": "#/$defs/Key" } },
                    "also": { "type": "array", "items": { "$ref": "#/$defs/Key" } },
                    "tree": { "$ref": "#/$defs/Tree" },
                    "count": { "type": "integer", "minimum": 0, "default": 5 },
                    "note": { "type": ["string", "null"] },
                    "when": { "type": "string", "format": "date-time" }
                },
                "$defs": {
                    "Key": { "type": "string", "enum": ["enter", "tab"] },
                    "Tree": { "type": "object", "properties": { "child": { "$ref": "#/$defs/Tree" } } }
                }
            })
        );
    }
}
