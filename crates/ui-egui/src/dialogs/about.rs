use super::Dialog;

/// Help ▸ About SheetsWaraq: the app, its version and where to reach Waraq.
pub(super) fn about(ui: &mut egui::Ui, _d: &mut Dialog) {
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
    ui.label(egui::RichText::new(copyright(ui)).small());
}

/// Licences and Notices: the open-source parts, whose full texts ship beside the program.
pub(super) fn notices(ui: &mut egui::Ui) {
    let lang = crate::i18n::current(ui.ctx());
    ui.label(lang.tr("This program includes open-source components under the MIT, Apache 2.0 and SIL Open Font licences."));
    ui.add_space(8.0);
    ui.label(lang.tr("Their full texts and their owners' notices are in the licenses folder beside the program."));
    ui.add_space(8.0);
    ui.label(egui::RichText::new(copyright(ui)).small());
}

/// The copyright line in the language of the window, with no mixed scripts.
fn copyright(ui: &egui::Ui) -> &'static str {
    if crate::i18n::current(ui.ctx()) == crate::i18n::Language::Ar { "© 2026 ورق للبرمجيات" } else { "Copyright © 2026 Waraq Software" }
}
