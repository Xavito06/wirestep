#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::time::Instant;

use egui_plot::{Line, Plot, PlotPoints};

#[derive(Default)]
pub struct WireStepApp {
    queue_samples: Vec<[f64; 2]>,
    selected_scenario: Option<PathBuf>,
}

impl WireStepApp {
    pub fn window_title(&self) -> String {
        format!("wirestep v{}", wirestep_core::CORE_VERSION)
    }

    pub fn queue_points(&self) -> &[[f64; 2]] {
        &self.queue_samples
    }

    fn render_queue_plot(&self, ui: &mut egui::Ui) {
        let points = PlotPoints::new(self.queue_points().to_vec());
        Plot::new("queue_occupancy").show(ui, |plot_ui| {
            plot_ui.line(Line::new(points).name("Queue"));
        });
    }
}

pub fn scenario_open_dialog() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("TOML Scenario", &["toml"])
}

pub fn frame_elapsed_ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1_000.0
}

impl eframe::App for WireStepApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let frame_start = Instant::now();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(self.window_title());
            ui.label("Phase 1 GUI shell — simulation canvas and inspector land in Phase 4.");

            if ui.button("Open scenario (.toml)").clicked() {
                if let Some(path) = scenario_open_dialog().pick_file() {
                    self.selected_scenario = Some(path);
                }
            }

            if let Some(path) = &self.selected_scenario {
                ui.label(format!("Selected: {}", path.display()));
            }

            self.render_queue_plot(ui);

            ui.separator();
            ui.label(format!(
                "Frame time: {:.3} ms",
                frame_elapsed_ms(frame_start)
            ));
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "wirestep",
        options,
        Box::new(|_cc| Ok(Box::<WireStepApp>::default())),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_default_carries_core_version_and_empty_queue_series() {
        let app = WireStepApp::default();
        assert_eq!(
            app.window_title(),
            format!("wirestep v{}", wirestep_core::CORE_VERSION)
        );
        assert!(app.queue_points().is_empty());
    }

    #[test]
    fn scenario_dialog_builder_accepts_toml_filter() {
        let _dialog = scenario_open_dialog();
    }

    #[test]
    fn frame_budget_timer_uses_std_instant_cleanly() {
        let start = std::time::Instant::now();
        assert!(frame_elapsed_ms(start) >= 0.0);
    }
}
