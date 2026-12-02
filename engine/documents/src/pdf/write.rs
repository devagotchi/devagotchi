//! `write_pdf` (and `edit_pdf`'s markdown pages): markdown to a PDF through Typst. The
//! markdown becomes the shared block model (`crate::markdown`), and the block model becomes
//! Typst markup that holds no text of its own: every text run, URL, language name and image
//! is an entry in `sys.inputs`, and the markup only places them (`#t.at(3)`). A string placed
//! that way is shown as written, so nothing a user wrote is ever read as markup or code
//! (`#import`, `#read(..)`, `$`, `*` stay text).

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_DOCUMENT_BYTES, MAX_PDF_PAGES, REFUSAL_DOCUMENT_LIMIT,
    REFUSAL_DOCUMENT_TOO_LARGE, REFUSAL_RENDER_FAILED,
};
use typst::foundations::{Array, Bytes, Dict, IntoValue, Str, Value};
use typst_layout::PagedDocument;

use super::world::{Day, JobWorld};
use crate::fonts::{Face, Role};
use crate::markdown::{self, Align, Block, Inline};

/// What a write needs besides the markdown: metadata, the images it shows (by the path the
/// markdown names, with their bytes), the pack's faces and today's date.
pub struct Write<'a> {
    pub title: Option<&'a str>,
    pub author: Option<&'a str>,
    pub images: &'a [(String, Vec<u8>)],
    pub faces: &'a [(Face, Vec<u8>)],
    pub today: Day,
}

/// A written PDF: its bytes and how many pages it has.
#[derive(Debug)]
pub struct Written {
    pub bytes: Vec<u8>,
    pub pages: u32,
}

/// The roles a PDF's text is set in.
pub const ROLES: [Role; 3] = [Role::Text, Role::Mono, Role::Math];

/// Typst markup for `blocks`, and the strings and images it places.
#[derive(Default)]
struct Markup {
    out: String,
    texts: Vec<String>,
    /// The images placed, by the index of their bytes in `images`.
    pictures: Vec<usize>,
}

impl Markup {
    /// `text` as an expression (`t.at(n)`) for code positions.
    fn string(&mut self, text: &str) -> String {
        self.texts.push(text.to_owned());
        format!("t.at({})", self.texts.len() - 1)
    }

    fn inlines(&mut self, inlines: &[Inline], images: &[(String, Vec<u8>)]) {
        for inline in inlines {
            match inline {
                Inline::Text(text) if text.is_empty() => {}
                Inline::Text(text) => {
                    let at = self.string(text);
                    self.out.push('#');
                    self.out.push_str(&at);
                }
                Inline::Code(text) => {
                    let at = self.string(text);
                    self.out.push_str(&format!("#raw({at})"));
                }
                Inline::Emphasis(inner) => self.wrap("emph", inner, images),
                Inline::Strong(inner) => self.wrap("strong", inner, images),
                Inline::Strikethrough(inner) => self.wrap("strike", inner, images),
                Inline::Link { url, inlines } if linkable(url) => {
                    let at = self.string(url);
                    self.out.push_str(&format!("#link({at})["));
                    self.inlines(inlines, images);
                    self.out.push(']');
                }
                Inline::Link { inlines, .. } => self.inlines(inlines, images),
                Inline::Image { source, alt } => {
                    let picture = self.picture(source, alt, images);
                    self.out.push_str(&format!("#box({picture})"));
                }
                Inline::Break => self.out.push_str("#linebreak()"),
            }
        }
    }

    fn wrap(&mut self, function: &str, inner: &[Inline], images: &[(String, Vec<u8>)]) {
        self.out.push_str(&format!("#{function}["));
        self.inlines(inner, images);
        self.out.push(']');
    }

    /// An `image(..)` call for the image the markdown names `source`. The broker passed in
    /// every image the markdown shows (`markdown::images`); one it did not is shown as its
    /// alternative text.
    fn picture(&mut self, source: &str, alt: &str, images: &[(String, Vec<u8>)]) -> String {
        let alt_at = self.string(alt);
        match images.iter().position(|(known, _)| known == source) {
            Some(index) => {
                self.pictures.push(index);
                format!("image(img.at({}), alt: {alt_at})", self.pictures.len() - 1)
            }
            None => format!("text({alt_at})"),
        }
    }

    fn blocks(&mut self, blocks: &[Block], images: &[(String, Vec<u8>)]) {
        for block in blocks {
            self.block(block, images);
            self.out.push_str("\n\n");
        }
    }

    /// `blocks` as one content argument: `[...]`.
    fn content(&mut self, blocks: &[Block], images: &[(String, Vec<u8>)]) {
        self.out.push('[');
        self.blocks(blocks, images);
        self.out.push(']');
    }

    fn block(&mut self, block: &Block, images: &[(String, Vec<u8>)]) {
        match block {
            Block::Heading { level, inlines } => {
                self.out
                    .push_str(&format!("#heading(level: {})[", level.clamp(&1, &6)));
                self.inlines(inlines, images);
                self.out.push(']');
            }
            // An image alone in its paragraph stands as a block, as wide as it is or the page.
            Block::Paragraph(inlines) => match inlines.as_slice() {
                [Inline::Image { source, alt }] => {
                    let picture = self.picture(source, alt, images);
                    self.out.push_str(&format!("#{picture}"));
                }
                _ => self.inlines(inlines, images),
            },
            Block::List { start, items } => {
                match start {
                    Some(start) => self
                        .out
                        .push_str(&format!("#enum(start: {start}, tight: true")),
                    None => self.out.push_str("#list(tight: true"),
                }
                for item in items {
                    self.out.push_str(", ");
                    self.content(item, images);
                }
                self.out.push(')');
            }
            Block::Quote(inner) => {
                self.out.push_str("#quote(block: true)");
                self.content(inner, images);
            }
            Block::Code { lang, text } => {
                let at = self.string(text.strip_suffix('\n').unwrap_or(text));
                match lang {
                    Some(lang) => {
                        let lang = self.string(lang);
                        self.out
                            .push_str(&format!("#raw({at}, block: true, lang: {lang})"));
                    }
                    None => self.out.push_str(&format!("#raw({at}, block: true)")),
                }
            }
            Block::Rule => self.out.push_str("#line(length: 100%)"),
            Block::PageBreak => self.out.push_str("#pagebreak(weak: true)"),
            Block::Table {
                columns,
                header,
                rows,
            } => self.table(columns, header, rows, images),
        }
    }

    fn table(
        &mut self,
        columns: &[Align],
        header: &[Vec<Inline>],
        rows: &[Vec<Vec<Inline>>],
        images: &[(String, Vec<u8>)],
    ) {
        let count = columns
            .len()
            .max(header.len())
            .max(rows.iter().map(Vec::len).max().unwrap_or(0))
            .max(1);
        let aligns: Vec<&str> = (0..count)
            .map(|column| match columns.get(column) {
                Some(Align::Left) => "left",
                Some(Align::Center) => "center",
                Some(Align::Right) => "right",
                Some(Align::None) | None => "auto",
            })
            .collect();
        self.out.push_str(&format!(
            "#table(columns: {count}, align: ({},), ",
            aligns.join(", ")
        ));
        // Every argument ends with its comma, which Typst allows after the last one too.
        let cells = |markup: &mut Self, row: &[Vec<Inline>]| {
            for column in 0..count {
                markup.out.push('[');
                if let Some(cell) = row.get(column) {
                    markup.inlines(cell, images);
                }
                markup.out.push_str("], ");
            }
        };
        if !header.is_empty() {
            self.out.push_str("table.header(");
            cells(self, header);
            self.out.push_str("), ");
        }
        for row in rows {
            cells(self, row);
        }
        self.out.push(')');
    }
}

/// Only addresses a reader can follow outside the document become links; anything else (a
/// relative path, a script) keeps its text and loses the link.
fn linkable(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    ["http://", "https://", "mailto:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
}

fn failed(message: impl Into<String>) -> BridgeError {
    BridgeError::new(REFUSAL_RENDER_FAILED, message)
}

/// The document's fixed preamble: names only, no text of the user's.
const PREAMBLE: &str = "#let t = sys.inputs.t\n#let img = sys.inputs.img\n\
#set page(paper: \"a4\", margin: 2.2cm, numbering: \"1\")\n\
#set text(font: sys.inputs.fonts.text, size: 11pt)\n\
#show raw: set text(font: sys.inputs.fonts.mono)\n\
#show math.equation: set text(font: sys.inputs.fonts.math)\n\
#show link: underline\n\
#show table.cell.where(y: 0): strong\n";

/// The Typst source and its inputs for `markdown`: what [`write`] compiles. Public to the
/// crate so a test can check the source holds none of the user's text.
pub(crate) fn source(markdown: &str, job: &Write<'_>) -> BridgeResult<(String, Dict)> {
    let blocks = markdown::parse(markdown)?;
    let mut markup = Markup::default();
    markup.blocks(&blocks, job.images);
    let mut out = String::from(PREAMBLE);
    let mut inputs = Dict::new();
    for (key, value) in [("title", job.title), ("author", job.author)] {
        if let Some(value) = value {
            out.push_str(&format!("#set document({key}: sys.inputs.{key})\n"));
            inputs.insert(key.into(), Str::from(value).into_value());
        }
    }
    out.push_str(&markup.out);
    let family = |role: Role| {
        job.faces
            .iter()
            .find(|(face, _)| face.role == role)
            .map(|(face, _)| face.family.clone())
            .unwrap_or_default()
    };
    let fonts: Dict = [
        ("text", family(Role::Text)),
        ("mono", family(Role::Mono)),
        ("math", family(Role::Math)),
    ]
    .into_iter()
    .map(|(role, family)| (Str::from(role), Str::from(family).into_value()))
    .collect();
    inputs.insert("fonts".into(), fonts.into_value());
    let texts: Array = markup
        .texts
        .into_iter()
        .map(|text| Str::from(text).into_value())
        .collect();
    inputs.insert("t".into(), texts.into_value());
    let pictures: Array = markup
        .pictures
        .into_iter()
        .map(|index| Value::Bytes(Bytes::new(job.images[index].1.clone())))
        .collect();
    inputs.insert("img".into(), pictures.into_value());
    Ok((out, inputs))
}

/// `markdown` made into a PDF. Refused `document_limit` past `MAX_PDF_PAGES` or the markdown
/// bounds, `document_too_large` when the PDF would pass `MAX_DOCUMENT_BYTES`, and
/// `render_failed` with Typst's own message when it cannot compile (an image it cannot read).
pub fn write(markdown: &str, job: &Write<'_>) -> BridgeResult<Written> {
    for (path, bytes) in job.images {
        check_image(path, bytes)?;
    }
    let (source, inputs) = source(markdown, job)?;
    let faces: Vec<Vec<u8>> = job.faces.iter().map(|(_, bytes)| bytes.clone()).collect();
    let world = JobWorld::new(source, inputs, &faces, job.today);
    let document = compile(&world)?;
    let pages = u32::try_from(document.pages().len()).unwrap_or(u32::MAX);
    if pages > MAX_PDF_PAGES {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_LIMIT,
            format!("the PDF would have {pages} pages; at most {MAX_PDF_PAGES} (MAX_PDF_PAGES)"),
        ));
    }
    let bytes = typst_pdf::pdf(&document, &typst_pdf::PdfOptions::default())
        .map_err(|errors| failed(first(&errors)))?;
    if bytes.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_TOO_LARGE,
            format!(
                "the PDF would be {} bytes; at most {MAX_DOCUMENT_BYTES} (MAX_DOCUMENT_BYTES)",
                bytes.len()
            ),
        ));
    }
    Ok(Written { bytes, pages })
}

/// An image the markdown shows, refused `document_damaged` unless it is a format Typst sets
/// and, for a raster image, decodes (Typst keeps the decoded image, so it is not decoded
/// twice).
fn check_image(path: &str, bytes: &[u8]) -> BridgeResult<()> {
    use typst::visualize::{ImageFormat, RasterImage};
    let damaged = |why: String| {
        BridgeError::new(
            devagotchi_contracts::REFUSAL_DOCUMENT_DAMAGED,
            format!("the image {path} {why}"),
        )
    };
    match ImageFormat::detect(bytes) {
        None => Err(damaged(
            "is not a PNG, JPEG, GIF, WebP, SVG or PDF".to_owned(),
        )),
        Some(ImageFormat::Raster(format)) => RasterImage::plain(Bytes::new(bytes.to_vec()), format)
            .map(drop)
            .map_err(|error| damaged(format!("cannot be read: {error}"))),
        Some(ImageFormat::Vector(_)) => Ok(()),
    }
}

pub(crate) fn compile(world: &JobWorld) -> BridgeResult<PagedDocument> {
    typst::compile::<PagedDocument>(world)
        .output
        .map_err(|errors| failed(format!("the PDF could not be set: {}", first(&errors))))
}

fn first(errors: &[typst::diag::SourceDiagnostic]) -> String {
    errors.first().map_or_else(
        || "no reason given".to_owned(),
        |error| error.message.to_string(),
    )
}
