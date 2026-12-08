#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::time::Instant;

use egui_plot::{Line, Plot, PlotPoints};

const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/brand/wirestep-mark-dark-256.png");

pub fn load_app_icon() -> Result<egui::IconData, String> {
    eframe::icon_data::from_png_bytes(APP_ICON_PNG)
        .map_err(|err| format!("failed to decode embedded dark PNG icon: {err}"))
}

pub fn configure_dark_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.send_viewport_cmd_to(
        egui::ViewportId::ROOT,
        egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark),
    );
}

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
    let icon = load_app_icon().map_err(|err| eframe::Error::AppCreation(err.into()))?;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_icon(icon),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        "wirestep",
        options,
        Box::new(|cc| {
            configure_dark_theme(&cc.egui_ctx);
            Ok(Box::<WireStepApp>::default())
        }),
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

    #[test]
    fn embedded_app_icon_decodes_as_256x256_transparent_rgba() {
        let icon = load_app_icon().expect("embedded PNG icon should decode cleanly");
        assert_eq!(icon.width, 256);
        assert_eq!(icon.height, 256);
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
        assert_eq!(icon.rgba[3], 0, "top-left corner must be transparent");

        let (pixels, remainder) = icon.rgba.as_chunks::<4>();
        assert!(remainder.is_empty());
        assert!(
            pixels.iter().any(|px| px[3] > 0),
            "icon must contain visible non-transparent pixels"
        );
    }

    #[test]
    fn dark_theme_lock_ignores_light_system_theme_and_sets_window_chrome_dark() {
        let ctx = egui::Context::default();
        configure_dark_theme(&ctx);

        let light_os_input = egui::RawInput {
            system_theme: Some(egui::Theme::Light),
            ..egui::RawInput::default()
        };
        let first_frame = ctx.run(light_os_input.clone(), |ctx| {
            assert_eq!(ctx.theme(), egui::Theme::Dark);
        });
        assert_eq!(
            first_frame.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .as_slice(),
            [egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark)].as_slice()
        );

        let second_frame = ctx.run(light_os_input, |ctx| {
            assert_eq!(ctx.theme(), egui::Theme::Dark);
        });
        assert!(second_frame.viewport_output[&egui::ViewportId::ROOT]
            .commands
            .is_empty());
    }
}
