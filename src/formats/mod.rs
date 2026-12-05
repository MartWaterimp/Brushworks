//! File formats: Brushworks projects, Paint.NET import and raster import/export.

pub mod bwp;
pub mod nrbf;
pub mod pdn;
pub mod raster;

use std::path::Path;
use std::sync::Arc;

use crate::blend;
use crate::document::{BlendMode, Layer, LayerStack};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Bwp,
    Pdn,
    Png,
    Jpeg,
    Gif,
    Bmp,
    Tiff,
    Webp,
}

impl Kind {
    pub fn extension(self) -> &'static str {
        match self {
            Kind::Bwp => "bwp",
            Kind::Pdn => "pdn",
            Kind::Png => "png",
            Kind::Jpeg => "jpg",
            Kind::Gif => "gif",
            Kind::Bmp => "bmp",
            Kind::Tiff => "tif",
            Kind::Webp => "webp",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Bwp => "Brushworks Project",
            Kind::Pdn => "Paint.NET Image",
            Kind::Png => "PNG Image",
            Kind::Jpeg => "JPEG Image",
            Kind::Gif => "GIF Image",
            Kind::Bmp => "BMP Image",
            Kind::Tiff => "TIFF Image",
            Kind::Webp => "WebP Image",
        }
    }

    pub fn is_project(self) -> bool {
        self == Kind::Bwp
    }

    fn image_format(self) -> Option<image::ImageFormat> {
        Some(match self {
            Kind::Png => image::ImageFormat::Png,
            Kind::Jpeg => image::ImageFormat::Jpeg,
            Kind::Gif => image::ImageFormat::Gif,
            Kind::Bmp => image::ImageFormat::Bmp,
            Kind::Tiff => image::ImageFormat::Tiff,
            Kind::Webp => image::ImageFormat::WebP,
            _ => return None,
        })
    }
}

pub fn kind_from_path(path: &Path) -> Option<Kind> {
    let ext = path
        .extension()?
        .to_string_lossy()
        .to_ascii_lowercase();
    Some(match ext.as_str() {
        "bwp" => Kind::Bwp,
        "pdn" => Kind::Pdn,
        "png" => Kind::Png,
        "jpg" | "jpeg" => Kind::Jpeg,
        "gif" => Kind::Gif,
        "bmp" => Kind::Bmp,
        "tif" | "tiff" => Kind::Tiff,
        "webp" => Kind::Webp,
        _ => return None,
    })
}

pub struct Loaded {
    pub stack: LayerStack,
    pub kind: Kind,
    pub dpi: f32,
    pub warnings: Vec<String>,
}

pub fn load(path: &Path) -> Result<Loaded, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("opening {}: {e}", path.display()))?;
    let kind = kind_from_path(path);

    if bwp::is_bwp(&bytes) {
        let (stack, dpi) = bwp::read_bytes(&bytes)?;
        return Ok(Loaded {
            stack,
            kind: Kind::Bwp,
            dpi,
            warnings: Vec::new(),
        });
    }
    if pdn::is_pdn(&bytes) || kind == Some(Kind::Pdn) {
        let doc = pdn::read(&bytes)?;
        let layers = doc
            .layers
            .into_iter()
            .map(|l| Layer {
                name: l.name,
                visible: l.visible,
                opacity: l.opacity,
                blend: l.blend,
                pixels: Arc::new(l.pixels),
            })
            .collect::<Vec<_>>();
        let stack = LayerStack::from_layers(doc.width, doc.height, layers, 0)?;
        return Ok(Loaded {
            stack,
            kind: Kind::Pdn,
            dpi: 96.0,
            warnings: doc.warnings,
        });
    }

    let (w, h, pixels) = raster::decode(&bytes)?;
    if w == 0 || h == 0 {
        return Err("the image is empty".into());
    }
    let layer = Layer::from_rgba(w, h, "Background", pixels)?;
    let stack = LayerStack::from_layers(w, h, vec![layer], 0)?;
    Ok(Loaded {
        stack,
        kind: kind.unwrap_or(Kind::Png),
        dpi: 96.0,
        warnings: Vec::new(),
    })
}

/// Import an image as a new layer on top of the document.
pub fn import_layer(path: &Path, width: u32, height: u32) -> Result<Layer, String> {
    let (w, h, pixels) = raster::decode_file(path)?;
    let mut layer = Layer::from_rgba(w, h, layer_name(path), pixels)?;
    if w != width || h != height {
        // Fit imported artwork onto the canvas without distortion.
        let scale = (width as f32 / w as f32).min(height as f32 / h as f32);
        let tw = ((w as f32 * scale).round() as u32).max(1);
        let th = ((h as f32 * scale).round() as u32).max(1);
        let scaled = crate::ops::resize(
            &LayerStack::from_layers(w, h, vec![layer.clone()], 0)?,
            tw,
            th,
        );
        let mut placed = Layer::empty(width, height, layer.name.clone());
        let ox = ((width - tw) / 2) as usize;
        let oy = ((height - th) / 2) as usize;
        let dst = placed.pixels_mut();
        for row in 0..th as usize {
            let s = row * tw as usize * 4;
            let d = ((row + oy) * width as usize + ox) * 4;
            dst[d..d + tw as usize * 4].copy_from_slice(&scaled.layers[0].pixels[s..s + tw as usize * 4]);
        }
        layer = placed;
    }
    Ok(layer)
}

fn layer_name(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Layer".into())
}

pub fn save_project(path: &Path, stack: &LayerStack, dpi: f32) -> Result<(), String> {
    bwp::write(path, stack, dpi)
}

/// Flatten and export. JPEG loses alpha, so transparency is composited onto white.
pub fn export(path: &Path, stack: &LayerStack, quality: u8) -> Result<(), String> {
    let kind = kind_from_path(path)
        .ok_or_else(|| "choose a supported export format (PNG, JPEG, TIFF, BMP, WebP)".to_string())?;
    let mut rgba = blend::composite(stack);
    if kind == Kind::Jpeg {
        for px in rgba.chunks_exact_mut(4) {
            let a = px[3] as f32 / 255.0;
            for c in 0..3 {
                px[c] = (px[c] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
            }
            px[3] = 255;
        }
    }
    match kind {
        Kind::Png => raster::encode_png(path, stack.width, stack.height, &rgba),
        Kind::Jpeg => raster::encode_jpeg(path, stack.width, stack.height, &rgba, quality),
        other => match other.image_format() {
            Some(fmt) => raster::encode_fallback(path, stack.width, stack.height, &rgba, fmt),
            None => Err("unsupported export format".into()),
        },
    }
}

/// Composite a document for display or export, flattening if asked.
pub fn flattened_layer(stack: &LayerStack) -> Layer {
    Layer {
        name: "Flattened".into(),
        visible: true,
        opacity: 255,
        blend: BlendMode::Normal,
        pixels: Arc::new(blend::composite(stack)),
    }
}
