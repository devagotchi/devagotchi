//! A part's blocks: each paragraph, table and content control directly in the body (or in a
//! header's or footer's root), with its true index, kind, style and the text a reader sees.
//! The index counts every such block, empty paragraphs included (the Go bridge's outline
//! skipped them, so its index drifted from the document's). The text leaves out what a reader
//! does not see: field codes (`w:instrText`), tracked deletions (`w:del`, `w:delText`,
//! `w:moveFrom`) and the fallback copy of alternate content (`mc:Fallback`).

use devagotchi_contracts::{BridgeResult, DocxBlockKind, MAX_XML_DEPTH};
use quick_xml::events::{BytesStart, Event};

use super::xml::{attribute, damaged, reader, resolve, too_deep};

/// One block of a part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub index: u32,
    pub kind: DocxBlockKind,
    pub style: Option<String>,
    /// A heading's level, 1 to 9.
    pub level: u8,
    pub text: String,
    pub images: u32,
}

/// The elements that are blocks where they stand in the body.
const BLOCKS: [&str; 5] = ["p", "tbl", "sdt", "customXml", "altChunk"];
/// The elements whose content a reader does not see.
const HIDDEN: [&str; 6] = [
    "del",
    "moveFrom",
    "delText",
    "instrText",
    "delInstrText",
    "Fallback",
];

/// The block being read.
struct Open {
    found: Found,
    /// The block element's local name and depth.
    name: String,
    depth: usize,
    outline: Option<u8>,
    list: bool,
    rows: Vec<Vec<String>>,
    row: Vec<String>,
    cell: String,
}

impl Open {
    /// Where text goes: the table cell being read, or the block's text.
    fn sink(&mut self) -> &mut String {
        if self.name == "tbl" {
            &mut self.cell
        } else {
            &mut self.found.text
        }
    }

    fn close(mut self) -> Found {
        if self.name == "tbl" {
            self.found.kind = DocxBlockKind::Table;
            self.found.text = self
                .rows
                .iter()
                .map(|row| format!("| {} |", row.join(" | ")))
                .collect::<Vec<_>>()
                .join("\n");
            return self.found;
        }
        let text = self.found.text.trim_end_matches('\n').to_owned();
        self.found.text = text;
        if self.name != "p" {
            self.found.kind = DocxBlockKind::Other;
            return self.found;
        }
        let styled = self.found.style.as_deref().and_then(heading_level);
        if let Some(level) = styled.or(self.outline.filter(|l| *l < 9).map(|l| l + 1)) {
            self.found.kind = DocxBlockKind::Heading;
            self.found.level = level;
        } else if self.list {
            self.found.kind = DocxBlockKind::ListItem;
        }
        self.found
    }
}

/// The heading level a style names: `Heading1` to `Heading9` (any case, spaces allowed), and
/// `Title` and `Subtitle` as 1 and 2.
fn heading_level(style: &str) -> Option<u8> {
    let lower = style.to_ascii_lowercase().replace(' ', "");
    match lower.as_str() {
        "title" => Some(1),
        "subtitle" => Some(2),
        _ => lower
            .strip_prefix("heading")
            .and_then(|level| level.parse::<u8>().ok())
            .filter(|level| (1..=9).contains(level)),
    }
}

fn local(element: &BytesStart<'_>) -> String {
    element.local_name().as_ref().to_owned()
}

/// Every block of `xml`, the part named `part`, in order.
pub fn blocks(xml: &str, part: &str) -> BridgeResult<Vec<Found>> {
    let (mut reader, _) = reader(xml);
    // Each open element's local name, and whether a reader sees what it holds.
    let mut stack: Vec<(String, bool)> = Vec::new();
    // The depth at which blocks stand, once the body (or the root) is open.
    let mut container: Option<usize> = None;
    let mut open: Option<Open> = None;
    let mut found = Vec::new();
    let mut index = 0u32;
    loop {
        let event = reader
            .read_event()
            .map_err(|error| damaged(part, format!("not well-formed XML: {error}")))?;
        let (element, empty) = match event {
            Event::Start(element) => (element, false),
            Event::Empty(element) => (element, true),
            Event::Text(text) => {
                take_text(&stack, open.as_mut(), &text.xml10_content());
                continue;
            }
            Event::CData(data) => {
                take_text(&stack, open.as_mut(), &data);
                continue;
            }
            Event::GeneralRef(reference) => {
                take_text(&stack, open.as_mut(), &resolve(&reference, part)?);
                continue;
            }
            Event::End(_) => {
                let (name, _) = stack
                    .pop()
                    .ok_or_else(|| damaged(part, "an element ends that never began"))?;
                let depth = stack.len();
                if let Some(block) = open.as_mut() {
                    end(block, &name, depth);
                    if depth == block.depth {
                        found.push(open.take().expect("open").close());
                    }
                }
                continue;
            }
            Event::Eof => return Ok(found),
            _ => continue,
        };
        let name = local(&element);
        let depth = stack.len();
        if depth >= MAX_XML_DEPTH as usize {
            return Err(too_deep(part));
        }
        let seen = stack.last().is_none_or(|(_, seen)| *seen) && !HIDDEN.contains(&name.as_str());
        if let Some(block) = open.as_mut() {
            start(block, &element, &name, depth, &stack, seen);
        } else if container == Some(depth) && BLOCKS.contains(&name.as_str()) {
            let block = Open {
                found: Found {
                    index,
                    kind: DocxBlockKind::Paragraph,
                    style: None,
                    level: 0,
                    text: String::new(),
                    images: 0,
                },
                name: name.clone(),
                depth,
                outline: None,
                list: false,
                rows: Vec::new(),
                row: Vec::new(),
                cell: String::new(),
            };
            index += 1;
            if empty {
                found.push(block.close());
            } else {
                open = Some(block);
            }
        } else if container.is_none() && ((depth == 0 && name != "document") || name == "body") {
            container = Some(depth + 1);
        }
        if !empty {
            stack.push((name, seen));
        }
    }
}

/// Text read inside a block: only a `t` element's, where a reader sees it.
fn take_text(stack: &[(String, bool)], open: Option<&mut Open>, text: &str) {
    if let (Some(block), Some((name, true))) = (open, stack.last())
        && name == "t"
    {
        block.sink().push_str(text);
    }
}

/// An element starting inside `block`, at `depth`, under `stack`.
fn start(
    block: &mut Open,
    element: &BytesStart<'_>,
    name: &str,
    depth: usize,
    stack: &[(String, bool)],
    seen: bool,
) {
    let parent = stack.last().map(|(name, _)| name.as_str());
    let properties = depth == block.depth + 2;
    match name {
        "pStyle" | "tblStyle" if properties && block.found.style.is_none() => {
            block.found.style = attribute(element, "val");
        }
        "numPr" if properties && parent == Some("pPr") => block.list = true,
        "outlineLvl" if properties && parent == Some("pPr") => {
            block.outline = attribute(element, "val").and_then(|val| val.parse().ok());
        }
        "tab" if seen && parent == Some("r") => block.sink().push('\t'),
        "br" | "cr" if seen && parent == Some("r") => block.sink().push('\n'),
        "noBreakHyphen" if seen && parent == Some("r") => block.sink().push('-'),
        "drawing" | "pict" if seen => block.found.images += 1,
        _ => {}
    }
}

/// An element ending inside `block`, its depth now `depth`.
fn end(block: &mut Open, name: &str, depth: usize) {
    let table = block.name == "tbl";
    match name {
        "p" if depth > block.depth => {
            let sink = block.sink();
            if table {
                if !sink.is_empty() && !sink.ends_with(' ') {
                    sink.push(' ');
                }
            } else if !sink.is_empty() {
                sink.push('\n');
            }
        }
        "tc" if table && depth == block.depth + 2 => {
            let cell = std::mem::take(&mut block.cell);
            block.row.push(cell.trim().replace('\n', " "));
        }
        "tr" if table && depth == block.depth + 1 => {
            let row = std::mem::take(&mut block.row);
            block.rows.push(row);
        }
        _ => {}
    }
}
