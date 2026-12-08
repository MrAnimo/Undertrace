use eframe::egui;

use crate::domain::target::{Target, TargetCategory};
use crate::gui::app::UndertraceApp;
use crate::gui::helpers::{target_category_label, target_category_selector};

impl UndertraceApp {
    pub(in crate::gui) fn show_targets(&mut self, ui: &mut egui::Ui) {
        ui.heading("Targets");
        ui.separator();

        ui.heading("Create Target");

        ui.label("Name");
        ui.text_edit_singleline(&mut self.new_target_name);

        ui.label("Description");
        ui.add(
            egui::TextEdit::multiline(&mut self.new_target_description)
                .desired_rows(2),
        );

        target_category_selector(ui, &mut self.new_target_category);

        if ui.button("Create Target").clicked() {
            let name = self.new_target_name.trim();

            if !name.is_empty() {
                let mut target = Target::new(name);

                target.category = self.new_target_category;

                let description = self.new_target_description.trim();

                if !description.is_empty() {
                    target.description = Some(description.to_string());
                }

                if let Some(session) = &mut self.session {
                    session.add_target(target);
                }

                self.new_target_name.clear();
                self.new_target_description.clear();
                self.new_target_category = TargetCategory::Unclassified;
            }
        }

        ui.separator();
        ui.heading("Registered Targets");

        let artifacts = self
            .session
            .as_ref()
            .map(|session| session.artifacts.clone())
            .unwrap_or_default();

        if let Some(targets) = self.session.as_ref().map(|session| session.targets.clone()) {
            if targets.is_empty() {
                ui.label("No targets registered.");
            } else {
                ui.label(format!("{} targets in this investigation", targets.len()));

                for target in &targets {
                    ui.group(|ui| {
                        if self.editing_target == Some(target.id) {
                            ui.heading("Edit Target");

                            ui.label("Name");
                            ui.text_edit_singleline(&mut self.edit_target_name);

                            ui.label("Description");
                            ui.add(
                                egui::TextEdit::multiline(
                                    &mut self.edit_target_description,
                                )
                                .desired_rows(2),
                            );

                            target_category_selector(
                                ui,
                                &mut self.edit_target_category,
                            );

                            ui.horizontal(|ui| {
                                if ui.button("Save changes").clicked() {
                                    let name = self.edit_target_name.trim().to_string();

                                    if !name.is_empty() {
                                        let description =
                                            self.edit_target_description.trim();

                                        let description = if description.is_empty() {
                                            None
                                        } else {
                                            Some(description.to_string())
                                        };

                                        if let Some(session) = &mut self.session {
                                            let _ = session.update_target(
                                                target.id,
                                                name,
                                                description,
                                                self.edit_target_category,
                                            );
                                        }

                                        self.editing_target = None;
                                        self.edit_target_name.clear();
                                        self.edit_target_description.clear();
                                        self.edit_target_category =
                                            TargetCategory::Unclassified;
                                    }
                                }

                                if ui.button("Cancel").clicked() {
                                    self.editing_target = None;
                                    self.edit_target_name.clear();
                                    self.edit_target_description.clear();
                                    self.edit_target_category =
                                        TargetCategory::Unclassified;
                                }
                            });
                        } else {
                            ui.heading(&target.name);

                            ui.label(target_category_label(target.category));

                            ui.label(format!("ID: {}", target.id.0));

                            if let Some(description) = &target.description {
                                ui.label(description);
                            }

                            ui.separator();
                            ui.label("Associated Artifacts");

                            if artifacts.is_empty() {
                                ui.label("No artifacts registered.");
                            } else {
                                egui::ComboBox::from_id_salt((
                                    "target_artifact_selector",
                                    target.id,
                                ))
                                .selected_text(
                                    self.selected_artifact_for_target
                                        .and_then(|id| {
                                            artifacts
                                                .iter()
                                                .find(|a| a.id == id)
                                                .map(|a| a.name.as_str())
                                        })
                                        .unwrap_or("Select an artifact..."),
                                )
                                .show_ui(ui, |ui| {
                                    for artifact in &artifacts {
                                        ui.selectable_value(
                                            &mut self.selected_artifact_for_target,
                                            Some(artifact.id),
                                            &artifact.name,
                                        );
                                    }
                                });

                                if ui.button("Associate Artifact").clicked() {
                                    if let Some(artifact_id) =
                                        self.selected_artifact_for_target
                                    {
                                        if let Some(session) = &mut self.session {
                                            let _ = session.associate_artifact(
                                                target.id,
                                                artifact_id,
                                            );
                                        }
                                    }
                                }
                            }

                            if target.artifacts.is_empty() {
                                ui.label("No artifacts associated.");
                            } else {
                                for artifact_id in &target.artifacts {
                                    if let Some(artifact) = artifacts
                                        .iter()
                                        .find(|a| a.id == *artifact_id)
                                    {
                                        ui.horizontal(|ui| {
                                            ui.label(&artifact.name);

                                            if ui.button("Disassociate").clicked() {
                                                if let Some(session) = &mut self.session {
                                                    let _ = session.disassociate_artifact(
                                                        target.id,
                                                        *artifact_id,
                                                    );
                                                }
                                            }
                                        });
                                    }
                                }
                            }

                            ui.horizontal(|ui| {
                                if ui.button("Edit").clicked() {
                                    self.edit_target_name = target.name.clone();

                                    self.edit_target_description =
                                        target.description.clone().unwrap_or_default();

                                    self.edit_target_category = target.category;

                                    self.editing_target = Some(target.id);
                                }

                                if ui.button("Delete").clicked() {
                                    if let Some(session) = &mut self.session {
                                        let _ = session.remove_target(target.id);
                                    }

                                    if self.editing_target == Some(target.id) {
                                        self.editing_target = None;
                                        self.edit_target_name.clear();
                                        self.edit_target_description.clear();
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
    }
}
