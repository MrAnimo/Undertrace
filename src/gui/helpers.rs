use eframe::egui;

use crate::domain::target::TargetCategory;

pub(in crate::gui) fn optional_field(value: &str) -> Option<String> {
    let value = value.trim();

    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

pub(in crate::gui) fn target_category_label(
    category: TargetCategory,
) -> &'static str {
    match category {
        TargetCategory::Unclassified => "Unclassified",
        TargetCategory::Device => "Device",
        TargetCategory::System => "System",
        TargetCategory::Process => "Process",
        TargetCategory::Component => "Component",
        TargetCategory::Other => "Other",
    }
}

pub(in crate::gui) fn target_category_selector(
    ui: &mut egui::Ui,
    category: &mut TargetCategory,
) {
    egui::ComboBox::from_label("Category")
        .selected_text(target_category_label(*category))
        .show_ui(ui, |ui| {
            ui.selectable_value(category, TargetCategory::Unclassified, "Unclassified");
            ui.selectable_value(category, TargetCategory::Device, "Device");
            ui.selectable_value(category, TargetCategory::System, "System");
            ui.selectable_value(category, TargetCategory::Process, "Process");
            ui.selectable_value(category, TargetCategory::Component, "Component");
            ui.selectable_value(category, TargetCategory::Other, "Other");
        });
}
