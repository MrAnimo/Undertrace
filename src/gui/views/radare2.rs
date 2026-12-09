
use eframe::egui;

use crate::analysis::manager::Radare2Event;
use crate::gui::app::UndertraceApp;

impl UndertraceApp {
    pub(in crate::gui) fn show_radare2(&mut self, ui: &mut egui::Ui) {
        ui.heading("Radare2");
        ui.separator();

        // -------------------------------------------------
        // 1. Receive pending events from Radare2 workers
        // -------------------------------------------------

        loop {
            match self.radare2_manager.try_recv_event() {
                Ok(Some(event)) => {
                    match event {
                        Radare2Event::Ready { analysis_id } => {
                            self.radare2_console
                                .entry(analysis_id)
                                .or_default()
                                .output
                                .push("Radare2 session ready.".to_string());
                        }

                        Radare2Event::OpenFailed {
                            analysis_id,
                            error,
                        } => {
                            self.radare2_console
                                .entry(analysis_id)
                                .or_default()
                                .output
                                .push(format!("Failed to open session: {}", error));
                        }

                        Radare2Event::CommandOutput {
                            analysis_id,
                            command: _,
                            output,
                        } => {
                            self.radare2_console
                                .entry(analysis_id)
                                .or_default()
                                .output
                                .push(output);
                        }

                        Radare2Event::CommandFailed {
                            analysis_id,
                            command,
                            error,
                        } => {
                            self.radare2_console
                                .entry(analysis_id)
                                .or_default()
                                .output
                                .push(format!(
                                    "Command '{}' failed: {}",
                                    command,
                                    error
                                ));
                        }

                        Radare2Event::Closed { analysis_id } => {
                            self.radare2_console
                                .entry(analysis_id)
                                .or_default()
                                .output
                                .push("Radare2 session closed.".to_string());
                        }
                    }
                }

                Ok(None) => break,

                Err(error) => {
                    if let Some(analysis_id) = self.active_radare2_analysis {
                        self.radare2_console
                            .entry(analysis_id)
                            .or_default()
                            .output
                            .push(format!("Manager error: {}", error));
                    }

                    break;
                }
            }
        }

        // -------------------------------------------------
        // 2. Obtain registered analyses
        // -------------------------------------------------

        let analyses = self
            .session
            .as_ref()
            .map(|session| session.analyses.clone())
            .unwrap_or_default();

        // Select the first available session if none is selected.

        if self.active_radare2_analysis.is_none() {
            self.active_radare2_analysis = analyses
                .iter()
                .find(|analysis| {
                    self.radare2_manager.has_session(analysis.id)
                        || self.radare2_console.contains_key(&analysis.id)
                })
                .map(|analysis| analysis.id);
        }

        // -------------------------------------------------
        // 3. Session tabs
        // -------------------------------------------------

        ui.heading("Sessions");

        let mut has_sessions = false;

        ui.horizontal_wrapped(|ui| {
            for analysis in &analyses {
                let has_session =
                    self.radare2_manager.has_session(analysis.id);

                let has_console =
                    self.radare2_console.contains_key(&analysis.id);

                if has_session || has_console {
                    has_sessions = true;

                    ui.selectable_value(
                        &mut self.active_radare2_analysis,
                        Some(analysis.id),
                        format!("{:?} · {}", analysis.mode, analysis.id.0),
                    );
                }
            }
        });

        if !has_sessions {
            ui.label("No Radare2 sessions available.");
            return;
        }

        ui.separator();

        // -------------------------------------------------
        // 4. Active analysis
        // -------------------------------------------------

        let Some(analysis_id) = self.active_radare2_analysis else {
            ui.label("No active analysis selected.");
            return;
        };

        let Some(analysis) = analyses
            .iter()
            .find(|analysis| analysis.id == analysis_id)
        else {
            ui.label("Selected analysis not found.");
            return;
        };

        ui.heading("Analysis Workspace");

        ui.label(format!("Analysis ID: {}", analysis.id.0));
        ui.label(format!("Mode: {:?}", analysis.mode));

        let session_active =
            self.radare2_manager.has_session(analysis_id);

        if session_active {
            ui.label("Radare2 session is active.");
        } else {
            ui.colored_label(
                egui::Color32::YELLOW,
                "Radare2 process is not active.",
            );
        }

        ui.separator();

        // -------------------------------------------------
        // 5. Terminal output
        // -------------------------------------------------

        ui.heading("Terminal Output");

        egui::ScrollArea::vertical()
            .max_height(400.0)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                if let Some(console) =
                    self.radare2_console.get(&analysis_id)
                {
                    for line in &console.output {
                        super::ansi::render(ui, line);
                    }
                }
            });

        ui.separator();

        // -------------------------------------------------
        // 6. Command input
        // -------------------------------------------------

        ui.heading("Command");

        let mut command_to_execute = None;

        {
            let console = self
                .radare2_console
                .entry(analysis_id)
                .or_default();

            ui.horizontal(|ui| {
                let response = ui.add_enabled(
                    session_active,
                    egui::TextEdit::singleline(
                        &mut console.command_input,
                    )
                    .hint_text("Enter radare2 command...")
                    .desired_width(f32::INFINITY),
                );

                let enter_pressed = response.lost_focus()
                    && ui.input(|input| {
                        input.key_pressed(egui::Key::Enter)
                    });

                let execute_clicked = ui
                    .add_enabled(session_active, egui::Button::new("Execute"))
                    .clicked();

                if execute_clicked || enter_pressed {
                    let command = console.command_input.trim().to_string();

                    if !command.is_empty() {
                        console.output.push(format!("> {}", command));
                        console.command_input.clear();

                        command_to_execute = Some(command);
                    }
                }
            });
        }

        // -------------------------------------------------
        // 7. Send command to the worker
        // -------------------------------------------------

        if let Some(command) = command_to_execute {
            if let Err(error) = self
                .radare2_manager
                .execute(analysis_id, command)
            {
                self.radare2_console
                    .entry(analysis_id)
                    .or_default()
                    .output
                    .push(format!("Unable to execute command: {}", error));
            }
        }
    }
}
