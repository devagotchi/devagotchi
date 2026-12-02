//! The shared block model (`crate::markdown`) as a WordprocessingML body: headings in Word's
//! Heading styles, lists as real Word numbering (a numbering instance per list, a numbered
//! list starting at its first number, nesting as list levels), tables with a header row that
//! repeats on each page, code in the Code style, page breaks, links as hyperlinks, and images
//! embedded from the bytes the job carries.

use std::fmt::Write as _;

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_DOCX_IMAGE_BYTES, REFUSAL_DOCUMENT_LIMIT,
    REFUSAL_FORMAT_UNSUPPORTED,
};

use super::escape;
use super::image::{Format, TEXT_WIDTH_EMU, extent, sniff};
use super::package::{BULLETS, NUMBERS, Numbering, Relationship};
use crate::markdown::{Align, Block, Inline};

/// An image the body embeds: the index of its bytes among the job's images, its part's file
/// name and format.
pub struct Media {
    pub index: usize,
    pub file: String,
    pub format: Format,
    pub id: String,
    cx: u64,
    cy: u64,
}

/// What a run looks like.
#[derive(Debug, Clone, Copy, Default)]
struct Marks {
    bold: bool,
    italic: bool,
    strike: bool,
    code: bool,
    link: bool,
}

/// The body being written and what it needs beside it: relationships, images, numbering.
pub struct Body<'a> {
    pub out: String,
    images: &'a [(String, Vec<u8>)],
    pub media: Vec<Media>,
    pub relationships: Vec<Relationship>,
    pub lists: Vec<Numbering>,
    /// The next drawing's id, unique in the document.
    drawings: u32,
}

/// Only addresses a reader can follow outside the document become links (as in a PDF).
fn linkable(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    ["http://", "https://", "mailto:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
}

impl<'a> Body<'a> {
    pub fn new(images: &'a [(String, Vec<u8>)], relationships: Vec<Relationship>) -> Self {
        Self {
            out: String::new(),
            images,
            media: Vec::new(),
            relationships,
            lists: Vec::new(),
            drawings: 0,
        }
    }

    fn relationship(&mut self, kind: &'static str, target: String, external: bool) -> String {
        let id = format!("rId{}", self.relationships.len() + 1);
        self.relationships.push(Relationship {
            id: id.clone(),
            kind,
            target,
            external,
        });
        id
    }

    /// One run of `text` with `marks`; tabs and line breaks in it (code) as Word's own.
    fn run(&mut self, text: &str, marks: Marks) {
        let mut rpr = String::new();
        if marks.code {
            rpr.push_str(r#"<w:rStyle w:val="CodeChar"/>"#);
        } else if marks.link {
            rpr.push_str(r#"<w:rStyle w:val="Hyperlink"/>"#);
        }
        if marks.bold {
            rpr.push_str("<w:b/><w:bCs/>");
        }
        if marks.italic {
            rpr.push_str("<w:i/><w:iCs/>");
        }
        if marks.strike {
            rpr.push_str("<w:strike/>");
        }
        self.out.push_str("<w:r>");
        if !rpr.is_empty() {
            let _ = write!(self.out, "<w:rPr>{rpr}</w:rPr>");
        }
        for (n, line) in text.split('\n').enumerate() {
            if n > 0 {
                self.out.push_str("<w:br/>");
            }
            for (m, piece) in line.split('\t').enumerate() {
                if m > 0 {
                    self.out.push_str("<w:tab/>");
                }
                if !piece.is_empty() {
                    let _ = write!(
                        self.out,
                        r#"<w:t xml:space="preserve">{}</w:t>"#,
                        escape(piece)
                    );
                }
            }
        }
        self.out.push_str("</w:r>");
    }

    fn inlines(&mut self, inlines: &[Inline], marks: Marks) -> BridgeResult<()> {
        for inline in inlines {
            match inline {
                Inline::Text(text) if text.is_empty() => {}
                Inline::Text(text) => self.run(text, marks),
                Inline::Code(text) => self.run(
                    text,
                    Marks {
                        code: true,
                        ..marks
                    },
                ),
                Inline::Emphasis(inner) => self.inlines(
                    inner,
                    Marks {
                        italic: true,
                        ..marks
                    },
                )?,
                Inline::Strong(inner) => self.inlines(
                    inner,
                    Marks {
                        bold: true,
                        ..marks
                    },
                )?,
                Inline::Strikethrough(inner) => self.inlines(
                    inner,
                    Marks {
                        strike: true,
                        ..marks
                    },
                )?,
                Inline::Link { url, inlines } if linkable(url) && !marks.link => {
                    let id = self.relationship("hyperlink", url.clone(), true);
                    let _ = write!(self.out, r#"<w:hyperlink r:id="{id}" w:history="1">"#);
                    self.inlines(
                        inlines,
                        Marks {
                            link: true,
                            ..marks
                        },
                    )?;
                    self.out.push_str("</w:hyperlink>");
                }
                Inline::Link { inlines, .. } => self.inlines(inlines, marks)?,
                Inline::Image { source, alt } => self.image(source, alt)?,
                Inline::Break => self.out.push_str("<w:r><w:br/></w:r>"),
            }
        }
        Ok(())
    }

    /// The image the markdown names `source`, embedded; one the job does not carry is shown
    /// as its alternative text.
    fn image(&mut self, source: &str, alt: &str) -> BridgeResult<()> {
        let Some(index) = self.images.iter().position(|(known, _)| known == source) else {
            self.run(alt, Marks::default());
            return Ok(());
        };
        let known = self.media.iter().position(|media| media.index == index);
        let at = match known {
            Some(at) => at,
            None => {
                let bytes = &self.images[index].1;
                if bytes.len() as u64 > MAX_DOCX_IMAGE_BYTES {
                    return Err(BridgeError::new(
                        REFUSAL_DOCUMENT_LIMIT,
                        format!(
                            "the image {source} is {} bytes; at most {MAX_DOCX_IMAGE_BYTES} (MAX_DOCX_IMAGE_BYTES)",
                            bytes.len()
                        ),
                    ));
                }
                let (format, width, height) = sniff(bytes).ok_or_else(|| {
                    BridgeError::new(
                        REFUSAL_FORMAT_UNSUPPORTED,
                        format!("the image {source} is not a PNG, JPEG or GIF; a Word document embeds those"),
                    )
                })?;
                let (cx, cy) = extent(width, height);
                let file = format!("image{}.{}", self.media.len() + 1, format.extension());
                let id = self.relationship("image", format!("media/{file}"), false);
                self.media.push(Media {
                    index,
                    file,
                    format,
                    id,
                    cx,
                    cy,
                });
                self.media.len() - 1
            }
        };
        self.drawings += 1;
        let (id, name) = (self.drawings, &self.media[at].file);
        let (cx, cy, embed) = (self.media[at].cx, self.media[at].cy, &self.media[at].id);
        let alt = escape(alt);
        let _ = write!(
            self.out,
            r#"<w:r><w:drawing><wp:inline distT="0" distB="0" distL="0" distR="0"><wp:extent cx="{cx}" cy="{cy}"/><wp:docPr id="{id}" name="Picture {id}" descr="{alt}"/><wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect="1"/></wp:cNvGraphicFramePr><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="{id}" name="{name}" descr="{alt}"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="{embed}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"#
        );
        Ok(())
    }

    /// One paragraph: its properties (`ppr`, without the element) and its runs.
    fn paragraph(&mut self, ppr: &str, inlines: &[Inline], marks: Marks) -> BridgeResult<()> {
        self.out.push_str("<w:p>");
        if !ppr.is_empty() {
            let _ = write!(self.out, "<w:pPr>{ppr}</w:pPr>");
        }
        self.inlines(inlines, marks)?;
        self.out.push_str("</w:p>");
        Ok(())
    }

    pub fn blocks(&mut self, blocks: &[Block], style: Option<&str>, list: u8) -> BridgeResult<()> {
        for block in blocks {
            self.block(block, style, list)?;
        }
        Ok(())
    }

    /// A block; `style` is the paragraph style a quote or list item gives what it holds,
    /// `list` how deep in lists it is.
    fn block(&mut self, block: &Block, style: Option<&str>, list: u8) -> BridgeResult<()> {
        let styled = |name: &str| format!(r#"<w:pStyle w:val="{name}"/>"#);
        let plain = style.map(styled).unwrap_or_default();
        match block {
            Block::Heading { level, inlines } => {
                let ppr = styled(&format!("Heading{}", level.clamp(&1, &6)));
                self.paragraph(&ppr, inlines, Marks::default())?;
            }
            Block::Paragraph(inlines) => self.paragraph(&plain, inlines, Marks::default())?,
            Block::List { start, items } => self.list(*start, items, list)?,
            Block::Quote(inner) => self.blocks(inner, Some("Quote"), list)?,
            Block::Code { text, .. } => {
                let text = text.strip_suffix('\n').unwrap_or(text);
                self.out
                    .push_str(r#"<w:p><w:pPr><w:pStyle w:val="Code"/></w:pPr>"#);
                if !text.is_empty() {
                    self.run(text, Marks::default());
                }
                self.out.push_str("</w:p>");
            }
            Block::Rule => self.out.push_str(r#"<w:p><w:pPr><w:pBdr><w:bottom w:val="single" w:sz="6" w:space="1" w:color="auto"/></w:pBdr></w:pPr></w:p>"#),
            Block::PageBreak => self
                .out
                .push_str(r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#),
            Block::Table {
                columns,
                header,
                rows,
            } => self.table(columns, header, rows)?,
        }
        Ok(())
    }

    /// A list as a numbering instance of its own: each item's first paragraph numbered at the
    /// list's level, the item's other paragraphs indented with it, and a list inside an item
    /// one level deeper.
    fn list(&mut self, start: Option<u64>, items: &[Vec<Block>], depth: u8) -> BridgeResult<()> {
        let level = depth.min(8);
        self.lists.push(Numbering {
            abstract_id: if start.is_some() { NUMBERS } else { BULLETS },
            level,
            start: start.unwrap_or(1),
        });
        let id = self.lists.len();
        let numbered = format!(
            r#"<w:pStyle w:val="ListParagraph"/><w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="{id}"/></w:numPr>"#
        );
        let under = format!(
            r#"<w:pStyle w:val="ListParagraph"/><w:ind w:left="{}"/>"#,
            720 * (u32::from(level) + 1)
        );
        for item in items {
            let mut first = true;
            for block in item {
                match block {
                    Block::Paragraph(inlines) if first => {
                        self.paragraph(&numbered, inlines, Marks::default())?;
                    }
                    Block::Paragraph(inlines) => {
                        self.paragraph(&under, inlines, Marks::default())?
                    }
                    other => {
                        if first {
                            // An item that starts with no paragraph still shows its number.
                            self.paragraph(&numbered, &[], Marks::default())?;
                        }
                        self.block(other, None, depth + 1)?;
                    }
                }
                first = false;
            }
            if item.is_empty() {
                self.paragraph(&numbered, &[], Marks::default())?;
            }
        }
        Ok(())
    }

    fn table(
        &mut self,
        columns: &[Align],
        header: &[Vec<Inline>],
        rows: &[Vec<Vec<Inline>>],
    ) -> BridgeResult<()> {
        let count = columns
            .len()
            .max(header.len())
            .max(rows.iter().map(Vec::len).max().unwrap_or(0))
            .max(1);
        let width = (TEXT_WIDTH_EMU / 635) as usize / count;
        self.out.push_str(r#"<w:tbl><w:tblPr><w:tblStyle w:val="TableGrid"/><w:tblW w:w="0" w:type="auto"/><w:tblLook w:val="04A0" w:firstRow="1" w:lastRow="0" w:firstColumn="0" w:lastColumn="0" w:noHBand="0" w:noVBand="1"/></w:tblPr><w:tblGrid>"#);
        for _ in 0..count {
            let _ = write!(self.out, r#"<w:gridCol w:w="{width}"/>"#);
        }
        self.out.push_str("</w:tblGrid>");
        if !header.is_empty() {
            self.row(header, columns, count, width, true)?;
        }
        for row in rows {
            self.row(row, columns, count, width, false)?;
        }
        self.out.push_str("</w:tbl>");
        Ok(())
    }

    fn row(
        &mut self,
        cells: &[Vec<Inline>],
        columns: &[Align],
        count: usize,
        width: usize,
        header: bool,
    ) -> BridgeResult<()> {
        self.out.push_str("<w:tr>");
        if header {
            self.out.push_str("<w:trPr><w:tblHeader/></w:trPr>");
        }
        for column in 0..count {
            let _ = write!(
                self.out,
                r#"<w:tc><w:tcPr><w:tcW w:w="{width}" w:type="dxa"/></w:tcPr>"#
            );
            let ppr = match columns.get(column) {
                Some(Align::Left) => r#"<w:jc w:val="left"/>"#,
                Some(Align::Center) => r#"<w:jc w:val="center"/>"#,
                Some(Align::Right) => r#"<w:jc w:val="right"/>"#,
                Some(Align::None) | None => "",
            };
            let cell = cells.get(column).map(Vec::as_slice).unwrap_or_default();
            self.paragraph(
                ppr,
                cell,
                Marks {
                    bold: header,
                    ..Marks::default()
                },
            )?;
            self.out.push_str("</w:tc>");
        }
        self.out.push_str("</w:tr>");
        Ok(())
    }
}
