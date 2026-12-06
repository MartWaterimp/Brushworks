//! Brushworks entry point.

use brushworks::app::BrushworksApp;
use brushworks::document::LayerStack;
use brushworks::formats;
use std::path::Path;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--build-info" || a == "-V") {
        println!("{}", brushworks::version::long_line());
        return Ok(());
    }

    if let Some(pos) = args.iter().position(|a| a == "--import-info") {
        match args.get(pos + 1) {
            Some(path) => return import_info(Path::new(path)),
            None => {
                eprintln!("usage: brushworks --import-info <file>");
                std::process::exit(2);
            }
        }
    }

    if args.iter().any(|a| a == "--self-test") {
        std::process::exit(self_test());
    }

    // `--screenshot out.png [document]` renders one frame headlessly and quits.
    let mut shot: Option<std::path::PathBuf> = None;
    let mut open: Option<std::path::PathBuf> = None;
    if let Some(pos) = args.iter().position(|a| a == "--screenshot") {
        match args.get(pos + 1) {
            Some(path) => {
                shot = Some(std::path::PathBuf::from(path));
                if let Some(doc) = args.get(pos + 2) {
                    open = Some(std::path::PathBuf::from(doc));
                }
            }
            None => {
                eprintln!("usage: brushworks --screenshot <out.png> [document]");
                std::process::exit(2);
            }
        }
    } else if let Some(doc) = args.iter().skip(1).find(|a| !a.starts_with('-')) {
        open = Some(std::path::PathBuf::from(doc));
    }

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([1480.0, 940.0])
        .with_min_inner_size([980.0, 640.0])
        .with_title("Brushworks");
    if let Some(icon) = app_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Brushworks",
        options,
        Box::new(move |cc| {
            let mut app = BrushworksApp::new(cc);
            if let Some(path) = open.clone() {
                app.open_path(path);
            }
            // BW_SHOT_DEMO makes a couple of edits first, so a capture can show
            // panels that are empty on a fresh document (History, chiefly).
            if std::env::var("BW_SHOT_DEMO").is_ok() {
                app.cmd(&cc.egui_ctx, brushworks::app::Cmd::AddLayer);
                app.cmd(&cc.egui_ctx, brushworks::app::Cmd::DuplicateLayer);
                app.cmd(&cc.egui_ctx, brushworks::app::Cmd::SelectAll);
                app.cmd(&cc.egui_ctx, brushworks::app::Cmd::AddLayer);
            }
            // The start screen is on by default; captures opt into it or into the
            // settings window so a plain screenshot shows the editor.
            app.welcome = std::env::var("BW_SHOT_WELCOME").is_ok();
            if std::env::var("BW_SHOT_SETTINGS").is_ok() {
                app.welcome = false;
                app.settings_open = true;
            }
            if std::env::var("BW_SHOT_FLOAT").is_ok() {
                app.welcome = false;
                app.float_panel(brushworks::app::DockPanel::Colors, eframe::egui::pos2(360.0, 150.0));
            }
            app.shot_path = shot.clone();
            Ok(Box::new(app))
        }),
    )
}

fn app_icon() -> Option<eframe::egui::IconData> {
    let bytes = include_bytes!("../assets/appicon.png");
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = image.dimensions();
    Some(eframe::egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    })
}

fn import_info(path: &Path) -> eframe::Result<()> {
    match formats::load(path) {
        Ok(loaded) => {
            println!("{}", path.display());
            println!(
                "  format: {:?}   size: {} × {}   dpi: {}",
                loaded.kind, loaded.stack.width, loaded.stack.height, loaded.dpi
            );
            for (i, layer) in loaded.stack.layers.iter().enumerate() {
                let non_transparent = layer
                    .pixels
                    .chunks_exact(4)
                    .filter(|p| p[3] > 0)
                    .count();
                println!(
                    "  layer {i}: \"{}\" visible={} opacity={} blend={:?} opaque_px={}",
                    layer.name,
                    layer.visible,
                    layer.opacity,
                    layer.blend,
                    non_transparent
                );
            }
            for warning in loaded.warnings {
                println!("  warning: {warning}");
            }
            Ok(())
        }
        Err(e) => {
            eprintln!("could not read {}: {e}", path.display());
            std::process::exit(1);
        }
    }
}

/// Headless smoke test of the model and the project format.
fn self_test() -> i32 {
    use brushworks::document::Layer;

    let temp = std::env::temp_dir().join("brushworks-self-test.bwp");
    let mut failures = 0;

    let mut stack = LayerStack::new(64, 48);
    stack.add_layer();
    stack.layers[1].name = "Ink".into();
    stack.layers[1].pixels_mut()[0..4].copy_from_slice(&[12, 34, 56, 255]);
    stack.layers[1].blend = brushworks::document::BlendMode::Multiply;
    stack.layers[1].opacity = 180;

    match formats::save_project(&temp, &stack, 96.0) {
        Ok(()) => match formats::load(&temp) {
            Ok(loaded) => {
                let ok = loaded.stack.width == 64
                    && loaded.stack.height == 48
                    && loaded.stack.layers.len() == 2
                    && loaded.stack.layers[1].name == "Ink"
                    && loaded.stack.layers[1].blend == brushworks::document::BlendMode::Multiply
                    && loaded.stack.layers[1].opacity == 180
                    && loaded.stack.layers[1].pixels[0..4] == [12, 34, 56, 255];
                report("project round trip", ok, &mut failures);
            }
            Err(e) => {
                println!("FAIL project reload: {e}");
                failures += 1;
            }
        },
        Err(e) => {
            println!("FAIL project save: {e}");
            failures += 1;
        }
    }
    let _ = std::fs::remove_file(&temp);

    // Blend maths
    let mut bottom = Layer::filled(2, 2, "a", [255, 0, 0, 255]);
    let mut base = LayerStack::blank(2, 2);
    base.layers[0] = bottom.clone();
    bottom.pixels_mut().fill(255);
    base.layers.push(Layer::filled(2, 2, "b", [0, 0, 255, 255]));
    let flat = brushworks::blend::composite(&base);
    report(
        "layer compositing",
        flat[0..4] == [0, 0, 255, 255],
        &mut failures,
    );

    // Painting
    let mut canvas = vec![0u8; 32 * 32 * 4];
    brushworks::paint::stamp(
        &mut canvas,
        32,
        32,
        16.0,
        16.0,
        5.0,
        0.8,
        [255, 255, 255, 255],
        1.0,
        None,
        false,
        true,
    );
    let center = (16 * 32 + 16) * 4;
    report(
        "painting kernel",
        canvas[center + 3] == 255,
        &mut failures,
    );

    println!();
    if failures == 0 {
        println!(
            "all self-tests passed — {}",
            brushworks::version::long_line()
        );
        0
    } else {
        println!("{failures} self-test(s) failed");
        1
    }
}

fn report(name: &str, ok: bool, failures: &mut i32) {
    if ok {
        println!("PASS {name}");
    } else {
        println!("FAIL {name}");
        *failures += 1;
    }
}
