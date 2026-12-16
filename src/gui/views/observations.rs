use eframe::egui;

use crate::domain::artifact::Artifact;
use crate::domain::ids::{ArtifactId, ObservationId, TargetId};
use crate::domain::observation::{
    Observation,
    ObservationPayload,
    ObservationSource,
};
use crate::domain::target::Target;
use crate::gui::app::UndertraceApp;

enum ObservationAction {
    Create {
        kind: String,
        data: serde_json::Value,
        artifact_id: Option<ArtifactId>,
        target_id: Option<TargetId>,
    },
    Update {
        observation_id: ObservationId,
        kind: String,
        data: serde_json::Value,
        artifact_id: Option<ArtifactId>,
        target_id: Option<TargetId>,
    },
    Remove(ObservationId),
}

fn optional_id_label<T>(
    id: Option<T>,
    entries: &[(T, String)],
) -> String
where
    T: Copy + PartialEq,
{
    id.and_then(|id| {
        entries
            .iter()
            .find(|(entry_id, _)| *entry_id == id)
            .map(|(_, label)| label.clone())
    })
    .unwrap_or_else(|| "None".into())
}

impl UndertraceApp {
    pub(in crate::gui) fn show_observations(
        &mut self,
        ui: &mut egui::Ui,
    ) {
        ui.heading("Observations");
        ui.separator();

        let Some(session) = self.session.as_ref() else {
            ui.label("No investigation session loaded.");
            return;
        };

        let observations = session.observations.clone();
        let artifacts: Vec<Artifact> = session.artifacts.clone();
        let targets: Vec<Target> = session.targets.clone();
        let evidence = session.evidence.clone();

        let artifact_options: Vec<_> = artifacts
            .iter()
            .map(|a| (a.id, a.name.clone()))
            .collect();

        let target_options: Vec<_> = targets
            .iter()
            .map(|t| (t.id, t.name.clone()))
            .collect();

        if let Some(id) = self.new_observation_artifact {
            if !artifacts.iter().any(|a| a.id == id) {
                self.new_observation_artifact = None;
            }
        }

        if let Some(id) = self.new_observation_target {
            if !targets.iter().any(|t| t.id == id) {
                self.new_observation_target = None;
            }
        }

        if let Some(id) = self.edit_observation_artifact {
            if !artifacts.iter().any(|a| a.id == id) {
                self.edit_observation_artifact = None;
            }
        }

        if let Some(id) = self.edit_observation_target {
            if !targets.iter().any(|t| t.id == id) {
                self.edit_observation_target = None;
            }
        }

        if let Some(id) = self.editing_observation {
            if !observations.iter().any(|o| o.id == id) {
                self.editing_observation = None;
            }
        }

        let mut actions = Vec::new();

        if let Some(error) = &self.observation_error {
            ui.colored_label(egui::Color32::LIGHT_RED, error);
            ui.add_space(6.0);
        }

        // Create Observation

        ui.heading("Create Observation");

        ui.label("Kind:");
        ui.text_edit_singleline(&mut self.new_observation_kind);

        ui.label("Data (JSON):");
        ui.add(
            egui::TextEdit::multiline(&mut self.new_observation_data)
                .desired_rows(4),
        );

        ui.label("Artifact (optional):");
        egui::ComboBox::from_id_salt("new_observation_artifact")
            .selected_text(optional_id_label(
                self.new_observation_artifact,
                &artifact_options,
            ))
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.new_observation_artifact,
                    None,
                    "None",
                );

                for (id, name) in &artifact_options {
                    ui.selectable_value(
                        &mut self.new_observation_artifact,
                        Some(*id),
                        name,
                    );
                }
            });

        ui.label("Target (optional):");
        egui::ComboBox::from_id_salt("new_observation_target")
            .selected_text(optional_id_label(
                self.new_observation_target,
                &target_options,
            ))
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.new_observation_target,
                    None,
                    "None",
                );

                for (id, name) in &target_options {
                    ui.selectable_value(
                        &mut self.new_observation_target,
                        Some(*id),
                        name,
                    );
                }
            });

        if ui.button("Create Observation").clicked() {
            let kind = self.new_observation_kind.trim().to_string();

            if kind.is_empty() {
                self.observation_error =
                    Some("Observation kind cannot be empty.".into());
            } else {
                match serde_json::from_str::<serde_json::Value>(
                    &self.new_observation_data,
                ) {
                    Ok(data) => {
                        actions.push(ObservationAction::Create {
                            kind,
                            data,
                            artifact_id: self.new_observation_artifact,
                            target_id: self.new_observation_target,
                        });
                    }
                    Err(error) => {
                        self.observation_error =
                            Some(format!("Invalid JSON: {error}"));
                    }
                }
            }
        }

        // Edit Observation

        if let Some(observation_id) = self.editing_observation {
            ui.add_space(12.0);
            ui.separator();
            ui.heading("Edit Observation");

            ui.label("Kind:");
            ui.text_edit_singleline(&mut self.edit_observation_kind);

            ui.label("Data (JSON):");
            ui.add(
                egui::TextEdit::multiline(
                    &mut self.edit_observation_data,
                )
                .desired_rows(4),
            );

            ui.label("Artifact (optional):");
            egui::ComboBox::from_id_salt("edit_observation_artifact")
                .selected_text(optional_id_label(
                    self.edit_observation_artifact,
                    &artifact_options,
                ))
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.edit_observation_artifact,
                        None,
                        "None",
                    );

                    for (id, name) in &artifact_options {
                        ui.selectable_value(
                            &mut self.edit_observation_artifact,
                            Some(*id),
                            name,
                        );
                    }
                });

            ui.label("Target (optional):");
            egui::ComboBox::from_id_salt("edit_observation_target")
                .selected_text(optional_id_label(
                    self.edit_observation_target,
                    &target_options,
                ))
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.edit_observation_target,
                        None,
                        "None",
                    );

                    for (id, name) in &target_options {
                        ui.selectable_value(
                            &mut self.edit_observation_target,
                            Some(*id),
                            name,
                        );
                    }
                });

            ui.horizontal(|ui| {
                if ui.button("Update Observation").clicked() {
                    let kind =
                        self.edit_observation_kind.trim().to_string();

                    if kind.is_empty() {
                        self.observation_error =
                            Some("Observation kind cannot be empty.".into());
                    } else {
                        match serde_json::from_str::<serde_json::Value>(
                            &self.edit_observation_data,
                        ) {
                            Ok(data) => {
                                actions.push(ObservationAction::Update {
                                    observation_id,
                                    kind,
                                    data,
                                    artifact_id: self.edit_observation_artifact,
                                    target_id: self.edit_observation_target,
                                });
                            }
                            Err(error) => {
                                self.observation_error =
                                    Some(format!("Invalid JSON: {error}"));
                            }
                        }
                    }
                }

                if ui.button("Cancel").clicked() {
                    self.editing_observation = None;
                    self.edit_observation_kind.clear();
                    self.edit_observation_data = "{}".into();
                    self.edit_observation_artifact = None;
                    self.edit_observation_target = None;
                }
            });
        }

        // Observation List

        ui.add_space(12.0);
        ui.separator();
        ui.heading("Recorded Observations");

        if observations.is_empty() {
            ui.label("No observations recorded.");
        } else {
            ui.label(format!(
                "{} observations in this investigation",
                observations.len(),
            ));

            for observation in &observations {
                ui.add_space(6.0);

                ui.group(|ui| {
                    ui.heading(format!("{:?}", observation.source));
                    ui.label(format!("ID: {}", observation.id.0));

                    if let Some(timestamp) = observation.timestamp {
                        ui.label(format!("Timestamp: {timestamp}"));
                    }

                    match &observation.payload {
                        ObservationPayload::Instruction {
                            address,
                            bytes,
                            mnemonic,
                        } => {
                            ui.label("Type: Instruction");
                            ui.label(format!("Address: 0x{address:X}"));

                            ui.label(format!(
                                "Bytes: {}",
                                bytes.iter()
                                    .map(|b| format!("{b:02X}"))
                                    .collect::<Vec<_>>()
                                    .join(" "),
                            ));

                            if let Some(mnemonic) = mnemonic {
                                ui.label(format!("Mnemonic: {mnemonic}"));
                            }
                        }

                        ObservationPayload::RegisterChange {
                            register,
                            previous,
                            current,
                        } => {
                            ui.label("Type: Register Change");
                            ui.label(format!("Register: {register}"));

                            ui.label(format!(
                                "Previous: {}",
                                previous
                                    .map(|v| format!("0x{v:X}"))
                                    .unwrap_or_else(|| "Unknown".into()),
                            ));

                            ui.label(format!("Current: 0x{current:X}"));
                        }

                        ObservationPayload::MemoryChange {
                            address,
                            previous,
                            current,
                        } => {
                            ui.label("Type: Memory Change");
                            ui.label(format!("Address: 0x{address:X}"));

                            ui.label(format!(
                                "Previous: {}",
                                previous
                                    .as_ref()
                                    .map(|bytes| bytes.iter()
                                        .map(|b| format!("{b:02X}"))
                                        .collect::<Vec<_>>()
                                        .join(" "))
                                    .unwrap_or_else(|| "Unknown".into()),
                            ));

                            ui.label(format!(
                                "Current: {}",
                                current.iter()
                                    .map(|b| format!("{b:02X}"))
                                    .collect::<Vec<_>>()
                                    .join(" "),
                            ));
                        }

                        ObservationPayload::Custom { kind, data } => {
                            ui.label(format!("Type: Custom ({kind})"));

                            ui.label(
                                serde_json::to_string_pretty(data)
                                    .unwrap_or_else(|_| "Invalid JSON".into()),
                            );
                        }
                    }

                    ui.add_space(4.0);

                    ui.label(format!(
                        "Artifact: {}",
                        optional_id_label(
                            observation.artifact_id,
                            &artifact_options,
                        ),
                    ));

                    ui.label(format!(
                        "Target: {}",
                        optional_id_label(
                            observation.target_id,
                            &target_options,
                        ),
                    ));

                    let linked_evidence = evidence.iter()
                        .filter(|e| {
                            e.observation_id == Some(observation.id)
                        })
                        .count();

                    ui.label(format!(
                        "Linked Evidence: {linked_evidence}",
                    ));

                    let is_manual = matches!(
                        (&observation.source, &observation.payload),
                        (
                            ObservationSource::UserInput,
                            ObservationPayload::Custom { .. },
                        )
                    );

                    if is_manual {
                        ui.horizontal(|ui| {
                            if ui.button("Edit").clicked() {
                                if let ObservationPayload::Custom {
                                    kind,
                                    data,
                                } = &observation.payload
                                {
                                    self.editing_observation =
                                        Some(observation.id);
                                    self.edit_observation_kind =
                                        kind.clone();
                                    self.edit_observation_data =
                                        serde_json::to_string_pretty(data)
                                            .unwrap_or_else(|_| "{}".into());
                                    self.edit_observation_artifact =
                                        observation.artifact_id;
                                    self.edit_observation_target =
                                        observation.target_id;
                                }
                            }

                            if ui.button("Delete").clicked() {
                                actions.push(
                                    ObservationAction::Remove(observation.id),
                                );
                            }
                        });
                    } else {
                        ui.label("Generated observation (read-only).");
                    }
                });
            }
        }

        // Apply Actions

        if let Some(session) = self.session.as_mut() {
            for action in actions {
                let is_create = matches!(
                    &action,
                    ObservationAction::Create { .. }
                );

                let edited_id = match &action {
                    ObservationAction::Update {
                        observation_id,
                        ..
                    } => Some(*observation_id),
                    _ => None,
                };

                let removed_id = match &action {
                    ObservationAction::Remove(observation_id) => {
                        Some(*observation_id)
                    }
                    _ => None,
                };

                let result = match action {
                    ObservationAction::Create {
                        kind,
                        data,
                        artifact_id,
                        target_id,
                    } => {
                        let mut observation = Observation::new(
                            ObservationSource::UserInput,
                            ObservationPayload::Custom { kind, data },
                        );

                        observation.artifact_id = artifact_id;
                        observation.target_id = target_id;

                        session.add_observation(observation)
                    }

                    ObservationAction::Update {
                        observation_id,
                        kind,
                        data,
                        artifact_id,
                        target_id,
                    } => {
                        session.update_observation(
                            observation_id,
                            artifact_id,
                            target_id,
                            ObservationPayload::Custom { kind, data },
                        )
                    }

                    ObservationAction::Remove(observation_id) => {
                        session.remove_observation(observation_id)
                    }
                };

                match result {
                    Ok(()) => {
                        self.observation_error = None;

                        if is_create {
                            self.new_observation_kind.clear();
                            self.new_observation_data = "{}".into();
                            self.new_observation_artifact = None;
                            self.new_observation_target = None;
                        }

                        if edited_id == self.editing_observation
                            || removed_id == self.editing_observation
                        {
                            self.editing_observation = None;
                            self.edit_observation_kind.clear();
                            self.edit_observation_data = "{}".into();
                            self.edit_observation_artifact = None;
                            self.edit_observation_target = None;
                        }
                    }

                    Err(error) => {
                        self.observation_error = Some(error.to_string());
                    }
                }
            }
        }
    }
}
