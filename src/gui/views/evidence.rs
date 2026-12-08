use eframe::egui;

use crate::gui::app::UndertraceApp;

impl UndertraceApp {
    pub(in crate::gui) fn show_evidence(&mut self, ui: &mut egui::Ui) {
        ui.heading("Evidence");

        if let Some(session) = &self.session {
            if session.evidence.is_empty() {
                ui.label("No evidence recorded.");
            } else {
                ui.label(format!(
                    "{} evidence entries in this investigation",
                    session.evidence.len()
                ));

                ui.separator();

                for evidence in &session.evidence {
                    ui.group(|ui| {
                        ui.heading("Evidence Entry");

                        ui.label(format!("ID: {}", evidence.id.0));

                        ui.label(format!(
                            "Observation: {}",
                            evidence.observation_id.0
                        ));

                        if let Some(interpretation) = &evidence.interpretation {
                            ui.add_space(4.0);
                            ui.label("Interpretation:");
                            ui.label(interpretation);
                        } else {
                            ui.label("No interpretation provided.");
                        }

                        let linked_hypotheses: Vec<_> = session
                            .hypotheses
                            .iter()
                            .filter(|hypothesis| {
                                hypothesis.evidence.contains(&evidence.id)
                            })
                            .collect();

                        ui.add_space(4.0);

                        ui.label(format!(
                            "Linked hypotheses: {}",
                            linked_hypotheses.len()
                        ));

                        for hypothesis in linked_hypotheses {
                            ui.label(format!("• {}", hypothesis.title));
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
