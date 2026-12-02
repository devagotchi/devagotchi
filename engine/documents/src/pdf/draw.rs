//! A PDF page drawn for the model to look at (`read_file`, DOC7): sized so it costs at most a
//! token budget by the vision formula (⌈w/28⌉ × ⌈h/28⌉, [`visual_tokens`]) and no side passes
//! [`MAX_VISUAL_EDGE`], drawn by hayro on white, and encoded as PNG or JPEG, whichever is
//! smaller (a page of text is usually a smaller PNG, a scan a smaller JPEG), in grey when the
//! page has no colour.

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_VISUAL_EDGE, MIN_PAGE_IMAGE_WIDTH, REFUSAL_DOCUMENT_DAMAGED,
    REFUSAL_RENDER_FAILED, visual_tokens,
};
use hayro::hayro_syntax::page::Page;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder};

/// JPEG quality for a page image: text stays legible, a scan stays small.
const JPEG_QUALITY: u8 = 80;

/// A drawn and encoded page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// `image/png` or `image/jpeg`.
    pub mime_type: &'static str,
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl Picture {
    /// What the picture costs the model, exactly.
    pub fn tokens(&self) -> u64 {
        visual_tokens(self.width, self.height)
    }
}

/// The widest drawing of a page `points_wide` by `points_high` whose size, as hayro rounds
/// it, costs at most `max_tokens` with no side past [`MAX_VISUAL_EDGE`]: its width and an
/// upper bound on its height.
pub fn fit(points_wide: f32, points_high: f32, max_tokens: u64) -> (u32, u32) {
    let ratio = f64::from(points_high) / f64::from(points_wide);
    let edge = f64::from(MAX_VISUAL_EDGE);
    let mut width = (edge.min(edge / ratio).floor() as u32).max(MIN_PAGE_IMAGE_WIDTH);
    loop {
        let height = ((f64::from(width) + 0.5) * ratio).ceil() as u32;
        if (visual_tokens(width, height) <= max_tokens && height <= MAX_VISUAL_EDGE)
            || width <= MIN_PAGE_IMAGE_WIDTH
        {
            return (width, height.min(MAX_VISUAL_EDGE));
        }
        width -= 1;
    }
}

/// `page` (counted from 1, for messages) drawn to cost at most `max_tokens`.
pub fn draw(page: &Page<'_>, number: u32, max_tokens: u64) -> BridgeResult<Picture> {
    let (points_wide, points_high) = page.render_dimensions();
    if !(points_wide > 0.0 && points_high > 0.0) {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_DAMAGED,
            format!("page {number} has no size to draw"),
        ));
    }
    let (mut width, mut height) = fit(points_wide, points_high, max_tokens);
    // `fit` bounds what hayro rounds to; should a drawing still pass the budget, a patch
    // narrower is drawn instead.
    for _ in 0..4 {
        let picture = drawn(page, number, width, height, points_wide, points_high)?;
        if picture.tokens() <= max_tokens || width <= MIN_PAGE_IMAGE_WIDTH {
            return Ok(picture);
        }
        width = width.saturating_sub(28).max(MIN_PAGE_IMAGE_WIDTH);
        height = height.saturating_sub(28).max(1);
    }
    Err(BridgeError::new(
        REFUSAL_RENDER_FAILED,
        format!("page {number} could not be drawn within {max_tokens} visual tokens"),
    ))
}

fn drawn(
    page: &Page<'_>,
    number: u32,
    width: u32,
    height: u32,
    points_wide: f32,
    points_high: f32,
) -> BridgeResult<Picture> {
    // hayro truncates the scaled size to whole pixels; half a pixel more lands on the width.
    let scale = ((width as f32 + 0.5) / points_wide).min((height as f32 + 0.5) / points_high);
    let settings = hayro::PixmapSettings {
        x_scale: scale,
        y_scale: scale,
        bg_color: hayro::vello_cpu::color::palette::css::WHITE,
    };
    let pixmap = hayro::render(
        page,
        &hayro::RenderCache::new(),
        &hayro::hayro_interpret::InterpreterSettings::default(),
        &hayro::RenderSettings::default(),
        &settings,
    );
    let (width, height) = (u32::from(pixmap.width()), u32::from(pixmap.height()));
    // On an opaque white background every pixel is opaque, so premultiplied is straight.
    let rgba = pixmap.data_as_u8_slice();
    let grey = rgba
        .chunks_exact(4)
        .all(|pixel| pixel[0] == pixel[1] && pixel[1] == pixel[2]);
    let (pixels, color): (Vec<u8>, ExtendedColorType) = if grey {
        (
            rgba.chunks_exact(4).map(|pixel| pixel[0]).collect(),
            ExtendedColorType::L8,
        )
    } else {
        (
            rgba.chunks_exact(4)
                .flat_map(|pixel| [pixel[0], pixel[1], pixel[2]])
                .collect(),
            ExtendedColorType::Rgb8,
        )
    };
    let failed = |what: &str, error: image::ImageError| {
        BridgeError::new(
            REFUSAL_RENDER_FAILED,
            format!("page {number} could not be encoded as {what}: {error}"),
        )
    };
    let mut png = Vec::new();
    PngEncoder::new_with_quality(&mut png, CompressionType::Best, FilterType::Adaptive)
        .write_image(&pixels, width, height, color)
        .map_err(|error| failed("PNG", error))?;
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY)
        .write_image(&pixels, width, height, color)
        .map_err(|error| failed("JPEG", error))?;
    let (mime_type, bytes) = if jpeg.len() < png.len() {
        ("image/jpeg", jpeg)
    } else {
        ("image/png", png)
    };
    Ok(Picture {
        mime_type,
        bytes,
        width,
        height,
    })
}
