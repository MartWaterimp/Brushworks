# Paint.NET (.pdn) layout as implemented here

Brushworks reads Paint.NET documents; it does not write them. The importer lives in
`src/formats/pdn.rs` (container + pixel chunks) and `src/formats/nrbf.rs` (the .NET
BinaryFormatter stream, MS-NRBF).

## Container

```
"PDN3" | u24le xml_len | xml (UTF-8) | 00 01 | NRBF stream | deferred pixel blocks
```

* The XML header is `<pdnImage width= height= layers= savedWithVersion=><custom><thumb png="…"/></custom></pdnImage>`.
  Only `savedWithVersion` is read, and only for the about/status text.
* After the XML either `00 01` (uncompressed stream) or `1F 8B` (one gzip member
  containing `00 01` plus the stream). The bytes after that member are the pixel blocks.
* Paint.NET 1.x/2.x files are the whole NRBF stream gzipped, with no header.

## Object graph

Root `PaintDotNet.Document`: `width`, `height`, `layers` → `PaintDotNet.LayerList`
with `ArrayList+_size` and `ArrayList+_items` (object array, possibly padded with nulls).

Each `PaintDotNet.BitmapLayer` carries `surface` and `Layer+properties`:

* `PaintDotNet.Surface`: `width`, `height`, `stride`, `scan0` → `PaintDotNet.MemoryBlock`
  (`length64`, `hasParent`, `deferred`).
* `Layer+properties`: `name`, `visible`, `opacity` (byte), `blendMode` →
  `PaintDotNet.LayerBlendMode { value__ }`. Paint.NET 3.x instead stores an empty
  `PaintDotNet.UserBlendOps+<Name>BlendOp` object under `properties.blendOp`.

Blend ids: 0 Normal, 1 Multiply, 2 Additive, 3 Color Burn, 4 Color Dodge, 5 Reflect,
6 Glow, 7 Overlay, 8 Difference, 9 Negation, 10 Lighten, 11 Darken, 12 Screen, 13 Xor.
Brushworks uses the same numbering in `.bwp` metadata.

## Deferred pixel blocks

For every `MemoryBlock` with `deferred = true`, one block follows the stream:

```
u8 format (0 = gzip chunks, 1 = raw) | u32be chunk_size | chunks*
chunk: u32be index | u32be stored_size | bytes
```

Chunks may arrive in any order. Rows are `stride` bytes apart, pixels are BGRA with
straight alpha (24bpp rows are handled too). `length64` is at least
`stride * (height - 1) + width * 4`.

## Limits and damage handling

Canvas sides up to 300 000 px, arrays and strings capped, every length checked against
the bytes left. A layer whose pixels cannot be decoded opens transparent with a warning
instead of failing the whole file.

The test suite builds a synthetic PDN3 file byte by byte (`tests/formats.rs`), covering
padded strides, out-of-order and gzipped chunks, and both gzip and raw streams.
