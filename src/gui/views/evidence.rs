use eframe::egui;

use crate::domain::evidence::Evidence;
use crate::domain::ids::{
    EvidenceId,
    HypothesisId,
    ObservationId,
};
use crate::domain::observation::Observation;
use crate::gui::app::UndertraceApp;

enum EvidenceAction {
    Create {
        observation_id: Option<ObservationId>,
        interpretation: Option<String>,
    },
    Update {
        evidence_id: EvidenceId,
        observation_id: Option<ObservationId>,
        interpretation: Option<String>,
    },
    DetachObservation(EvidenceId),
    Remove(EvidenceId),
    Attach {
        hypothesis_id: HypothesisId,
        evidence_id: EvidenceId,
    },
    Detach {
        hypothesis_id: HypothesisId,
        evidence_id: EvidenceId,
    },
}

fn optional_text(value: &str) -> Option<String> {
    let value = value.trim();

    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn observation_label(observation: &Observation) -> String {
    format!(
        "{:?} — {}",
        observation.source,
        observation.id.0
    )
}

impl UndertraceApp {
    pub(in crate::gui) fn show_evidence(
        &mut self,
        ui: &mut egui::Ui,
    ) {
        ui.heading("Evidence");
        ui.separator();

        let Some(session) = self.session.as_ref() else {
            ui.label("No investigation session loaded.");
            return;
        };

        let observations = session.observations.clone();
        let evidence_entries = session.evidence.clone();
        let hypotheses = session.hypotheses.clone();

        if let Some(observation_id) = self.new_evidence_observation {
            if !observations.iter().any(|o| o.id == observation_id) {
                self.new_evidence_observation = None;
            }
        }

        if let Some(observation_id) = self.edit_evidence_observation {
            if !observations.iter().any(|o| o.id == observation_id) {
                self.edit_evidence_observation = None;
            }
        }

        if let Some(hypothesis_id) = self.selected_hypothesis_for_evidence {
            if !hypotheses.iter().any(|h| h.id == hypothesis_id) {
                self.selected_hypothesis_for_evidence =
                    hypotheses.first().map(|h| h.id);
            }
        } else {
            self.selected_hypothesis_for_evidence =
                hypotheses.first().map(|h| h.id);
        }

        if let Some(evidence_id) = self.editing_evidence {
            if !evidence_entries.iter().any(|e| e.id == evidence_id) {
                self.editing_evidence = None;
                self.edit_evidence_observation = None;
                self.edit_evidence_interpretation.clear();
            }
        }

        let mut actions = Vec::new();

        if let Some(error) = &self.evidence_error {
            ui.colored_label(
                egui::Color32::LIGHT_RED,
                error,
            );
            ui.add_space(6.0);
        }

        // Create Evidence

        ui.heading("Create Evidence");

        ui.label("Observation (optional):");

        egui::ComboBox::from_id_salt("new_evidence_observation")
            .selected_text(
                observations
                    .iter()
                    .find(|o| Some(o.id) == self.new_evidence_observation)
                    .map(observation_label)
                    .unwrap_or_else(|| "None".into()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.new_evidence_observation,
                    None,
                    "None",
                );

                for observation in &observations {
                    ui.selectable_value(
                        &mut self.new_evidence_observation,
                        Some(observation.id),
                        observation_label(observation),
                    );
                }
            });

        ui.add_space(4.0);
        ui.label("Interpretation (optional):");

        ui.add(
            egui::TextEdit::multiline(
                &mut self.new_evidence_interpretation,
            )
            .desired_rows(3),
        );

        if ui.button("Create Evidence").clicked() {
            actions.push(EvidenceAction::Create {
                observation_id: self.new_evidence_observation,
                interpretation: optional_text(
                    &self.new_evidence_interpretation,
                ),
            });
        }

        // Edit Evidence

        if let Some(evidence_id) = self.editing_evidence {
            ui.add_space(12.0);
            ui.separator();
            ui.heading("Edit Evidence");

            ui.label("Observation (optional):");

            egui::ComboBox::from_id_salt("edit_evidence_observation")
                .selected_text(
                    observations
                        .iter()
                        .find(|o| Some(o.id) == self.edit_evidence_observation)
                        .map(observation_label)
                        .unwrap_or_else(|| "None".into()),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.edit_evidence_observation,
                        None,
                        "None",
                    );

                    for observation in &observations {
                        ui.selectable_value(
                            &mut self.edit_evidence_observation,
                            Some(observation.id),
                            observation_label(observation),
                        );
                    }
                });

            ui.add_space(4.0);
            ui.label("Interpretation (optional):");

            ui.add(
                egui::TextEdit::multiline(
                    &mut self.edit_evidence_interpretation,
                )
                .desired_rows(3),
            );

            ui.horizontal(|ui| {
                if ui.button("Update Evidence").clicked() {
                    actions.push(EvidenceAction::Update {
                        evidence_id,
                        observation_id: self.edit_evidence_observation,
                        interpretation: optional_text(
                            &self.edit_evidence_interpretation,
                        ),
                    });
                }

                if ui.button("Cancel").clicked() {
                    self.editing_evidence = None;
                    self.edit_evidence_observation = None;
                    self.edit_evidence_interpretation.clear();
                }
            });
        }

        // Evidence List

        ui.add_space(12.0);
        ui.separator();
        ui.heading("Recorded Evidence");

        if evidence_entries.is_empty() {
            ui.label("No evidence recorded.");
        } else {
            ui.label(format!(
                "{} evidence entries in this investigation",
                evidence_entries.len()
            ));

            ui.add_space(6.0);

            for evidence in &evidence_entries {
                ui.group(|ui| {
                    ui.heading("Evidence Entry");

                    ui.label(format!(
                        "ID: {}",
                        evidence.id.0
                    ));

                    if let Some(observation_id) = evidence.observation_id {
                        if let Some(observation) = observations
                            .iter()
                            .find(|o| o.id == observation_id)
                        {
                            ui.label(format!(
                                "Observation: {}",
                                observation_label(observation)
                            ));
                        } else {
                            ui.colored_label(
                                egui::Color32::LIGHT_RED,
                                format!(
                                    "Observation not found: {}",
                                    observation_id.0
                                ),
                            );
                        }
                    } else {
                        ui.label("Observation: None");
                    }

                    ui.add_space(4.0);

                    if let Some(interpretation) = &evidence.interpretation {
                        ui.label("Interpretation:");
                        ui.label(interpretation);
                    } else {
                        ui.label("No interpretation provided.");
                    }

                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        if ui.button("Edit").clicked() {
                            self.editing_evidence = Some(evidence.id);
                            self.edit_evidence_observation =
                                evidence.observation_id;
                            self.edit_evidence_interpretation =
                                evidence.interpretation.clone().unwrap_or_default();
                        }

                        if evidence.observation_id.is_some()
                            && ui.button("Detach Observation").clicked()
                        {
                            actions.push(
                                EvidenceAction::DetachObservation(evidence.id),
                            );
                        }

                        if ui.button("Delete").clicked() {
                            actions.push(
                                EvidenceAction::Remove(evidence.id),
                            );
                        }
                    });

                    // Linked Hypotheses

                    let linked_hypotheses: Vec<_> = hypotheses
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
                        ui.horizontal(|ui| {
                            ui.label(format!(
                                "• {}",
                                hypothesis.title
                            ));

                            if ui.button("Detach").clicked() {
                                actions.push(EvidenceAction::Detach {
                                    hypothesis_id: hypothesis.id,
                                    evidence_id: evidence.id,
                                });
                            }
                        });
                    }

                    // Associate Hypothesis

                    ui.add_space(4.0);

                    if hypotheses.is_empty() {
                        ui.label("No hypotheses available.");
                    } else {
                        egui::ComboBox::from_id_salt((
                            "evidence_hypothesis",
                            evidence.id.0,
                        ))
                        .selected_text(
                            hypotheses
                                .iter()
                                .find(|h| {
                                    Some(h.id)
                                        == self.selected_hypothesis_for_evidence
                                })
                                .map(|h| h.title.clone())
                                .unwrap_or_else(|| {
                                    "Select a hypothesis".into()
                                }),
                        )
                        .show_ui(ui, |ui| {
                            for hypothesis in &hypotheses {
                                ui.selectable_value(
                                    &mut self.selected_hypothesis_for_evidence,
                                    Some(hypothesis.id),
                                    &hypothesis.title,
                                );
                            }
                        });

                        let already_linked = self
                            .selected_hypothesis_for_evidence
                            .map(|hypothesis_id| {
                                hypotheses.iter().any(|hypothesis| {
                                    hypothesis.id == hypothesis_id
                                        && hypothesis.evidence.contains(&evidence.id)
                                })
                            })
                            .unwrap_or(false);

                        if ui
                            .add_enabled(
                                !already_linked,
                                egui::Button::new("Associate"),
                            )
                            .clicked()
                        {
                            if let Some(hypothesis_id) =
                                self.selected_hypothesis_for_evidence
                            {
                                actions.push(EvidenceAction::Attach {
                                    hypothesis_id,
                                    evidence_id: evidence.id,
                                });
                            }
                        }
                    }
                });

                ui.add_space(6.0);
            }
        }


        // Apply Actions

        if let Some(session) = self.session.as_mut() {
            for action in actions {
                let clear_create = matches!(
                    &action,
                    EvidenceAction::Create { .. }
                );

                let clear_edit = matches!(
                    &action,
                    EvidenceAction::Update { .. }
                );

                let removed_id = match &action {
                    EvidenceAction::Remove(evidence_id) => {
                        Some(*evidence_id)
                    }
                    _ => None,
                };

                let result = match action {
                    EvidenceAction::Create {
                        observation_id,
                        interpretation,
                    } => {
                        let mut evidence = Evidence::new(observation_id);
                        evidence.interpretation = interpretation;

                        session.add_evidence(evidence)
                    }

                    EvidenceAction::Update {
                        evidence_id,
                        observation_id,
                        interpretation,
                    } => {
                        session.update_evidence(
                            evidence_id,
                            observation_id,
                            interpretation,
                        )
                    }

                    EvidenceAction::DetachObservation(evidence_id) => {
                        session.detach_observation(evidence_id)
                    }

                    EvidenceAction::Remove(evidence_id) => {
                        session.remove_evidence(evidence_id)
                    }

                    EvidenceAction::Attach {
                        hypothesis_id,
                        evidence_id,
                    } => {
                        session.attach_evidence(
                            hypothesis_id,
                            evidence_id,
                        )
                    }

                    EvidenceAction::Detach {
                        hypothesis_id,
                        evidence_id,
                    } => {
                        session.detach_evidence(
                            hypothesis_id,
                            evidence_id,
                        )
                    }
                };

                match result {
                    Ok(()) => {
                        self.evidence_error = None;

                        if clear_create {
                            self.new_evidence_interpretation.clear();
                        }

                        if clear_edit
                            || removed_id == self.editing_evidence
                        {
                            self.editing_evidence = None;
                            self.edit_evidence_observation = None;
                            self.edit_evidence_interpretation.clear();
                        }
                    }

                    Err(error) => {
                        self.evidence_error = Some(error.to_string());
                    }
                }
            }
        }
    }
}
