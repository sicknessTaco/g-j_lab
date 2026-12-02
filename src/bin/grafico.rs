#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[path = "../gui.rs"]
mod gui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 820.0])
            .with_min_inner_size([620.0, 500.0]),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Matrix Lab · Gauss-Jordan",
        options,
        Box::new(|cc| Ok(Box::new(gui::GaussJordanApp::new(cc)))),
    )
}
