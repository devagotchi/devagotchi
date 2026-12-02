//! An image sized to what it costs a model (token economy, TOK5): Claude counts one visual
//! token per started 28 by 28 pixel patch (`devagotchi_contracts::visual_tokens`), and scales
//! down past 1,568 pixels on a side (2,576 on the high-resolution tier) anyway. An image over
//! the budget a call asks for (`max_tokens`, default 1,568; `fidelity: high`, 4,784) is scaled
//! down here, keeping its proportions, never up; the answer says its size and its tokens.

use std::io::Cursor;

use devagotchi_contracts::{
    BridgeError, HIGH_VISUAL_EDGE, HIGH_VISUAL_TOKENS, ImageFidelity, MAX_VISUAL_EDGE,
    MAX_VISUAL_TOKENS, VISUAL_PATCH_PIXELS, visual_tokens,
};
use image::{ImageFormat, ImageReader, Limits, codecs::jpeg::JpegEncoder, imageops::FilterType};

use super::{Image, MAX_IMAGE_SIDE};

/// Most memory a decode may take: an 8000 by 8000 image in 8-bit RGBA, and a little more.
const MAX_DECODE_BYTES: u64 = 300 * 1024 * 1024;
/// JPEG quality of a scaled JPEG.
const JPEG_QUALITY: u8 = 85;

/// What an image may cost: at most `tokens` visual tokens and `edge` pixels on a side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    pub tokens: u64,
    pub edge: u32,
}

/// The budget a call asks for: `max_tokens` (1..=4784; default by `fidelity`), and the long
/// edge of the tier those tokens are on.
pub fn budget(max_tokens: Option<u64>, fidelity: ImageFidelity) -> Result<Budget, BridgeError> {
    let high = fidelity == ImageFidelity::High;
    let tokens = max_tokens.unwrap_or(if high {
        HIGH_VISUAL_TOKENS
    } else {
        MAX_VISUAL_TOKENS
    });
    if !(1..=HIGH_VISUAL_TOKENS).contains(&tokens) {
        return Err(BridgeError::new(
            "invalid_request",
            format!("max_tokens must be 1..={HIGH_VISUAL_TOKENS}"),
        ));
    }
    let edge = if high || tokens > MAX_VISUAL_TOKENS {
        HIGH_VISUAL_EDGE
    } else {
        MAX_VISUAL_EDGE
    };
    Ok(Budget { tokens, edge })
}

/// The largest size of `width` by `height`, in its proportions, within `budget`; the size
/// itself when it already is. Never larger than it was.
pub fn fitted(width: u32, height: u32, budget: Budget) -> (u32, u32) {
    let within = |w: u32, h: u32| visual_tokens(w, h) <= budget.tokens && w.max(h) <= budget.edge;
    if within(width, height) {
        return (width, height);
    }
    let patch = f64::from(VISUAL_PATCH_PIXELS);
    let by_edge = f64::from(budget.edge) / f64::from(width.max(height));
    let by_tokens =
        (budget.tokens as f64 * patch * patch / (f64::from(width) * f64::from(height))).sqrt();
    let mut scale = by_edge.min(by_tokens).min(1.0);
    loop {
        let w = ((f64::from(width) * scale).floor() as u32).max(1);
        let h = ((f64::from(height) * scale).floor() as u32).max(1);
        if within(w, h) || (w == 1 && h == 1) {
            return (w, h);
        }
        scale *= 0.98;
    }
}

/// `bytes`, an image of `mime_type`, drawn at `width` by `height`: a JPEG stays a JPEG,
/// anything else becomes a PNG.
fn draw(
    bytes: &[u8],
    mime_type: &str,
    width: u32,
    height: u32,
) -> Result<(Vec<u8>, &'static str), String> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| error.to_string())?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_SIDE);
    limits.max_image_height = Some(MAX_IMAGE_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    reader.limits(limits);
    let decoded = reader.decode().map_err(|error| error.to_string())?;
    let small = decoded.resize_exact(width, height, FilterType::Triangle);
    let mut out = Vec::new();
    if mime_type == "image/jpeg" {
        small
            .to_rgb8()
            .write_with_encoder(JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY))
            .map_err(|error| error.to_string())?;
        return Ok((out, "image/jpeg"));
    }
    small
        .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    Ok((out, "image/png"))
}

/// `image` within `budget`: as it is when it already fits, else scaled down, off the async
/// workers (G6).
pub async fn fit(image: Image, budget: Budget) -> Result<Image, BridgeError> {
    let (width, height) = fitted(image.width, image.height, budget);
    if (width, height) == (image.width, image.height) {
        return Ok(image);
    }
    let bytes = image.bytes;
    let mime_type = image.mime_type;
    let drawn = tokio::task::spawn_blocking(move || draw(&bytes, mime_type, width, height))
        .await
        .map_err(|error| BridgeError::new("internal_error", error.to_string()))?;
    let (bytes, mime_type) = drawn.map_err(|why| {
        BridgeError::new(
            "not_an_image",
            format!(
                "{} could not be decoded to scale it to {width}x{height}: {why}",
                image.path
            ),
        )
    })?;
    Ok(Image {
        path: image.path,
        mime_type,
        size: bytes.len() as u64,
        scaled_from: Some((image.width, image.height)),
        width,
        height,
        bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standard() -> Budget {
        budget(None, ImageFidelity::Standard).unwrap()
    }

    #[test]
    fn a_large_image_fits_its_budget_and_a_small_one_is_never_scaled_up() {
        let (w, h) = fitted(4000, 3000, standard());
        assert!(visual_tokens(w, h) <= MAX_VISUAL_TOKENS, "{w}x{h}");
        assert!(w.max(h) <= MAX_VISUAL_EDGE);
        assert!(
            (f64::from(w) / f64::from(h) - 4.0 / 3.0).abs() < 0.01,
            "keeps its proportions: {w}x{h}"
        );
        assert_eq!(fitted(200, 100, standard()), (200, 100));
        let high = budget(None, ImageFidelity::High).unwrap();
        let (w, h) = fitted(4000, 3000, high);
        assert!(
            visual_tokens(w, h) <= HIGH_VISUAL_TOKENS && visual_tokens(w, h) > MAX_VISUAL_TOKENS
        );
        let tight = budget(Some(64), ImageFidelity::Standard).unwrap();
        let (w, h) = fitted(1000, 1000, tight);
        assert!(visual_tokens(w, h) <= 64, "{w}x{h}");
        assert!(budget(Some(0), ImageFidelity::Standard).is_err());
        assert!(budget(Some(HIGH_VISUAL_TOKENS + 1), ImageFidelity::High).is_err());
    }

    #[tokio::test]
    async fn a_scaled_image_reports_the_size_and_tokens_it_now_has() {
        let mut png = Vec::new();
        image::RgbImage::from_pixel(3000, 2000, image::Rgb([10, 200, 30]))
            .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .unwrap();
        let image = Image {
            path: "/big.png".into(),
            mime_type: "image/png",
            size: png.len() as u64,
            width: 3000,
            height: 2000,
            scaled_from: None,
            bytes: png,
        };
        let fitted = fit(image, standard()).await.unwrap();
        assert_eq!(fitted.scaled_from, Some((3000, 2000)));
        assert!(fitted.visual_tokens() <= MAX_VISUAL_TOKENS);
        assert_eq!(
            super::super::dimensions(&fitted.bytes),
            Some((fitted.width, fitted.height)),
            "the bytes are the size it says"
        );
        let result = serde_json::to_value(fitted.into_result()).unwrap();
        let said: serde_json::Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(
            said["visual_tokens"].as_u64(),
            Some(visual_tokens(
                said["width"].as_u64().unwrap() as u32,
                said["height"].as_u64().unwrap() as u32
            ))
        );
        assert_eq!(said["scaled_from"]["width"], 3000);
    }
}
