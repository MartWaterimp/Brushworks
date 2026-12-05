//! Tools, mirroring Paint.NET's tool palette.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    RectSelect,
    LassoSelect,
    EllipseSelect,
    MagicWand,
    MovePixels,
    MoveSelection,
    Zoom,
    Pan,
    Bucket,
    Gradient,
    Brush,
    Eraser,
    Pencil,
    ColorPicker,
    CloneStamp,
    Recolor,
    Text,
    Line,
    Rectangle,
    Ellipse,
    FreeformShape,
}

impl Tool {
    /// Two-column palette, in Paint.NET's order.
    pub const PALETTE: [[Tool; 2]; 11] = [
        [Tool::RectSelect, Tool::LassoSelect],
        [Tool::EllipseSelect, Tool::MagicWand],
        [Tool::MovePixels, Tool::MoveSelection],
        [Tool::Zoom, Tool::Pan],
        [Tool::Bucket, Tool::Gradient],
        [Tool::Brush, Tool::Eraser],
        [Tool::Pencil, Tool::ColorPicker],
        [Tool::CloneStamp, Tool::Recolor],
        [Tool::Text, Tool::Line],
        [Tool::Rectangle, Tool::Ellipse],
        [Tool::FreeformShape, Tool::FreeformShape],
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tool::RectSelect => "Rectangle Select",
            Tool::LassoSelect => "Lasso Select",
            Tool::EllipseSelect => "Ellipse Select",
            Tool::MagicWand => "Magic Wand",
            Tool::MovePixels => "Move Selected Pixels",
            Tool::MoveSelection => "Move Selection",
            Tool::Zoom => "Zoom",
            Tool::Pan => "Pan",
            Tool::Bucket => "Paint Bucket",
            Tool::Gradient => "Gradient",
            Tool::Brush => "Paintbrush",
            Tool::Eraser => "Eraser",
            Tool::Pencil => "Pencil",
            Tool::ColorPicker => "Color Picker",
            Tool::CloneStamp => "Clone Stamp",
            Tool::Recolor => "Recolor",
            Tool::Text => "Text",
            Tool::Line => "Line / Curve",
            Tool::Rectangle => "Rectangle",
            Tool::Ellipse => "Ellipse",
            Tool::FreeformShape => "Freeform Shape",
        }
    }

    pub fn shortcut(self) -> Option<char> {
        Some(match self {
            Tool::RectSelect => 'S',
            Tool::LassoSelect => 'S',
            Tool::EllipseSelect => 'S',
            Tool::MagicWand => 'W',
            Tool::MovePixels => 'M',
            Tool::MoveSelection => 'M',
            Tool::Zoom => 'Z',
            Tool::Pan => 'H',
            Tool::Bucket => 'F',
            Tool::Gradient => 'G',
            Tool::Brush => 'B',
            Tool::Eraser => 'E',
            Tool::Pencil => 'P',
            Tool::ColorPicker => 'K',
            Tool::CloneStamp => 'L',
            Tool::Recolor => 'R',
            Tool::Text => 'T',
            Tool::Line => 'O',
            Tool::Rectangle => 'O',
            Tool::Ellipse => 'O',
            Tool::FreeformShape => 'O',
        })
    }

    /// Tools that are wired up in v0.1 beta.
    pub fn available(self) -> bool {
        !matches!(self, Tool::Recolor | Tool::Text | Tool::FreeformShape)
    }

    pub fn hint(self) -> &'static str {
        match self {
            Tool::RectSelect => "Drag to select a rectangle",
            Tool::LassoSelect => "Drag to draw a freehand selection",
            Tool::EllipseSelect => "Drag to select an ellipse",
            Tool::MagicWand => "Click to select a colour region",
            Tool::MovePixels => "Drag to move the active layer's pixels",
            Tool::MoveSelection => "Drag to move the selection outline",
            Tool::Zoom => "Click to zoom in, Option-click to zoom out",
            Tool::Pan => "Drag to pan the canvas",
            Tool::Bucket => "Click to fill an area with the primary colour",
            Tool::Gradient => "Drag to draw a gradient",
            Tool::Brush => "Drag to paint with the primary colour",
            Tool::Eraser => "Drag to erase the active layer",
            Tool::Pencil => "Drag to draw hard 1-pixel lines",
            Tool::ColorPicker => "Click to sample a colour",
            Tool::CloneStamp => "Option-click to set the source, then drag to clone",
            Tool::Recolor => "Not in this beta",
            Tool::Text => "Not in this beta",
            Tool::Line => "Drag to draw a line",
            Tool::Rectangle => "Drag to draw a rectangle",
            Tool::Ellipse => "Drag to draw an ellipse",
            Tool::FreeformShape => "Not in this beta",
        }
    }

    pub fn uses_brush_size(self) -> bool {
        matches!(
            self,
            Tool::Brush
                | Tool::Eraser
                | Tool::Pencil
                | Tool::CloneStamp
                | Tool::Line
                | Tool::Rectangle
                | Tool::Ellipse
        )
    }

    pub fn uses_tolerance(self) -> bool {
        matches!(self, Tool::Bucket | Tool::MagicWand)
    }

    pub fn is_shape(self) -> bool {
        matches!(self, Tool::Line | Tool::Rectangle | Tool::Ellipse)
    }

    pub fn is_selection(self) -> bool {
        matches!(
            self,
            Tool::RectSelect | Tool::EllipseSelect | Tool::LassoSelect | Tool::MagicWand
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FillStyle {
    Outline,
    Filled,
    OutlineAndFill,
}

impl FillStyle {
    pub const ALL: [FillStyle; 3] = [
        FillStyle::Outline,
        FillStyle::Filled,
        FillStyle::OutlineAndFill,
    ];
    pub fn label(self) -> &'static str {
        match self {
            FillStyle::Outline => "Outline",
            FillStyle::Filled => "Filled",
            FillStyle::OutlineAndFill => "Outline & Fill",
        }
    }
    pub fn fills(self) -> bool {
        matches!(self, FillStyle::Filled | FillStyle::OutlineAndFill)
    }
    pub fn outlines(self) -> bool {
        matches!(self, FillStyle::Outline | FillStyle::OutlineAndFill)
    }
}

#[derive(Clone, Copy)]
pub struct ToolOptions {
    pub size: f32,
    pub hardness: f32,
    pub tolerance: u8,
    pub antialias: bool,
    pub fill: FillStyle,
    pub sample_merged: bool,
    pub gradient_transparent: bool,
}

impl Default for ToolOptions {
    fn default() -> Self {
        ToolOptions {
            size: 12.0,
            hardness: 0.7,
            tolerance: 50,
            antialias: true,
            fill: FillStyle::Outline,
            sample_merged: true,
            gradient_transparent: false,
        }
    }
}
