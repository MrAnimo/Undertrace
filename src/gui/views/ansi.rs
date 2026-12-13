
use eframe::egui::{self, Color32, RichText};

use crate::gui::app::{
    Radare2AnsiSpan,
    Radare2ParsedLine,
};

#[derive(Clone, Copy)]
struct AnsiStyle {
    foreground: Option<Color32>,
    bold: bool,
}

pub(super) struct AnsiParseResult {
    pub(super) lines: Vec<Radare2ParsedLine>,
    pub(super) clear_screen: bool,
}

impl AnsiStyle {
    fn new() -> Self {
        Self {
            foreground: None,
            bold: false,
        }
    }

    fn reset(&mut self) {
        self.foreground = None;
        self.bold = false;
    }

    fn apply_sgr(&mut self, codes: &[u8]) {
        let mut index = 0;

        while index < codes.len() {
            match codes[index] {
                0 => self.reset(),
                1 => self.bold = true,
                22 => self.bold = false,

                30..=37 => {
                    self.foreground =
                        Some(basic_color(codes[index] - 30));
                }

                39 => self.foreground = None,

                90..=97 => {
                    self.foreground =
                        Some(bright_color(codes[index] - 90));
                }

                _ => {}
            }

            index += 1;
        }
    }
}

fn basic_color(index: u8) -> Color32 {
    match index {
        0 => Color32::from_rgb(0, 0, 0),
        1 => Color32::from_rgb(205, 49, 49),
        2 => Color32::from_rgb(13, 188, 121),
        3 => Color32::from_rgb(229, 229, 16),
        4 => Color32::from_rgb(36, 114, 200),
        5 => Color32::from_rgb(188, 63, 188),
        6 => Color32::from_rgb(17, 168, 205),
        7 => Color32::from_rgb(229, 229, 229),
        _ => Color32::LIGHT_GRAY,
    }
}

fn bright_color(index: u8) -> Color32 {
    match index {
        0 => Color32::from_rgb(102, 102, 102),
        1 => Color32::from_rgb(241, 76, 76),
        2 => Color32::from_rgb(35, 209, 139),
        3 => Color32::from_rgb(245, 245, 67),
        4 => Color32::from_rgb(59, 142, 234),
        5 => Color32::from_rgb(214, 112, 214),
        6 => Color32::from_rgb(41, 184, 219),
        7 => Color32::from_rgb(255, 255, 255),
        _ => Color32::WHITE,
    }
}

fn push_span(
    lines: &mut Vec<Radare2ParsedLine>,
    current_text: &mut String,
    style: AnsiStyle,
) {
    if !current_text.is_empty() {
        lines.last_mut().unwrap().spans.push(
            Radare2AnsiSpan {
                text: std::mem::take(current_text),
                foreground: style.foreground,
                bold: style.bold,
            },
        );
    }
}

/// Parses ANSI sequences once when output arrives.
pub(super) fn parse(input: &str) -> AnsiParseResult {
    let mut lines = vec![Radare2ParsedLine::default()];
    let mut current_text = String::new();
    let mut style = AnsiStyle::new();
    let mut clear_screen = false;

    let mut index = 0;

    while index < input.len() {
        let remaining = &input[index..];

        if remaining.starts_with("\x1b[") {
            push_span(
                &mut lines,
                &mut current_text,
                style,
            );

            let sequence_start = index + 2;

            let sequence_end = input[sequence_start..]
                .char_indices()
                .find(|(_, character)| {
                    ('@'..='~').contains(character)
                });

            if let Some((relative_end, final_character)) =
                sequence_end
            {
                let parameter_end =
                    sequence_start + relative_end;

                let parameters =
                    &input[sequence_start..parameter_end];

                match final_character {
                    // Select Graphic Rendition.
                    'm' => {
                        let codes: Vec<u8> =
                            if parameters.is_empty() {
                                vec![0]
                            } else {
                                parameters
                                    .split(';')
                                    .filter_map(|value| {
                                        value.parse::<u8>().ok()
                                    })
                                    .collect()
                            };

                        if !codes.is_empty() {
                            style.apply_sgr(&codes);
                        }
                    }

                    // Erase Display.
                    'J' => {
                        let mode = parameters
                            .parse::<u8>()
                            .unwrap_or(0);

                        if mode == 2 {
                            clear_screen = true;
                        }
                    }

                    // Cursor Position.
                    // We don't emulate cursor movement yet.
                    'H' => {}

                    _ => {}
                }

                index = parameter_end
                    + final_character.len_utf8();

                continue;
            }

            // Incomplete escape sequence.
            current_text.push('\x1b');
            index += 1;
            continue;
        }

        let character = remaining.chars().next().unwrap();

        if character == '\n' {
            push_span(
                &mut lines,
                &mut current_text,
                style,
            );

            lines.push(Radare2ParsedLine::default());
        } else if character != '\r' {
            current_text.push(character);
        }

        index += character.len_utf8();
    }

    push_span(
        &mut lines,
        &mut current_text,
        style,
    );

    AnsiParseResult {
        lines,
        clear_screen,
    }
}

/// Renders an already parsed terminal line.
pub(super) fn render_line(
    ui: &mut egui::Ui,
    line: &Radare2ParsedLine,
) {
    let default_color = ui.visuals().text_color();

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;

        if line.spans.is_empty() {
            ui.label(" ");
            return;
        }

        for span in &line.spans {
            let mut text = RichText::new(span.text.clone())
                .monospace()
                .color(
                    span.foreground.unwrap_or(default_color)
                );

            if span.bold {
                text = text.strong();
            }

            ui.add(egui::Label::new(text).extend());
        }
    });
}
