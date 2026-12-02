//! A Word part's XML read as tokens with their byte spans, checked well-formed under
//! `MAX_XML_DEPTH` (quick-xml counts no depth of its own): the one walk the view, the edit's
//! check and the outline share.

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_XML_DEPTH, REFUSAL_DOCUMENT_DAMAGED, REFUSAL_DOCUMENT_LIMIT,
    REFUSAL_FORMAT_UNSUPPORTED,
};
use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesStart, Event};

/// What a token is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// `<name ...>`.
    Open,
    /// `</name>`.
    Close,
    /// `<name .../>`, and what holds no content: the declaration, a comment, a processing
    /// instruction.
    Empty,
    /// Character data: text, entity references and CDATA, merged when they touch.
    Text,
}

/// One token of a part and its bytes' span (`start..end`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Token {
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
}

pub(crate) fn damaged(part: &str, why: impl std::fmt::Display) -> BridgeError {
    BridgeError::new(
        REFUSAL_DOCUMENT_DAMAGED,
        format!("the document's part {part} is damaged: {why}"),
    )
}

/// `bytes` as text: Word writes its parts in UTF-8; a part in another encoding is
/// `format_unsupported`.
pub(crate) fn text<'a>(bytes: &'a [u8], part: &str) -> BridgeResult<&'a str> {
    std::str::from_utf8(bytes).map_err(|_| {
        BridgeError::new(
            REFUSAL_FORMAT_UNSUPPORTED,
            format!("the document's part {part} is not UTF-8; only UTF-8 parts are read here"),
        )
    })
}

/// A reader over `xml` that checks every end tag against its start, and how many bytes of
/// `xml` it skipped: a byte order mark, which is not XML (its positions start after it).
pub(crate) fn reader(xml: &str) -> (Reader<&[u8]>, usize) {
    let skip = if xml.starts_with('\u{feff}') { 3 } else { 0 };
    let mut reader = Reader::from_str(&xml[skip..]);
    reader.config_mut().check_end_names = true;
    (reader, skip)
}

pub(crate) fn position(reader: &Reader<&[u8]>) -> usize {
    usize::try_from(reader.buffer_position()).unwrap_or(usize::MAX)
}

pub(crate) fn too_deep(part: &str) -> BridgeError {
    BridgeError::new(
        REFUSAL_DOCUMENT_LIMIT,
        format!(
            "the document's part {part} nests elements deeper than {MAX_XML_DEPTH} (MAX_XML_DEPTH)"
        ),
    )
}

/// Every token of `xml` (the part named `part`), in order. Refused `document_damaged` for what
/// is not well-formed XML: an end that does not match its start, a part cut short, an
/// attribute without its quotes or given twice, an entity XML does not define, a second root
/// or text outside the root; and `document_limit` past `MAX_XML_DEPTH`.
pub(crate) fn tokens(xml: &str, part: &str) -> BridgeResult<Vec<Token>> {
    let (mut reader, skip) = reader(xml);
    let mut out: Vec<Token> = Vec::new();
    let mut depth = 0u32;
    let mut rooted = false;
    loop {
        let start = position(&reader) + skip;
        let event = reader
            .read_event()
            .map_err(|error| damaged(part, format!("not well-formed XML: {error}")))?;
        let end = position(&reader) + skip;
        let kind = match event {
            Event::Start(element) => {
                if depth == 0 && rooted {
                    return Err(damaged(part, "it has a second root element"));
                }
                if depth >= MAX_XML_DEPTH {
                    return Err(too_deep(part));
                }
                check_attributes(&element, part)?;
                depth += 1;
                rooted = true;
                Kind::Open
            }
            Event::Empty(element) => {
                if depth == 0 && rooted {
                    return Err(damaged(part, "it has a second root element"));
                }
                check_attributes(&element, part)?;
                rooted |= depth == 0;
                Kind::Empty
            }
            Event::End(_) => {
                depth = depth
                    .checked_sub(1)
                    .ok_or_else(|| damaged(part, "an element ends that never began"))?;
                Kind::Close
            }
            Event::Text(text) => {
                if depth == 0 && !text.trim().is_empty() {
                    return Err(damaged(part, "it has text outside its root element"));
                }
                Kind::Text
            }
            Event::CData(_) => {
                if depth == 0 {
                    return Err(damaged(part, "it has text outside its root element"));
                }
                Kind::Text
            }
            Event::GeneralRef(reference) => {
                if depth == 0 {
                    return Err(damaged(part, "it has text outside its root element"));
                }
                resolve(&reference, part)?;
                Kind::Text
            }
            Event::Decl(_) | Event::PI(_) | Event::Comment(_) => Kind::Empty,
            Event::DocType(_) => {
                return Err(BridgeError::new(
                    REFUSAL_FORMAT_UNSUPPORTED,
                    format!("the document's part {part} declares a DTD, which Word never writes"),
                ));
            }
            Event::Eof => {
                if depth > 0 {
                    return Err(damaged(part, "it ends inside an element"));
                }
                if !rooted {
                    return Err(damaged(part, "it has no root element"));
                }
                return Ok(out);
            }
        };
        match out.last_mut() {
            // Text, references and CDATA side by side are one run of character data.
            Some(last) if kind == Kind::Text && last.kind == Kind::Text && last.end == start => {
                last.end = end;
            }
            _ => out.push(Token { kind, start, end }),
        }
    }
}

fn check_attributes(element: &BytesStart<'_>, part: &str) -> BridgeResult<()> {
    for attribute in element.attributes() {
        let attribute =
            attribute.map_err(|error| damaged(part, format!("an attribute: {error}")))?;
        attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|error| damaged(part, format!("an attribute's value: {error}")))?;
    }
    Ok(())
}

/// The text an entity reference stands for: a character reference, or one of XML's five
/// predefined entities. Any other is refused: a Word part declares no entities.
pub(crate) fn resolve(reference: &str, part: &str) -> BridgeResult<String> {
    if let Some(number) = reference.strip_prefix('#') {
        let code = match number.strip_prefix('x') {
            Some(hex) => u32::from_str_radix(hex, 16).ok(),
            None => number.parse::<u32>().ok(),
        };
        return code
            .and_then(char::from_u32)
            .filter(|ch| *ch != '\0')
            .map(String::from)
            .ok_or_else(|| damaged(part, format!("the character reference &{reference};")));
    }
    resolve_predefined_entity(reference)
        .map(str::to_owned)
        .ok_or_else(|| damaged(part, format!("the entity &{reference}; is not defined")))
}

/// The value of `element`'s first attribute whose local name is `local` (`w:val` whatever
/// the prefix), unescaped.
pub(crate) fn attribute(element: &BytesStart<'_>, local: &str) -> Option<String> {
    element.attributes().flatten().find_map(|attribute| {
        let key: &str = attribute.key.as_ref();
        let name = key.rsplit(':').next().unwrap_or(key);
        (name == local).then(|| {
            attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .map(|value| value.into_owned())
                .unwrap_or_default()
        })
    })
}
