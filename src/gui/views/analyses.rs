use eframe::egui;

use crate::domain::analysis::{AnalysisMode, AnalysisStatus};
use crate::gui::app::UndertraceApp;

impl UndertraceApp {
    pub(in crate::gui) fn show_analyses(&mut self, ui: &mut egui::Ui) {
        ui.heading("Analyses");
        ui.separator();

        let mut analysis_error = None;
        let mut analysis_to_remove = None;
        let mut analysis_to_open = None;

        let artifacts = self
            .session
            .as_ref()
            .map(|session| session.artifacts.clone())
            .unwrap_or_default();

        let analyses = self
            .session
            .as_ref()
            .map(|session| session.analyses.clone())
            .unwrap_or_default();

        if self.session.is_none() {
            ui.label("No investigation session loaded.");
            return;
        }

        ui.heading("Create Analysis");

        ui.label("Analysis Mode");
        ui.label("Static");

        ui.label("Artifact");

        let selected_artifact_name = self
            .selected_artifact_for_analysis
            .and_then(|id| {
                artifacts
                    .iter()
                    .find(|artifact| artifact.id == id)
                    .map(|artifact| artifact.name.as_str())
            })
            .unwrap_or("Select an artifact...");

        egui::ComboBox::from_id_salt("analysis_artifact_selector")
            .selected_text(selected_artifact_name)
            .show_ui(ui, |ui| {
                for artifact in &artifacts {
                    ui.selectable_value(
                        &mut self.selected_artifact_for_analysis,
                        Some(artifact.id),
                        &artifact.name,
                    );
                }
            });

        if ui.button("Create Static Analysis").clicked() {
            if let Some(artifact_id) = self.selected_artifact_for_analysis {
                if let Some(session) = &mut self.session {
                    if let Err(error) = session.add_analysis(
                        AnalysisMode::Static,
                        Some(artifact_id),
                        None,
                    ) {
                        analysis_error = Some(error.to_string());
                    }
                }
            } else {
                analysis_error =
                    Some("Select an artifact before creating an analysis.".to_string());
            }
        }

        ui.separator();
        ui.heading("Registered Analyses");

        if analyses.is_empty() {
            ui.label("No analyses registered.");
        } else {
            ui.label(format!(
                "{} analyses in this investigation",
                analyses.len()
            ));

            for analysis in &analyses {
                ui.group(|ui| {
                    ui.heading(format!("{:?} Analysis", analysis.mode));

                    ui.label(format!("ID: {}", analysis.id.0));
                    ui.label(format!("Mode: {:?}", analysis.mode));
                    ui.label("Status");

                    let mut selected_status = analysis.status;

                    egui::ComboBox::from_id_salt(("analysis_status", analysis.id))
                        .selected_text(format!("{:?}", selected_status))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut selected_status,
                                AnalysisStatus::Pending,
                                "Pending",
                            );

                            ui.selectable_value(
                                &mut selected_status,
                                AnalysisStatus::Running,
                                "Running",
                            );

                            ui.selectable_value(
                                &mut selected_status,
                                AnalysisStatus::Completed,
                                "Completed",
                            );

                            ui.selectable_value(
                                &mut selected_status,
                                AnalysisStatus::Failed,
                                "Failed",
                            );

                            ui.selectable_value(
                                &mut selected_status,
                                AnalysisStatus::Cancelled,
                                "Cancelled",
                            );
                        });

                    if selected_status != analysis.status {
                        if let Some(session) = &mut self.session {
                            if let Err(error) = session.set_analysis_status(
                                analysis.id,
                                selected_status,
                            ) {
                                analysis_error = Some(error.to_string());
                            }
                        }
                    }

                    ui.separator();
                    ui.label("Associated Artifact");

                    if let Some(artifact_id) = analysis.artifact_id {
                        if let Some(artifact) = artifacts
                            .iter()
                            .find(|artifact| artifact.id == artifact_id)
                        {
                            ui.label(&artifact.name);
                            ui.label(format!(
                                "Path: {}",
                                artifact.path.display()
                            ));
                        } else {
                            ui.label("Referenced artifact not found.");
                        }
                    } else {
                        ui.label("No artifact associated.");
                    }

                    ui.separator();

                    if analysis.artifact_id.is_some() {
                        if ui.button("Open with Radare2").clicked() {
                            analysis_to_open = Some(analysis.id);
                        }
                    }

                    ui.separator();

                    if ui.button("Delete Analysis").clicked() {
                        analysis_to_remove = Some(analysis.id);
                    }
                });

                ui.add_space(6.0);
            }
        }

        if let Some(analysis_id) = analysis_to_open {
            let analysis_data = self
                .session
                .as_ref()
                .and_then(|session| {
                    session
                        .analyses
                        .iter()
                        .find(|analysis| analysis.id == analysis_id)
                        .cloned()
                });

            let artifact = self
                .session
                .as_ref()
                .and_then(|session| {
                    let artifact_id = session
                        .analyses
                        .iter()
                        .find(|analysis| analysis.id == analysis_id)?
                        .artifact_id?;

                    session
                        .artifacts
                        .iter()
                        .find(|artifact| artifact.id == artifact_id)
                        .cloned()
                });

            match (analysis_data, artifact) {
                (Some(analysis), Some(artifact)) => {
                    match self.radare2_manager.open_session(
                        &analysis,
                        artifact,
                    ) {
                        Ok(()) => {
                            self.active_radare2_analysis = Some(analysis_id);
                            self.selected_view =
                                crate::gui::app::View::Radare2;
                        }

                        Err(error) => {
                            analysis_error = Some(error.to_string());
                        }
                    }
                }

                _ => {
                    analysis_error = Some(
                        "Unable to find the analysis or its associated artifact."
                            .to_string(),
                    );
                }
            }
        }

        if let Some(analysis_id) = analysis_to_remove {
            let close_result =
                if self.radare2_manager.has_session(analysis_id) {
                    self.radare2_manager.close_session(analysis_id)
                } else {
                    Ok(())
                };

            match close_result {
                Ok(()) => {
                    let remove_result = self
                        .session
                        .as_mut()
                        .map(|session| session.remove_analysis(analysis_id));

                    match remove_result {
                        Some(Ok(())) => {
                            self.radare2_console.remove(&analysis_id);

                            if self.active_radare2_analysis == Some(analysis_id) {
                                self.active_radare2_analysis = None;
                            }
                        }

                        Some(Err(error)) => {
                            analysis_error = Some(error.to_string());
                        }

                        None => {
                            analysis_error =
                                Some("No investigation session loaded.".to_string());
                        }
                    }
                }

                Err(error) => {
                    analysis_error = Some(error.to_string());
                }
            }
        }

        if let Some(error) = &analysis_error {
            ui.colored_label(egui::Color32::RED, error);
        }
    }
}
