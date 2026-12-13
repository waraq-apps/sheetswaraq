use super::Dialog;

/// Help ▸ About SheetsWaraq: the app, its contributors and the AI models that helped. The credits
/// are compiled in (`crate::credits`, docs/contributors.md).
pub(super) fn about(ui: &mut egui::Ui, d: &mut Dialog) {
    ui.horizontal(|ui| {
        for tab in ["About"] {
            if ui.selectable_label(d.tab == tab, tab).clicked() {
                d.tab = tab.to_string();
            }
        }
    });
    ui.separator();
    match d.tab.as_str() {
        "Contributors" => crate::credits::contributors_ui(ui),
        "Models" => crate::credits::models_ui(ui),
        _ => {
            ui.heading(crate::i18n::current(ui.ctx()).tr(crate::channel::name()));
            ui.label(format!("Version {}", crate::channel::version()));
            if let Some(commit) = crate::channel::commit() {
                ui.label(egui::RichText::new(format!("Built from {commit}")).small());
            }
            ui.add_space(4.0);
            ui.label(crate::i18n::current(ui.ctx()).tr("A fast, native spreadsheet by Waraq."));
            ui.hyperlink_to("waraqapps.com", "https://waraqapps.com");
        }
    }
}
