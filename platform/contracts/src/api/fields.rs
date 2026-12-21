//! Who fills each field of an action's input (`.ai/areas/hub-agenticff/agenticff-factory-flow.md`
//! §3.1). The class is a JSON Schema annotation on the field, so the UI's generated client and
//! the MCP tool's schema read the same one:
//!
//! ```text
//! #[schemars(extend("x-field-class" = "ai"))]
//! pub title: String,
//! ```

use std::collections::BTreeMap;
use std::fmt;

use serde_json::Value;

/// The annotation's key on a field's JSON Schema. schemars takes only a literal in its
/// attribute, so the attribute spells the key out; the tests hold the two to each other.
pub const FIELD_CLASS_KEY: &str = "x-field-class";

/// Who supplies one field of an action's input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FieldClass {
    /// The hub, from the token and the context (the account, the bound board, the calling
    /// machine). Never in an MCP tool's input schema.
    Known,
    /// The AI, from the conversation. The person sees it and can change it.
    Ai,
    /// The person: a choice or a fact an AI must not guess. The AI may suggest a default.
    Ask,
    /// The person only, on the hub's own page. Never in a tool's schema, an answer, a log, an
    /// audit line or an event.
    Secret,
}

impl FieldClass {
    pub const ALL: [FieldClass; 4] = [
        FieldClass::Known,
        FieldClass::Ai,
        FieldClass::Ask,
        FieldClass::Secret,
    ];

    /// `known`, `ai`, `ask` or `secret`: the annotation's value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Known => "known",
            Self::Ai => "ai",
            Self::Ask => "ask",
            Self::Secret => "secret",
        }
    }

    pub fn parse(text: &str) -> Option<FieldClass> {
        Self::ALL.into_iter().find(|class| class.as_str() == text)
    }
}

/// Why an input's field classes could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldClassError {
    /// The schema is not an object's, so it has no fields to class.
    NotAnObject,
    /// A field carries no class.
    Unclassed { field: String },
    /// A field's class is not one of the four.
    Unknown { field: String, value: String },
}

impl fmt::Display for FieldClassError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnObject => {
                write!(f, "the input is not an object, so its fields have no class")
            }
            Self::Unclassed { field } => write!(
                f,
                "the field `{field}` has no class: give it \
                 `#[schemars(extend(\"{FIELD_CLASS_KEY}\" = \"...\"))]` with known, ai, ask or secret"
            ),
            Self::Unknown { field, value } => write!(
                f,
                "the field `{field}` has the class {value}, which is not known, ai, ask or secret"
            ),
        }
    }
}

impl std::error::Error for FieldClassError {}

/// Each field of an input's JSON Schema with its class, by the field's name on the wire. It
/// refuses a field with no class and a class that is not one of the four, so an input is
/// classed whole or not at all.
pub fn field_classes(
    schema: &schemars::Schema,
) -> Result<BTreeMap<String, FieldClass>, FieldClassError> {
    let object = schema.as_object().ok_or(FieldClassError::NotAnObject)?;
    let properties = match object.get("properties") {
        Some(Value::Object(properties)) => properties,
        Some(_) => return Err(FieldClassError::NotAnObject),
        // An object with no fields has none to class.
        None if object.get("type").and_then(Value::as_str) == Some("object") => {
            return Ok(BTreeMap::new());
        }
        None => return Err(FieldClassError::NotAnObject),
    };
    let mut classes = BTreeMap::new();
    for (field, property) in properties {
        let value = property
            .get(FIELD_CLASS_KEY)
            .ok_or_else(|| FieldClassError::Unclassed {
                field: field.clone(),
            })?;
        let class =
            value
                .as_str()
                .and_then(FieldClass::parse)
                .ok_or_else(|| FieldClassError::Unknown {
                    field: field.clone(),
                    value: value.to_string(),
                })?;
        classes.insert(field.clone(), class);
    }
    Ok(classes)
}
