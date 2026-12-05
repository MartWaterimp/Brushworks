//! Format tests. The Paint.NET fixture is written byte by byte from the
//! documented PDN3/NRBF layout, so the importer is tested without Paint.NET.

use std::io::Write;

use brushworks::document::{BlendMode, Layer};
use brushworks::formats::{bwp, pdn, raster};
use brushworks::selection::Selection;

// ---------------------------------------------------------------------------
// NRBF/PDN fixture writer

fn s(buf: &mut Vec<u8>, value: &str) {
    let bytes = value.as_bytes();
    let mut n = bytes.len();
    loop {
        let mut byte = (n & 0x7f) as u8;
        n >>= 7;
        if n > 0 {
            byte |= 0x80;
        }
        buf.push(byte);
        if n == 0 {
            break;
        }
    }
    buf.extend_from_slice(bytes);
}

fn reference(buf: &mut Vec<u8>, id: i32) {
    buf.push(9);
    buf.extend_from_slice(&id.to_le_bytes());
}

/// ClassWithMembersAndTypes. `prims` supplies the primitive type byte for every
/// member whose binary type is Primitive (0) or PrimitiveArray (7).
fn class(
    buf: &mut Vec<u8>,
    id: i32,
    name: &str,
    members: &[&str],
    types: &[u8],
    prims: &[u8],
    library: i32,
) {
    buf.push(5);
    buf.extend_from_slice(&id.to_le_bytes());
    s(buf, name);
    buf.extend_from_slice(&(members.len() as i32).to_le_bytes());
    for m in members {
        s(buf, m);
    }
    buf.extend_from_slice(types);
    let mut pi = 0;
    for t in types {
        if *t == 0 || *t == 7 {
            buf.push(prims[pi]);
            pi += 1;
        }
    }
    buf.extend_from_slice(&library.to_le_bytes());
}

#[allow(clippy::too_many_arguments)]
fn layer(
    buf: &mut Vec<u8>,
    layer_id: i32,
    surface_id: i32,
    block_id: i32,
    props_id: i32,
    name: &str,
    opacity: u8,
    blend: Option<i32>,
    stride: u32,
    length: usize,
    w: u32,
    h: u32,
    deferred: bool,
) {
    class(
        buf,
        layer_id,
        "PaintDotNet.BitmapLayer",
        &["Layer+width", "Layer+height", "surface", "Layer+properties"],
        &[0, 0, 2, 2],
        &[8, 8],
        3,
    );
    buf.extend_from_slice(&(w as i32).to_le_bytes());
    buf.extend_from_slice(&(h as i32).to_le_bytes());
    reference(buf, surface_id);
    reference(buf, props_id);

    class(
        buf,
        surface_id,
        "PaintDotNet.Surface",
        &["width", "height", "stride", "scan0"],
        &[0, 0, 0, 2],
        &[8, 8, 8],
        3,
    );
    buf.extend_from_slice(&(w as i32).to_le_bytes());
    buf.extend_from_slice(&(h as i32).to_le_bytes());
    buf.extend_from_slice(&(stride as i32).to_le_bytes());
    reference(buf, block_id);

    class(
        buf,
        block_id,
        "PaintDotNet.MemoryBlock",
        &["length64", "hasParent", "deferred"],
        &[0, 0, 0],
        &[9, 1, 1],
        3,
    );
    buf.extend_from_slice(&(length as i64).to_le_bytes());
    buf.push(0);
    buf.push(deferred as u8);

    let mut members = vec!["name", "visible", "opacity"];
    let mut types = vec![1u8, 0, 0];
    let prims = vec![1u8, 2];
    if blend.is_some() {
        members.push("blendMode");
        types.push(2);
    }
    class(
        buf,
        props_id,
        "PaintDotNet.LayerProperties",
        &members,
        &types,
        &prims,
        3,
    );
    // Strings are written as BinaryObjectString records by BinaryFormatter.
    buf.push(6);
    buf.extend_from_slice(&(props_id + 5).to_le_bytes());
    s(buf, name);
    buf.push(1);
    buf.push(opacity);
    if let Some(value) = blend {
        class(
            buf,
            props_id + 1,
            "PaintDotNet.LayerBlendMode",
            &["value__"],
            &[0],
            &[8],
            3,
        );
        buf.extend_from_slice(&value.to_le_bytes());
    }
}

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn pixels(w: u32, h: u32, stride: u32, seed: u8) -> Vec<u8> {
    let mut data = vec![0u8; stride as usize * h as usize];
    for y in 0..h {
        for x in 0..w {
            let o = (y * stride + x * 4) as usize;
            data[o] = seed; // B
            data[o + 1] = 0x20; // G
            data[o + 2] = 0x10; // R
            data[o + 3] = 255; // A
        }
    }
    data
}

fn write_chunks(out: &mut Vec<u8>, data: &[u8], chunk_size: usize, compress: bool, reverse: bool) {
    out.push(if compress { 0 } else { 1 });
    out.extend_from_slice(&(chunk_size as u32).to_be_bytes());
    let count = data.len().div_ceil(chunk_size);
    let mut order: Vec<usize> = (0..count).collect();
    if reverse {
        order.reverse();
    }
    for index in order {
        let start = index * chunk_size;
        let end = (start + chunk_size).min(data.len());
        let payload = if compress {
            gzip(&data[start..end])
        } else {
            data[start..end].to_vec()
        };
        out.extend_from_slice(&(index as u32).to_be_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        out.extend_from_slice(&payload);
    }
}

struct Fixture {
    width: u32,
    height: u32,
    stride: u32,
    top: Vec<u8>,
    bottom: Vec<u8>,
}

impl Fixture {
    fn new() -> Self {
        let (width, height) = (7u32, 5u32);
        let stride = width * 4 + 4; // padded rows
        Fixture {
            width,
            height,
            stride,
            top: pixels(width, height, stride, 0xAA),
            bottom: pixels(width, height, stride, 0x11),
        }
    }

    fn build(&self, gzip_stream: bool, compress_chunks: bool) -> Vec<u8> {
        let mut stream = Vec::new();
        // SerializationHeaderRecord
        stream.push(0);
        stream.extend_from_slice(&1i32.to_le_bytes());
        stream.extend_from_slice(&(-1i32).to_le_bytes());
        stream.extend_from_slice(&1i32.to_le_bytes());
        stream.extend_from_slice(&0i32.to_le_bytes());
        // BinaryLibrary
        stream.push(12);
        stream.extend_from_slice(&2i32.to_le_bytes());
        s(&mut stream, "PaintDotNet.Data");

        let length = self.stride as usize * self.height as usize;
        // Layer order in the file is bottom-first.
        layer(
            &mut stream,
            10,
            11,
            12,
            14,
            "Background",
            255,
            Some(12), // Screen
            self.stride,
            length,
            self.width,
            self.height,
            true,
        );
        layer(
            &mut stream,
            20,
            21,
            22,
            24,
            "Ink",
            128,
            None,
            self.stride,
            length,
            self.width,
            self.height,
            true,
        );

        // Document
        class(
            &mut stream,
            1,
            "PaintDotNet.Document",
            &["width", "height", "layers"],
            &[0, 0, 2],
            &[8, 8],
            2,
        );
        stream.extend_from_slice(&(self.width as i32).to_le_bytes());
        stream.extend_from_slice(&(self.height as i32).to_le_bytes());
        reference(&mut stream, 3);

        // LayerList with an ArrayList-shaped item array.
        class(
            &mut stream,
            3,
            "PaintDotNet.LayerList",
            &["ArrayList+_size", "ArrayList+_items"],
            &[0, 5],
            &[8],
            2,
        );
        stream.extend_from_slice(&2i32.to_le_bytes());
        stream.push(7); // BinaryArray
        stream.extend_from_slice(&4i32.to_le_bytes());
        stream.push(0); // single dimensional
        stream.extend_from_slice(&1i32.to_le_bytes());
        stream.extend_from_slice(&2i32.to_le_bytes());
        stream.push(2); // Object array
        reference(&mut stream, 10);
        reference(&mut stream, 20);
        stream.push(11); // MessageEnd

        let mut out = Vec::new();
        out.extend_from_slice(b"PDN3");
        out.extend_from_slice(&[0, 0, 0]); // empty XML header
        if gzip_stream {
            let mut body = vec![0u8, 1u8];
            body.extend_from_slice(&stream);
            out.extend_from_slice(&gzip(&body));
        } else {
            out.extend_from_slice(&[0, 1]);
            out.extend_from_slice(&stream);
        }
        write_chunks(&mut out, &self.bottom, 64, compress_chunks, true);
        write_chunks(&mut out, &self.top, 64, compress_chunks, false);
        out
    }
}

// ---------------------------------------------------------------------------
// Tests

#[test]
fn pdn_reads_raw_deferred_chunks_with_padded_stride() {
    let fixture = Fixture::new();
    let bytes = fixture.build(false, false);
    let doc = pdn::read(&bytes).expect("fixture parses");
    assert_eq!((doc.width, doc.height), (7, 5));
    assert_eq!(doc.layers.len(), 2);
    assert_eq!(doc.layers[0].name, "Background");
    assert_eq!(doc.layers[0].blend, BlendMode::Screen);
    assert_eq!(doc.layers[0].opacity, 255);
    assert_eq!(doc.layers[1].name, "Ink");
    assert_eq!(doc.layers[1].opacity, 128);
    assert_eq!(doc.layers[1].blend, BlendMode::Normal);
    // BGRA 0x11,0x20,0x10,0xff becomes RGBA.
    assert_eq!(&doc.layers[0].pixels[0..4], &[0x10, 0x20, 0x11, 255]);
    assert_eq!(doc.layers[0].pixels.len(), 7 * 5 * 4);
    assert!(doc.warnings.is_empty(), "{:?}", doc.warnings);
}

#[test]
fn pdn_reads_gzip_stream_and_gzip_chunks() {
    let fixture = Fixture::new();
    let bytes = fixture.build(true, true);
    let doc = pdn::read(&bytes).expect("gzip fixture parses");
    assert_eq!(doc.layers.len(), 2);
    assert_eq!(doc.layers[1].name, "Ink");
    assert_eq!(&doc.layers[1].pixels[0..4], &[0x10, 0x20, 0xAA, 255]);
}

#[test]
fn pdn_rejects_garbage() {
    assert!(pdn::read(b"not a paint.net file").is_err());
    assert!(pdn::read(b"PDN3").is_err());
    // Truncated header.
    assert!(pdn::read(b"PDN3\x00\x00\x10").is_err());
}

fn temp_path(name: &str) -> std::path::PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("brushworks-test-{}-{name}", std::process::id()));
    path
}

#[test]
fn bwp_round_trip_keeps_layers_and_pixels() {
    let mut stack = brushworks::document::LayerStack::new(9, 6);
    stack.add_layer();
    stack.layers[1].name = "Ink".into();
    stack.layers[1].blend = BlendMode::Multiply;
    stack.layers[1].opacity = 77;
    stack.layers[1].visible = false;
    stack.layers[1].pixels_mut()[0..4].copy_from_slice(&[1, 2, 3, 4]);
    stack.active = 1;

    let path = temp_path("roundtrip.bwp");
    bwp::write(&path, &stack, 300.0).expect("writes");
    let (loaded, dpi) = bwp::read(&path).expect("reads");
    assert_eq!(dpi, 300.0);
    assert_eq!((loaded.width, loaded.height), (9, 6));
    assert_eq!(loaded.layers.len(), 2);
    assert_eq!(loaded.layers[1].name, "Ink");
    assert_eq!(loaded.layers[1].blend, BlendMode::Multiply);
    assert_eq!(loaded.layers[1].opacity, 77);
    assert!(!loaded.layers[1].visible);
    assert_eq!(&loaded.layers[1].pixels[0..4], &[1, 2, 3, 4]);
    let size = std::fs::metadata(&path).unwrap().len();
    // "Light" project files: well under the raw size for flat art.
    assert!(size < 9 * 6 * 4 * 2, "project file is {size} bytes");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn bwp_rejects_foreign_files() {
    assert!(bwp::read_bytes(b"hello").is_err());
    let mut bad = b"BRUSHWORKS".to_vec();
    bad.extend_from_slice(&99u16.to_le_bytes());
    bad.extend_from_slice(&0u16.to_le_bytes());
    bad.extend_from_slice(&0u32.to_le_bytes());
    assert!(bwp::read_bytes(&bad).is_err());
}

#[test]
fn png_export_round_trip() {
    let mut stack = brushworks::document::LayerStack::blank(4, 4);
    stack.layers[0] = Layer::filled(4, 4, "Background", [10, 200, 30, 255]);
    let path = temp_path("export.png");
    brushworks::formats::export(&path, &stack, 92).expect("exports");
    let (w, h, rgba) = raster::decode_file(&path).expect("decodes");
    assert_eq!((w, h), (4, 4));
    assert_eq!(&rgba[0..4], &[10, 200, 30, 255]);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn selection_rect_limits_fill() {
    let mut selection = Selection::new(8, 8);
    selection.set_rect(0.0, 0.0, 4.0, 4.0);
    let mut pixels = vec![0u8; 8 * 8 * 4];
    brushworks::paint::fill_rect(
        &mut pixels,
        8,
        8,
        (0.0, 0.0),
        (8.0, 8.0),
        false,
        1.0,
        [255, 0, 0, 255],
        selection.mask_opt(),
    );
    let inside = (1 * 8 + 1) * 4;
    let outside = (6 * 8 + 6) * 4;
    assert_eq!(&pixels[inside..inside + 4], &[255, 0, 0, 255]);
    assert_eq!(&pixels[outside..outside + 4], &[0, 0, 0, 0]);
}
