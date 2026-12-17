use super::Dialog;

/// The logo, decoded once and kept as a texture.
fn logo(ui: &egui::Ui) -> Option<egui::TextureHandle> {
    let id = egui::Id::new("about_logo");
    if let Some(texture) = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(texture);
    }
    let rgba = image::load_from_memory(include_bytes!("../../../../assets/app-icon/hicolor/128x128/apps/com.waraqapps.sheetswaraq.png")).ok()?.into_rgba8();
    let color = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
    let texture = ui.ctx().load_texture("about logo", color, egui::TextureOptions::LINEAR);
    ui.ctx().data_mut(|d| d.insert_temp(id, texture.clone()));
    Some(texture)
}

/// Help ▸ About SheetsWaraq: the logo, the app, its version and where to reach Waraq, with an OK.
pub(super) fn about(ui: &mut egui::Ui, _d: &mut Dialog, open: &mut bool) {
    let lang = crate::i18n::current(ui.ctx());
    let rtl = crate::rtl::on(ui.ctx());
    ui.add_space(4.0);
    let layout = if rtl { egui::Layout::right_to_left(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Min) };
    ui.with_layout(layout, |ui| {
        if let Some(texture) = logo(ui) {
            ui.add(egui::Image::new(&texture).fit_to_exact_size(egui::vec2(56.0, 56.0)));
        }
        ui.add_space(12.0);
        crate::rtl::vertical(ui, |ui| {
            ui.heading(lang.tr(crate::channel::name()));
            ui.label(lang.tr_fill("Version {version}", &[("version", &crate::channel::version().to_string())]));
            if let Some(commit) = crate::channel::commit() {
                ui.label(egui::RichText::new(lang.tr_fill("Built from {commit}", &[("commit", &commit.to_string())])).small());
            }
        });
    });
    ui.add_space(10.0);
    crate::rtl::vertical(ui, |ui| {
        ui.label(lang.tr("A fast, native spreadsheet by Waraq."));
        ui.hyperlink_to("waraqapps.com", "https://waraqapps.com");
        ui.add_space(6.0);
        ui.hyperlink_to(lang.tr("Send feedback or report a problem"), "https://github.com/waraq-apps/sheetswaraq/issues/new");
        ui.add_space(8.0);
        ui.label(egui::RichText::new(copyright(ui)).small());
    });
    ui.add_space(12.0);
    ui.with_layout(crate::rtl::end(ui.ctx()), |ui| {
        if ui.add(egui::Button::new(lang.tr("OK")).min_size(egui::vec2(92.0, 30.0))).clicked() {
            *open = false;
        }
    });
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
