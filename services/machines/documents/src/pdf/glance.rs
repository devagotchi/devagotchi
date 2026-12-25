//! What a PDF page draws, and whether its text is worth reading: how `read_file`'s `auto`
//! chooses between a page's text and its image (the documents plan's DOC7).
//!
//! A page is shown as text when its text layer is usable, and drawn when it is not:
//! - **no text** while the page draws something (a scan, a picture, text in a font whose
//!   characters cannot be recovered);
//! - **garbled text**: more than [`MAX_ODD_SHARE`] of its characters are replacement, control
//!   or private-use characters, or fewer than [`MIN_WORD_SHARE`] are letters or digits;
//! - **mostly images**: images cover at least [`MIN_IMAGE_COVER`] of the page;
//! - **mostly drawing** (a chart, a form's boxes): at least [`MIN_DRAWING_SEGMENTS`] vector
//!   segments, and at least one for every [`CHARS_PER_SEGMENT`] characters of text;
//! - **form fields** (Widget annotations), whose values are not in the text.
//!
//! The thresholds were set on the fixtures in `tests/shown.rs` and the strings in
//! `tests/glance.rs`, whose measured values are in the documents plan (DOC7).

use std::collections::BTreeMap;

use devagotchi_contracts::MAX_PDF_STREAM_BYTES;
use lopdf::content::{Content, Operation};
use lopdf::{Dictionary, Document, Object, ObjectId};

/// Most of a page's characters that may be odd (U+FFFD, control, private use) in usable text.
pub const MAX_ODD_SHARE: f64 = 0.1;
/// Fewest of a page's characters that are letters or digits in usable text.
pub const MIN_WORD_SHARE: f64 = 0.5;
/// Share of the page images cover from which it is drawn.
pub const MIN_IMAGE_COVER: f64 = 0.5;
/// Fewest vector segments that make a page a drawing.
pub const MIN_DRAWING_SEGMENTS: u32 = 24;
/// A drawing has at least one segment for every this many characters of text.
pub const CHARS_PER_SEGMENT: usize = 4;

/// Deepest a form XObject is followed into another.
const MAX_FORM_DEPTH: u32 = 4;
/// Most operations counted on one page, forms included.
const MAX_OPERATIONS: usize = 500_000;

/// What a page draws.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Glance {
    /// The share of the page's area images cover, summed (overlaps count twice) and capped at 1.
    pub image_cover: f64,
    /// Vector path segments: a line or a curve 1, a rectangle 4.
    pub segments: u32,
    /// Text-showing operations (`Tj`, `TJ`, `'`, `"`).
    pub text_runs: u32,
    /// Form fields: Widget annotations.
    pub fields: u32,
}

/// Characters of a page's extracted text, by kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Letters {
    /// Characters that are not whitespace.
    pub chars: usize,
    /// Of those, letters and digits (any script).
    pub word: usize,
    /// Of those, U+FFFD, control and private-use characters.
    pub odd: usize,
}

impl Letters {
    pub fn of(text: &str) -> Self {
        let mut letters = Self::default();
        for c in text.chars().filter(|c| !c.is_whitespace()) {
            letters.chars += 1;
            if c.is_alphanumeric() {
                letters.word += 1;
            }
            if c == '\u{FFFD}'
                || c.is_control()
                || ('\u{E000}'..='\u{F8FF}').contains(&c)
                || ('\u{F0000}'..='\u{10FFFF}').contains(&c)
            {
                letters.odd += 1;
            }
        }
        letters
    }

    /// Why this text is garbled, when it is.
    pub fn garbled(&self) -> Option<String> {
        if self.chars == 0 {
            return None;
        }
        let chars = self.chars as f64;
        if self.odd as f64 > MAX_ODD_SHARE * chars {
            return Some(format!(
                "garbled text: {} of {} characters are replacement, control or private-use characters",
                self.odd, self.chars
            ));
        }
        if (self.word as f64) < MIN_WORD_SHARE * chars {
            return Some(format!(
                "garbled text: only {} of {} characters are letters or digits",
                self.word, self.chars
            ));
        }
        None
    }
}

/// Why `auto` draws a page whose extracted text is `text` and which draws `glance`, or `None`
/// when its text is shown.
pub fn judge(text: &str, glance: &Glance) -> Option<String> {
    let letters = Letters::of(text);
    if letters.chars == 0 {
        return (glance.image_cover > 0.0 || glance.segments > 0 || glance.text_runs > 0).then(
            || {
                if glance.text_runs > 0 {
                    "no text could be extracted from the text it draws".to_owned()
                } else {
                    "no text layer (a scan or a picture)".to_owned()
                }
            },
        );
    }
    if let Some(why) = letters.garbled() {
        return Some(why);
    }
    if glance.image_cover >= MIN_IMAGE_COVER {
        return Some(format!(
            "images cover {:.0}% of the page (a scan or mostly pictures)",
            glance.image_cover * 100.0
        ));
    }
    if glance.fields > 0 {
        return Some(format!(
            "{} form fields, whose values are not in the text",
            glance.fields
        ));
    }
    if glance.segments >= MIN_DRAWING_SEGMENTS
        && glance.segments as usize * CHARS_PER_SEGMENT >= letters.chars
    {
        return Some(format!(
            "mostly drawing: {} vector segments to {} characters (a chart, a diagram or a form)",
            glance.segments, letters.chars
        ));
    }
    None
}

/// A 2D affine matrix, PDF's `[a b c d e f]`.
#[derive(Debug, Clone, Copy)]
struct Matrix([f64; 6]);

impl Matrix {
    const IDENTITY: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    fn of(operands: &[Object]) -> Option<Self> {
        let mut m = [0.0; 6];
        if operands.len() != 6 {
            return None;
        }
        for (slot, operand) in m.iter_mut().zip(operands) {
            *slot = f64::from(operand.as_float().ok()?);
        }
        Some(Self(m))
    }

    /// `self` then `outer`: PDF's `self × outer`.
    fn then(self, outer: Self) -> Self {
        let [a, b, c, d, e, f] = self.0;
        let [oa, ob, oc, od, oe, of] = outer.0;
        Self([
            a * oa + b * oc,
            a * ob + b * od,
            c * oa + d * oc,
            c * ob + d * od,
            e * oa + f * oc + oe,
            e * ob + f * od + of,
        ])
    }

    /// The area the unit square covers under this matrix.
    fn area(self) -> f64 {
        let [a, b, c, d, ..] = self.0;
        (a * d - b * c).abs()
    }
}

/// The page's own and inherited value of `key` (`MediaBox`, `Resources`).
fn inherited<'a>(document: &'a Document, page: ObjectId, key: &[u8]) -> Option<&'a Object> {
    let mut node = document.get_dictionary(page).ok()?;
    for _ in 0..32 {
        if let Ok(value) = node.get(key) {
            return Some(value);
        }
        node = document
            .get_dictionary(node.get(b"Parent").ok()?.as_reference().ok()?)
            .ok()?;
    }
    None
}

fn dictionary<'a>(document: &'a Document, object: &'a Object) -> Option<&'a Dictionary> {
    match document.dereference(object).ok()?.1 {
        Object::Dictionary(dictionary) => Some(dictionary),
        Object::Stream(stream) => Some(&stream.dict),
        _ => None,
    }
}

/// The page's area in square points (US Letter when it names no media box).
fn area(document: &Document, page: ObjectId) -> f64 {
    let corners = inherited(document, page, b"MediaBox")
        .and_then(|value| document.dereference(value).ok())
        .and_then(|(_, value)| value.as_array().ok())
        .and_then(|values| {
            values
                .iter()
                .map(|value| value.as_float().ok().map(f64::from))
                .collect::<Option<Vec<f64>>>()
        });
    match corners.as_deref() {
        Some([x0, y0, x1, y1]) if (x1 - x0).abs() * (y1 - y0).abs() > 0.0 => {
            (x1 - x0).abs() * (y1 - y0).abs()
        }
        _ => 612.0 * 792.0,
    }
}

/// The XObjects a resource dictionary names: name to object id.
fn xobjects(document: &Document, resources: Option<&Dictionary>) -> BTreeMap<Vec<u8>, ObjectId> {
    let mut found = BTreeMap::new();
    let Some(named) = resources
        .and_then(|resources| resources.get(b"XObject").ok())
        .and_then(|value| dictionary(document, value))
    else {
        return found;
    };
    for (name, value) in named.iter() {
        if let Ok(id) = value.as_reference() {
            found.insert(name.clone(), id);
        }
    }
    found
}

struct Walk<'a> {
    document: &'a Document,
    glance: Glance,
    area: f64,
    operations: usize,
}

impl Walk<'_> {
    fn content(
        &mut self,
        operations: &[Operation],
        names: &BTreeMap<Vec<u8>, ObjectId>,
        base: Matrix,
        depth: u32,
    ) {
        let mut stack = Vec::new();
        let mut ctm = base;
        for operation in operations {
            self.operations += 1;
            if self.operations > MAX_OPERATIONS {
                return;
            }
            match operation.operator.as_str() {
                "q" => stack.push(ctm),
                "Q" => ctm = stack.pop().unwrap_or(base),
                "cm" => {
                    if let Some(m) = Matrix::of(&operation.operands) {
                        ctm = m.then(ctm);
                    }
                }
                "l" | "c" | "v" | "y" => {
                    self.glance.segments = self.glance.segments.saturating_add(1)
                }
                "re" => self.glance.segments = self.glance.segments.saturating_add(4),
                "Tj" | "TJ" | "'" | "\"" => {
                    self.glance.text_runs = self.glance.text_runs.saturating_add(1);
                }
                "BI" => self.glance.image_cover += ctm.area() / self.area,
                "Do" => {
                    let Some(id) = operation
                        .operands
                        .first()
                        .and_then(|name| name.as_name().ok())
                        .and_then(|name| names.get(name))
                    else {
                        continue;
                    };
                    self.xobject(*id, names, ctm, depth);
                }
                _ => {}
            }
        }
    }

    fn xobject(
        &mut self,
        id: ObjectId,
        names: &BTreeMap<Vec<u8>, ObjectId>,
        ctm: Matrix,
        depth: u32,
    ) {
        let Ok(Object::Stream(stream)) = self.document.get_object(id) else {
            return;
        };
        match stream.dict.get(b"Subtype").and_then(Object::as_name) {
            Ok(b"Image") => self.glance.image_cover += ctm.area() / self.area,
            Ok(b"Form") if depth < MAX_FORM_DEPTH => {
                let matrix = stream
                    .dict
                    .get(b"Matrix")
                    .ok()
                    .and_then(|value| value.as_array().ok())
                    .and_then(|values| Matrix::of(values))
                    .unwrap_or(Matrix::IDENTITY);
                let Ok(bytes) = stream.get_plain_content_with_limit(MAX_PDF_STREAM_BYTES as usize)
                else {
                    return;
                };
                let Ok(content) = Content::decode(&bytes) else {
                    return;
                };
                let own = stream
                    .dict
                    .get(b"Resources")
                    .ok()
                    .and_then(|value| dictionary(self.document, value));
                let mut inner = names.clone();
                inner.extend(xobjects(self.document, own));
                self.content(&content.operations, &inner, matrix.then(ctm), depth + 1);
            }
            _ => {}
        }
    }
}

/// What page `page` of `document` draws. A content stream that cannot be read draws nothing
/// here; its text, which cannot be read either, decides.
pub fn glance(document: &Document, page: ObjectId) -> Glance {
    let mut walk = Walk {
        document,
        glance: Glance::default(),
        area: area(document, page),
        operations: 0,
    };
    walk.glance.fields = document
        .get_page_annotations(page)
        .map(|annotations| {
            annotations
                .iter()
                .filter(|annotation| {
                    annotation.get(b"Subtype").and_then(Object::as_name).ok() == Some(b"Widget")
                })
                .count() as u32
        })
        .unwrap_or(0);
    let Ok(bytes) = document.get_page_content_with_limit(page, MAX_PDF_STREAM_BYTES as usize)
    else {
        return walk.glance;
    };
    let Ok(content) = Content::decode(&bytes) else {
        return walk.glance;
    };
    let resources =
        inherited(document, page, b"Resources").and_then(|value| dictionary(document, value));
    let names = xobjects(document, resources);
    walk.content(&content.operations, &names, Matrix::IDENTITY, 0);
    walk.glance.image_cover = walk.glance.image_cover.min(1.0);
    walk.glance
}
