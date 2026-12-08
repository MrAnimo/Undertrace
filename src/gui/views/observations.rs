use eframe::egui;

use crate::domain::observation::ObservationPayload;
use crate::gui::app::UndertraceApp;

impl UndertraceApp {
    pub(in crate::gui) fn show_observations(&mut self, ui: &mut egui::Ui) {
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
}
