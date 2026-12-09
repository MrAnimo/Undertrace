use eframe::egui;
use std::path::PathBuf;
use std::collections::HashMap;

use crate::domain::ids::{AnalysisId, ArtifactId, TargetId};
use crate::domain::session::InvestigationSession;
use crate::domain::target::TargetCategory;
use crate::gui::theme::config::ThemeConfig;
use crate::gui::theme::style::apply_style;
use crate::analysis::manager::Radare2Manager;

pub(super) struct Radare2ConsoleState {
    pub(super) command_input: String,
    pub(super) output: Vec<String>,
}

impl Default for Radare2ConsoleState {
    fn default() -> Self {
        Self {
            command_input: String::new(),
            output: Vec::new(),
        }
    }
}

pub struct UndertraceApp {
    pub(super) theme: ThemeConfig,
    theme_applied: bool,
    pub(super) selected_view: View,
    pub(super) session: Option<InvestigationSession>,
    pub(super) radare2_manager: Radare2Manager,
    pub(super) active_radare2_analysis: Option<AnalysisId>,
    pub(super) radare2_console: HashMap<AnalysisId, Radare2ConsoleState>,

    pub(super) new_artifact_name: String,
    pub(super) new_artifact_description: String,
    pub(super) new_artifact_path: Option<PathBuf>,
    pub(super) new_artifact_format: String,
    pub(super) new_artifact_architecture: String,
    pub(super) new_artifact_source: String,

    pub(super) editing_artifact: Option<ArtifactId>,
    pub(super) edit_artifact_name: String,
    pub(super) edit_artifact_description: String,
    pub(super) edit_artifact_path: Option<PathBuf>,
    pub(super) edit_artifact_format: String,
    pub(super) edit_artifact_architecture: String,
    pub(super) edit_artifact_source: String,

    pub(super) selected_target_for_artifact: Option<TargetId>,

    pub(super) new_target_name: String,
    pub(super) new_target_description: String,
    pub(super) new_target_category: TargetCategory,

    pub(super) editing_target: Option<TargetId>,
    pub(super) edit_target_name: String,
    pub(super) edit_target_description: String,
    pub(super) edit_target_category: TargetCategory,

    pub(super) selected_artifact_for_target: Option<ArtifactId>,
    pub(super) selected_artifact_for_analysis: Option<ArtifactId>,
}

#[derive(Default, PartialEq, Clone, Copy)]
pub enum View {
    #[default]
    Overview,
    Targets,
    Artifacts,
    Analyses,
    Radare2,
    Observations,
    Hypotheses,
    Evidence,
}

impl Default for UndertraceApp {
    fn default() -> Self {
        Self {
            theme: ThemeConfig::default(),
            theme_applied: false,
            selected_view: View::Overview,
            session: Some(InvestigationSession::new("Untitled Investigation")),
            radare2_manager: Radare2Manager::default(),
            active_radare2_analysis: None,
            radare2_console: HashMap::new(),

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
            selected_artifact_for_analysis: None,
        }
    }
}

impl UndertraceApp {
    pub fn show_current_view(&mut self, ui: &mut egui::Ui) {
        match self.selected_view {
            View::Overview => self.show_overview(ui),
            View::Artifacts => self.show_artifacts(ui),
            View::Analyses => self.show_analyses(ui),
            View::Radare2 => self.show_radare2(ui),
            View::Observations => self.show_observations(ui),
            View::Hypotheses => self.show_hypotheses(ui),
            View::Evidence => self.show_evidence(ui),
            View::Targets => self.show_targets(ui),
        }
    }
}

impl eframe::App for UndertraceApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.theme_applied {
            apply_style(
                ui.ctx(),
                &self.theme.style,
                &self.theme.colors,
            );

            self.theme_applied = true;
        }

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

                ui.selectable_value(&mut self.selected_view, View::Overview, "Overview");
                ui.selectable_value(&mut self.selected_view, View::Artifacts, "Artifacts");
                ui.selectable_value(&mut self.selected_view, View::Analyses, "Analyses");
                ui.selectable_value(&mut self.selected_view, View::Radare2, "Radare2");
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
                self.show_current_view(ui);
            });
        });
    }
}
