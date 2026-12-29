// Hide the console window in Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
#[cfg(test)]
mod build_version;
mod control;
mod log;
mod midi;
mod playback;
mod render;
mod sync;
mod synth;
mod theme;
mod version;
mod wake;
mod widgets;

use std::path::PathBuf;

// The pure modules live in the core crate; this keeps their `crate::name` paths working here.
use roll_model_core::{
    analysis, clock, config, controller, controller_layout, cues, drums, export, html_export, import, notation, practice, practice_tempo,
    progress, rudiments, score, trigger, units,
};

fn main() -> eframe::Result<()> {
    // Optional: a MusicXML file to open on start-up.
    let initial = std::env::args_os().nth(1).map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(format!("Roll Model {}", version::VERSION))
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([760.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native("Roll Model", options, Box::new(move |cc| Ok(Box::new(app::DrumApp::new(cc, initial)))))
}
