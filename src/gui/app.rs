use eframe::egui;
use std::path::PathBuf;
use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

use crate::domain::ids::{
    AnalysisId,
    ArtifactId,
    EvidenceId,
    HypothesisId,
    ObservationId,
    TargetId,
};
use crate::domain::session::InvestigationSession;
use crate::domain::target::TargetCategory;
use crate::gui::theme::config::ThemeConfig;
use crate::gui::theme::style::apply_style;
use crate::analysis::manager::Radare2Manager;
use crate::compute::{
    ComputeCapabilities,
    ComputeExecution,
    ComputePolicy,
    ComputeRequestId,
    ComputeRuntime,
    ComputeRuntimeEvent,
};

#[derive(Debug, Clone)]
pub(super) struct Radare2AnsiSpan {
    pub(super) text: String,
    pub(super) foreground: Option<egui::Color32>,
    pub(super) bold: bool,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Radare2ParsedLine {
    pub(super) spans: Vec<Radare2AnsiSpan>,
}

pub(super) struct Radare2ConsoleState {
    pub(super) command_input: String,

    // Parsed ANSI output with a configurable history limit.
    pub(super) parsed_output: VecDeque<Radare2ParsedLine>,
    pub(super) max_output_lines: usize,

    pub(super) command_history: Vec<String>,
    pub(super) history_index: Option<usize>,
    pub(super) history_draft: String,

    pub(super) hex_cols: usize,
    pub(super) hex_cols_input: String,
    pub(super) pending_hex_cols: Option<usize>,

    // Editing for History limit
    pub(super) max_output_lines_input: String,
}

impl Default for Radare2ConsoleState {
    fn default() -> Self {
        Self {
            command_input: String::new(),
            parsed_output: VecDeque::new(),
            max_output_lines: 5_000,
            command_history: Vec::new(),
            history_index: None,
            history_draft: String::new(),
            max_output_lines_input: "5000".to_string(),
            hex_cols: 16,
            hex_cols_input: "16".to_string(),
            pending_hex_cols: None,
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
    pub(super) radare2_expanded: bool,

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

    // Compute runtime
    pub(super) compute_runtime: Option<ComputeRuntime>,
    pub(super) compute_runtime_error: Option<String>,
    pub(super) compute_runtime_ready: bool,
    pub(super) compute_worker_stopped: bool,

    // Compute hardware and configuration
    pub(super) compute_capabilities: Option<ComputeCapabilities>,
    pub(super) compute_gpu_backend_count: usize,
    pub(super) compute_policy: ComputePolicy,
    pub(super) compute_selected_adapter: Option<String>,

    // Compute execution state
    pub(super) compute_pending: HashMap<ComputeRequestId, String>,
    pub(super) compute_last_execution: Option<(ComputeRequestId, ComputeExecution)>,
    pub(super) compute_last_error: Option<(ComputeRequestId, String)>,

    // Observation Management
    pub(super) new_observation_kind: String,
    pub(super) new_observation_data: String,
    pub(super) new_observation_artifact: Option<ArtifactId>,
    pub(super) new_observation_target: Option<TargetId>,

    pub(super) editing_observation: Option<ObservationId>,
    pub(super) edit_observation_kind: String,
    pub(super) edit_observation_data: String,
    pub(super) edit_observation_artifact: Option<ArtifactId>,
    pub(super) edit_observation_target: Option<TargetId>,

    pub(super) observation_error: Option<String>,

    // Evidence Management
    pub(super) new_evidence_observation: Option<ObservationId>,
    pub(super) new_evidence_interpretation: String,

    pub(super) editing_evidence: Option<EvidenceId>,
    pub(super) edit_evidence_observation: Option<ObservationId>,
    pub(super) edit_evidence_interpretation: String,

    pub(super) selected_hypothesis_for_evidence: Option<HypothesisId>,
    pub(super) evidence_error: Option<String>,
}

#[derive(Default, PartialEq, Clone, Copy)]
pub enum View {
    #[default]
    Overview,
    Targets,
    Artifacts,
    Analyses,
    Compute,
    Radare2,
    Observations,
    Hypotheses,
    Evidence,
}

impl Default for UndertraceApp {
    fn default() -> Self {
        let (compute_runtime, compute_runtime_error) =
            match ComputeRuntime::new() {
                Ok(runtime) => (Some(runtime), None),
                Err(error) => (None, Some(error.to_string())),
            };

        Self {
            theme: ThemeConfig::default(),
            theme_applied: false,
            selected_view: View::Overview,
            session: Some(InvestigationSession::new("Untitled Investigation")),
            radare2_manager: Radare2Manager::default(),
            active_radare2_analysis: None,
            radare2_console: HashMap::new(),
            radare2_expanded: false,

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

            compute_runtime,
            compute_runtime_error,
            compute_runtime_ready: false,
            compute_worker_stopped: false,

            compute_capabilities: None,
            compute_gpu_backend_count: 0,
            compute_policy: ComputePolicy::Auto,
            compute_selected_adapter: None,

            compute_pending: HashMap::new(),
            compute_last_execution: None,
            compute_last_error: None,

            new_observation_kind: String::new(),
            new_observation_data: String::from("{}"),
            new_observation_artifact: None,
            new_observation_target: None,

            editing_observation: None,
            edit_observation_kind: String::new(),
            edit_observation_data: String::from("{}"),
            edit_observation_artifact: None,
            edit_observation_target: None,

            observation_error: None,

            new_evidence_observation: None,
            new_evidence_interpretation: String::new(),

            editing_evidence: None,
            edit_evidence_observation: None,
            edit_evidence_interpretation: String::new(),

            selected_hypothesis_for_evidence: None,
            evidence_error: None,
        }
    }
}

impl UndertraceApp {
    pub fn show_current_view(&mut self, ui: &mut egui::Ui) {
        match self.selected_view {
            View::Overview => self.show_overview(ui),
            View::Artifacts => self.show_artifacts(ui),
            View::Analyses => self.show_analyses(ui),
            View::Compute => self.show_compute(ui),
            View::Radare2 => self.show_radare2(ui),
            View::Observations => self.show_observations(ui),
            View::Hypotheses => self.show_hypotheses(ui),
            View::Evidence => self.show_evidence(ui),
            View::Targets => self.show_targets(ui),
        }
    }

    fn process_compute_events(&mut self, ctx: &egui::Context) {
        let mut events = Vec::new();
        let mut disconnected = false;

        if let Some(runtime) = &self.compute_runtime {
            loop {
                match runtime.try_recv_event() {
                    Ok(event) => events.push(event),

                    Err(TryRecvError::Empty) => break,

                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }

        for event in events {
            match event {
                ComputeRuntimeEvent::Initializing => {
                    self.compute_runtime_ready = false;
                }

                ComputeRuntimeEvent::Ready {
                    capabilities,
                    gpu_backend_count,
                } => {
                    self.compute_capabilities = Some(capabilities);
                    self.compute_gpu_backend_count = gpu_backend_count;
                    self.compute_runtime_ready = true;
                    self.compute_worker_stopped = false;
                    self.compute_runtime_error = None;
                }

                ComputeRuntimeEvent::ExecutionCompleted {
                    request_id,
                    execution,
                } => {
                    self.compute_pending.remove(&request_id);
                    self.compute_last_error = None;
                    self.compute_last_execution =
                        Some((request_id, execution));
                }

                ComputeRuntimeEvent::ExecutionFailed {
                    request_id,
                    error,
                } => {
                    self.compute_pending.remove(&request_id);
                    self.compute_last_error =
                        Some((request_id, error));
                }

                ComputeRuntimeEvent::Stopped => {
                    self.compute_worker_stopped = true;
                    self.compute_runtime_ready = false;
                }
            }
        }

        if disconnected {
            self.compute_worker_stopped = true;
            self.compute_runtime_ready = false;
        }

        if (self.compute_runtime.is_some()
            && !self.compute_runtime_ready
            && !self.compute_worker_stopped)
            || !self.compute_pending.is_empty()
        {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

impl eframe::App for UndertraceApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.process_compute_events(ui.ctx());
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
                        ui.label("v0.2.0");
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
                ui.selectable_value(&mut self.selected_view, View::Compute, "Compute");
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
            if self.selected_view == View::Radare2 {
                self.show_current_view(ui);
            } else {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.show_current_view(ui);
                });
            }
        });
    }

    fn on_exit(&mut self) {
        eprintln!("[Undertrace] eframe called on_exit()");

        if let Some(runtime) = self.compute_runtime.as_mut() {
            match runtime.shutdown() {
                Ok(()) => {
                    eprintln!("[Undertrace] Compute Runtime stopped.");

                    self.compute_worker_stopped = true;
                    self.compute_runtime_ready = false;
                }

                Err(error) => {
                    eprintln!(
                        "[Undertrace] Compute Runtime shutdown failed: {error}"
                    );

                    self.compute_runtime_error = Some(
                        format!("Compute Runtime shutdown failed: {error}")
                    );
                }
            }
        }
    }
}
