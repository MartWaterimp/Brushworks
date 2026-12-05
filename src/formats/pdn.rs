//! Paint.NET (.pdn) importer.
//!
//! Layout (see the format notes in `docs/pdn-format.md`):
//! `"PDN3"`, a 24-bit little-endian XML header length, that XML, then `00 01`
//! followed by an uncompressed NRBF stream (or `1F 8B` and a gzip member that
//! contains `00 01` plus the stream). Deferred layer surfaces follow the stream
//! as numbered chunks of BGRA pixels, straight alpha, `stride` bytes per row.

use crate::document::BlendMode;
use crate::formats::nrbf;
use std::io::Read;

pub struct PdnLayer {
    pub name: String,
    pub visible: bool,
    pub opacity: u8,
    pub blend: BlendMode,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub struct PdnDocument {
    pub width: u32,
    pub height: u32,
    pub layers: Vec<PdnLayer>,
    pub saved_with: Option<String>,
    pub warnings: Vec<String>,
}

pub fn is_pdn(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PDN3")
        || (bytes.starts_with(&[0x1f, 0x8b]) && gunzip_all(bytes).is_ok())
}

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.pos + n > self.bytes.len() {
            return Err("Paint.NET file is truncated".into());
        }
        let s = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    fn be_u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }
}

pub fn read(bytes: &[u8]) -> Result<PdnDocument, String> {
    if !bytes.starts_with(b"PDN3") {
        // Paint.NET 1.x/2.x saved the whole NRBF stream gzipped, with no header.
        if bytes.starts_with(&[0x1f, 0x8b]) {
            let data = gunzip_all(bytes)?;
            return read(&data);
        }
        return Err("not a Paint.NET file".into());
    }

    if bytes.len() < 7 {
        return Err("Paint.NET header is truncated".into());
    }
    let xml_len =
        (bytes[4] as usize) | ((bytes[5] as usize) << 8) | ((bytes[6] as usize) << 16);
    let mut pos = 7;
    if xml_len > bytes.len().saturating_sub(pos) {
        return Err("Paint.NET XML header is truncated".into());
    }
    let xml = String::from_utf8_lossy(&bytes[pos..pos + xml_len]).to_string();
    pos += xml_len;
    let saved_with = attribute(&xml, "savedWithVersion");

    let mut warnings = Vec::new();
    // The NRBF payload is either bare or wrapped in a gzip member.
    let mut owned: Option<Vec<u8>> = None;
    let payload_start: usize;
    if bytes[pos..].starts_with(&[0x00, 0x01]) {
        payload_start = pos + 2;
    } else if bytes[pos..].starts_with(&[0x1f, 0x8b]) {
        let (inflated, consumed) = gunzip_member(&bytes[pos..])?;
        payload_start = pos + consumed;
        owned = Some(inflated);
    } else {
        return Err("Paint.NET data marker is missing".into());
    }

    let stream: &[u8] = match &owned {
        Some(data) => data.strip_prefix(&[0x00, 0x01]).unwrap_or(data),
        None => &bytes[payload_start..],
    };

    let graph = nrbf::parse(stream).map_err(|e| format!("Paint.NET data graph: {e}"))?;
    // For an uncompressed stream the pixel blocks start after MessageEnd; for a
    // gzipped stream they start right after the gzip member.
    let chunks_start = if owned.is_some() {
        payload_start
    } else {
        payload_start + graph.consumed.min(bytes.len() - payload_start)
    };
    let root = graph
        .root_object()
        .ok_or_else(|| "Paint.NET document object is missing".to_string())?;

    let width = root
        .int(&["width", "Width"])
        .ok_or_else(|| "Paint.NET document has no width".to_string())?
        as u32;
    let height = root
        .int(&["height", "Height"])
        .ok_or_else(|| "Paint.NET document has no height".to_string())?
        as u32;
    if width == 0 || height == 0 || width > 300_000 || height > 300_000 {
        return Err(format!("unsupported canvas size {width} × {height}"));
    }

    let list = root
        .find(&["layers", "Layers"])
        .and_then(|v| graph.resolve(v))
        .ok_or_else(|| "Paint.NET layer list is missing".to_string())?;
    let declared = list.int(&["ArrayList+_size", "count", "Count"]).unwrap_or(0).max(0) as usize;
    let items = list
        .find(&["ArrayList+_items", "items", "Items"])
        .and_then(|v| graph.array(v))
        .ok_or_else(|| "Paint.NET layers are missing".to_string())?;
    let count = if declared > 0 {
        declared.min(items.len())
    } else {
        items.len()
    };
    if count == 0 {
        return Err("Paint.NET document has no layers".into());
    }

    struct Pending {
        surface_bytes: Option<Vec<u8>>,
        deferred: bool,
        length: usize,
        stride: u32,
    }

    let mut layers = Vec::with_capacity(count);
    let mut pending = Vec::with_capacity(count);
    for item in items.iter().take(count) {
        let layer = match graph.resolve(item) {
            Some(l) => l,
            None => continue,
        };
        let props = layer
            .find(&["Layer+properties", "properties"])
            .and_then(|v| graph.resolve(v));
        let name = props
            .and_then(|p| p.string(&["name", "Name"]))
            .unwrap_or("Layer")
            .to_string();
        let visible = props.and_then(|p| p.boolean(&["visible", "Visible"])).unwrap_or(true);
        let opacity = props
            .and_then(|p| p.int(&["opacity", "Opacity"]))
            .unwrap_or(255)
            .clamp(0, 255) as u8;

        let mut blend = None;
        if let Some(p) = props {
            if let Some(mode_obj) = p.find(&["blendMode", "BlendMode"]).and_then(|v| graph.resolve(v)) {
                if let Some(id) = mode_obj.int(&["value__", "Value"]) {
                    blend = BlendMode::from_id(id as i32);
                    if blend.is_none() {
                        warnings.push(format!("unknown blend mode {id} on layer \"{name}\""));
                    }
                }
            }
        }
        if blend.is_none() {
            if let Some(blend_op) = layer
                .find(&["properties"])
                .and_then(|v| graph.resolve(v))
                .and_then(|p| p.find(&["blendOp", "BlendOp"]))
                .and_then(|v| graph.resolve(v))
            {
                blend = BlendMode::from_class_name(&blend_op.class);
            }
        }

        let surface = layer
            .find(&["surface", "Surface"])
            .and_then(|v| graph.resolve(v));
        let stride = surface
            .and_then(|s| s.int(&["stride", "Stride"]))
            .unwrap_or((width * 4) as i64)
            .max(0) as u32;
        let (deferred, length, inline_bytes) = match surface
            .and_then(|s| s.find(&["scan0", "Scan0"]))
            .and_then(|v| graph.resolve(v))
        {
            Some(block) => {
                let deferred = block.boolean(&["deferred", "Deferred"]).unwrap_or(false);
                let length = block
                    .int(&["length64", "Length64", "length"])
                    .unwrap_or(0)
                    .max(0) as usize;
                let bytes = block.members.iter().find_map(|(_, v)| match v {
                    nrbf::Val::Bytes(b) => Some(b.clone()),
                    _ => None,
                });
                (deferred, length, bytes)
            }
            None => (false, 0, None),
        };
        if !deferred && inline_bytes.is_none() {
            warnings.push(format!("layer \"{name}\" has no readable pixel data"));
        }

        layers.push(PdnLayer {
            name,
            visible,
            opacity,
            blend: blend.unwrap_or(BlendMode::Normal),
            width,
            height,
            pixels: Vec::new(),
        });
        pending.push(Pending {
            surface_bytes: inline_bytes,
            deferred,
            length,
            stride,
        });
    }

    if layers.is_empty() {
        return Err("Paint.NET document has no readable layers".into());
    }

    // Deferred surfaces follow the stream in layer order.
    let mut cursor = Cursor {
        bytes: &bytes[..],
        pos: chunks_start,
    };
    for (layer, p) in layers.iter_mut().zip(pending.iter()) {
        let raw = if p.deferred {
            match read_chunks(&mut cursor, p.length.max(1)) {
                Ok(data) => data,
                Err(e) => {
                    warnings.push(format!("layer \"{}\": {e}", layer.name));
                    Vec::new()
                }
            }
        } else {
            p.surface_bytes.clone().unwrap_or_default()
        };
        if p.deferred && raw.is_empty() {
            continue;
        }
        layer.pixels = convert_surface(&raw, width, height, p.stride.max(width * 4));
    }

    Ok(PdnDocument {
        width,
        height,
        layers,
        saved_with,
        warnings,
    })
}

fn attribute(xml: &str, name: &str) -> Option<String> {
    let key = format!("{name}=\"");
    let start = xml.find(&key)? + key.len();
    let end = xml[start..].find('"')? + start;
    Some(xml[start..end].to_string())
}

/// Convert BGRA rows with `stride` padding into tight RGBA.
fn convert_surface(raw: &[u8], width: u32, height: u32, stride: u32) -> Vec<u8> {
    let mut out = vec![0u8; width as usize * height as usize * 4];
    if raw.is_empty() {
        return out;
    }
    let stride = stride.max(1) as usize;
    let bpp = if stride >= width as usize * 4 {
        4
    } else if stride >= width as usize * 3 {
        3
    } else {
        4
    };
    for y in 0..height as usize {
        let src_row = y * stride;
        if src_row >= raw.len() {
            break;
        }
        for x in 0..width as usize {
            let s = src_row + x * bpp;
            if s + bpp > raw.len() {
                break;
            }
            let d = (y * width as usize + x) * 4;
            out[d] = raw[s + 2];
            out[d + 1] = raw[s + 1];
            out[d + 2] = raw[s];
            out[d + 3] = if bpp == 4 { raw[s + 3] } else { 255 };
        }
    }
    out
}

fn read_chunks(cursor: &mut Cursor, length: usize) -> Result<Vec<u8>, String> {
    let format = cursor.u8()?;
    let chunk_size = cursor.be_u32()? as usize;
    if chunk_size == 0 {
        return Err("zero chunk size".into());
    }
    if length > 1 << 31 {
        return Err("pixel block is too large".into());
    }
    let chunk_count = length.div_ceil(chunk_size);
    let mut data = vec![0u8; length];
    for _ in 0..chunk_count {
        let index = cursor.be_u32()? as usize;
        let stored = cursor.be_u32()? as usize;
        let raw = cursor.take(stored)?;
        if index >= chunk_count {
            continue;
        }
        let offset = index * chunk_size;
        let actual = chunk_size.min(length.saturating_sub(offset));
        let chunk: std::borrow::Cow<[u8]> = if format == 0 {
            match gunzip_all(raw) {
                Ok(v) => std::borrow::Cow::Owned(v),
                Err(_) => continue,
            }
        } else {
            std::borrow::Cow::Borrowed(raw)
        };
        let n = actual.min(chunk.len());
        data[offset..offset + n].copy_from_slice(&chunk[..n]);
    }
    Ok(data)
}

fn gunzip_all(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(bytes)
        .read_to_end(&mut out)
        .map_err(|e| format!("gzip: {e}"))?;
    Ok(out)
}

/// Decompress one gzip member and report how many input bytes it consumed.
fn gunzip_member(bytes: &[u8]) -> Result<(Vec<u8>, usize), String> {
    let mut decoder = flate2::bufread::GzDecoder::new(bytes);
    let mut out = Vec::new();
    decoder
        .read_to_end(&mut out)
        .map_err(|e| format!("gzip: {e}"))?;
    let rest = decoder.into_inner();
    Ok((out, bytes.len().saturating_sub(rest.len())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_pdn() {
        assert!(read(b"hello world").is_err());
        assert!(!is_pdn(b"\x89PNG"));
    }

    #[test]
    fn bgra_rows_convert() {
        // Two pixels, one row, BGRA order.
        let raw = vec![1, 2, 3, 4, 5, 6, 7, 8];
        let out = convert_surface(&raw, 2, 1, 8);
        assert_eq!(&out[0..4], &[3, 2, 1, 4]);
        assert_eq!(&out[4..8], &[7, 6, 5, 8]);
    }

    #[test]
    fn padded_stride_is_honoured() {
        let mut raw = vec![0u8; 12 * 2];
        raw[0..4].copy_from_slice(&[10, 20, 30, 255]);
        raw[12..16].copy_from_slice(&[40, 50, 60, 255]);
        let out = convert_surface(&raw, 2, 2, 12);
        assert_eq!(&out[0..4], &[30, 20, 10, 255]);
        assert_eq!(&out[8..12], &[60, 50, 40, 255]);
    }
}
