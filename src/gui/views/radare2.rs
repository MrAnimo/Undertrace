use eframe::egui;

use crate::analysis::manager::Radare2Event;
use crate::gui::app::{
    Radare2ConsoleState,
    UndertraceApp,
};

impl Radare2ConsoleState {
    fn push_output(&mut self, output: String) {
        let parsed = super::ansi::parse(&output);

        if parsed.clear_screen {
            self.parsed_output.clear();
        }

        // Avoid inserting an empty line when the only output
        // was a terminal clear operation.
        if parsed.clear_screen
            && parsed.lines.len() == 1
            && parsed.lines[0].spans.is_empty()
        {
            return;
        }

        self.parsed_output.extend(parsed.lines);

        let limit = self.max_output_lines.max(1);

        while self.parsed_output.len() > limit {
            self.parsed_output.pop_front();
        }
    }
}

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
                    let event_analysis_id = match &event {
                        Radare2Event::Ready { analysis_id }
                        | Radare2Event::OpenFailed { analysis_id, .. }
                        | Radare2Event::CommandOutput { analysis_id, .. }
                        | Radare2Event::CommandFailed { analysis_id, .. }
                        | Radare2Event::HexColumnsUpdated { analysis_id, .. }
                        | Radare2Event::HexColumnsFailed { analysis_id, .. }
                        | Radare2Event::Closed { analysis_id } => *analysis_id,
                    };

                    let analysis_exists = self
                        .session
                        .as_ref()
                        .is_some_and(|session| {
                            session
                                .analyses
                                .iter()
                                .any(|analysis| analysis.id == event_analysis_id)
                        });

                    // Ignore events belonging to deleted analyses.
                    if !analysis_exists {
                        continue;
                    }

                    match event {
                        Radare2Event::Ready { analysis_id } => {
                            self.radare2_console
                                .entry(analysis_id)
                                .or_default()
                                .push_output(
                                    "Radare2 session ready.".to_string()
                                );
                        }

                        Radare2Event::OpenFailed {
                            analysis_id,
                            error,
                        } => {
                            self.radare2_console
                                .entry(analysis_id)
                                .or_default()
                                .push_output(
                                    format!("Failed to open session: {}", error)
                                );
                        }

                        Radare2Event::CommandOutput {
                            analysis_id,
                            command: _,
                            output,
                        } => {
                            self.radare2_console
                                .entry(analysis_id)
                                .or_default()
                                .push_output(output);
                        }

                        Radare2Event::CommandFailed {
                            analysis_id,
                            command,
                            error,
                        } => {
                            self.radare2_console
                                .entry(analysis_id)
                                .or_default()
                                .push_output(
                                    format!(
                                        "Command '{}' failed: {}",
                                        command,
                                        error
                                    )
                                );
                        }

                        Radare2Event::HexColumnsUpdated {
                            analysis_id,
                            columns,
                        } => {
                            let console = self
                                .radare2_console
                                .entry(analysis_id)
                                .or_default();

                            console.hex_cols = columns;
                            console.pending_hex_cols = None;
                            console.hex_cols_input = columns.to_string();
                        }

                        Radare2Event::HexColumnsFailed {
                            analysis_id,
                            columns,
                            error,
                        } => {
                            let console = self
                                .radare2_console
                                .entry(analysis_id)
                                .or_default();

                            console.pending_hex_cols = None;
                            console.hex_cols_input =
                                console.hex_cols.to_string();

                            console.push_output(format!(
                                "Unable to set hex.cols={columns}: {error}"
                            ));
                        }

                        Radare2Event::Closed { analysis_id } => {
                            self.radare2_console
                                .entry(analysis_id)
                                .or_default()
                                .push_output(
                                    "Radare2 session closed.".to_string()
                                );
                        }
                    }
                }

                Ok(None) => break,

                Err(error) => {
                    if let Some(analysis_id) = self.active_radare2_analysis {
                        self.radare2_console
                            .entry(analysis_id)
                            .or_default()
                            .push_output(
                                format!("Manager error: {}", error)
                            );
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

        // Clear the active selection if its analysis no longer exists.

        if self.active_radare2_analysis.is_some_and(|analysis_id| {
            !analyses
                .iter()
                .any(|analysis| analysis.id == analysis_id)
        }) {
            self.active_radare2_analysis = None;
        }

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

        let has_sessions = analyses.iter().any(|analysis| {
            self.radare2_manager.has_session(analysis.id)
                || self.radare2_console.contains_key(&analysis.id)
        });

        if !has_sessions {
            ui.label("No Radare2 sessions available.");
            return;
        }

        if !self.radare2_expanded {
            ui.heading("Sessions");

            ui.horizontal_wrapped(|ui| {
                for analysis in &analyses {
                    let has_session =
                        self.radare2_manager.has_session(analysis.id);

                    let has_console =
                        self.radare2_console.contains_key(&analysis.id);

                    if has_session || has_console {
                        ui.selectable_value(
                            &mut self.active_radare2_analysis,
                            Some(analysis.id),
                            format!("{:?} · {}", analysis.mode, analysis.id.0),
                        );
                    }
                }
            });

            ui.separator();
        }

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

        let session_active =
            self.radare2_manager.has_session(analysis_id);

        if self.radare2_expanded {
            ui.horizontal(|ui| {
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        if ui.button("Restore").clicked() {
                            self.radare2_expanded = false;
                        }
                    },
                );
            });
        } else {
            ui.horizontal(|ui| {
                ui.heading("Analysis Workspace");

                if ui.button("Expand").clicked() {
                    self.radare2_expanded = true;
                }
            });

            ui.label(format!("Analysis ID: {}", analysis.id.0));
            ui.label(format!("Mode: {:?}", analysis.mode));

            if session_active {
                ui.label("Radare2 session is active.");
            } else {
                ui.colored_label(
                    egui::Color32::YELLOW,
                    "Radare2 process is not active.",
                );
            }

            ui.separator();
        }

        // -------------------------------------------------
        // 5. Terminal output
        // -------------------------------------------------

        if !self.radare2_expanded {
            ui.heading("Terminal Output");
        }

        let mut hex_cols_to_set = None;

        if let Some(console) =
            self.radare2_console.get_mut(&analysis_id)
        {
            if !self.radare2_expanded {
                ui.horizontal_wrapped(|ui| {
                    ui.label("History limit:");

                    let response = ui.add(
                        egui::TextEdit::singleline(
                            &mut console.max_output_lines_input,
                        )
                        .desired_width(90.0)
                        .char_limit(6),
                    );

                    let enter_pressed =
                        response.has_focus()
                        && ui.input(|input| {
                            input.key_pressed(egui::Key::Enter)
                        });

                    if response.lost_focus() || enter_pressed {
                        if let Ok(value) =
                            console.max_output_lines_input.parse::<usize>()
                        {
                            console.max_output_lines =
                                value.clamp(100, 100_000);
                        }

                        console.max_output_lines_input =
                            console.max_output_lines.to_string();
                    }

                    ui.separator();

                    ui.label("Hex columns:");

                    let response = ui.add_enabled(
                        session_active
                            && console.pending_hex_cols.is_none(),
                        egui::TextEdit::singleline(
                            &mut console.hex_cols_input,
                        )
                        .desired_width(55.0)
                        .char_limit(3),
                    );

                    let enter_pressed =
                        response.has_focus()
                        && ui.input(|input| {
                            input.key_pressed(egui::Key::Enter)
                        });

                    if response.lost_focus() || enter_pressed {
                        match console.hex_cols_input.parse::<usize>() {
                            Ok(value) => {
                                let value = value.clamp(1, 256);

                                console.hex_cols_input =
                                    value.to_string();

                                if session_active
                                    && value != console.hex_cols
                                {
                                    console.pending_hex_cols = Some(value);
                                    hex_cols_to_set = Some(value);
                                }
                            }

                            Err(_) => {
                                console.hex_cols_input =
                                    console.hex_cols.to_string();
                            }
                        }
                    }

                    if console.pending_hex_cols.is_some() {
                        ui.small("Applying...");
                    }
                });
            }

            let limit = console.max_output_lines.max(1);

            while console.parsed_output.len() > limit {
                console.parsed_output.pop_front();
            }
        }

        if let Some(hex_cols) = hex_cols_to_set {
            if let Err(error) = self
                .radare2_manager
                .set_hex_cols(analysis_id, hex_cols)
            {
                if let Some(console) =
                    self.radare2_console.get_mut(&analysis_id)
                {
                    console.pending_hex_cols = None;

                    console.hex_cols_input =
                        console.hex_cols.to_string();

                    console.push_output(format!(
                        "Unable to queue hex.cols={hex_cols}: {error}"
                    ));
                }
            }
        }

        let command_reserved_height =
            ui.text_style_height(&egui::TextStyle::Heading)
            + ui.spacing().interact_size.y
            + ui.spacing().item_spacing.y * 4.0;

        let available_terminal_height =
            (ui.available_height() - command_reserved_height).max(0.0);

        let terminal_max_height = if self.radare2_expanded {
            available_terminal_height
        } else {
            available_terminal_height.clamp(80.0, 400.0)
        };

        if let Some(console) =
            self.radare2_console.get(&analysis_id)
        {
            let row_height =
                ui.text_style_height(&egui::TextStyle::Monospace);

            egui::ScrollArea::both()
                .auto_shrink([false, false])
                .max_height(terminal_max_height)
                .stick_to_bottom(true)
                .show_rows(
                    ui,
                    row_height,
                    console.parsed_output.len(),
                    |ui, row_range| {
                        for row_index in row_range {
                            super::ansi::render_line(
                                ui,
                                &console.parsed_output[row_index],
                            );
                        }
                    },
                );
        }

        ui.separator();

        // -------------------------------------------------
        // 6. Command input and history navigation
        // -------------------------------------------------

        ui.heading("Command");

        let mut command_to_execute = None;

        {
            let console = self
                .radare2_console
                .entry(analysis_id)
                .or_default();

            let command_input_id =
                egui::Id::new(("radare2_command_input", analysis_id));

            let input_has_focus =
                ui.memory(|memory| memory.has_focus(command_input_id));

            // Navigate backwards through command history.
            let history_up = input_has_focus
                && ui.input_mut(|input| {
                    input.consume_key(
                        egui::Modifiers::NONE,
                        egui::Key::ArrowUp,
                    )
                });

            if history_up && !console.command_history.is_empty() {
                match console.history_index {
                    None => {
                        console.history_draft =
                            console.command_input.clone();

                        let index = console.command_history.len() - 1;

                        console.history_index = Some(index);
                        console.command_input =
                            console.command_history[index].clone();
                    }

                    Some(index) if index > 0 => {
                        let index = index - 1;

                        console.history_index = Some(index);
                        console.command_input =
                            console.command_history[index].clone();
                    }

                    _ => {}
                }
            }

            // Navigate forwards through command history.
            let history_down = input_has_focus
                && ui.input_mut(|input| {
                    input.consume_key(
                        egui::Modifiers::NONE,
                        egui::Key::ArrowDown,
                    )
                });

            if history_down {
                if let Some(index) = console.history_index {
                    if index + 1 < console.command_history.len() {
                        let next_index = index + 1;

                        console.history_index = Some(next_index);
                        console.command_input =
                            console.command_history[next_index].clone();
                    } else {
                        console.history_index = None;
                        console.command_input =
                            std::mem::take(&mut console.history_draft);
                    }
                }
            }

            ui.horizontal(|ui| {
                let response = ui.add_enabled(
                    session_active,
                    egui::TextEdit::singleline(
                        &mut console.command_input,
                    )
                    .id(command_input_id)
                    .hint_text("Enter radare2 command...")
                    .desired_width(f32::INFINITY),
                );

                let enter_pressed = response.lost_focus()
                    && ui.input(|input| {
                        input.key_pressed(egui::Key::Enter)
                    });

                let execute_clicked = ui
                    .add_enabled(
                        session_active,
                        egui::Button::new("Execute"),
                    )
                    .clicked();

                if execute_clicked || enter_pressed {
                    let command = console.command_input.trim().to_string();

                    if !command.is_empty() {
                        console.push_output(format!("> {}", command));

                        console.command_history.push(command.clone());
                        console.history_index = None;
                        console.history_draft.clear();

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
                    .push_output(format!("Unable to execute command: {}", error)
                );
            }
        }
    }
}
