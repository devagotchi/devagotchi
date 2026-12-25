//! Each block of structured data in a page's head, read and checked: what it must carry and does
//! not, what it could carry and does not, and what is not readable at all.

use serde_json::Value;

use super::super::model::StructuredData;

/// What each type the hub writes must carry, and what a richer result asks for besides.
const RULES: &[(&str, &[&str], &[&str])] = &[
    ("Organization", &["name", "url"], &["logo"]),
    ("WebSite", &["name", "url"], &[]),
    (
        "SoftwareApplication",
        &["name", "offers"],
        &[
            "applicationCategory",
            "operatingSystem",
            "aggregateRating or review",
        ],
    ),
    ("HowTo", &["name", "step"], &["totalTime"]),
    ("FAQPage", &["mainEntity"], &[]),
    (
        "BlogPosting",
        &["headline"],
        &["image", "author", "datePublished", "dateModified"],
    ),
    (
        "TechArticle",
        &["headline"],
        &["image", "author", "datePublished", "dateModified"],
    ),
    (
        "VideoObject",
        &["name", "thumbnailUrl", "uploadDate"],
        &["description", "duration"],
    ),
];

/// What a page's head carries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Checked {
    pub found: Vec<StructuredData>,
    /// A block that is not readable structured data, in words.
    pub unreadable: Vec<String>,
}

/// Whether `value` carries `key` with something in it; `a or b` is either.
fn carries(value: &Value, key: &str) -> bool {
    key.split(" or ").any(|key| match value.get(key) {
        None | Some(Value::Null) => false,
        Some(Value::String(text)) => !text.trim().is_empty(),
        Some(Value::Array(items)) => !items.is_empty(),
        Some(_) => true,
    })
}

/// Every `<script type="application/ld+json">` block of `head`, in order, read and checked.
pub fn check(head: &str) -> Checked {
    const OPEN: &str = "<script type=\"application/ld+json\">";
    let mut out = Checked::default();
    for (n, rest) in head.split(OPEN).skip(1).enumerate() {
        let Some((text, _)) = rest.split_once("</script>") else {
            out.unreadable
                .push(format!("Block {} is not closed.", n + 1));
            continue;
        };
        let value: Value = match serde_json::from_str(text) {
            Ok(value) => value,
            Err(error) => {
                out.unreadable
                    .push(format!("Block {} is not JSON: {error}.", n + 1));
                continue;
            }
        };
        if value.get("@context").and_then(Value::as_str) != Some("https://schema.org") {
            out.unreadable
                .push(format!("Block {} does not say it is schema.org.", n + 1));
            continue;
        }
        let Some(kind) = value.get("@type").and_then(Value::as_str) else {
            out.unreadable
                .push(format!("Block {} does not say its type.", n + 1));
            continue;
        };
        let (must, could) = RULES
            .iter()
            .find(|(name, _, _)| *name == kind)
            .map(|(_, must, could)| (*must, *could))
            .unwrap_or((&["name"], &[]));
        let lacking = |keys: &[&str]| -> Vec<String> {
            keys.iter()
                .filter(|key| !carries(&value, key))
                .map(|key| (*key).to_string())
                .collect()
        };
        out.found.push(StructuredData {
            kind: kind.to_string(),
            missing: lacking(must),
            recommended: lacking(could),
        });
    }
    out
}

/// The types of `expected` that `found` does not carry.
pub fn absent(found: &[StructuredData], expected: &[&str]) -> Vec<String> {
    expected
        .iter()
        .filter(|kind| !found.iter().any(|data| data.kind == **kind))
        .map(|kind| (*kind).to_string())
        .collect()
}
