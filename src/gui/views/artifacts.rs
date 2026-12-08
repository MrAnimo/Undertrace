use eframe::egui;

use crate::domain::artifact::Artifact;
use crate::gui::app::UndertraceApp;
use crate::gui::helpers::optional_field;

impl UndertraceApp {
    pub(in crate::gui) fn show_artifacts(&mut self, ui: &mut egui::Ui) {
        ui.heading("Artifacts");
        ui.separator();

        let mut artifact_error = None;

        ui.heading("Create Artifact");

        ui.label("Name");
        ui.text_edit_singleline(&mut self.new_artifact_name);

        ui.label("Description");
        ui.add(
            egui::TextEdit::multiline(&mut self.new_artifact_description)
                .desired_rows(2),
        );

        ui.label("File");

        if ui.button("Select file...").clicked() {
            self.new_artifact_path = rfd::FileDialog::new().pick_file();
        }

        if let Some(path) = &self.new_artifact_path {
            ui.label(format!("Selected: {}", path.display()));
        } else {
            ui.label("No file selected.");
        }

        ui.label("Format");
        ui.text_edit_singleline(&mut self.new_artifact_format);

        ui.label("Architecture");
        ui.text_edit_singleline(&mut self.new_artifact_architecture);

        ui.label("Source");
        ui.text_edit_singleline(&mut self.new_artifact_source);

        if ui.button("Create Artifact").clicked() {
            let name = self.new_artifact_name.trim();
            let path = self.new_artifact_path.clone();

            if name.is_empty() {
                artifact_error = Some("Artifact name is required.".to_string());
            } else if let Some(path) = path {
                if path.is_file() {
                    let mut artifact = Artifact::new(name, path);

                    artifact.description =
                        optional_field(&self.new_artifact_description);
                    artifact.format =
                        optional_field(&self.new_artifact_format);
                    artifact.architecture =
                        optional_field(&self.new_artifact_architecture);
                    artifact.source =
                        optional_field(&self.new_artifact_source);

                    if let Some(session) = &mut self.session {
                        session.add_artifact(artifact);

                        self.new_artifact_name.clear();
                        self.new_artifact_description.clear();
                        self.new_artifact_path = None;
                        self.new_artifact_format.clear();
                        self.new_artifact_architecture.clear();
                        self.new_artifact_source.clear();
                    }
                } else {
                    artifact_error =
                        Some("Selected path is not a valid file.".to_string());
                }
            } else {
                artifact_error =
                    Some("Select a file before creating the artifact.".to_string());
            }
        }

        if let Some(error) = &artifact_error {
            ui.colored_label(egui::Color32::RED, error);
        }

        ui.separator();
        ui.heading("Registered Artifacts");

        let artifacts = self
            .session
            .as_ref()
            .map(|session| session.artifacts.clone());

        let targets = self
            .session
            .as_ref()
            .map(|session| session.targets.clone())
            .unwrap_or_default();

        if let Some(artifacts) = artifacts {
            if artifacts.is_empty() {
                ui.label("No artifacts registered.");
            } else {
                ui.label(format!(
                    "{} artifacts in this investigation",
                    artifacts.len()
                ));

                for artifact in &artifacts {
                    ui.group(|ui| {
                        if self.editing_artifact == Some(artifact.id) {
                            ui.heading("Edit Artifact");

                            ui.label("Name");
                            ui.text_edit_singleline(&mut self.edit_artifact_name);

                            ui.label("Description");
                            ui.add(
                                egui::TextEdit::multiline(
                                    &mut self.edit_artifact_description,
                                )
                                .desired_rows(2),
                            );

                            ui.label("File");

                            if ui.button("Select file...").clicked() {
                                self.edit_artifact_path =
                                    rfd::FileDialog::new().pick_file();
                            }

                            if let Some(path) = &self.edit_artifact_path {
                                ui.label(format!("Selected: {}", path.display()));
                            } else {
                                ui.label("No file selected.");
                            }

                            ui.label("Format");
                            ui.text_edit_singleline(&mut self.edit_artifact_format);

                            ui.label("Architecture");
                            ui.text_edit_singleline(
                                &mut self.edit_artifact_architecture,
                            );

                            ui.label("Source");
                            ui.text_edit_singleline(&mut self.edit_artifact_source);

                            ui.horizontal(|ui| {
                                if ui.button("Save changes").clicked() {
                                    let name =
                                        self.edit_artifact_name.trim().to_string();

                                    let path = self.edit_artifact_path.clone();

                                    if name.is_empty() {
                                        artifact_error = Some(
                                            "Artifact name is required.".to_string(),
                                        );
                                    } else if let Some(path) = path {
                                        if path.is_file() {
                                            if let Some(session) = &mut self.session {
                                                let _ = session.update_artifact(
                                                    artifact.id,
                                                    name,
                                                    optional_field(
                                                        &self.edit_artifact_description,
                                                    ),
                                                    path,
                                                    optional_field(
                                                        &self.edit_artifact_format,
                                                    ),
                                                    optional_field(
                                                        &self.edit_artifact_architecture,
                                                    ),
                                                    optional_field(
                                                        &self.edit_artifact_source,
                                                    ),
                                                );
                                            }

                                            self.editing_artifact = None;
                                            self.edit_artifact_name.clear();
                                            self.edit_artifact_description.clear();
                                            self.edit_artifact_path = None;
                                            self.edit_artifact_format.clear();
                                            self.edit_artifact_architecture.clear();
                                            self.edit_artifact_source.clear();
                                        } else {
                                            artifact_error = Some(
                                                "Selected path is not a valid file."
                                                    .to_string(),
                                            );
                                        }
                                    } else {
                                        artifact_error = Some(
                                            "Select a file before saving.".to_string(),
                                        );
                                    }
                                }

                                if ui.button("Cancel").clicked() {
                                    self.editing_artifact = None;
                                    self.edit_artifact_name.clear();
                                    self.edit_artifact_description.clear();
                                    self.edit_artifact_path = None;
                                    self.edit_artifact_format.clear();
                                    self.edit_artifact_architecture.clear();
                                    self.edit_artifact_source.clear();
                                }
                            });
                        } else {
                            ui.heading(&artifact.name);

                            ui.label(format!("ID: {}", artifact.id.0));
                            ui.label(format!("Path: {}", artifact.path.display()));

                            if let Some(description) = &artifact.description {
                                ui.label(format!("Description: {}", description));
                            }

                            if let Some(format) = &artifact.format {
                                ui.label(format!("Format: {}", format));
                            }

                            if let Some(architecture) = &artifact.architecture {
                                ui.label(format!("Architecture: {}", architecture));
                            }

                            if let Some(source) = &artifact.source {
                                ui.label(format!("Source: {}", source));
                            }

                            ui.separator();
                            ui.label("Associated Targets");

                            if targets.is_empty() {
                                ui.label("No targets registered.");
                            } else {
                                egui::ComboBox::from_id_salt((
                                    "artifact_target_selector",
                                    artifact.id,
                                ))
                                .selected_text(
                                    self.selected_target_for_artifact
                                        .and_then(|id| {
                                            targets
                                                .iter()
                                                .find(|target| target.id == id)
                                                .map(|target| target.name.as_str())
                                        })
                                        .unwrap_or("Select a target..."),
                                )
                                .show_ui(ui, |ui| {
                                    for target in &targets {
                                        ui.selectable_value(
                                            &mut self.selected_target_for_artifact,
                                            Some(target.id),
                                            &target.name,
                                        );
                                    }
                                });

                                if ui.button("Associate Target").clicked() {
                                    if let Some(target_id) =
                                        self.selected_target_for_artifact
                                    {
                                        if let Some(session) = &mut self.session {
                                            let _ = session.associate_artifact(
                                                target_id,
                                                artifact.id,
                                            );
                                        }
                                    }
                                }
                            }

                            let associated_targets: Vec<_> = targets
                                .iter()
                                .filter(|target| {
                                    target.artifacts.contains(&artifact.id)
                                })
                                .collect();

                            if associated_targets.is_empty() {
                                ui.label("No targets associated.");
                            } else {
                                for target in associated_targets {
                                    ui.horizontal(|ui| {
                                        ui.label(&target.name);

                                        if ui.button("Disassociate").clicked() {
                                            if let Some(session) = &mut self.session {
                                                let _ = session.disassociate_artifact(
                                                    target.id,
                                                    artifact.id,
                                                );
                                            }
                                        }
                                    });
                                }
                            }

                            ui.horizontal(|ui| {
                                if ui.button("Edit").clicked() {
                                    self.edit_artifact_name =
                                        artifact.name.clone();

                                    self.edit_artifact_description =
                                        artifact.description.clone().unwrap_or_default();

                                    self.edit_artifact_path =
                                        Some(artifact.path.clone());

                                    self.edit_artifact_format =
                                        artifact.format.clone().unwrap_or_default();

                                    self.edit_artifact_architecture =
                                        artifact.architecture.clone().unwrap_or_default();

                                    self.edit_artifact_source =
                                        artifact.source.clone().unwrap_or_default();

                                    self.editing_artifact = Some(artifact.id);
                                }

                                if ui.button("Delete").clicked() {
                                    if let Some(session) = &mut self.session {
                                        let _ = session.remove_artifact(artifact.id);
                                    }

                                    if self.editing_artifact == Some(artifact.id) {
                                        self.editing_artifact = None;
                                    }
                                }
                            });
                        }
                    });

                    ui.add_space(6.0);
                }
            }
        } else {
            ui.label("No investigation session loaded.");
        }

        if let Some(error) = &artifact_error {
            ui.colored_label(egui::Color32::RED, error);
        }
    }
}
