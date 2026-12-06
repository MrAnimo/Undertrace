use eframe::egui;

#[derive(Default)]
struct UndertraceApp {
    selected_view: View,
}

#[derive(Default, PartialEq, Clone, Copy)]
enum View {
    #[default]
    Overview,
    Artifacts,
    Observations,
    Hypotheses,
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

                    ui.label("Welcome to Undertrace.");

                    ui.separator();

                    ui.label("No investigation session loaded.");

                    ui.add_space(12.0);

                    ui.horizontal(|ui| {
                        ui.label("Artifacts");
                        ui.label("0");
                    });

                    ui.horizontal(|ui| {
                        ui.label("Observations");
                        ui.label("0");
                    });

                    ui.horizontal(|ui| {
                        ui.label("Hypotheses");
                        ui.label("0");
                    });
                }

                View::Artifacts => {
                    ui.heading("Artifacts");
                    ui.label("No artifacts loaded.");
                }

                View::Observations => {
                    ui.heading("Observations");
                    ui.label("No observations recorded.");
                }

                View::Hypotheses => {
                    ui.heading("Hypotheses");
                    ui.label("No hypotheses created.");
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
