//! The XML parts an Excel job reads itself (the workbook, its relationships, the content
//! types, a sheet, the shared strings), walked under `MAX_XML_DEPTH` (quick-xml counts no
//! depth of its own) with each tag's byte span, so an edit can copy what it does not change.

use std::borrow::Cow;

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_XML_DEPTH, REFUSAL_DOCUMENT_DAMAGED, REFUSAL_DOCUMENT_LIMIT,
};
use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::events::{BytesStart, Event};

/// One tag of a part, as [`walk`] meets it.
pub(crate) enum Tag<'a> {
    /// `<name ...>`, whose content and end follow.
    Open(BytesStart<'a>),
    /// `<name .../>`.
    Empty(BytesStart<'a>),
    /// `</name>`, by its local name.
    Close(String),
}

/// A tag, where it sits (`start..end`, its bytes in the part) and how deep (the root is 0;
/// a closing tag has its opening tag's depth).
pub(crate) struct Step<'a> {
    pub tag: Tag<'a>,
    pub depth: u32,
    pub start: usize,
    pub end: usize,
}

pub(crate) fn damaged(part: &str, why: impl std::fmt::Display) -> BridgeError {
    BridgeError::new(
        REFUSAL_DOCUMENT_DAMAGED,
        format!("the workbook's part {part} is damaged: {why}"),
    )
}

/// Every tag of `xml` (the part named `part`), in order, to `each`. Refused
/// `document_damaged` for what is not well-formed XML (an end that does not match, a part cut
/// short), and `document_limit` past `MAX_XML_DEPTH`.
pub(crate) fn walk<'a>(
    xml: &'a [u8],
    part: &str,
    mut each: impl FnMut(Step<'a>) -> BridgeResult<()>,
) -> BridgeResult<()> {
    let mut reader = Reader::from_reader(xml);
    reader.config_mut().check_end_names = true;
    let mut depth = 0u32;
    loop {
        let start = position(&reader);
        let event = reader
            .read_event()
            .map_err(|error| damaged(part, format!("not well-formed XML: {error}")))?;
        let end = position(&reader);
        let (tag, at) = match event {
            Event::Start(element) => {
                if depth >= MAX_XML_DEPTH {
                    return Err(BridgeError::new(
                        REFUSAL_DOCUMENT_LIMIT,
                        format!(
                            "the workbook's part {part} nests elements deeper than {MAX_XML_DEPTH} (MAX_XML_DEPTH)"
                        ),
                    ));
                }
                depth += 1;
                (Tag::Open(element), depth - 1)
            }
            Event::Empty(element) => (Tag::Empty(element), depth),
            Event::End(element) => {
                depth = depth
                    .checked_sub(1)
                    .ok_or_else(|| damaged(part, "an element ends that never began"))?;
                (Tag::Close(element.local_name().as_ref().to_owned()), depth)
            }
            Event::Eof => {
                if depth > 0 {
                    return Err(damaged(part, "it ends inside an element"));
                }
                return Ok(());
            }
            _ => continue,
        };
        each(Step {
            tag,
            depth: at,
            start,
            end,
        })?;
    }
}

fn position(reader: &Reader<&[u8]>) -> usize {
    usize::try_from(reader.buffer_position()).unwrap_or(usize::MAX)
}

/// Whether `element`'s local name is `name` (any namespace prefix).
pub(crate) fn is(element: &BytesStart<'_>, name: &str) -> bool {
    element.local_name().as_ref() == name
}

/// `element`'s namespace prefix with its colon (`x:`), or nothing: the prefix new elements
/// beside it take.
pub(crate) fn prefix(element: &BytesStart<'_>) -> String {
    let name = element.name();
    let name = name.as_ref();
    match name.rfind(':') {
        Some(at) => name[..=at].to_owned(),
        None => String::new(),
    }
}

/// The value of `element`'s attribute `key` (its full name, prefix and all), unescaped.
pub(crate) fn attribute(
    element: &BytesStart<'_>,
    key: &str,
    part: &str,
) -> BridgeResult<Option<String>> {
    for attribute in element.attributes() {
        let attribute =
            attribute.map_err(|error| damaged(part, format!("an attribute: {error}")))?;
        if attribute.key.as_ref() == key {
            let value = attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .map_err(|error| damaged(part, format!("the attribute {key}: {error}")))?;
            return Ok(Some(value.into_owned()));
        }
    }
    Ok(None)
}

/// The value of `element`'s first prefixed attribute whose local name is `local` (`r:id`
/// whatever the prefix), unescaped.
pub(crate) fn prefixed_attribute(
    element: &BytesStart<'_>,
    local: &str,
    part: &str,
) -> BridgeResult<Option<String>> {
    for attribute in element.attributes() {
        let attribute =
            attribute.map_err(|error| damaged(part, format!("an attribute: {error}")))?;
        let key = attribute.key.as_ref();
        if let Some(at) = key.rfind(':')
            && &key[at + 1..] == local
        {
            let value = attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .map_err(|error| damaged(part, format!("the attribute {local}: {error}")))?;
            return Ok(Some(value.into_owned()));
        }
    }
    Ok(None)
}

/// `element` written again, its attributes as they were (raw, still escaped) except those
/// `set` names: one set to `Some` keeps its place (or goes last when it was not there), one
/// set to `None` is left out. Values in `set` are escaped by the caller.
pub(crate) fn retag(
    element: &BytesStart<'_>,
    empty: bool,
    set: &[(&str, Option<&str>)],
    part: &str,
) -> BridgeResult<String> {
    let name = element.name();
    let mut out = format!("<{}", name.as_ref());
    let mut placed = Vec::new();
    for attribute in element.attributes() {
        let attribute =
            attribute.map_err(|error| damaged(part, format!("an attribute: {error}")))?;
        let key = attribute.key.as_ref().to_owned();
        let value: Cow<'_, str> = match set.iter().find(|(name, _)| *name == key) {
            Some((_, Some(value))) => {
                placed.push(key.clone());
                Cow::Borrowed(value)
            }
            Some((_, None)) => continue,
            None => Cow::Owned(attribute.value.replace('"', "&quot;")),
        };
        out.push_str(&format!(" {key}=\"{value}\""));
    }
    for (key, value) in set {
        if let Some(value) = value
            && !placed.iter().any(|known| known == key)
        {
            out.push_str(&format!(" {key}=\"{value}\""));
        }
    }
    out.push_str(if empty { "/>" } else { ">" });
    Ok(out)
}

/// `text` escaped for an attribute value or element text.
pub(crate) fn escape(text: &str) -> Cow<'_, str> {
    quick_xml::escape::escape(text)
}
