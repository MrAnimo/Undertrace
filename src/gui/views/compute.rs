
use eframe::egui;

use crate::compute::{
    ComputeOperation,
    ComputePolicy,
};

use crate::gui::app::UndertraceApp;

impl UndertraceApp {
    pub(in crate::gui) fn show_compute(
        &mut self,
        ui: &mut egui::Ui,
    ) {
        ui.heading("Compute");
        ui.label("Hardware acceleration and compute execution");

        ui.separator();

        // --------------------------------------------------
        // Runtime status
        // --------------------------------------------------

        ui.heading("Runtime");

        if let Some(error) = &self.compute_runtime_error {
            ui.colored_label(egui::Color32::RED, error);
        } else if self.compute_worker_stopped {
            ui.colored_label(
                egui::Color32::RED,
                "Compute worker stopped.",
            );
        } else if self.compute_runtime_ready {
            ui.colored_label(
                egui::Color32::GREEN,
                "Compute runtime ready.",
            );
        } else {
            ui.label("Detecting adapters and initializing backends...");
        }

        if self.compute_runtime_ready {
            ui.label(format!(
                "Initialized GPU backends: {}",
                self.compute_gpu_backend_count
            ));
        }

        ui.separator();

        // --------------------------------------------------
        // Hardware
        // --------------------------------------------------

        ui.heading("Hardware");

        let adapters = self
            .compute_capabilities
            .as_ref()
            .map(|capabilities| capabilities.adapters.clone())
            .unwrap_or_default();

        if let Some(capabilities) = &self.compute_capabilities {
            ui.label(format!(
                "CPU available: {}",
                capabilities.cpu_available
            ));

            ui.label(format!(
                "Detected adapters: {}",
                capabilities.adapter_count()
            ));

            ui.label(format!(
                "GPU accelerators: {}",
                capabilities.accelerator_adapter_count()
            ));
        }

        if adapters.is_empty() {
            ui.label("No adapters detected yet.");
        } else {
            for adapter in &adapters {
                ui.group(|ui| {
                    ui.heading(&adapter.name);

                    ui.label(format!("ID: {}", adapter.id));
                    ui.label(format!(
                        "Type: {}",
                            match &adapter.device_type {
                                crate::compute::ComputeDeviceType::DiscreteGpu => "Discrete GPU",
                                crate::compute::ComputeDeviceType::IntegratedGpu => "Integrated GPU",
                                crate::compute::ComputeDeviceType::VirtualGpu => "Virtual GPU",
                                crate::compute::ComputeDeviceType::Cpu => "CPU",
                                crate::compute::ComputeDeviceType::Other => "Other",
                            }
                    ));
                    ui.label(format!("Backend: {}", adapter.backend));
                    ui.label(format!("Driver: {}", adapter.driver));

                    ui.horizontal(|ui| {
                        ui.label("Compute support:");

                        if adapter.compute_supported {
                            ui.colored_label(
                                egui::Color32::GREEN,
                                "Available",
                            );
                        } else {
                            ui.colored_label(
                                egui::Color32::YELLOW,
                                "Unavailable",
                            );
                        }
                    });

                    ui.label(format!(
                        "GPU accelerator eligible: {}",
                        adapter.device_type.is_gpu_accelerator()
                            && adapter.compute_supported
                    ));
                });
            }
        }

        ui.separator();

        // --------------------------------------------------
        // Execution settings
        // --------------------------------------------------

        ui.heading("Execution Settings");

        ui.horizontal(|ui| {
            ui.label("Policy:");

            egui::ComboBox::from_id_salt("compute_policy")
                .selected_text(match self.compute_policy {
                    ComputePolicy::Auto => "Auto",
                    ComputePolicy::CpuOnly => "CPU Only",
                    ComputePolicy::GpuOnly => "GPU Only",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.compute_policy,
                        ComputePolicy::Auto,
                        "Auto",
                    );

                    ui.selectable_value(
                        &mut self.compute_policy,
                        ComputePolicy::CpuOnly,
                        "CPU Only",
                    );

                    ui.selectable_value(
                        &mut self.compute_policy,
                        ComputePolicy::GpuOnly,
                        "GPU Only",
                    );
                });
        });

        let selected_adapter_name = self
            .compute_selected_adapter
            .as_ref()
            .and_then(|id| {
                adapters.iter().find(|adapter| &adapter.id == id)
            })
            .map(|adapter| adapter.name.as_str())
            .unwrap_or("Automatic selection");

        ui.horizontal(|ui| {
            ui.label("GPU Adapter:");

            egui::ComboBox::from_id_salt("compute_adapter")
                .selected_text(selected_adapter_name)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.compute_selected_adapter,
                        None,
                        "Automatic selection",
                    );

                    for adapter in &adapters {
                        let eligible =
                            adapter.compute_supported
                                && adapter.device_type.is_gpu_accelerator();

                        if eligible {
                            ui.selectable_value(
                                &mut self.compute_selected_adapter,
                                Some(adapter.id.clone()),
                                &adapter.name,
                            );
                        }
                    }
                });
        });

        ui.label(
            "The adapter selection is ignored when using CPU Only.",
        );

        ui.separator();

        // --------------------------------------------------
        // Execution workspace
        // --------------------------------------------------

        ui.heading("Execution Workspace");

        ui.label("Operation: Vector Addition");
        ui.label("C[i] = A[i] + B[i]");
        ui.label("Input size: 5 elements");

        let can_execute =
            self.compute_runtime_ready
                && !self.compute_worker_stopped;

        if ui
            .add_enabled(
                can_execute,
                egui::Button::new("Execute Vector Addition"),
            )
            .clicked()
        {
            let operation = ComputeOperation::VectorAdd {
                lhs: vec![1.0, 2.0, 3.0, 4.0, 5.0],
                rhs: vec![10.0, 20.0, 30.0, 40.0, 50.0],
            };

            let adapter_id =
                if self.compute_policy == ComputePolicy::CpuOnly {
                    None
                } else {
                    self.compute_selected_adapter.clone()
                };

            if let Some(runtime) = self.compute_runtime.as_mut() {
                match runtime.submit(
                    operation,
                    self.compute_policy,
                    adapter_id,
                ) {
                    Ok(request_id) => {
                        self.compute_pending.insert(
                            request_id,
                            "Vector Addition".to_string(),
                        );

                        self.compute_last_error = None;
                    }

                    Err(error) => {
                        self.compute_runtime_error = Some(error);
                    }
                }
            }
        }

        if !self.compute_pending.is_empty() {
            ui.separator();
            ui.heading("Pending Operations");

            for (request_id, description) in &self.compute_pending {
                ui.label(format!(
                    "{} · Request {}",
                    description,
                    request_id.0
                ));
            }
        }

        // --------------------------------------------------
        // Last execution
        // --------------------------------------------------

        if let Some((request_id, execution)) =
            &self.compute_last_execution
        {
            ui.separator();
            ui.heading("Last Execution");

            ui.label(format!("Request ID: {}", request_id.0));
            ui.label(format!("Backend: {}", execution.backend_name()));

            ui.label(format!(
                "Adapter: {}",
                execution.adapter_id.as_deref().unwrap_or("None")
            ));

            ui.label(format!(
                "Fallback: {}",
                    match &execution.fallback_reason {
                        None => "Not used".to_string(),
                        Some(reason) => format!("{reason:?}"),
                    }
            ));

            ui.label("Result:");

            match &execution.result {
                crate::compute::ComputeResult::Vector(values) => {
                    ui.monospace(format!("{values:?}"));
                }
            }
        }

        if let Some((request_id, error)) = &self.compute_last_error {
            ui.separator();
            ui.heading("Execution Error");

            ui.label(format!("Request ID: {}", request_id.0));
            ui.colored_label(egui::Color32::RED, error);
        }
    }
}
