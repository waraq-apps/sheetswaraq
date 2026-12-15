use super::Dialog;

/// Help ▸ About SheetsWaraq: the app, its contributors and the AI models that helped. The credits
/// are compiled in (`crate::credits`, docs/contributors.md).
pub(super) fn about(ui: &mut egui::Ui, d: &mut Dialog) {
    ui.horizontal(|ui| {
        for tab in ["About"] {
            if ui.selectable_label(d.tab == tab, crate::i18n::current(ui.ctx()).tr(tab)).clicked() {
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
            ui.label(crate::i18n::current(ui.ctx()).tr_fill("Version {version}", &[("version", &crate::channel::version().to_string())]));
            if let Some(commit) = crate::channel::commit() {
                ui.label(egui::RichText::new(crate::i18n::current(ui.ctx()).tr_fill("Built from {commit}", &[("commit", &commit.to_string())])).small());
            }
            ui.add_space(4.0);
            ui.label(crate::i18n::current(ui.ctx()).tr("A fast, native spreadsheet by Waraq."));
            ui.hyperlink_to("waraqapps.com", "https://waraqapps.com");
            ui.add_space(8.0);
            ui.hyperlink_to(crate::i18n::current(ui.ctx()).tr("Send feedback or report a problem"), "https://github.com/waraq-apps/sheetswaraq/issues/new");
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Copyright (c) 2026 عارف أبورويس — ورق").small());
            ui.label(egui::RichText::new(crate::i18n::current(ui.ctx()).tr("Open source under the MIT and Apache 2.0 licences; see the licenses folder.")).small());
        }
    }
}
