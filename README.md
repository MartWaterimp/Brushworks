# Brushworks

A true Paint.NET alternative for macOS, written in Rust. Same layout philosophy —
menu bar, tool strip on the left, tool options above the canvas, Layers and History on
the right, Colors bottom-left, status bar underneath — with a native macOS look (SF
system font, system accent colour, light and dark appearance, real menus and panels).
The macOS menu bar carries the same commands, a start screen offers New, Open and
Settings on launch, and every shortcut can be rebound in Settings (⌘,). The Tools,
Colors, Layers and History windows can be dragged out of the dock by their caption
and dropped back with a double-click.

**v0.1 beta** · build number in the status bar and in About.

![Brushworks icon](assets/appicon.png)

![The Brushworks window: menu bar, tool options, tool strip and Colors docked left, a Paint.NET project on the canvas, Layers docked right, status bar underneath](docs/screenshot.png)

## What works in this beta

* Layers: add, duplicate, delete, merge down, reorder, rename, opacity, visibility and
  all 14 Paint.NET blend modes (Normal … Xor) with Paint.NET's compositing formula.
* Tools: rectangle/ellipse/lasso select, magic wand, move pixels, move selection,
  zoom, pan, paint bucket, linear gradient, paintbrush, eraser, pencil, colour picker,
  clone stamp, line, rectangle and ellipse (outline / filled).
* Selection masks clip every paint operation; marching ants, rulers, pixel grid.
* Undo/redo, plus a History window listing every step — click any step to rewind to
  it or re-apply forward.
* Cut/copy/paste, crop to selection, resize image, canvas size, flips, 90°/180°
  rotation, flatten.
* Adjustments: invert colours, black and white, brightness/contrast.
  Effects: gaussian blur, sharpen.
* Files: **.bwp** projects (layered, zlib-compressed), **.pdn** import (Paint.NET
  3.x–5.x including gzip/raw streams and deferred BGRA chunks), and PNG/JPEG/GIF/BMP/
  TIFF/WebP import plus PNG/JPEG/TIFF/BMP/WebP export.

* Colors window: Paint.NET's colour wheel with a brightness bar beneath it, the
  primary/secondary pair with its hex value, and a 40-swatch palette.
* Settings (⌘,): a window of its own — move, resize or close it like any other —
  to rebind, clear or reset every keyboard shortcut. Changes are saved
  to `~/Library/Application Support/Brushworks/keymap.conf` and applied to the menu
  bar immediately.

Not in this beta: text, recolor and freeform-shape tools; .pdn export; PSD.

## Build

Requires a Rust toolchain (1.88+) and the macOS command line tools.

```sh
cargo run --release           # run from the terminal
scripts/bundle.sh             # build dist/Brushworks.app, bumping the build number
scripts/bundle.sh --install   # …and copy it to /Applications
cargo test                    # model, painting and format tests
cargo run -- --build-info     # print the exact build for a bug report
```

`scripts/bundle.sh --no-bump` keeps the current build number. The bundle is built
into `dist/`, so run `--install` (or drag it to Applications yourself) before you
expect to find Brushworks in Launchpad or Spotlight.

## Build numbers

`build-number.txt` holds the current build; `scripts/bundle.sh` bumps it once per
packaged build and bakes it in. The status bar, About box and
`brushworks --build-info` all report the same number, and *Help → Report a Bug…*
pre-fills a GitHub issue with it.

## Files

* `.bwp` — Brushworks project. `BRUSHWORKS` magic, versioned, a small JSON header with
  canvas size, DPI, layer names/blend/opacity, then one zlib stream per layer. Stays
  close to raw pixel size, like Paint.NET's own files.
* `.pdn` — read-only, see [docs/pdn-format.md](docs/pdn-format.md).

## Layout

```
src/app.rs        state, commands, painting entry points, keyboard shortcuts
src/document.rs   layers, blend modes, canvas
src/blend.rs      Paint.NET's alpha-composite formula per blend mode
src/paint.rs      brushes, flood fill, wand, gradient, shapes, adjustments, blur
src/ops.rs        resize, canvas size, crop, flip, rotate, merge, flatten, thumbnails
src/formats/      .bwp, .pdn (+ NRBF reader), raster import/export
src/ui/           menus, tool options, tool palette, canvas, layers, colours, dialogs
src/ui/dock.rs    utility-window captions, dragging them out to float
src/theme.rs      macOS appearance and system font
src/keymap.rs     shortcuts, their defaults and the saved bindings
src/native_menu.rs the macOS menu bar (muda)
```
