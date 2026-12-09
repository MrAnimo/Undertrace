
use eframe::egui::{self, Color32, RichText};

struct AnsiStyle {
    foreground: Color32,
    bold: bool,
}

impl AnsiStyle {
    fn new(default_color: Color32) -> Self {
        Self {
            foreground: default_color,
            bold: false,
        }
    }

    fn reset(&mut self, default_color: Color32) {
        self.foreground = default_color;
        self.bold = false;
    }

    fn apply_sgr(&mut self, codes: &[u8], default_color: Color32) {
        let mut index = 0;

        while index < codes.len() {
            match codes[index] {
                0 => self.reset(default_color),
                1 => self.bold = true,
                22 => self.bold = false,

                30..=37 => {
                    self.foreground = basic_color(codes[index] - 30);
                }

                39 => self.foreground = default_color,

                90..=97 => {
                    self.foreground = bright_color(codes[index] - 90);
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

struct AnsiSpan {
    text: String,
    style: AnsiStyle,
}

fn push_span(
    lines: &mut Vec<Vec<AnsiSpan>>,
    current_text: &mut String,
    style: &AnsiStyle,
) {
    if !current_text.is_empty() {
        lines.last_mut().unwrap().push(AnsiSpan {
            text: std::mem::take(current_text),
            style: AnsiStyle {
                foreground: style.foreground,
                bold: style.bold,
            },
        });
    }
}

fn parse_ansi(input: &str, default_color: Color32) -> Vec<Vec<AnsiSpan>> {
    let mut lines = vec![Vec::new()];
    let mut current_text = String::new();
    let mut style = AnsiStyle::new(default_color);

    let mut index = 0;

    while index < input.len() {
        let remaining = &input[index..];

        if remaining.starts_with("\x1b[") {
            push_span(&mut lines, &mut current_text, &style);

            let sequence_start = index + 2;

            if let Some(relative_end) = input[sequence_start..].find('m') {
                let sequence_end = sequence_start + relative_end;

                let codes: Vec<u8> = if sequence_end == sequence_start {
                    vec![0]
                } else {
                    input[sequence_start..sequence_end]
                        .split(';')
                        .filter_map(|value| value.parse::<u8>().ok())
                        .collect()
                };

                if !codes.is_empty() {
                    style.apply_sgr(&codes, default_color);
                }

                index = sequence_end + 1;
                continue;
            }

            current_text.push('\x1b');
            index += 1;
            continue;
        }

        let character = remaining.chars().next().unwrap();

        if character == '\n' {
            push_span(&mut lines, &mut current_text, &style);
            lines.push(Vec::new());
        } else if character != '\r' {
            current_text.push(character);
        }

        index += character.len_utf8();
    }

    push_span(&mut lines, &mut current_text, &style);

    lines
}

pub(super) fn render(ui: &mut egui::Ui, input: &str) {
    let default_color = ui.visuals().text_color();
    let lines = parse_ansi(input, default_color);

    for line in lines {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;

            for span in line {
                let mut text = RichText::new(span.text)
                    .monospace()
                    .color(span.style.foreground);

                if span.style.bold {
                    text = text.strong();
                }

                ui.label(text);
            }
        });
    }
}