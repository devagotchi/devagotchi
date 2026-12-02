//! What an embedded image is and how large: PNG, JPEG and GIF, read from their own headers
//! (no decoder), sized for the page at 96 pixels to the inch and never wider or taller than
//! the page's text.

/// An image's format, as its first bytes say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
    Gif,
}

impl Format {
    /// The file extension its part takes, which `[Content_Types].xml` maps to its type.
    pub fn extension(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Jpeg => "jpeg",
            Format::Gif => "gif",
        }
    }

    pub fn content_type(self) -> &'static str {
        match self {
            Format::Png => "image/png",
            Format::Jpeg => "image/jpeg",
            Format::Gif => "image/gif",
        }
    }
}

/// English Metric Units in one pixel at 96 to the inch.
const EMU_PER_PIXEL: u64 = 9525;
/// The page's text, A4 with inch margins: 9026 twips wide, 13958 tall, in EMU (635 a twip).
pub const TEXT_WIDTH_EMU: u64 = 9026 * 635;
const TEXT_HEIGHT_EMU: u64 = 13958 * 635;

fn be16(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from(u16::from_be_bytes(
        bytes.get(at..at + 2)?.try_into().ok()?,
    )))
}

fn le16(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from(u16::from_le_bytes(
        bytes.get(at..at + 2)?.try_into().ok()?,
    )))
}

/// A JPEG's size, from its first start-of-frame segment.
fn jpeg_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    while at + 4 <= bytes.len() {
        if bytes[at] != 0xFF {
            return None;
        }
        let marker = bytes[at + 1];
        match marker {
            // Fill bytes before a marker.
            0xFF => at += 1,
            // Markers that stand alone, with no length.
            0x01 | 0xD0..=0xD7 => at += 2,
            // Start of frame, every kind but the tables that share its range.
            0xC0..=0xCF if !matches!(marker, 0xC4 | 0xC8 | 0xCC) => {
                return Some((be16(bytes, at + 7)?, be16(bytes, at + 5)?));
            }
            _ => at += 2 + usize::try_from(be16(bytes, at + 2)?).ok()?,
        }
    }
    None
}

/// `bytes`' format and size in pixels (width, height), or `None` when they are not a PNG,
/// JPEG or GIF this reader can size.
pub fn sniff(bytes: &[u8]) -> Option<(Format, u32, u32)> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.get(12..16) == Some(b"IHDR") {
        let width = u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?);
        let height = u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?);
        return Some((Format::Png, width, height));
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some((Format::Gif, le16(bytes, 6)?, le16(bytes, 8)?));
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        let (width, height) = jpeg_size(bytes)?;
        return Some((Format::Jpeg, width, height));
    }
    None
}

/// The size an image of `width` by `height` pixels takes on the page, in EMU: its own at 96
/// to the inch, scaled down (never up) to fit the text's width and height.
pub fn extent(width: u32, height: u32) -> (u64, u64) {
    let (width, height) = (u64::from(width.max(1)), u64::from(height.max(1)));
    let (cx, cy) = (width * EMU_PER_PIXEL, height * EMU_PER_PIXEL);
    let scale = |cx: u64, cy: u64, bound: u64, by_width: bool| {
        if by_width {
            (bound, (cy * bound / cx).max(1))
        } else {
            ((cx * bound / cy).max(1), bound)
        }
    };
    let (cx, cy) = if cx > TEXT_WIDTH_EMU {
        scale(cx, cy, TEXT_WIDTH_EMU, true)
    } else {
        (cx, cy)
    };
    if cy > TEXT_HEIGHT_EMU {
        scale(cx, cy, TEXT_HEIGHT_EMU, false)
    } else {
        (cx, cy)
    }
}
