//! macOS-flavoured theme: SF system font, system accent blue, translucent-looking
//! panel surfaces and rounded controls, while the panel *layout* stays Paint.NET's.

use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, TextStyle};

#[derive(Clone, Copy)]
pub struct Skin {
    pub dark: bool,
    pub window_bg: Color32,
    pub panel: Color32,
    pub panel_alt: Color32,
    pub header: Color32,
    pub field: Color32,
    pub stroke: Color32,
    pub stroke_strong: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub accent: Color32,
    pub button: Color32,
    pub button_hover: Color32,
    pub button_active: Color32,
    pub canvas_bg: Color32,
    pub ruler: Color32,
    pub selection: Color32,
}

pub fn skin(dark: bool) -> Skin {
    if dark {
        Skin {
            dark,
            window_bg: Color32::from_rgb(24, 24, 26),
            panel: Color32::from_rgb(40, 40, 43),
            panel_alt: Color32::from_rgb(48, 48, 52),
            header: Color32::from_rgb(35, 35, 38),
            field: Color32::from_rgb(24, 24, 26),
            stroke: Color32::from_rgba_unmultiplied(255, 255, 255, 22),
            stroke_strong: Color32::from_rgba_unmultiplied(255, 255, 255, 40),
            text: Color32::from_rgb(237, 237, 240),
            text_dim: Color32::from_rgb(150, 150, 156),
            accent: Color32::from_rgb(10, 132, 255),
            button: Color32::from_rgb(58, 58, 62),
            button_hover: Color32::from_rgb(70, 70, 75),
            button_active: Color32::from_rgb(84, 84, 90),
            canvas_bg: Color32::from_rgb(30, 30, 33),
            ruler: Color32::from_rgb(38, 38, 41),
            selection: Color32::from_rgba_unmultiplied(10, 132, 255, 90),
        }
    } else {
        Skin {
            dark,
            window_bg: Color32::from_rgb(228, 228, 230),
            panel: Color32::from_rgb(242, 242, 244),
            panel_alt: Color32::from_rgb(250, 250, 251),
            header: Color32::from_rgb(232, 232, 234),
            field: Color32::from_rgb(255, 255, 255),
            stroke: Color32::from_rgba_unmultiplied(0, 0, 0, 26),
            stroke_strong: Color32::from_rgba_unmultiplied(0, 0, 0, 46),
            text: Color32::from_rgb(29, 29, 31),
            text_dim: Color32::from_rgb(110, 110, 115),
            accent: Color32::from_rgb(0, 122, 255),
            button: Color32::from_rgb(252, 252, 253),
            button_hover: Color32::from_rgb(246, 246, 248),
            button_active: Color32::from_rgb(226, 226, 229),
            canvas_bg: Color32::from_rgb(150, 150, 152),
            ruler: Color32::from_rgb(238, 238, 240),
            selection: Color32::from_rgba_unmultiplied(0, 122, 255, 90),
        }
    }
}

/// Use the macOS system font when one is available, so the app reads as native.
pub fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/SFNSDisplay.ttf",
        "/System/Library/Fonts/SFNSRounded.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/Library/Fonts/Arial.ttf",
    ];
    let mut fonts = egui::FontDefinitions::default();
    let mut installed = false;
    for path in candidates {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        // Validate with the same parser egui uses; a bad font file must not crash us.
        if ab_glyph::FontArc::try_from_vec(bytes.clone()).is_err() {
            continue;
        }
        fonts.font_data.insert(
            "system".to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(bytes)),
        );
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "system".to_owned());
        installed = true;
        break;
    }
    if installed {
        ctx.set_fonts(fonts);
    }
}

pub fn apply(ctx: &egui::Context, dark: bool) {
    let skin = skin(dark);
    let mut style = (*ctx.style()).clone();

    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.dark_mode = dark;
    visuals.panel_fill = skin.panel;
    visuals.window_fill = skin.window_bg;
    visuals.extreme_bg_color = skin.field;
    visuals.faint_bg_color = skin.panel_alt;
    visuals.window_stroke = Stroke::new(1.0, skin.stroke);
    visuals.override_text_color = Some(skin.text);
    visuals.hyperlink_color = skin.accent;
    visuals.selection.bg_fill = skin.selection;
    visuals.selection.stroke = Stroke::new(1.0, skin.accent);

    visuals.widgets.noninteractive.bg_fill = skin.panel;
    visuals.widgets.noninteractive.weak_bg_fill = skin.panel;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, skin.stroke);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, skin.text);

    visuals.widgets.inactive.bg_fill = skin.button;
    visuals.widgets.inactive.weak_bg_fill = skin.button;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, skin.stroke);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, skin.text);

    visuals.widgets.hovered.bg_fill = skin.button_hover;
    visuals.widgets.hovered.weak_bg_fill = skin.button_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, skin.stroke_strong);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, skin.text);

    visuals.widgets.active.bg_fill = skin.button_active;
    visuals.widgets.active.weak_bg_fill = skin.button_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, skin.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, skin.text);

    visuals.widgets.open.bg_fill = skin.button_active;
    visuals.widgets.open.weak_bg_fill = skin.button_active;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, skin.stroke_strong);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, skin.text);

    style.visuals = visuals;

    style.spacing.item_spacing = egui::vec2(6.0, 5.0);
    style.spacing.button_padding = egui::vec2(9.0, 4.0);
    style.spacing.interact_size = egui::vec2(32.0, 22.0);
    style.spacing.slider_width = 130.0;
    style.spacing.menu_margin = egui::Margin::same(6);
    style.spacing.window_margin = egui::Margin::same(10);

    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(15.0, FontFamily::Proportional),
    );
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(12.5, FontFamily::Proportional));
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(12.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(11.0, FontFamily::Proportional),
    );

    ctx.set_style(style);
}

/// Paint.NET's panel caption: a short strip naming the panel, with a hairline
/// underneath. Used for Tools, Colors and Layers.
pub fn panel_title(ui: &mut egui::Ui, skin: Skin, title: &str) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 23.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, skin.header);
    painter.text(
        egui::Pos2::new(rect.left() + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(11.5),
        skin.text,
    );
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        egui::Stroke::new(1.0, skin.stroke_strong),
    );
}

/// A bordered window inside a dock column, like Paint.NET's Tools, Colors and
/// Layers windows. The column backdrop shows around the window.
pub fn dock_window<R>(
    ui: &mut egui::Ui,
    skin: Skin,
    width: f32,
    height: Option<f32>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let mut out = None;
    egui::Frame::NONE
        .fill(skin.panel)
        .stroke(egui::Stroke::new(1.0, skin.stroke_strong))
        .outer_margin(egui::Margin {
            left: 5,
            right: 0,
            top: 0,
            bottom: 0,
        })
        .inner_margin(egui::Margin::same(0))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.set_max_width(width);
            if let Some(height) = height {
                ui.set_height(height);
                ui.set_max_height(height);
            }
            out = Some(add(ui));
        });
    ui.add_space(5.0);
    out.expect("dock_window content ran")
}

/// Panel caption with a close box on the right, as Paint.NET's utility windows
/// have. Returns true when the close box was clicked.
pub fn panel_title_closable(ui: &mut egui::Ui, skin: Skin, title: &str) -> bool {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 23.0), egui::Sense::hover());
    let button = egui::Rect::from_center_size(
        egui::Pos2::new(rect.right() - 13.0, rect.center().y),
        egui::vec2(18.0, 17.0),
    );
    let response = ui.interact(button, ui.id().with("panel_close"), egui::Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, skin.header);
    painter.text(
        egui::Pos2::new(rect.left() + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(11.5),
        skin.text,
    );
    if response.hovered() {
        painter.rect_filled(button, 3.0, skin.button_hover);
    }
    let color = if response.hovered() {
        skin.text
    } else {
        skin.text_dim
    };
    let c = button.center();
    let arm = 3.5;
    painter.line_segment(
        [
            egui::Pos2::new(c.x - arm, c.y - arm),
            egui::Pos2::new(c.x + arm, c.y + arm),
        ],
        egui::Stroke::new(1.3, color),
    );
    painter.line_segment(
        [
            egui::Pos2::new(c.x + arm, c.y - arm),
            egui::Pos2::new(c.x - arm, c.y + arm),
        ],
        egui::Stroke::new(1.3, color),
    );
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        egui::Stroke::new(1.0, skin.stroke_strong),
    );
    response.clicked()
}

/// Horizontal hairline under a top panel (menu bar, tool options).
pub fn panel_edge_h(ui: &egui::Ui, rect: egui::Rect, skin: Skin) {
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        egui::Stroke::new(1.0, skin.stroke_strong),
    );
}

/// Vertical hairline that separates a docked panel from the canvas.
pub fn panel_edge(ui: &egui::Ui, rect: egui::Rect, skin: Skin, at_left: bool) {
    let x = if at_left { rect.left() + 0.5 } else { rect.right() - 0.5 };
    ui.painter()
        .vline(x, rect.y_range(), egui::Stroke::new(1.0, skin.stroke_strong));
}

/// Small helper used by panels for the standard header strip.
#[allow(dead_code)]
pub fn header_frame(skin: Skin) -> egui::Frame {
    egui::Frame::NONE
        .fill(skin.header)
        .inner_margin(egui::Margin::symmetric(8, 4))
}

pub fn panel_frame(skin: Skin) -> egui::Frame {
    egui::Frame::NONE
        .fill(skin.panel)
        .inner_margin(egui::Margin::same(8))
}
