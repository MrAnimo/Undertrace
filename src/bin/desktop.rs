use eframe::egui;
use undertrace::domain::hypothesis::HypothesisStatus;
use undertrace::domain::ids::TargetId;
use undertrace::domain::observation::ObservationPayload;
use undertrace::domain::session::InvestigationSession;
use undertrace::domain::target::Target;

struct UndertraceApp {
    selected_view: View,
    session: Option<InvestigationSession>,
    new_target_name: String,
    new_target_description: String,
    editing_target: Option<TargetId>,
    edit_target_name: String,
    edit_target_description: String,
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
        }
    }
}

impl eframe::App for UndertraceApp {
    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ) {
        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Undertrace");

                ui.separator();

                ui.label("Runtime Investigation Environment");

                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.label("v0.1.0");
                    },
                );
            });
        });

        egui::Panel::left("sidebar")
            .default_size(190.0)
            .show(ui, |ui| {
                ui.heading("Investigation");

                ui.separator();

                ui.selectable_value(
                    &mut self.selected_view,
                    View::Overview,
                    "Overview",
                );

                ui.selectable_value(
                    &mut self.selected_view,
                    View::Artifacts,
                    "Artifacts",
                );

                ui.selectable_value(
                    &mut self.selected_view,
                    View::Observations,
                    "Observations",
                );

                ui.selectable_value(
                    &mut self.selected_view,
                    View::Hypotheses,
                    "Hypotheses",
                );

                ui.selectable_value(
                    &mut self.selected_view,
                    View::Evidence,
                    "Evidence",
                );

                ui.selectable_value(
                    &mut self.selected_view,
                    View::Targets,
                    "Targets",
                );
            });

        egui::Panel::bottom("status_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Undertrace");
                ui.separator();
                ui.label("Ready");
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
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

                    if let Some(session) = &self.session {
                        if session.artifacts.is_empty() {
                            ui.label("No artifacts loaded.");
                        } else {
                            ui.label(format!(
                                "{} artifacts in this investigation",
                                session.artifacts.len()
                            ));

                            ui.separator();

                            for artifact in &session.artifacts {
                                ui.group(|ui| {
                                    ui.heading(&artifact.name);

                                    ui.label(format!("ID: {}", artifact.id.0));

                                    if let Some(format) = &artifact.format {
                                        ui.label(format!("Format: {}", format));
                                    }

                                    if let Some(architecture) = &artifact.architecture {
                                        ui.label(format!(
                                            "Architecture: {}",
                                            architecture
                                        ));
                                    }

                                    if let Some(source) = &artifact.source {
                                        ui.label(format!("Source: {}", source));
                                    }
                                });

                                ui.add_space(6.0);
                            }
                        }
                    } else {
                        ui.label("No investigation session loaded.");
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

                                    ui.label(format!(
                                        "ID: {}",
                                        observation.id.0
                                    ));

                                    if let Some(timestamp) = observation.timestamp {
                                        ui.label(format!(
                                            "Timestamp: {}",
                                            timestamp
                                        ));
                                    }

                                    match &observation.payload {
                                        ObservationPayload::Instruction {
                                            address,
                                            bytes,
                                            mnemonic,
                                        } => {
                                            ui.label("Type: Instruction");

                                            ui.label(format!(
                                                "Address: 0x{:X}",
                                                address
                                            ));

                                            ui.label(format!(
                                                "Bytes: {}",
                                                bytes.iter()
                                                    .map(|b| format!("{:02X}", b))
                                                    .collect::<Vec<_>>()
                                                    .join(" ")
                                            ));

                                            if let Some(mnemonic) = mnemonic {
                                                ui.label(format!(
                                                    "Mnemonic: {}",
                                                    mnemonic
                                                ));
                                            }
                                        }

                                        ObservationPayload::RegisterChange {
                                            register,
                                            previous,
                                            current,
                                        } => {
                                            ui.label("Type: Register Change");

                                            ui.label(format!(
                                                "Register: {}",
                                                register
                                            ));

                                            ui.label(format!(
                                                "Previous: {}",
                                                previous
                                                    .map(|v| format!("0x{:X}", v))
                                                    .unwrap_or_else(|| "Unknown".into())
                                            ));

                                            ui.label(format!(
                                                "Current: 0x{:X}",
                                                current
                                            ));
                                        }

                                        ObservationPayload::MemoryChange {
                                            address,
                                            previous,
                                            current,
                                        } => {
                                            ui.label("Type: Memory Change");

                                            ui.label(format!(
                                                "Address: 0x{:X}",
                                                address
                                            ));

                                            ui.label(format!(
                                                "Previous: {}",
                                                previous
                                                    .as_ref()
                                                    .map(|bytes| bytes.iter()
                                                        .map(|b| format!("{:02X}", b))
                                                        .collect::<Vec<_>>()
                                                        .join(" "))
                                                    .unwrap_or_else(|| "Unknown".into())
                                            ));

                                            ui.label(format!(
                                                "Current: {}",
                                                current.iter()
                                                    .map(|b| format!("{:02X}", b))
                                                    .collect::<Vec<_>>()
                                                    .join(" ")
                                            ));
                                        }

                                        ObservationPayload::Custom {
                                            kind,
                                            data,
                                        } => {
                                            ui.label(format!(
                                                "Type: Custom ({})",
                                                kind
                                            ));

                                            ui.label(
                                                serde_json::to_string_pretty(data)
                                                    .unwrap_or_else(|_| "Invalid JSON".into())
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

                                    ui.label(format!(
                                        "ID: {}",
                                        hypothesis.id.0
                                    ));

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
                                        ui.label(format!(
                                            "• {}",
                                            evidence_id.0
                                        ));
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

                                    ui.label(format!(
                                        "ID: {}",
                                        evidence.id.0
                                    ));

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
                                        ui.label(format!(
                                            "• {}",
                                            hypothesis.title
                                        ));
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
                    ui.add(
                        egui::TextEdit::multiline(&mut self.new_target_description)
                            .desired_rows(2),
                    );

                    if ui.button("Create Target").clicked() {
                        let name = self.new_target_name.trim();

                        if !name.is_empty() {
                            let mut target = Target::new(name);

                            let description = self.new_target_description.trim();

                            if !description.is_empty() {
                                target.description = Some(description.to_string());
                            }

                            if let Some(session) = &mut self.session {
                                session.add_target(target);
                            }

                            self.new_target_name.clear();
                            self.new_target_description.clear();
                        }
                    }

                    ui.separator();
                    ui.heading("Registered Targets");

                    if let Some(targets) = self
                        .session
                        .as_ref()
                        .map(|session| session.targets.clone())
                    {

                        if targets.is_empty() {
                            ui.label("No targets registered.");
                        } else {
                            ui.label(format!(
                                "{} targets in this investigation",
                                targets.len()
                            ));

                            for target in &targets {
                                ui.group(|ui| {
                                    if self.editing_target == Some(target.id) {
                                        ui.heading("Edit Target");

                                        ui.label("Name");
                                        ui.text_edit_singleline(
                                            &mut self.edit_target_name,
                                        );

                                        ui.label("Description");
                                        ui.add(
                                            egui::TextEdit::multiline(
                                                &mut self.edit_target_description,
                                            )
                                            .desired_rows(2),
                                        );

                                        ui.horizontal(|ui| {
                                            if ui.button("Save changes").clicked() {
                                                let name = self
                                                    .edit_target_name
                                                    .trim()
                                                    .to_string();

                                                if !name.is_empty() {
                                                    let description = self
                                                        .edit_target_description
                                                        .trim();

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
                                                        );
                                                    }

                                                    self.editing_target = None;
                                                    self.edit_target_name.clear();
                                                    self.edit_target_description.clear();
                                                }
                                            }

                                            if ui.button("Cancel").clicked() {
                                                self.editing_target = None;
                                                self.edit_target_name.clear();
                                                self.edit_target_description.clear();
                                            }
                                        });
                                    } else {
                                        ui.heading(&target.name);

                                        ui.label(format!("ID: {}", target.id.0));

                                        if let Some(description) = &target.description {
                                            ui.label(description);
                                        }

                                        ui.label(format!(
                                            "Associated artifacts: {}",
                                            target.artifacts.len()
                                        ));

                                        if target.artifacts.is_empty() {
                                            ui.label("No artifacts associated.");
                                        }

                                        if ui.button("Edit").clicked() {
                                            self.edit_target_name = target.name.clone();

                                            self.edit_target_description = target
                                                .description
                                                .clone()
                                                .unwrap_or_default();

                                            self.editing_target = Some(target.id);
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
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Undertrace",
        options,
        Box::new(|_cc| Ok(Box::new(UndertraceApp::default()))),
    )
}
