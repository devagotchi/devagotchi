//! Markdown to one block model, shared by the PDF and Word writers so both read markdown the
//! same way (`.ai/machines/patterns/documents.md`). pulldown-cmark's events, with tables,
//! strikethrough and task lists; never wiki links (RUSTSEC-2026-0414, -0433), never math or
//! raw HTML as anything but text. Every text run stays data: a writer places it as text, never
//! as markup.
//!
//! Owns: no state.
//! Serves: [`parse`] (markdown text to [`Block`]s), and [`images`] (the image paths a text
//! shows, in order and once each), which the broker resolves through the grant before a job.
//! Settings: none.
//! Depends on: `pulldown-cmark`; `devagotchi-contracts` for the bounds
//! (`MAX_MARKDOWN_DEPTH`, `MAX_MARKDOWN_IMAGES`).

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_MARKDOWN_DEPTH, MAX_MARKDOWN_IMAGES, REFUSAL_DOCUMENT_LIMIT,
};
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag};

/// A block of a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// A heading, level 1 to 6.
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    /// A list: numbered from `start` when it has one, bulleted otherwise. Each item is blocks.
    List {
        start: Option<u64>,
        items: Vec<Vec<Block>>,
    },
    Quote(Vec<Block>),
    /// Preformatted text, with the language a fence names.
    Code {
        lang: Option<String>,
        text: String,
    },
    Rule,
    /// A page break: `<!-- pagebreak -->`, a `<div>` whose style breaks the page (as Desktop
    /// Commander and the Go bridge write one), or a paragraph of `\pagebreak` alone.
    PageBreak,
    /// A table: its header cells and its rows of cells, each cell inlines.
    Table {
        columns: Vec<Align>,
        header: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
}

/// How a table column is aligned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    None,
    Left,
    Center,
    Right,
}

/// A run within a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Code(String),
    Emphasis(Vec<Inline>),
    Strong(Vec<Inline>),
    Strikethrough(Vec<Inline>),
    Link {
        url: String,
        inlines: Vec<Inline>,
    },
    /// An image the text shows: its path as written, and its alternative text.
    Image {
        source: String,
        alt: String,
    },
    /// A hard line break.
    Break,
}

/// The markdown options every writer reads with: tables, strikethrough, task lists. Nothing
/// that turns text into something else (math, wiki links, smart punctuation).
fn options() -> Options {
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS
}

fn limit(message: String) -> BridgeError {
    BridgeError::new(REFUSAL_DOCUMENT_LIMIT, message)
}

/// The image paths `markdown` shows, each once, in the order they first appear. Refused
/// `document_limit` past `MAX_MARKDOWN_IMAGES`.
pub fn images(markdown: &str) -> BridgeResult<Vec<String>> {
    let mut found: Vec<String> = Vec::new();
    for event in Parser::new_ext(markdown, options()) {
        if let Event::Start(Tag::Image { dest_url, .. }) = event
            && !found.iter().any(|known| known == dest_url.as_ref())
        {
            if found.len() == MAX_MARKDOWN_IMAGES {
                return Err(limit(format!(
                    "the markdown shows more than {MAX_MARKDOWN_IMAGES} images (MAX_MARKDOWN_IMAGES)"
                )));
            }
            found.push(dest_url.into_string());
        }
    }
    Ok(found)
}

/// A paragraph that holds only this is a page break (as LaTeX and pandoc write one).
const PAGE_BREAK_COMMAND: &str = r"\pagebreak";

/// Whether raw HTML is a page break: `<!-- pagebreak -->`, or a `<div>` whose style breaks the
/// page before or after it (`page-break-before: always`, `break-after: page`).
fn page_break(html: &str) -> bool {
    let squeezed: String = html
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase();
    if squeezed == "<!--pagebreak-->" {
        return true;
    }
    squeezed.starts_with("<div")
        && (squeezed.ends_with("</div>") || squeezed.ends_with("/>"))
        && [
            "page-break-before:always",
            "page-break-after:always",
            "break-before:page",
            "break-after:page",
        ]
        .iter()
        .any(|style| squeezed.contains(style))
}

/// What an open container is.
#[derive(Debug)]
enum Kind {
    Document,
    Paragraph,
    Heading(u8),
    Quote,
    List(Option<u64>),
    Item,
    Code(Option<String>),
    /// Raw HTML, kept as preformatted text unless it is a page break.
    Html,
    Table(Vec<Align>),
    Head,
    Row,
    Cell,
    Emphasis,
    Strong,
    Strikethrough,
    Link(String),
    Image(String),
    /// A container this reader does not give a shape of its own: its content is kept.
    Plain,
}

/// One child of an open container: blocks, or runs not yet gathered into a paragraph.
#[derive(Debug)]
enum Part {
    Block(Block),
    Inline(Inline),
    Item(Vec<Block>),
    Row(Vec<Vec<Inline>>),
    Cell(Vec<Inline>),
}

struct Open {
    kind: Kind,
    parts: Vec<Part>,
}

/// `parts` as blocks: runs next to each other become one paragraph.
fn blocks(parts: Vec<Part>) -> Vec<Block> {
    let mut out = Vec::new();
    let mut runs = Vec::new();
    for part in parts {
        match part {
            Part::Inline(inline) => runs.push(inline),
            Part::Block(block) => {
                if !runs.is_empty() {
                    out.push(Block::Paragraph(std::mem::take(&mut runs)));
                }
                out.push(block);
            }
            Part::Item(item) => {
                if !runs.is_empty() {
                    out.push(Block::Paragraph(std::mem::take(&mut runs)));
                }
                out.extend(item);
            }
            Part::Row(cells) => out.extend(cells.into_iter().map(Block::Paragraph)),
            Part::Cell(cell) => runs.extend(cell),
        }
    }
    if !runs.is_empty() {
        out.push(Block::Paragraph(runs));
    }
    out
}

/// `parts` as runs: a block inside a run (which markdown does not make) keeps its text.
fn inlines(parts: Vec<Part>) -> Vec<Inline> {
    let mut out = Vec::new();
    for part in parts {
        match part {
            Part::Inline(inline) => out.push(inline),
            Part::Cell(cell) => out.extend(cell),
            Part::Block(block) => out.push(Inline::Text(plain_block(&block))),
            Part::Item(items) => out.extend(items.iter().map(|b| Inline::Text(plain_block(b)))),
            Part::Row(cells) => out.extend(cells.into_iter().flatten()),
        }
    }
    out
}

/// The text of `inlines`, without their marks (an image's alternative text).
pub fn plain(inlines: &[Inline]) -> String {
    let mut text = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(t) | Inline::Code(t) => text.push_str(t),
            Inline::Emphasis(i) | Inline::Strong(i) | Inline::Strikethrough(i) => {
                text.push_str(&plain(i));
            }
            Inline::Link { inlines, .. } => text.push_str(&plain(inlines)),
            Inline::Image { alt, .. } => text.push_str(alt),
            Inline::Break => text.push(' '),
        }
    }
    text
}

fn plain_block(block: &Block) -> String {
    match block {
        Block::Heading { inlines, .. } | Block::Paragraph(inlines) => plain(inlines),
        Block::Code { text, .. } => text.clone(),
        _ => String::new(),
    }
}

/// The open container `kind` closed with `parts`, as what its parent holds.
fn close(kind: Kind, parts: Vec<Part>) -> Part {
    match kind {
        Kind::Document | Kind::Plain | Kind::Item => Part::Item(blocks(parts)),
        Kind::Paragraph => {
            let inlines = inlines(parts);
            if plain(&inlines).trim() == PAGE_BREAK_COMMAND {
                Part::Block(Block::PageBreak)
            } else {
                Part::Block(Block::Paragraph(inlines))
            }
        }
        Kind::Html => {
            let text = plain(&inlines(parts));
            if page_break(&text) {
                Part::Block(Block::PageBreak)
            } else {
                Part::Block(Block::Code { lang: None, text })
            }
        }
        Kind::Heading(level) => Part::Block(Block::Heading {
            level,
            inlines: inlines(parts),
        }),
        Kind::Quote => Part::Block(Block::Quote(blocks(parts))),
        Kind::List(start) => Part::Block(Block::List {
            start,
            items: parts
                .into_iter()
                .map(|part| match part {
                    Part::Item(item) => item,
                    other => blocks(vec![other]),
                })
                .collect(),
        }),
        Kind::Code(lang) => Part::Block(Block::Code {
            lang,
            text: plain(&inlines(parts)),
        }),
        Kind::Table(columns) => {
            let mut header = Vec::new();
            let mut rows = Vec::new();
            for part in parts {
                match part {
                    // The head row comes first and holds its cells directly.
                    Part::Row(cells) if header.is_empty() && rows.is_empty() => header = cells,
                    Part::Row(cells) => rows.push(cells),
                    other => rows.push(vec![inlines(vec![other])]),
                }
            }
            Part::Block(Block::Table {
                columns,
                header,
                rows,
            })
        }
        Kind::Head | Kind::Row => Part::Row(
            parts
                .into_iter()
                .map(|part| match part {
                    Part::Cell(cell) => cell,
                    other => inlines(vec![other]),
                })
                .collect(),
        ),
        Kind::Cell => Part::Cell(inlines(parts)),
        Kind::Emphasis => Part::Inline(Inline::Emphasis(inlines(parts))),
        Kind::Strong => Part::Inline(Inline::Strong(inlines(parts))),
        Kind::Strikethrough => Part::Inline(Inline::Strikethrough(inlines(parts))),
        Kind::Link(url) => Part::Inline(Inline::Link {
            url,
            inlines: inlines(parts),
        }),
        Kind::Image(source) => Part::Inline(Inline::Image {
            source,
            alt: plain(&inlines(parts)),
        }),
    }
}

fn kind(tag: Tag<'_>) -> Kind {
    match tag {
        Tag::Paragraph => Kind::Paragraph,
        Tag::Heading { level, .. } => Kind::Heading(level as u8),
        Tag::BlockQuote(_) => Kind::Quote,
        Tag::CodeBlock(CodeBlockKind::Fenced(lang)) => {
            let lang = lang.split_whitespace().next().unwrap_or_default();
            Kind::Code((!lang.is_empty()).then(|| lang.to_owned()))
        }
        Tag::CodeBlock(CodeBlockKind::Indented) => Kind::Code(None),
        Tag::HtmlBlock => Kind::Html,
        Tag::List(start) => Kind::List(start),
        Tag::Item => Kind::Item,
        Tag::Table(aligns) => Kind::Table(
            aligns
                .into_iter()
                .map(|align| match align {
                    pulldown_cmark::Alignment::None => Align::None,
                    pulldown_cmark::Alignment::Left => Align::Left,
                    pulldown_cmark::Alignment::Center => Align::Center,
                    pulldown_cmark::Alignment::Right => Align::Right,
                })
                .collect(),
        ),
        Tag::TableHead => Kind::Head,
        Tag::TableRow => Kind::Row,
        Tag::TableCell => Kind::Cell,
        Tag::Emphasis => Kind::Emphasis,
        Tag::Strong => Kind::Strong,
        Tag::Strikethrough => Kind::Strikethrough,
        Tag::Link { dest_url, .. } => Kind::Link(dest_url.into_string()),
        Tag::Image { dest_url, .. } => Kind::Image(dest_url.into_string()),
        // Not enabled by `options`, so not made; kept as their content if they ever are.
        Tag::FootnoteDefinition(_)
        | Tag::DefinitionList
        | Tag::DefinitionListTitle
        | Tag::DefinitionListDefinition
        | Tag::Superscript
        | Tag::Subscript
        | Tag::MetadataBlock(_) => Kind::Plain,
    }
}

/// `markdown` as blocks. Refused `document_limit` when lists and quotes nest deeper than
/// `MAX_MARKDOWN_DEPTH`.
pub fn parse(markdown: &str) -> BridgeResult<Vec<Block>> {
    let mut stack = vec![Open {
        kind: Kind::Document,
        parts: Vec::new(),
    }];
    let push = |stack: &mut Vec<Open>, part: Part| {
        stack
            .last_mut()
            .expect("the document stays open until the end")
            .parts
            .push(part);
    };
    for event in Parser::new_ext(markdown, options()) {
        match event {
            Event::Start(tag) => {
                if stack.len() > MAX_MARKDOWN_DEPTH {
                    return Err(limit(format!(
                        "the markdown nests deeper than {MAX_MARKDOWN_DEPTH} (MAX_MARKDOWN_DEPTH)"
                    )));
                }
                stack.push(Open {
                    kind: kind(tag),
                    parts: Vec::new(),
                });
            }
            Event::End(_) => {
                // pulldown-cmark closes what it opened, in order; the document is never closed
                // here.
                if stack.len() > 1 {
                    let open = stack.pop().expect("checked above");
                    let part = close(open.kind, open.parts);
                    push(&mut stack, part);
                }
            }
            Event::Text(text)
            | Event::Html(text)
            | Event::InlineHtml(text)
            | Event::InlineMath(text)
            | Event::DisplayMath(text) => {
                push(&mut stack, Part::Inline(Inline::Text(text.into_string())))
            }
            Event::Code(text) => push(&mut stack, Part::Inline(Inline::Code(text.into_string()))),
            Event::FootnoteReference(name) => {
                push(&mut stack, Part::Inline(Inline::Text(format!("[^{name}]"))));
            }
            Event::SoftBreak => push(&mut stack, Part::Inline(Inline::Text(" ".into()))),
            Event::HardBreak => push(&mut stack, Part::Inline(Inline::Break)),
            Event::Rule => push(&mut stack, Part::Block(Block::Rule)),
            Event::TaskListMarker(done) => push(
                &mut stack,
                Part::Inline(Inline::Text(if done { "[x] " } else { "[ ] " }.into())),
            ),
        }
    }
    // Whatever is still open (only the document, for well-formed events) closes here.
    while stack.len() > 1 {
        let open = stack.pop().expect("checked above");
        let part = close(open.kind, open.parts);
        push(&mut stack, part);
    }
    let document = stack.pop().expect("the document");
    Ok(blocks(document.parts))
}

#[cfg(test)]
mod tests;
