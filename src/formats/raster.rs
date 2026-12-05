//! Raster import/export built on the `image` crate.

use image::ImageEncoder;
use std::path::Path;

pub fn decode(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let img = image::load_from_memory(bytes).map_err(|e| format!("decoding image: {e}"))?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Ok((w, h, rgba.into_raw()))
}

pub fn decode_file(path: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("opening {}: {e}", path.display()))?;
    decode(&bytes)
}

pub fn encode_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("creating file: {e}"))?;
    let writer = std::io::BufWriter::new(file);
    image::codecs::png::PngEncoder::new(writer)
        .write_image(rgba, width, height, image::ExtendedColorType::Rgba8)
        .map_err(|e| format!("PNG: {e}"))
}

pub fn encode_jpeg(
    path: &Path,
    width: u32,
    height: u32,
    rgba: &[u8],
    quality: u8,
) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("creating file: {e}"))?;
    let writer = std::io::BufWriter::new(file);
    image::codecs::jpeg::JpegEncoder::new_with_quality(writer, quality.clamp(1, 100))
        .write_image(rgba, width, height, image::ExtendedColorType::Rgba8)
        .map_err(|e| format!("JPEG: {e}"))
}

pub fn encode_fallback(
    path: &Path,
    width: u32,
    height: u32,
    rgba: &[u8],
    format: image::ImageFormat,
) -> Result<(), String> {
    let buffer = image::RgbaImage::from_raw(width, height, rgba.to_vec())
        .ok_or_else(|| "pixel buffer does not match the canvas".to_string())?;
    buffer
        .save_with_format(path, format)
        .map_err(|e| format!("saving {}: {e}", path.display()))
}
