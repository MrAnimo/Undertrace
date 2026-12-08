use eframe::egui;

use crate::gui::app::UndertraceApp;

impl UndertraceApp {
    pub(in crate::gui) fn show_overview(&mut self, ui: &mut egui::Ui) {
        ui.heading("Investigation Overview");

        if let Some(session) = &self.session {
            ui.label(format!("Session: {}", session.name));

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Artifacts");
                ui.label(session.artifacts.len().to_string());
            });

            ui.horizontal(|ui| {
                ui.label("Observations");
                ui.label(session.observations.len().to_string());
            });

            ui.horizontal(|ui| {
                ui.label("Hypotheses");
                ui.label(session.hypotheses.len().to_string());
            });

            ui.horizontal(|ui| {
                ui.label("Evidence");
                ui.label(session.evidence.len().to_string());
            });
        } else {
            ui.label("No investigation session loaded.");
        }
    }
}
