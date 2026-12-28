#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Native desktop GUI frontend (`eframe`/`egui` 0.29) for the `wirestep` network simulator.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Instant;

use egui_plot::{Line, Plot, PlotPoints};

const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/brand/wirestep-mark-dark-256.png");
const WINDOW_TITLE: &str = concat!("wirestep v", env!("CARGO_PKG_VERSION"));

fn load_app_icon() -> Result<egui::IconData, String> {
    eframe::icon_data::from_png_bytes(APP_ICON_PNG)
        .map_err(|err| format!("failed to decode embedded dark PNG icon: {err}"))
}

fn configure_dark_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.send_viewport_cmd_to(
        egui::ViewportId::ROOT,
        egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark),
    );
}

#[derive(Debug, Default)]
struct WireStepApp {
    queue_samples: Vec<[f64; 2]>,
    selected_scenario: Option<PathBuf>,
    pending_scenario_dialog: Option<Receiver<Option<PathBuf>>>,
    last_error: Option<String>,
}

impl WireStepApp {
    fn queue_points(&self) -> &[[f64; 2]] {
        &self.queue_samples
    }

    fn selected_scenario(&self) -> Option<&Path> {
        self.selected_scenario.as_deref()
    }

    fn is_scenario_dialog_open(&self) -> bool {
        self.pending_scenario_dialog.is_some()
    }

    fn attach_scenario_dialog_receiver(&mut self, rx: Receiver<Option<PathBuf>>) {
        self.pending_scenario_dialog = Some(rx);
    }

    fn poll_scenario_dialog(&mut self) {
        let Some(rx) = &self.pending_scenario_dialog else {
            return;
        };
        match rx.try_recv() {
            Ok(Some(path)) => {
                self.selected_scenario = Some(path);
                self.last_error = None;
                self.pending_scenario_dialog = None;
            }
            Ok(None) | Err(TryRecvError::Disconnected) => {
                self.pending_scenario_dialog = None;
            }
            Err(TryRecvError::Empty) => {}
        }
    }

    fn spawn_scenario_dialog(&mut self, ctx: &egui::Context) {
        if self.is_scenario_dialog_open() {
            return;
        }
        self.last_error = None;
        let (tx, rx) = mpsc::channel();
        let repaint_ctx = ctx.clone();
        match thread::Builder::new()
            .name("wirestep-file-dialog".into())
            .spawn(move || {
                let picked = scenario_open_dialog().pick_file();
                // Receiver is dropped if the app closes while the file dialog is open.
                let _ = tx.send(picked);
                repaint_ctx.request_repaint();
            }) {
            Ok(_) => self.attach_scenario_dialog_receiver(rx),
            Err(err) => {
                self.last_error = Some(format!("Failed to open file dialog: {err}"));
            }
        }
    }

    fn render_shell(&mut self, ctx: &egui::Context) {
        let frame_start = Instant::now();
        self.poll_scenario_dialog();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(WINDOW_TITLE);
            ui.label("Phase 1 GUI shell — simulation canvas and inspector land in Phase 4.");

            let button_label = if self.is_scenario_dialog_open() {
                "Selecting scenario (.toml)..."
            } else {
                "Open scenario (.toml)"
            };
            if ui
                .add_enabled(
                    !self.is_scenario_dialog_open(),
                    egui::Button::new(button_label),
                )
                .clicked()
            {
                self.spawn_scenario_dialog(ctx);
            }

            if let Some(path) = self.selected_scenario() {
                ui.label(format!("Selected: {}", path.display()));
            }
            if let Some(err) = &self.last_error {
                ui.colored_label(egui::Color32::LIGHT_RED, err);
            }

            self.render_queue_plot(ui);

            ui.separator();
            ui.label(format!(
                "Frame time: {:.3} ms",
                frame_elapsed_ms(frame_start)
            ));
        });
    }

    fn render_queue_plot(&self, ui: &mut egui::Ui) {
        let points = PlotPoints::from_iter(self.queue_points().iter().copied());
        Plot::new("queue_occupancy").show(ui, |plot_ui| {
            plot_ui.line(Line::new(points).name("Queue"));
        });
    }
}

fn scenario_open_dialog() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("TOML Scenario", &["toml"])
}

fn frame_elapsed_ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1_000.0
}

impl eframe::App for WireStepApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render_shell(ctx);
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
            WINDOW_TITLE,
            format!("wirestep v{}", wirestep_core::CORE_VERSION)
        );
        assert!(app.queue_points().is_empty());
        assert!(app.last_error.is_none());
    }

    #[test]
    fn disconnected_scenario_dialog_clears_open_state_and_preserves_selection() {
        let mut app = WireStepApp::default();
        let (tx1, rx1) = std::sync::mpsc::channel();
        app.attach_scenario_dialog_receiver(rx1);
        tx1.send(Some(PathBuf::from("scenarios/e1_lan_routers.toml")))
            .expect("send initial path");
        app.poll_scenario_dialog();

        let (tx2, rx2) = std::sync::mpsc::channel();
        app.attach_scenario_dialog_receiver(rx2);
        drop(tx2);
        app.poll_scenario_dialog();

        assert!(!app.is_scenario_dialog_open());
        assert_eq!(
            app.selected_scenario(),
            Some(std::path::Path::new("scenarios/e1_lan_routers.toml"))
        );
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

    #[test]
    fn pending_scenario_dialog_updates_selection_without_blocking_ui() {
        let mut app = WireStepApp::default();
        assert!(!app.is_scenario_dialog_open());
        assert_eq!(app.selected_scenario(), None);

        let (tx, rx) = std::sync::mpsc::channel();
        app.attach_scenario_dialog_receiver(rx);
        assert!(app.is_scenario_dialog_open());

        app.poll_scenario_dialog();
        assert!(app.is_scenario_dialog_open());

        tx.send(Some(PathBuf::from("scenarios/e1_lan_routers.toml")))
            .expect("send selected path");
        app.poll_scenario_dialog();
        assert!(!app.is_scenario_dialog_open());
        assert_eq!(
            app.selected_scenario(),
            Some(std::path::Path::new("scenarios/e1_lan_routers.toml"))
        );
    }

    #[test]
    fn cancelled_scenario_dialog_preserves_previous_selection() {
        let mut app = WireStepApp::default();
        let (tx1, rx1) = std::sync::mpsc::channel();
        app.attach_scenario_dialog_receiver(rx1);
        tx1.send(Some(PathBuf::from("scenarios/e1_lan_routers.toml")))
            .expect("send initial path");
        app.poll_scenario_dialog();

        let (tx2, rx2) = std::sync::mpsc::channel();
        app.attach_scenario_dialog_receiver(rx2);
        tx2.send(None).expect("send cancel");
        app.poll_scenario_dialog();

        assert!(!app.is_scenario_dialog_open());
        assert_eq!(
            app.selected_scenario(),
            Some(std::path::Path::new("scenarios/e1_lan_routers.toml"))
        );
    }

    #[test]
    fn idle_gui_shell_does_not_schedule_continuous_repaints() {
        let mut app = WireStepApp::default();
        let ctx = egui::Context::default();
        let _warmup = ctx.run(egui::RawInput::default(), |ctx| {
            app.render_shell(ctx);
        });
        let idle_frame = ctx.run(egui::RawInput::default(), |ctx| {
            app.render_shell(ctx);
        });
        assert_eq!(
            idle_frame.viewport_output[&egui::ViewportId::ROOT].repaint_delay,
            std::time::Duration::MAX,
            "idle GUI must sleep instead of forcing 60 Hz continuous repaints"
        );
    }
}
