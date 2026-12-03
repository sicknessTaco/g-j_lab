#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[path = "../gui.rs"]
mod gui;

fn main() -> eframe::Result {
    let credits = match g_j_lab::checksum::check_startup() {
        Ok(credits) => credits,
        Err(rejected) => {
            eprintln!("{rejected}");
            let alert = gui::show_integrity_alert();
            g_j_lab::checksum::report_cleanup(&rejected.finish());
            alert?;
            std::process::exit(78);
        }
    };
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
        Box::new(move |cc| Ok(Box::new(gui::GaussJordanApp::new(cc, credits)))),
    )
}
