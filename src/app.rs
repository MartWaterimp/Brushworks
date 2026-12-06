//! The editor state and its commands.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, Color32, Pos2, Rect, Vec2};

use crate::blend;
use crate::document::{BlendMode, Document, Layer, LayerStack};
use crate::formats::{self, Kind};
use crate::history::History;
use crate::ops::{self, Anchor};
use crate::paint;
use crate::selection::Selection;
use crate::theme::{self, Skin};
use crate::tools::{Tool, ToolOptions};
use crate::ui;

pub const OPEN_EXTENSIONS: &[&str] = &[
    "bwp", "pdn", "png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff", "webp",
];
pub const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff", "webp"];

/// Paint.NET's default swatches, rounded to what the palette panel shows.
pub const DEFAULT_PALETTE: [u32; 40] = [
    0x000000, 0x404040, 0x808080, 0xBFBFBF, 0xFFFFFF, 0x7F0000, 0xFF0000, 0xFF7F7F, 0xFF7F00,
    0xFFBF7F, 0x7F7F00, 0xFFFF00, 0xFFFF7F, 0x007F00, 0x00FF00, 0x7FFF7F, 0x007F7F, 0x00FFFF,
    0x7FFFFF, 0x00007F, 0x0000FF, 0x7F7FFF, 0x7F007F, 0xFF00FF, 0xFF7FFF, 0x7F3F00, 0xBF7F3F,
    0x3F3F00, 0xBFBF3F, 0x003F00, 0x3FBF3F, 0x003F3F, 0x3FBFBF, 0x00003F, 0x3F3FBF, 0x3F003F,
    0xBF3FBF, 0x1F1F1F, 0x5F5F5F, 0x9F9F9F,
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    New,
    Open,
    Save,
    SaveAs,
    Export,
    Close,
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    EraseSelection,
    FillSelection,
    SelectAll,
    Deselect,
    InvertSelection,
    ZoomIn,
    ZoomOut,
    ActualSize,
    FitWindow,
    ToggleRulers,
    ToggleGrid,
    ToggleColors,
    ToggleLayers,
    ToggleDark,
    ResizeImage,
    CanvasSize,
    FlipH,
    FlipV,
    RotateCw,
    RotateCcw,
    Rotate180,
    CropToSelection,
    Flatten,
    AddLayer,
    DuplicateLayer,
    DeleteLayer,
    MergeDown,
    MoveLayerUp,
    MoveLayerDown,
    LayerProperties,
    ImportLayer,
    InvertColors,
    BlackAndWhite,
    BrightnessContrast,
    GaussianBlur,
    Sharpen,
    About,
    ReportBug,
    Shortcuts,
    Settings,
    ToggleHistory,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PaintMode {
    Paint,
    Erase,
    Pencil,
    Clone,
}

pub enum Drag {
    Paint { last: Pos2, mode: PaintMode },
    Shape { start: Pos2, end: Pos2 },
    SelectRect { start: Pos2, end: Pos2 },
    SelectEllipse { start: Pos2, end: Pos2 },
    Lasso { points: Vec<Pos2> },
    Gradient { start: Pos2, end: Pos2 },
    Pan { last: Pos2 },
    MoveLayer { start: Pos2, orig: Arc<Vec<u8>> },
    MoveSelection { start: Pos2, orig: Vec<u8> },
}

pub struct ViewState {
    pub zoom: f32,
    pub pan: Vec2,
    pub fit: bool,
    pub rulers: bool,
    pub grid: bool,
    pub grid_size: u32,
}

impl Default for ViewState {
    fn default() -> Self {
        ViewState {
            zoom: 1.0,
            pan: Vec2::ZERO,
            fit: true,
            rulers: true,
            grid: false,
            grid_size: 16,
        }
    }
}

impl ViewState {
    pub fn image_origin(&self, canvas: Rect, w: u32, h: u32) -> Pos2 {
        canvas.center() - Vec2::new(w as f32, h as f32) * 0.5 * self.zoom + self.pan
    }

    pub fn fit_to(&mut self, canvas: Rect, w: u32, h: u32) {
        let pad = 28.0;
        let zx = (canvas.width() - pad).max(16.0) / w.max(1) as f32;
        let zy = (canvas.height() - pad).max(16.0) / h.max(1) as f32;
        self.zoom = zx.min(zy).clamp(0.01, 64.0);
        self.pan = Vec2::ZERO;
    }

    pub fn zoom_at(&mut self, canvas: Rect, w: u32, h: u32, anchor: Pos2, new_zoom: f32) {
        let new_zoom = new_zoom.clamp(0.01, 64.0);
        let origin = self.image_origin(canvas, w, h);
        let image_point = (anchor - origin) / self.zoom;
        self.zoom = new_zoom;
        let centered = canvas.center() - Vec2::new(w as f32, h as f32) * 0.5 * self.zoom;
        self.pan = anchor - centered - image_point * self.zoom;
    }
}

#[derive(Clone)]
pub struct Clip {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ColorTarget {
    Primary,
    Secondary,
}

pub struct NewImageState {
    pub width: u32,
    pub height: u32,
    pub dpi: u32,
    pub white: bool,
}

impl Default for NewImageState {
    fn default() -> Self {
        NewImageState {
            width: 800,
            height: 600,
            dpi: 96,
            white: true,
        }
    }
}

pub struct ResizeState {
    pub width: u32,
    pub height: u32,
    pub keep_aspect: bool,
    pub aspect: f32,
}

pub struct CanvasState {
    pub width: u32,
    pub height: u32,
    pub anchor: Anchor,
}

pub struct LayerPropsState {
    pub index: usize,
    pub name: String,
    pub opacity: u8,
    pub blend: BlendMode,
    pub visible: bool,
}

pub struct BrightnessState {
    pub brightness: f32,
    pub contrast: f32,
}

pub struct ColorPickerState {
    pub target: ColorTarget,
    pub h: f32,
    pub s: f32,
    pub v: f32,
    pub alpha: u8,
}

pub enum Dialog {
    None,
    New(NewImageState),
    Resize(ResizeState),
    Canvas(CanvasState),
    LayerProperties(LayerPropsState),
    Brightness(BrightnessState),
    Color(ColorPickerState),
    About,
    Message { title: String, text: String },
    Confirm { title: String, text: String, action: PendingAction },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PendingAction {
    New,
    Open,
    Close,
    Quit,
}

/// The four utility windows Paint.NET stacks in its side columns. Each can be
/// pulled out of the dock by its caption and lives on as a floating window.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DockPanel {
    Tools,
    Colors,
    Layers,
    History,
}

impl DockPanel {
    pub const ALL: [DockPanel; 4] = [
        DockPanel::Tools,
        DockPanel::Colors,
        DockPanel::Layers,
        DockPanel::History,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            DockPanel::Tools => "Tools",
            DockPanel::Colors => "Colors",
            DockPanel::Layers => "Layers",
            DockPanel::History => "History",
        }
    }

    /// Width the window has in the dock, which its floating copy keeps.
    pub fn width(self) -> f32 {
        match self {
            DockPanel::Tools => 75.0,
            DockPanel::Colors => 176.0,
            DockPanel::Layers | DockPanel::History => 226.0,
        }
    }

    /// Height of the floating copy; `None` lets the window size itself.
    pub fn float_height(self) -> Option<f32> {
        match self {
            DockPanel::Tools | DockPanel::Colors => None,
            DockPanel::Layers => Some(320.0),
            DockPanel::History => Some(240.0),
        }
    }

    pub fn shown(self, app: &BrushworksApp) -> bool {
        match self {
            DockPanel::Tools => true,
            DockPanel::Colors => app.show_colors,
            DockPanel::Layers => app.show_layers,
            DockPanel::History => app.show_history,
        }
    }
}

pub struct BrushworksApp {
    pub doc: Document,
    pub selection: Selection,
    pub history: History,
    pub tool: Tool,
    pub opts: ToolOptions,
    pub primary: Color32,
    pub secondary: Color32,
    pub view: ViewState,
    pub drag: Option<Drag>,
    pub dialog: Dialog,
    pub texture: Option<egui::TextureHandle>,
    pub tex_smooth: bool,
    pub revision: u64,
    pub rendered_revision: u64,
    pub pointer: Option<Pos2>,
    pub status: String,
    pub skin: Skin,
    pub show_colors: bool,
    pub show_layers: bool,
    pub show_history: bool,
    /// Positions of the panels that have been dragged out of their dock column.
    pub floated: [Option<Pos2>; 4],
    /// Hue/saturation/value shown by the Colors wheel. Kept separately so an
    /// achromatic primary colour does not erase the wheel's hue.
    pub hsv: (f32, f32, f32),
    /// The primary colour last mirrored into `hsv`.
    pub hsv_rgb: Color32,
    pub welcome: bool,
    pub settings_open: bool,
    pub recording: Option<crate::keymap::Action>,
    pub keymap: crate::keymap::Keymap,
    pub native: Option<crate::native_menu::Native>,
    pub palette: Vec<Color32>,
    pub clipboard: Option<Clip>,
    pub clone_anchor: Option<Pos2>,
    pub clone_source: Option<Vec<u8>>,
    pub clone_offset: Vec2,
    pub checker: Option<egui::TextureHandle>,
    pub canvas_rect: Rect,
    pub last_title: String,
    pub pending: Option<PendingAction>,
    pub logo: Option<egui::TextureHandle>,
    pub thumbs: Vec<egui::TextureHandle>,
    pub thumbs_revision: u64,
    /// When set, the app captures one frame to this path and quits. Used by
    /// `brushworks --screenshot` to inspect the UI without a window server grab.
    pub shot_path: Option<PathBuf>,

    pub shot_frames: u32,
}

impl BrushworksApp {
    pub fn is_floating(&self, panel: DockPanel) -> bool {
        self.floated[panel.index()].is_some()
    }

    pub fn float_panel(&mut self, panel: DockPanel, pos: Pos2) {
        self.floated[panel.index()] = Some(pos);
    }

    pub fn move_panel(&mut self, panel: DockPanel, delta: Vec2) {
        if let Some(pos) = self.floated[panel.index()].as_mut() {
            *pos += delta;
        }
    }

    pub fn dock_panel(&mut self, panel: DockPanel) {
        self.floated[panel.index()] = None;
    }

    /// Mirror the primary colour into the wheel's hue/saturation/value.
    pub fn sync_primary_hsv(&mut self) {
        if self.hsv_rgb == self.primary {
            return;
        }
        let (hue, sat, value) = rgb_to_hsv(self.primary.r(), self.primary.g(), self.primary.b());
        // A grey has no hue of its own; keep the wheel where the user left it.
        self.hsv = (if sat <= 0.001 { self.hsv.0 } else { hue }, sat, value);
        self.hsv_rgb = self.primary;
    }

    /// Set the primary colour from the wheel and its brightness bar.
    pub fn set_primary_hsv(&mut self, hue: f32, sat: f32, value: f32) {
        self.hsv = (hue.rem_euclid(360.0), sat.clamp(0.0, 1.0), value.clamp(0.0, 1.0));
        let (r, g, b) = hsv_to_rgb(self.hsv.0, self.hsv.1, self.hsv.2);
        self.primary = Color32::from_rgb(r, g, b);
        self.hsv_rgb = self.primary;
    }

    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let keymap = crate::keymap::Keymap::load();
        let native = crate::native_menu::install(&keymap);
        let dark = cc.egui_ctx.style().visuals.dark_mode;
        theme::install_fonts(&cc.egui_ctx);
        theme::apply(&cc.egui_ctx, dark);
        let skin = theme::skin(dark);
        let doc = Document::new(800, 600);
        let selection = Selection::new(800, 600);
        BrushworksApp {
            doc,
            selection,
            history: History::default(),
            tool: Tool::Brush,
            opts: ToolOptions::default(),
            primary: Color32::from_rgb(0, 0, 0),
            secondary: Color32::WHITE,
            view: ViewState::default(),
            drag: None,
            dialog: Dialog::None,
            texture: None,
            tex_smooth: true,
            revision: 1,
            rendered_revision: u64::MAX,
            pointer: None,
            status: "Ready — Brushworks 0.1 beta".into(),
            skin,
            show_colors: true,
            show_layers: true,
            show_history: true,
            floated: [None; 4],
            hsv: (0.0, 0.0, 0.0),
            hsv_rgb: Color32::from_rgb(0, 0, 0),
            welcome: true,
            settings_open: false,
            recording: None,
            keymap,
            native,
            palette: DEFAULT_PALETTE
                .iter()
                .map(|v| {
                    Color32::from_rgb(
                        ((v >> 16) & 0xff) as u8,
                        ((v >> 8) & 0xff) as u8,
                        (v & 0xff) as u8,
                    )
                })
                .collect(),
            clipboard: None,
            clone_anchor: None,
            clone_source: None,
            clone_offset: Vec2::ZERO,
            checker: None,
            canvas_rect: Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0)),
            last_title: String::new(),
            pending: None,
            logo: None,
            thumbs: Vec::new(),
            thumbs_revision: u64::MAX,
            shot_path: None,

            shot_frames: 0,
        }
    }

    /// Ask the renderer for one frame, write it as a PNG, then close.
    fn pump_screenshot(&mut self, ctx: &egui::Context) {
        if self.shot_path.is_none() {
            return;
        }
        self.shot_frames += 1;
        ctx.request_repaint();

        let shot = ctx.input(|i| {
            i.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = shot {
            if let Some(path) = self.shot_path.take() {
                save_capture(&path, &image);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if self.shot_frames == 3 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
    }

    // -- state helpers ------------------------------------------------------

    pub fn touch(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.doc.dirty = true;
    }

    pub fn push_history(&mut self, label: &str) {
        self.history
            .push(label, &self.doc.stack, &self.selection);
    }

    pub fn set_tool(&mut self, tool: Tool) {
        if tool.available() {
            self.tool = tool;
            self.status = tool.hint().to_string();
        }
    }

    pub fn primary_rgba(&self) -> [u8; 4] {
        self.primary.to_array()
    }

    pub fn secondary_rgba(&self) -> [u8; 4] {
        self.secondary.to_array()
    }

    pub fn mask(&self) -> Option<&[u8]> {
        self.selection.mask_opt()
    }

    pub fn message(&mut self, title: impl Into<String>, text: impl Into<String>) {
        self.dialog = Dialog::Message {
            title: title.into(),
            text: text.into(),
        };
    }

    pub fn ensure_texture(&mut self, ctx: &egui::Context) {
        if self.texture.is_some() && self.rendered_revision == self.revision {
            return;
        }
        let (w, h) = (self.doc.stack.width, self.doc.stack.height);
        let pixels = blend::composite(&self.doc.stack);
        let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &pixels);
        let smooth = self.view.zoom < 1.0;
        if let Some(tex) = &mut self.texture {
            if smooth != self.tex_smooth {
                tex.set(image, if smooth {
                    egui::TextureOptions::LINEAR
                } else {
                    egui::TextureOptions::NEAREST
                });
                self.tex_smooth = smooth;
            } else {
                tex.set(
                    image,
                    if smooth {
                        egui::TextureOptions::LINEAR
                    } else {
                        egui::TextureOptions::NEAREST
                    },
                );
            }
        } else {
            self.texture = Some(ctx.load_texture(
                "canvas",
                image,
                if smooth {
                    egui::TextureOptions::LINEAR
                } else {
                    egui::TextureOptions::NEAREST
                },
            ));
            self.tex_smooth = smooth;
        }
        self.rendered_revision = self.revision;
    }

    /// Layer previews for the layers panel, rebuilt only when the document changes.
    pub fn ensure_thumbs(&mut self, ctx: &egui::Context) {
        if self.thumbs_revision == self.revision && !self.thumbs.is_empty() {
            return;
        }
        let (w, h) = (self.doc.stack.width, self.doc.stack.height);
        self.thumbs.clear();
        for layer in &self.doc.stack.layers {
            let (tw, th, pixels) = crate::ops::thumbnail(layer, w, h, 40);
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [tw as usize, th as usize],
                &pixels,
            );
            self.thumbs.push(ctx.load_texture(
                format!("thumb{}", self.thumbs.len()),
                image,
                egui::TextureOptions::LINEAR,
            ));
        }
        self.thumbs_revision = self.revision;
    }

    pub fn new_document(&mut self, width: u32, height: u32, white: bool) {
        let stack = if white {
            LayerStack::new(width, height)
        } else {
            LayerStack::blank(width, height)
        };
        self.doc = Document::from_stack(stack);
        self.selection.reset(width, height);
        self.history.clear();
        self.view.fit = true;
        self.revision = self.revision.wrapping_add(1);
        self.status = format!("New image {width} × {height}");
    }

    pub fn open_path(&mut self, path: PathBuf) {
        match formats::load(&path) {
            Ok(loaded) => {
                let (w, h) = (loaded.stack.width, loaded.stack.height);
                self.doc = Document::from_stack(loaded.stack);
                self.doc.dpi = loaded.dpi;
                self.doc.path = Some(path.clone());
                self.doc.dirty = false;
                self.selection.reset(w, h);
                self.history.clear();
                self.view.fit = true;
                self.revision = self.revision.wrapping_add(1);
                self.status = format!("Opened {} — {}", path.display(), loaded.kind.label());
                if !loaded.warnings.is_empty() {
                    self.message("Opened with warnings", loaded.warnings.join("\n"));
                }
            }
            Err(e) => self.message("Could not open the file", e),
        }
    }

    fn file_stem(&self) -> String {
        self.doc
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Untitled".into())
    }

    pub fn maybe_discard(&mut self, action: PendingAction) -> bool {
        if !self.doc.dirty {
            return true;
        }
        self.dialog = Dialog::Confirm {
            title: "Unsaved changes".into(),
            text: format!(
                "Save the changes to \"{}\" before continuing?",
                self.file_stem()
            ),
            action,
        };
        self.pending = Some(action);
        false
    }

    pub fn run_pending(&mut self, ctx: &egui::Context, action: PendingAction) {
        self.pending = None;
        match action {
            PendingAction::New => {
                self.dialog = Dialog::New(NewImageState::default());
            }
            PendingAction::Open => self.open_file_dialog(),
            PendingAction::Close => self.new_document(800, 600, true),
            PendingAction::Quit => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    pub fn open_file_dialog(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("All supported", OPEN_EXTENSIONS)
            .add_filter("Brushworks Project", &["bwp"])
            .add_filter("Paint.NET Image", &["pdn"])
            .add_filter("Images", IMAGE_EXTENSIONS)
            .pick_file()
        else {
            return;
        };
        self.open_path(path);
    }

    pub fn save(&mut self, save_as: bool) {
        let existing = self
            .doc
            .path
            .clone()
            .filter(|p| formats::kind_from_path(p) == Some(Kind::Bwp));
        let path = if save_as || existing.is_none() {
            let Some(mut chosen) = rfd::FileDialog::new()
                .add_filter("Brushworks Project", &["bwp"])
                .set_file_name(format!("{}.bwp", self.file_stem()))
                .save_file()
            else {
                return;
            };
            if chosen.extension().is_none() {
                chosen.set_extension("bwp");
            }
            chosen
        } else {
            existing.unwrap()
        };
        match formats::save_project(&path, &self.doc.stack, self.doc.dpi) {
            Ok(()) => {
                self.status = format!("Saved {}", path.display());
                self.doc.path = Some(path);
                self.doc.dirty = false;
            }
            Err(e) => self.message("Could not save", e),
        }
    }

    pub fn export_dialog(&mut self) {
        let default = format!("{}.png", self.file_stem());
        let Some(mut path) = rfd::FileDialog::new()
            .add_filter("PNG Image", &["png"])
            .add_filter("JPEG Image", &["jpg", "jpeg"])
            .add_filter("TIFF Image", &["tif", "tiff"])
            .add_filter("BMP Image", &["bmp"])
            .add_filter("WebP Image", &["webp"])
            .set_file_name(default)
            .save_file()
        else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension("png");
        }
        match formats::export(&path, &self.doc.stack, 92) {
            Ok(()) => self.status = format!("Exported {}", path.display()),
            Err(e) => self.message("Could not export", e),
        }
    }

    pub fn import_layer_dialog(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", IMAGE_EXTENSIONS)
            .pick_file()
        else {
            return;
        };
        let (w, h) = (self.doc.stack.width, self.doc.stack.height);
        match formats::import_layer(&path, w, h) {
            Ok(layer) => {
                self.push_history("Import Layer");
                self.doc.stack.layers.push(layer);
                self.doc.stack.active = self.doc.stack.layers.len() - 1;
                self.touch();
                self.status = format!("Imported {}", path.display());
            }
            Err(e) => self.message("Could not import", e),
        }
    }

    // -- painting -----------------------------------------------------------

    pub fn paint_dab(&mut self, at: Pos2, mode: PaintMode) {
        let (w, h) = (self.doc.stack.width, self.doc.stack.height);
        let radius = match mode {
            PaintMode::Pencil => 0.5,
            _ => (self.opts.size * 0.5).max(0.5),
        };
        let hardness = self.opts.hardness;
        let antialias = self.opts.antialias && mode != PaintMode::Pencil;
        let color = self.primary_rgba();
        let erasing = mode == PaintMode::Erase;
        let clone = mode == PaintMode::Clone;
        let offset = self.clone_offset;
        let index = self.doc.stack.active;

        let source = if clone {
            self.clone_source.clone()
        } else {
            None
        };
        let layer = &mut self.doc.stack.layers[index];
        let mask = self.selection.mask_opt();
        let pixels = layer.pixels_mut();

        if clone {
            let Some(source) = source else { return };
            let cx = at.x;
            let cy = at.y;
            let x0 = ((cx - radius - 1.0).floor().max(0.0)) as i32;
            let y0 = ((cy - radius - 1.0).floor().max(0.0)) as i32;
            let x1 = ((cx + radius + 1.0).ceil().min(w as f32)) as i32;
            let y1 = ((cy + radius + 1.0).ceil().min(h as f32)) as i32;
            let edge = (radius * (1.0 - hardness)).max(0.6);
            for y in y0..y1 {
                for x in x0..x1 {
                    let dx = x as f32 + 0.5 - cx;
                    let dy = y as f32 + 0.5 - cy;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist > radius + 1.0 {
                        continue;
                    }
                    let cov = ((radius - dist) / edge).clamp(0.0, 1.0) * 0.85;
                    if cov <= 0.0 {
                        continue;
                    }
                    let sx = x as f32 + offset.x;
                    let sy = y as f32 + offset.y;
                    if sx < 0.0 || sy < 0.0 || sx >= w as f32 || sy >= h as f32 {
                        continue;
                    }
                    let si = ((sy.floor() as usize) * w as usize + sx.floor() as usize) * 4;
                    let di = (y as usize * w as usize + x as usize) * 4;
                    if si + 4 > source.len() {
                        continue;
                    }
                    let cov = cov * paint::mask_cov(mask, di / 4);
                    paint::over_pixel(
                        &mut pixels[di..di + 4],
                        [source[si], source[si + 1], source[si + 2], source[si + 3]],
                        cov,
                    );
                }
            }
            return;
        }

        paint::stamp(
            pixels,
            w,
            h,
            at.x,
            at.y,
            radius,
            hardness,
            color,
            1.0,
            mask,
            erasing,
            antialias,
        );
    }

    pub fn paint_segment(&mut self, from: Pos2, to: Pos2, mode: PaintMode) {
        let radius = match mode {
            PaintMode::Pencil => 0.5,
            _ => (self.opts.size * 0.5).max(0.5),
        };
        let dist = (to - from).length();
        let spacing = (radius * 0.35).max(0.6);
        let steps = (dist / spacing).ceil().max(1.0) as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            self.paint_dab(
                Pos2::new(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t),
                mode,
            );
        }
        self.touch();
    }

    pub fn commit_shape(&mut self, tool: Tool, a: Pos2, b: Pos2, secondary: bool) {
        let (w, h) = (self.doc.stack.width, self.doc.stack.height);
        let color = if secondary {
            self.secondary_rgba()
        } else {
            self.primary_rgba()
        };
        let outline = self.opts.fill.outlines();
        let filled = self.opts.fill.fills();
        let stroke = self.opts.size.max(1.0);
        let index = self.doc.stack.active;
        let layer = &mut self.doc.stack.layers[index];
        let mask = self.selection.mask_opt();
        let pixels = layer.pixels_mut();
        match tool {
            Tool::Line => paint::stroke_line(
                pixels,
                w,
                h,
                (a.x, a.y),
                (b.x, b.y),
                stroke,
                color,
                mask,
                self.opts.antialias,
            ),
            Tool::Rectangle => {
                if filled {
                    let mut inner = a;
                    let mut outer = b;
                    if outline {
                        let inset = stroke * 0.5;
                        inner = Pos2::new(a.x.min(b.x) + inset, a.y.min(b.y) + inset);
                        outer = Pos2::new(a.x.max(b.x) - inset, a.y.max(b.y) - inset);
                    }
                    paint::fill_rect(pixels, w, h, (inner.x, inner.y), (outer.x, outer.y), false, stroke, color, mask);
                }
                if outline {
                    paint::fill_rect(
                        pixels,
                        w,
                        h,
                        (a.x, a.y),
                        (b.x, b.y),
                        true,
                        stroke,
                        color,
                        mask,
                    );
                }
            }
            Tool::Ellipse => {
                if filled {
                    paint::fill_ellipse(pixels, w, h, (a.x, a.y), (b.x, b.y), false, stroke, color, mask);
                }
                if outline {
                    paint::fill_ellipse(pixels, w, h, (a.x, a.y), (b.x, b.y), true, stroke, color, mask);
                }
            }
            _ => {}
        }
        self.touch();
    }

    pub fn commit_gradient(&mut self, a: Pos2, b: Pos2) {
        let (w, h) = (self.doc.stack.width, self.doc.stack.height);
        let mut start = self.primary_rgba();
        let end = if self.opts.gradient_transparent {
            [start[0], start[1], start[2], 0]
        } else {
            self.secondary_rgba()
        };
        if start[3] == 0 {
            start[3] = 255;
        }
        let index = self.doc.stack.active;
        let layer = &mut self.doc.stack.layers[index];
        let mask = self.selection.mask_opt();
        paint::gradient(layer.pixels_mut(), w, h, (a.x, a.y), (b.x, b.y), start, end, mask);
        self.touch();
    }

    pub fn fill_selection(&mut self, erase: bool) {
        let (w, h) = (self.doc.stack.width, self.doc.stack.height);
        let color = if erase {
            [0, 0, 0, 0]
        } else {
            self.primary_rgba()
        };
        self.push_history(if erase { "Erase Selection" } else { "Fill Selection" });
        let index = self.doc.stack.active;
        let layer = &mut self.doc.stack.layers[index];
        let mask = self.selection.mask_opt();
        let pixels = layer.pixels_mut();
        for i in 0..w as usize * h as usize {
            let cov = paint::mask_cov(mask, i);
            if cov <= 0.0 {
                continue;
            }
            let o = i * 4;
            if erase {
                pixels[o + 3] = 0;
            } else {
                paint::over_pixel(&mut pixels[o..o + 4], color, cov);
            }
        }
        self.touch();
    }

    pub fn apply_layer_op(&mut self, label: &str, apply: impl FnOnce(&mut LayerStack)) {
        self.push_history(label);
        apply(&mut self.doc.stack);
        self.doc.stack.ensure_active();
        self.touch();
    }

    pub fn apply_pixels(&mut self, label: &str, apply: impl FnOnce(&mut Vec<u8>, u32, u32, Option<&[u8]>)) {
        self.push_history(label);
        let (w, h) = (self.doc.stack.width, self.doc.stack.height);
        let index = self.doc.stack.active;
        let layer = &mut self.doc.stack.layers[index];
        {
            let mask = self.selection.mask_opt();
            let pixels = layer.pixels_mut();
            apply(pixels, w, h, mask);
        }
        self.touch();
    }

    pub fn copy_selection(&mut self, cut: bool) {
        let (w, h) = (self.doc.stack.width, self.doc.stack.height);
        let (x, y, cw, ch) = match self.selection.bounds() {
            Some(b) => b,
            None => (0, 0, w as i32, h as i32),
        };
        let mut pixels = vec![0u8; cw as usize * ch as usize * 4];
        {
            let layer = self.doc.stack.active_layer();
            for row in 0..ch as usize {
                for col in 0..cw as usize {
                    let sx = x as usize + col;
                    let sy = y as usize + row;
                    if sx >= w as usize || sy >= h as usize {
                        continue;
                    }
                    if !self.selection.contains(sx as u32, sy as u32) {
                        continue;
                    }
                    let si = (sy * w as usize + sx) * 4;
                    let di = (row * cw as usize + col) * 4;
                    pixels[di..di + 4].copy_from_slice(&layer.pixels[si..si + 4]);
                }
            }
        }
        self.clipboard = Some(Clip {
            width: cw as u32,
            height: ch as u32,
            pixels,
        });
        if cut {
            self.fill_selection(true);
        }
        self.status = if cut { "Cut".into() } else { "Copied".into() };
    }

    pub fn paste(&mut self) {
        let Some(clip) = self.clipboard.clone() else {
            self.status = "Nothing to paste".into();
            return;
        };
        let (w, h) = (self.doc.stack.width, self.doc.stack.height);
        self.push_history("Paste");
        let mut layer = Layer::empty(w, h, "Pasted");
        let ox = (w.saturating_sub(clip.width)) / 2;
        let oy = (h.saturating_sub(clip.height)) / 2;
        {
            let dst = layer.pixels_mut();
            for row in 0..clip.height as usize {
                let dy = oy as usize + row;
                if dy >= h as usize {
                    break;
                }
                for col in 0..clip.width as usize {
                    let dx = ox as usize + col;
                    if dx >= w as usize {
                        break;
                    }
                    let si = (row * clip.width as usize + col) * 4;
                    let di = (dy * w as usize + dx) * 4;
                    dst[di..di + 4].copy_from_slice(&clip.pixels[si..si + 4]);
                }
            }
        }
        self.doc.stack.layers.push(layer);
        self.doc.stack.active = self.doc.stack.layers.len() - 1;
        self.selection.clear();
        self.touch();
        self.status = "Pasted as a new layer".into();
    }

    pub fn undo(&mut self) {
        match self.history.undo(&self.doc.stack, &self.selection) {
            Some(snapshot) => {
                let label = snapshot.label.clone();
                self.restore(snapshot);
                self.status = format!("Undo: {label}");
            }
            None => self.status = "Nothing to undo".into(),
        }
    }

    pub fn redo(&mut self) {
        match self.history.redo(&self.doc.stack, &self.selection) {
            Some(snapshot) => {
                let label = snapshot.label.clone();
                self.restore(snapshot);
                self.status = format!("Redo: {label}");
            }
            None => self.status = "Nothing to redo".into(),
        }
    }

    /// While a shortcut is being recorded in Settings, take the next key press.
    pub(crate) fn pump_binding_capture(&mut self, ctx: &egui::Context) {
        let Some(action) = self.recording else {
            return;
        };
        let captured = ctx.input(|i| {
            i.events.iter().find_map(|event| match event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => Some((*key, *modifiers)),
                _ => None,
            })
        });
        let Some((key, modifiers)) = captured else {
            return;
        };
        self.recording = None;
        if key == egui::Key::Escape {
            return;
        }
        let binding = crate::keymap::Binding::new(
            key,
            modifiers.command,
            modifiers.shift,
            modifiers.alt,
        );
        self.keymap.set(action, Some(binding));
        self.keymap.save();
        self.rebuild_menu();
        self.status = format!("{} is now {}", action.label(), binding.text());
    }

    /// Rebuild the system menu bar so it shows the current shortcuts.
    pub fn rebuild_menu(&mut self) {
        self.native = crate::native_menu::install(&self.keymap);
    }

    /// Jump to the state after `target` edits, from the History panel.
    pub fn jump_history(&mut self, target: usize) {
        if let Some(snapshot) = self
            .history
            .jump_to(target, &self.doc.stack, &self.selection)
        {
            self.status = format!("History: {}", snapshot.label);
            self.restore(snapshot);
        }
    }

    fn restore(&mut self, snapshot: crate::history::Snapshot) {
        let (w, h) = (snapshot.stack.width, snapshot.stack.height);
        self.doc.stack = snapshot.stack;
        self.selection = snapshot.selection;
        if self.selection.width != w || self.selection.height != h {
            self.selection.reset(w, h);
        }
        self.touch();
    }

    pub fn open_layer_properties(&mut self) {
        let layer = self.doc.stack.active_layer();
        self.dialog = Dialog::LayerProperties(LayerPropsState {
            index: self.doc.stack.active,
            name: layer.name.clone(),
            opacity: layer.opacity,
            blend: layer.blend,
            visible: layer.visible,
        });
    }

    pub fn open_color_picker(&mut self, target: ColorTarget) {
        let color = match target {
            ColorTarget::Primary => self.primary,
            ColorTarget::Secondary => self.secondary,
        };
        let (h, s, v) = rgb_to_hsv(color.r(), color.g(), color.b());
        self.dialog = Dialog::Color(ColorPickerState {
            target,
            h,
            s,
            v,
            alpha: color.a(),
        });
    }

    pub fn set_color(&mut self, target: ColorTarget, color: Color32) {
        match target {
            ColorTarget::Primary => self.primary = color,
            ColorTarget::Secondary => self.secondary = color,
        }
    }

    pub fn swap_colors(&mut self) {
        std::mem::swap(&mut self.primary, &mut self.secondary);
    }

    // -- commands -----------------------------------------------------------

    pub fn cmd(&mut self, ctx: &egui::Context, cmd: Cmd) {
        let (w, h) = (self.doc.stack.width, self.doc.stack.height);
        match cmd {
            Cmd::New => {
                if self.maybe_discard(PendingAction::New) {
                    self.dialog = Dialog::New(NewImageState::default());
                }
            }
            Cmd::Open => {
                if self.maybe_discard(PendingAction::Open) {
                    self.open_file_dialog();
                }
            }
            Cmd::Save => self.save(false),
            Cmd::SaveAs => self.save(true),
            Cmd::Export => self.export_dialog(),
            Cmd::Close => {
                if self.maybe_discard(PendingAction::Close) {
                    self.new_document(800, 600, true);
                }
            }
            Cmd::Quit => {
                if self.maybe_discard(PendingAction::Quit) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Cmd::Undo => self.undo(),
            Cmd::Redo => self.redo(),
            Cmd::Cut => self.copy_selection(true),
            Cmd::Copy => self.copy_selection(false),
            Cmd::Paste => self.paste(),
            Cmd::EraseSelection => self.fill_selection(true),
            Cmd::FillSelection => self.fill_selection(false),
            Cmd::SelectAll => {
                self.selection.select_all();
                self.status = "Selected all".into();
            }
            Cmd::Deselect => {
                self.selection.clear();
                self.status = "Deselected".into();
            }
            Cmd::InvertSelection => {
                self.selection.invert();
                self.status = "Inverted selection".into();
            }
            Cmd::ZoomIn => {
                let rect = self.canvas_rect;
                self.view.fit = false;
                self.view.zoom_at(rect, w, h, rect.center(), self.view.zoom * 1.25);
            }
            Cmd::ZoomOut => {
                let rect = self.canvas_rect;
                self.view.fit = false;
                self.view.zoom_at(rect, w, h, rect.center(), self.view.zoom / 1.25);
            }
            Cmd::ActualSize => {
                let rect = self.canvas_rect;
                self.view.fit = false;
                self.view.zoom_at(rect, w, h, rect.center(), 1.0);
            }
            Cmd::FitWindow => self.view.fit = true,
            Cmd::ToggleRulers => self.view.rulers = !self.view.rulers,
            Cmd::ToggleGrid => self.view.grid = !self.view.grid,
            Cmd::ToggleColors => self.show_colors = !self.show_colors,
            Cmd::ToggleLayers => self.show_layers = !self.show_layers,
            Cmd::ToggleHistory => self.show_history = !self.show_history,
            Cmd::Settings => {
                self.welcome = false;
                self.settings_open = !self.settings_open;
                self.recording = None;
            }
            Cmd::ToggleDark => {
                let dark = !self.skin.dark;
                self.skin = theme::skin(dark);
                theme::apply(ctx, dark);
            }
            Cmd::ResizeImage => {
                self.dialog = Dialog::Resize(ResizeState {
                    width: w,
                    height: h,
                    keep_aspect: true,
                    aspect: w as f32 / h.max(1) as f32,
                });
            }
            Cmd::CanvasSize => {
                self.dialog = Dialog::Canvas(CanvasState {
                    width: w,
                    height: h,
                    anchor: Anchor::Center,
                });
            }
            Cmd::FlipH => {
                self.apply_layer_op("Flip Horizontal", ops::flip_horizontal);
                self.status = "Flipped horizontally".into();
            }
            Cmd::FlipV => {
                self.apply_layer_op("Flip Vertical", ops::flip_vertical);
                self.status = "Flipped vertically".into();
            }
            Cmd::RotateCw => self.rotate(90),
            Cmd::RotateCcw => self.rotate(270),
            Cmd::Rotate180 => self.rotate(180),
            Cmd::CropToSelection => match self.selection.bounds() {
                Some((x, y, cw, ch)) => {
                    self.push_history("Crop to Selection");
                    let new_stack = ops::crop(&self.doc.stack, x as u32, y as u32, cw as u32, ch as u32);
                    let (nw, nh) = (new_stack.width, new_stack.height);
                    self.doc.stack = new_stack;
                    self.selection.reset(nw, nh);
                    self.view.fit = true;
                    self.touch();
                    self.status = format!("Cropped to {cw} × {ch}");
                }
                None => self.status = "Crop needs a selection".into(),
            },
            Cmd::Flatten => {
                self.push_history("Flatten");
                ops::flatten(&mut self.doc.stack);
                self.touch();
                self.status = "Flattened image".into();
            }
            Cmd::AddLayer => {
                self.push_history("Add Layer");
                self.doc.stack.add_layer();
                self.touch();
            }
            Cmd::DuplicateLayer => {
                self.push_history("Duplicate Layer");
                self.doc.stack.duplicate_layer();
                self.touch();
            }
            Cmd::DeleteLayer => {
                self.push_history("Delete Layer");
                self.doc.stack.delete_layer();
                self.touch();
            }
            Cmd::MergeDown => {
                self.push_history("Merge Layer Down");
                match ops::merge_down(&mut self.doc.stack) {
                    Ok(()) => {
                        self.touch();
                        self.status = "Merged layer down".into();
                    }
                    Err(e) => {
                        self.status = e;
                        self.history.undo(&self.doc.stack.clone(), &self.selection);
                    }
                }
            }
            Cmd::MoveLayerUp => {
                self.push_history("Move Layer Up");
                self.doc.stack.move_layer_up();
                self.touch();
            }
            Cmd::MoveLayerDown => {
                self.push_history("Move Layer Down");
                self.doc.stack.move_layer_down();
                self.touch();
            }
            Cmd::LayerProperties => self.open_layer_properties(),
            Cmd::ImportLayer => self.import_layer_dialog(),
            Cmd::InvertColors => {
                self.apply_pixels("Invert Colors", |pixels, _, _, mask| {
                    paint::invert_colors(pixels, mask)
                });
                self.status = "Inverted colors".into();
            }
            Cmd::BlackAndWhite => {
                self.apply_pixels("Black and White", |pixels, _, _, mask| {
                    paint::desaturate(pixels, mask)
                });
                self.status = "Black and white".into();
            }
            Cmd::BrightnessContrast => {
                self.dialog = Dialog::Brightness(BrightnessState {
                    brightness: 0.0,
                    contrast: 0.0,
                })
            }
            Cmd::GaussianBlur => {
                self.apply_pixels("Gaussian Blur", |pixels, w, h, _| {
                    paint::gaussian_blur(pixels, w, h, 3)
                });
                self.status = "Gaussian blur (radius 3)".into();
            }
            Cmd::Sharpen => {
                self.apply_pixels("Sharpen", |pixels, w, h, _| paint::sharpen(pixels, w, h, 1.2));
                self.status = "Sharpened".into();
            }
            Cmd::About => self.dialog = Dialog::About,
            Cmd::ReportBug => {
                let url = crate::version::bug_report_url();
                let _ = std::process::Command::new("open").arg(url).spawn();
                self.status = "Opened a pre-filled bug report in your browser".into();
            }
            Cmd::Shortcuts => {
                self.welcome = false;
                self.settings_open = true;
                self.recording = None;
            }
        }
    }

    fn rotate(&mut self, degrees: i32) {
        self.push_history(match degrees {
            90 => "Rotate 90° Clockwise",
            180 => "Rotate 180°",
            _ => "Rotate 90° Counter-Clockwise",
        });
        let rotated = ops::rotate(&self.doc.stack, degrees);
        let (w, h) = (rotated.width, rotated.height);
        self.doc.stack = rotated;
        self.selection.reset(w, h);
        self.view.fit = true;
        self.touch();
    }

    // -- keyboard -----------------------------------------------------------

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        // Recording a binding or editing settings owns the keyboard.
        if self.recording.is_some() || self.settings_open {
            return;
        }
        // Once the system menu bar is installed, AppKit handles the ⌘ shortcuts
        // itself, so let it and avoid firing each one twice.
        if crate::native_menu::active() && ctx.input(|i| i.modifiers.command) {
            return;
        }
        let mut actions: Vec<Cmd> = Vec::new();
        let mut tool: Option<Tool> = None;
        let mut size_delta = 0.0f32;
        let mut swap = false;
        ctx.input(|i| {
            use egui::Key;
            let cmd = i.modifiers.command;
            let shift = i.modifiers.shift;
            if cmd {
                if i.key_pressed(Key::Z) {
                    actions.push(if shift { Cmd::Redo } else { Cmd::Undo });
                }
                if i.key_pressed(Key::N) {
                    actions.push(if shift { Cmd::AddLayer } else { Cmd::New });
                }
                if i.key_pressed(Key::O) {
                    actions.push(Cmd::Open);
                }
                if i.key_pressed(Key::S) {
                    actions.push(if shift { Cmd::SaveAs } else { Cmd::Save });
                }
                if i.key_pressed(Key::E) {
                    actions.push(Cmd::Export);
                }
                if i.key_pressed(Key::A) {
                    actions.push(Cmd::SelectAll);
                }
                if i.key_pressed(Key::D) {
                    actions.push(Cmd::Deselect);
                }
                if i.key_pressed(Key::I) {
                    actions.push(if shift { Cmd::InvertColors } else { Cmd::InvertSelection });
                }
                if i.key_pressed(Key::C) {
                    actions.push(Cmd::Copy);
                }
                if i.key_pressed(Key::X) {
                    actions.push(Cmd::Cut);
                }
                if i.key_pressed(Key::V) {
                    actions.push(Cmd::Paste);
                }
                if i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals) {
                    actions.push(Cmd::ZoomIn);
                }
                if i.key_pressed(Key::Minus) {
                    actions.push(Cmd::ZoomOut);
                }
                if i.key_pressed(Key::Num0) {
                    actions.push(Cmd::ActualSize);
                }
                if i.key_pressed(Key::Num9) {
                    actions.push(Cmd::FitWindow);
                }
            } else {
                if i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace) {
                    actions.push(Cmd::EraseSelection);
                }
                if i.key_pressed(Key::OpenBracket) {
                    size_delta = -1.0;
                }
                if i.key_pressed(Key::CloseBracket) {
                    size_delta = 1.0;
                }
                if i.key_pressed(Key::X) {
                    swap = true;
                }
                let map = [
                    (Key::B, Tool::Brush),
                    (Key::P, Tool::Pencil),
                    (Key::E, Tool::Eraser),
                    (Key::F, Tool::Bucket),
                    (Key::G, Tool::Gradient),
                    (Key::K, Tool::ColorPicker),
                    (Key::S, Tool::RectSelect),
                    (Key::W, Tool::MagicWand),
                    (Key::M, Tool::MovePixels),
                    (Key::Z, Tool::Zoom),
                    (Key::H, Tool::Pan),
                    (Key::L, Tool::CloneStamp),
                    (Key::T, Tool::Text),
                    (Key::O, Tool::Rectangle),
                ];
                for (key, t) in map {
                    if i.key_pressed(key) {
                        tool = Some(t);
                    }
                }
            }
        });
        if swap {
            self.swap_colors();
        }
        if size_delta != 0.0 {
            self.opts.size = (self.opts.size + size_delta).clamp(1.0, 500.0);
        }
        if let Some(t) = tool {
            self.set_tool(t);
        }
        for action in actions {
            self.cmd(ctx, action);
        }
    }
}

impl eframe::App for BrushworksApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let title = self.doc.title();
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }

        for cmd in crate::native_menu::poll() {
            self.cmd(ctx, cmd);
        }
        self.pump_binding_capture(ctx);
        self.handle_shortcuts(ctx);
        self.pump_screenshot(ctx);

        let menu_frame = egui::Frame::NONE
            .fill(self.skin.header)
            .inner_margin(egui::Margin::symmetric(6, 2));
        egui::TopBottomPanel::top("menu_bar")
            .exact_height(28.0)
            .frame(menu_frame)
            .show(ctx, |ui| ui::menu::show(self, ui));

        let toolbar_frame = egui::Frame::NONE
            .fill(self.skin.panel)
            .inner_margin(egui::Margin::symmetric(8, 4));
        egui::TopBottomPanel::top("tool_options")
            .exact_height(38.0)
            .frame(toolbar_frame)
            .show(ctx, |ui| ui::toolbar::show(self, ui));

        let status_frame = egui::Frame::NONE
            .fill(self.skin.header)
            .inner_margin(egui::Margin::symmetric(8, 3));
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(24.0)
            .frame(status_frame)
            .show(ctx, |ui| ui::status_bar::show(self, ui));

        // Left dock: the Tools window with the Colors window beneath it, sitting on
        // the dock backdrop exactly as Paint.NET stacks those two windows. A window
        // dragged out by its caption is drawn floating instead.
        let skin = self.skin;
        let tools_docked = !self.is_floating(DockPanel::Tools);
        let colors_docked = self.show_colors && !self.is_floating(DockPanel::Colors);
        if tools_docked || colors_docked {
            let left_frame = egui::Frame::NONE
                .fill(skin.window_bg)
                .inner_margin(egui::Margin::same(0));
            egui::SidePanel::left("tools")
                .exact_width(186.0)
                .resizable(false)
                .frame(left_frame)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("left_dock")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add_space(5.0);
                            if tools_docked {
                                theme::dock_window(ui, skin, 75.0, None, |ui| {
                                    ui::tools_panel::show(self, ui)
                                });
                            }
                            if colors_docked {
                                theme::dock_window(ui, skin, 176.0, None, |ui| {
                                    ui::colors_panel::show(self, ui)
                                });
                            }
                        });
                    let rect = ui.max_rect();
                    theme::panel_edge(ui, rect, skin, false);
                });
        }

        // Right dock: Layers above History, the way Paint.NET stacks them.
        let layers_docked = self.show_layers && !self.is_floating(DockPanel::Layers);
        let history_docked = self.show_history && !self.is_floating(DockPanel::History);
        if layers_docked || history_docked {
            let right_frame = egui::Frame::NONE
                .fill(skin.window_bg)
                .inner_margin(egui::Margin::same(0));
            egui::SidePanel::right("layers")
                .exact_width(236.0)
                .resizable(false)
                .frame(right_frame)
                .show(ctx, |ui| {
                    ui.add_space(5.0);
                    let total = ui.available_height();
                    if layers_docked {
                        let height = if history_docked {
                            (total * 0.56).clamp(230.0, 620.0)
                        } else {
                            total - 5.0
                        };
                        theme::dock_window(ui, skin, 226.0, Some(height), |ui| {
                            ui::layers_panel::show(self, ui)
                        });
                    }
                    if history_docked {
                        let height = (ui.available_height() - 5.0).max(140.0);
                        theme::dock_window(ui, skin, 226.0, Some(height), |ui| {
                            ui::history_panel::show(self, ui)
                        });
                    }
                    let rect = ui.max_rect();
                    theme::panel_edge(ui, rect, skin, true);
                });
        }

        let canvas_frame = egui::Frame::NONE.fill(self.skin.canvas_bg);
        egui::CentralPanel::default()
            .frame(canvas_frame)
            .show(ctx, |ui| ui::canvas::show(self, ui));

        // Dock windows that have been dragged out of their column.
        for panel in DockPanel::ALL {
            if !panel.shown(self) {
                continue;
            }
            let Some(pos) = self.floated[panel.index()] else {
                continue;
            };
            let frame = egui::Frame::window(&ctx.style())
                .fill(self.skin.panel)
                .inner_margin(egui::Margin::same(0));
            egui::Area::new(egui::Id::new(("floating_dock", panel.index())))
                .fixed_pos(pos)
                .order(egui::Order::Middle)
                .show(ctx, |ui| {
                    frame.show(ui, |ui| {
                        ui.set_width(panel.width());
                        if let Some(height) = panel.float_height() {
                            ui.set_height(height);
                        }
                        ui::dock::content(self, ui, panel);
                    });
                });
        }

        ui::dialogs::show(self, ctx);
        if self.welcome && !matches!(self.dialog, Dialog::None) {
            self.welcome = false;
        }
        ui::welcome::show(self, ctx);
        ui::settings::show(self, ctx);
    }
}

/// Write a rendered frame to `path` as PNG.
pub fn save_capture(path: &std::path::Path, image: &egui::ColorImage) {
    let (w, h) = (image.width() as u32, image.height() as u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for px in &image.pixels {
        rgba.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]);
    }
    match image::save_buffer(path, &rgba, w, h, image::ColorType::Rgba8) {
        Ok(()) => println!("wrote {} ({w}×{h})", path.display()),
        Err(e) => eprintln!("could not write {}: {e}", path.display()),
    }
}

// -- colour helpers ---------------------------------------------------------

pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let r = r as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let h = if delta < 0.0001 {
        0.0
    } else if max == r {
        (60.0 * ((g - b) / delta)).rem_euclid(360.0)
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let s = if max <= 0.0 { 0.0 } else { delta / max };
    (h, s, max)
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}
