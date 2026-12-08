use eframe::egui;

use crate::domain::hypothesis::HypothesisStatus;
use crate::gui::app::UndertraceApp;

impl UndertraceApp {
    pub(in crate::gui) fn show_hypotheses(&mut self, ui: &mut egui::Ui) {
        ui.heading("Hypotheses");

        if let Some(session) = &self.session {
            if session.hypotheses.is_empty() {
                ui.label("No hypotheses created.");
            } else {
                ui.label(format!(
                    "{} hypotheses in this investigation",
                    session.hypotheses.len()
                ));

                ui.separator();

                for hypothesis in &session.hypotheses {
                    ui.group(|ui| {
                        ui.heading(&hypothesis.title);

                        ui.label(format!("ID: {}", hypothesis.id.0));

                        let status = match &hypothesis.status {
                            HypothesisStatus::Open => "Open",
                            HypothesisStatus::Supported => "Supported",
                            HypothesisStatus::Challenged => "Challenged",
                            HypothesisStatus::Rejected => "Rejected",
                            HypothesisStatus::Archived => "Archived",
                        };

                        ui.label(format!("Status: {}", status));

                        ui.add_space(4.0);

                        ui.label(&hypothesis.explanation);

                        ui.add_space(4.0);

                        ui.label(format!(
                            "Evidence references: {}",
                            hypothesis.evidence.len()
                        ));

                        for evidence_id in &hypothesis.evidence {
                            ui.label(format!("• {}", evidence_id.0));
                        }
                    });

                    ui.add_space(6.0);
                }
            }
        } else {
            ui.label("No investigation session loaded.");
        }
    }
}
