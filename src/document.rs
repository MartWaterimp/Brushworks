//! Document model: layers, blend modes and canvas size.

use std::path::PathBuf;
use std::sync::Arc;

pub const MAX_DIM: u32 = 65535;
pub const MAX_PIXELS: u64 = 1 << 28;

/// Paint.NET's blend mode numbering is part of the .pdn format, so the order of
/// this enum matters: `as i32` must equal the Paint.NET id.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BlendMode {
    Normal = 0,
    Multiply = 1,
    Additive = 2,
    ColorBurn = 3,
    ColorDodge = 4,
    Reflect = 5,
    Glow = 6,
    Overlay = 7,
    Difference = 8,
    Negation = 9,
    Lighten = 10,
    Darken = 11,
    Screen = 12,
    Xor = 13,
}

impl BlendMode {
    pub const ALL: [BlendMode; 14] = [
        BlendMode::Normal,
        BlendMode::Multiply,
        BlendMode::Additive,
        BlendMode::ColorBurn,
        BlendMode::ColorDodge,
        BlendMode::Reflect,
        BlendMode::Glow,
        BlendMode::Overlay,
        BlendMode::Difference,
        BlendMode::Negation,
        BlendMode::Lighten,
        BlendMode::Darken,
        BlendMode::Screen,
        BlendMode::Xor,
    ];

    pub fn label(self) -> &'static str {
        match self {
            BlendMode::Normal => "Normal",
            BlendMode::Multiply => "Multiply",
            BlendMode::Additive => "Additive",
            BlendMode::ColorBurn => "Color Burn",
            BlendMode::ColorDodge => "Color Dodge",
            BlendMode::Reflect => "Reflect",
            BlendMode::Glow => "Glow",
            BlendMode::Overlay => "Overlay",
            BlendMode::Difference => "Difference",
            BlendMode::Negation => "Negation",
            BlendMode::Lighten => "Lighten",
            BlendMode::Darken => "Darken",
            BlendMode::Screen => "Screen",
            BlendMode::Xor => "Xor",
        }
    }

    pub fn to_id(self) -> i32 {
        self as i32
    }

    pub fn from_id(id: i32) -> Option<Self> {
        BlendMode::ALL.iter().copied().find(|m| m.to_id() == id)
    }

    /// Paint.NET 3.x stored an empty `UserBlendOps+<Name>BlendOp` object instead
    /// of the blend mode enum.
    pub fn from_class_name(name: &str) -> Option<Self> {
        let name = name.rsplit(['.', '+']).next().unwrap_or(name);
        for mode in BlendMode::ALL {
            let wanted = if mode == BlendMode::Xor {
                "XorBlendOp".to_string()
            } else {
                format!("{}BlendOp", mode.label().replace(" ", ""))
            };
            if name.eq_ignore_ascii_case(&wanted) {
                return Some(mode);
            }
        }
        None
    }
}

pub fn bytes_for(width: u32, height: u32) -> usize {
    width as usize * height as usize * 4
}

#[derive(Clone, PartialEq)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    /// 0..=255, matching Paint.NET's byte opacity.
    pub opacity: u8,
    pub blend: BlendMode,
    /// Straight (non-premultiplied) RGBA8, row-major, `width * height * 4` bytes.
    pub pixels: Arc<Vec<u8>>,
}

impl Layer {
    pub fn empty(width: u32, height: u32, name: impl Into<String>) -> Self {
        Layer {
            name: name.into(),
            visible: true,
            opacity: 255,
            blend: BlendMode::Normal,
            pixels: Arc::new(vec![0; bytes_for(width, height)]),
        }
    }

    pub fn filled(width: u32, height: u32, name: impl Into<String>, color: [u8; 4]) -> Self {
        let mut layer = Layer::empty(width, height, name);
        let mut data = vec![0u8; bytes_for(width, height)];
        for px in data.chunks_exact_mut(4) {
            px.copy_from_slice(&color);
        }
        layer.pixels = Arc::new(data);
        layer
    }

    pub fn from_rgba(
        width: u32,
        height: u32,
        name: impl Into<String>,
        pixels: Vec<u8>,
    ) -> Result<Self, String> {
        if pixels.len() != bytes_for(width, height) {
            return Err(format!(
                "layer pixel buffer is {} bytes, expected {}",
                pixels.len(),
                bytes_for(width, height)
            ));
        }
        Ok(Layer {
            name: name.into(),
            visible: true,
            opacity: 255,
            blend: BlendMode::Normal,
            pixels: Arc::new(pixels),
        })
    }

    pub fn pixels_mut(&mut self) -> &mut Vec<u8> {
        Arc::make_mut(&mut self.pixels)
    }

    pub fn pixel(&self, width: u32, x: u32, y: u32) -> [u8; 4] {
        let i = (y as usize * width as usize + x as usize) * 4;
        let p = &self.pixels[i..i + 4];
        [p[0], p[1], p[2], p[3]]
    }
}

#[derive(Clone)]
pub struct LayerStack {
    pub width: u32,
    pub height: u32,
    pub layers: Vec<Layer>,
    pub active: usize,
}

impl LayerStack {
    /// A new image with a single opaque white background, like Paint.NET's New dialog.
    pub fn new(width: u32, height: u32) -> Self {
        LayerStack {
            width,
            height,
            layers: vec![Layer::filled(width, height, "Background", [255, 255, 255, 255])],
            active: 0,
        }
    }

    pub fn blank(width: u32, height: u32) -> Self {
        LayerStack {
            width,
            height,
            layers: vec![Layer::empty(width, height, "Layer 1")],
            active: 0,
        }
    }

    pub fn from_layers(
        width: u32,
        height: u32,
        layers: Vec<Layer>,
        active: usize,
    ) -> Result<Self, String> {
        if layers.is_empty() {
            return Err("a document needs at least one layer".into());
        }
        for layer in &layers {
            if layer.pixels.len() != bytes_for(width, height) {
                return Err("layer size does not match the canvas".into());
            }
        }
        let active = active.min(layers.len() - 1);
        Ok(LayerStack {
            width,
            height,
            layers,
            active,
        })
    }

    pub fn ensure_active(&mut self) {
        if self.layers.is_empty() {
            self.layers.push(Layer::empty(self.width, self.height, "Background"));
        }
        if self.active >= self.layers.len() {
            self.active = self.layers.len() - 1;
        }
    }

    pub fn active_layer(&self) -> &Layer {
        &self.layers[self.active.min(self.layers.len().saturating_sub(1))]
    }

    pub fn active_layer_mut(&mut self) -> &mut Layer {
        let idx = self.active.min(self.layers.len().saturating_sub(1));
        &mut self.layers[idx]
    }

    pub fn add_layer(&mut self) -> usize {
        let n = self.layers.len() + 1;
        let name = format!("Layer {n}");
        let layer = Layer::empty(self.width, self.height, name);
        let at = (self.active + 1).min(self.layers.len());
        self.layers.insert(at, layer);
        self.active = at;
        at
    }

    pub fn duplicate_layer(&mut self) -> usize {
        let at = self.active + 1;
        let mut copy = self.layers[self.active].clone();
        copy.name = format!("{} copy", copy.name);
        self.layers.insert(at, copy);
        self.active = at;
        at
    }

    pub fn delete_layer(&mut self) {
        if self.layers.len() > 1 {
            self.layers.remove(self.active);
            if self.active >= self.layers.len() {
                self.active = self.layers.len() - 1;
            }
        } else {
            let (w, h) = (self.width, self.height);
            self.layers[0] = Layer::empty(w, h, "Background");
        }
    }

    pub fn move_layer_up(&mut self) {
        if self.active + 1 < self.layers.len() {
            self.layers.swap(self.active, self.active + 1);
            self.active += 1;
        }
    }

    pub fn move_layer_down(&mut self) {
        if self.active > 0 {
            self.layers.swap(self.active, self.active - 1);
            self.active -= 1;
        }
    }
}

#[derive(Clone)]
pub struct Document {
    pub stack: LayerStack,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub dpi: f32,
}

impl Document {
    pub fn new(width: u32, height: u32) -> Self {
        Document {
            stack: LayerStack::new(width, height),
            path: None,
            dirty: false,
            dpi: 96.0,
        }
    }

    pub fn from_stack(stack: LayerStack) -> Self {
        Document {
            stack,
            path: None,
            dirty: false,
            dpi: 96.0,
        }
    }

    pub fn title(&self) -> String {
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Untitled".to_string());
        let mark = if self.dirty { " •" } else { "" };
        format!("{name}{mark} — Brushworks")
    }
}
