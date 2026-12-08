use eframe::egui;
use undertrace::domain::hypothesis::HypothesisStatus;
use undertrace::domain::artifact::Artifact;
use undertrace::domain::ids::{ArtifactId, TargetId};
use undertrace::domain::observation::ObservationPayload;
use undertrace::domain::session::InvestigationSession;
use undertrace::domain::target::{Target, TargetCategory};
use std::path::PathBuf;

struct UndertraceApp {
    selected_view: View,
    session: Option<InvestigationSession>,
    new_target_name: String,
    new_target_description: String,
    editing_target: Option<TargetId>,
    edit_target_name: String,
    edit_target_description: String,
    new_target_category: TargetCategory,
    edit_target_category: TargetCategory,

    new_artifact_name: String,
    new_artifact_description: String,
    new_artifact_path: Option<PathBuf>,
    new_artifact_format: String,
    new_artifact_architecture: String,
    new_artifact_source: String,

    editing_artifact: Option<ArtifactId>,
    edit_artifact_name: String,
    edit_artifact_description: String,
    edit_artifact_path: Option<PathBuf>,
    edit_artifact_format: String,
    edit_artifact_architecture: String,
    edit_artifact_source: String,

    selected_artifact_for_target: Option<ArtifactId>,
    selected_target_for_artifact: Option<TargetId>,
}

#[derive(Default, PartialEq, Clone, Copy)]
enum View {
    #[default]
    Overview,
    Targets,
    Artifacts,
    Observations,
    Hypotheses,
    Evidence,
}

impl Default for UndertraceApp {
    fn default() -> Self {
        Self {
            selected_view: View::Overview,
            session: Some(InvestigationSession::new("Untitled Investigation")),
            new_target_name: String::new(),
            new_target_description: String::new(),
            editing_target: None,
            edit_target_name: String::new(),
            edit_target_description: String::new(),
            new_target_category: TargetCategory::Unclassified,
            edit_target_category: TargetCategory::Unclassified,

            new_artifact_name: String::new(),
            new_artifact_description: String::new(),
            new_artifact_path: None,
            new_artifact_format: String::new(),
            new_artifact_architecture: String::new(),
            new_artifact_source: String::new(),

            editing_artifact: None,
            edit_artifact_name: String::new(),
            edit_artifact_description: String::new(),
            edit_artifact_path: None,
            edit_artifact_format: String::new(),
            edit_artifact_architecture: String::new(),
            edit_artifact_source: String::new(),

            selected_artifact_for_target: None,
            selected_target_for_artifact: None,
        }
    }
}

impl eframe::App for UndertraceApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Undertrace");

                ui.separator();

                ui.label("Runtime Investigation Environment");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("v0.1.0");
                });
            });
        });

        egui::Panel::left("sidebar")
            .default_size(190.0)
            .show(ui, |ui| {
                ui.heading("Investigation");

                ui.separator();

                ui.selectable_value(&mut self.selected_view, View::Overview, "Overview");

                ui.selectable_value(&mut self.selected_view, View::Artifacts, "Artifacts");

                ui.selectable_value(&mut self.selected_view, View::Observations, "Observations");

                ui.selectable_value(&mut self.selected_view, View::Hypotheses, "Hypotheses");

                ui.selectable_value(&mut self.selected_view, View::Evidence, "Evidence");

                ui.selectable_value(&mut self.selected_view, View::Targets, "Targets");
            });

        egui::Panel::bottom("status_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Undertrace");
                ui.separator();
                ui.label("Ready");
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                match self.selected_view {
            View::Overview => {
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

            View::Artifacts => {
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

            View::Observations => {
                ui.heading("Observations");

                if let Some(session) = &self.session {
                    if session.observations.is_empty() {
                        ui.label("No observations recorded.");
                    } else {
                        ui.label(format!(
                            "{} observations in this investigation",
                            session.observations.len()
                        ));

                        ui.separator();

                        for observation in &session.observations {
                            ui.group(|ui| {
                                ui.heading(format!("{:?}", observation.source));

                                ui.label(format!("ID: {}", observation.id.0));

                                if let Some(timestamp) = observation.timestamp {
                                    ui.label(format!("Timestamp: {}", timestamp));
                                }

                                match &observation.payload {
                                    ObservationPayload::Instruction {
                                        address,
                                        bytes,
                                        mnemonic,
                                    } => {
                                        ui.label("Type: Instruction");

                                        ui.label(format!("Address: 0x{:X}", address));

                                        ui.label(format!(
                                            "Bytes: {}",
                                            bytes
                                                .iter()
                                                .map(|b| format!("{:02X}", b))
                                                .collect::<Vec<_>>()
                                                .join(" ")
                                        ));

                                        if let Some(mnemonic) = mnemonic {
                                            ui.label(format!("Mnemonic: {}", mnemonic));
                                        }
                                    }

                                    ObservationPayload::RegisterChange {
                                        register,
                                        previous,
                                        current,
                                    } => {
                                        ui.label("Type: Register Change");

                                        ui.label(format!("Register: {}", register));

                                        ui.label(format!(
                                            "Previous: {}",
                                            previous
                                                .map(|v| format!("0x{:X}", v))
                                                .unwrap_or_else(|| "Unknown".into())
                                        ));

                                        ui.label(format!("Current: 0x{:X}", current));
                                    }

                                    ObservationPayload::MemoryChange {
                                        address,
                                        previous,
                                        current,
                                    } => {
                                        ui.label("Type: Memory Change");

                                        ui.label(format!("Address: 0x{:X}", address));

                                        ui.label(format!(
                                            "Previous: {}",
                                            previous
                                                .as_ref()
                                                .map(|bytes| bytes
                                                    .iter()
                                                    .map(|b| format!("{:02X}", b))
                                                    .collect::<Vec<_>>()
                                                    .join(" "))
                                                .unwrap_or_else(|| "Unknown".into())
                                        ));

                                        ui.label(format!(
                                            "Current: {}",
                                            current
                                                .iter()
                                                .map(|b| format!("{:02X}", b))
                                                .collect::<Vec<_>>()
                                                .join(" ")
                                        ));
                                    }

                                    ObservationPayload::Custom { kind, data } => {
                                        ui.label(format!("Type: Custom ({})", kind));

                                        ui.label(
                                            serde_json::to_string_pretty(data)
                                                .unwrap_or_else(|_| "Invalid JSON".into()),
                                        );
                                    }
                                }
                            });

                            ui.add_space(6.0);
                        }
                    }
                } else {
                    ui.label("No investigation session loaded.");
                }
            }

            View::Hypotheses => {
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

            View::Evidence => {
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

                                ui.label(format!("Observation: {}", evidence.observation_id.0));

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
                                    .filter(|hypothesis| hypothesis.evidence.contains(&evidence.id))
                                    .collect();

                                ui.add_space(4.0);

                                ui.label(format!("Linked hypotheses: {}", linked_hypotheses.len()));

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

            View::Targets => {
                ui.heading("Targets");
                ui.separator();

                ui.heading("Create Target");

                ui.label("Name");
                ui.text_edit_singleline(&mut self.new_target_name);

                ui.label("Description");
                ui.add(egui::TextEdit::multiline(&mut self.new_target_description).desired_rows(2));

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

                if let Some(targets) = self.session.as_ref().map(|session| session.targets.clone())
                {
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
                                                        if let Some(session) =
                                                            &mut self.session
                                                        {
                                                            let _ = session
                                                                .disassociate_artifact(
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
        });
    });
    }
}

fn optional_field(value: &str) -> Option<String> {
    let value = value.trim();

    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn target_category_label(category: TargetCategory) -> &'static str {
    match category {
        TargetCategory::Unclassified => "Unclassified",
        TargetCategory::Device => "Device",
        TargetCategory::System => "System",
        TargetCategory::Process => "Process",
        TargetCategory::Component => "Component",
        TargetCategory::Other => "Other",
    }
}

fn target_category_selector(
    ui: &mut egui::Ui,
    category: &mut TargetCategory,
) {
    egui::ComboBox::from_label("Category")
        .selected_text(target_category_label(*category))
        .show_ui(ui, |ui| {
            ui.selectable_value(category, TargetCategory::Unclassified, "Unclassified");
            ui.selectable_value(category, TargetCategory::Device, "Device");
            ui.selectable_value(category, TargetCategory::System, "System");
            ui.selectable_value(category, TargetCategory::Process, "Process");
            ui.selectable_value(category, TargetCategory::Component, "Component");
            ui.selectable_value(category, TargetCategory::Other, "Other");
        });
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Undertrace",
        options,
        Box::new(|_cc| Ok(Box::new(UndertraceApp::default()))),
    )
}
