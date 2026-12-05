//! Brushworks project format (.bwp), v1.
//!
//! A small JSON header plus one zlib-compressed RGBA buffer per layer. Like
//! Paint.NET's own files, this stays close to raw pixel size, but zlib on RGBA
//! is usually lighter than PDN's gzip on BGRA.

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::document::{bytes_for, BlendMode, Layer, LayerStack};

pub const MAGIC: &[u8] = b"BRUSHWORKS";
pub const VERSION: u16 = 1;
const RESERVED: u16 = 0;

#[derive(Serialize, Deserialize)]
struct Meta {
    app: String,
    version: String,
    build: u64,
    width: u32,
    height: u32,
    #[serde(default = "default_dpi")]
    dpi: f32,
    #[serde(default)]
    active: usize,
    layers: Vec<LayerMeta>,
}

fn default_dpi() -> f32 {
    96.0
}

#[derive(Serialize, Deserialize)]
struct LayerMeta {
    name: String,
    visible: bool,
    opacity: u8,
    blend: String,
}

fn magic_ok(bytes: &[u8]) -> bool {
    bytes.starts_with(MAGIC)
}

pub fn is_bwp(bytes: &[u8]) -> bool {
    magic_ok(bytes)
}

pub fn write(path: &Path, stack: &LayerStack, dpi: f32) -> Result<(), String> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&RESERVED.to_le_bytes());

    let meta = Meta {
        app: "Brushworks".into(),
        version: crate::version::VERSION.into(),
        build: crate::version::build_number(),
        width: stack.width,
        height: stack.height,
        dpi,
        active: stack.active,
        layers: stack
            .layers
            .iter()
            .map(|l| LayerMeta {
                name: l.name.clone(),
                visible: l.visible,
                opacity: l.opacity,
                blend: l.blend.label().to_string(),
            })
            .collect(),
    };
    let json = serde_json::to_vec(&meta).map_err(|e| e.to_string())?;
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(&json);

    out.extend_from_slice(&(stack.layers.len() as u32).to_le_bytes());
    for layer in &stack.layers {
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        encoder
            .write_all(&layer.pixels)
            .map_err(|e| format!("compressing layer: {e}"))?;
        let compressed = encoder.finish().map_err(|e| e.to_string())?;
        out.extend_from_slice(&(layer.pixels.len() as u32).to_le_bytes());
        out.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
        out.extend_from_slice(&compressed);
    }

    // Write to a temporary file first so a failed save never eats the old one.
    let tmp = path.with_extension("bwp~");
    {
        let mut file = File::create(&tmp).map_err(|e| format!("creating {}: {e}", tmp.display()))?;
        file.write_all(&out).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
    }
    std::fs::rename(&tmp, path).map_err(|e| format!("replacing {}: {e}", path.display()))?;
    Ok(())
}

pub fn read(path: &Path) -> Result<(LayerStack, f32), String> {
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|e| format!("opening {}: {e}", path.display()))?
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    read_bytes(&bytes)
}

pub fn read_bytes(bytes: &[u8]) -> Result<(LayerStack, f32), String> {
    if !magic_ok(bytes) || bytes.len() < MAGIC.len() + 4 {
        return Err("not a Brushworks project".into());
    }
    let mut pos = MAGIC.len();
    let version = u16::from_le_bytes(bytes[pos..pos + 2].try_into().unwrap());
    pos += 4; // version + reserved
    if version > VERSION {
        return Err(format!(
            "this project was saved by a newer Brushworks (project version {version})"
        ));
    }
    let json_len = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
    pos += 4;
    if pos + json_len > bytes.len() {
        return Err("project header is truncated".into());
    }
    let meta: Meta =
        serde_json::from_slice(&bytes[pos..pos + json_len]).map_err(|e| format!("header: {e}"))?;
    pos += json_len;
    if meta.width == 0 || meta.height == 0 || meta.width > 65535 || meta.height > 65535 {
        return Err(format!("unsupported canvas size {} × {}", meta.width, meta.height));
    }
    let layer_count = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
    pos += 4;
    if layer_count == 0 || layer_count > 4096 {
        return Err(format!("implausible layer count {layer_count}"));
    }
    let expected = bytes_for(meta.width, meta.height);

    let mut layers = Vec::with_capacity(layer_count);
    for i in 0..layer_count {
        if pos + 8 > bytes.len() {
            return Err("layer table is truncated".into());
        }
        let raw_len = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        let comp_len = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
        pos += 8;
        if pos + comp_len > bytes.len() {
            return Err("layer data is truncated".into());
        }
        if raw_len != expected {
            return Err(format!(
                "layer {i} is {raw_len} bytes, expected {expected}"
            ));
        }
        let mut pixels = Vec::with_capacity(raw_len);
        flate2::read::ZlibDecoder::new(&bytes[pos..pos + comp_len])
            .read_to_end(&mut pixels)
            .map_err(|e| format!("layer {i}: {e}"))?;
        pos += comp_len;
        if pixels.len() != raw_len {
            return Err(format!("layer {i} decompressed to {} bytes", pixels.len()));
        }
        let lm = meta.layers.get(i);
        layers.push(Layer {
            name: lm.map(|m| m.name.clone()).unwrap_or_else(|| format!("Layer {}", i + 1)),
            visible: lm.map(|m| m.visible).unwrap_or(true),
            opacity: lm.map(|m| m.opacity).unwrap_or(255),
            blend: lm
                .and_then(|m| BlendMode::ALL.iter().copied().find(|b| b.label() == m.blend))
                .unwrap_or(BlendMode::Normal),
            pixels: Arc::new(pixels),
        });
    }

    let stack = LayerStack::from_layers(meta.width, meta.height, layers, meta.active)?;
    Ok((stack, meta.dpi))
}
