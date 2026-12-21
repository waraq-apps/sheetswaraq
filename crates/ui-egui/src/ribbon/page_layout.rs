use super::controls::{act, anchor_keytip, checkbox_on, control_keytip, invoke, keytip, menu_items, sep};
use super::{Color32, Icon, Sense, SheetApp, Tokens, Ui, big_button, json, keytip_table, vec2};

pub(super) fn page_layout(app: &mut SheetApp, ui: &mut Ui) {
    let th = big_button(ui, Icon::Theme, "Themes", "Themes", true);
    anchor_keytip(app, ui, &th, &["pageLayout.theme"]);
    egui::Popup::menu(&th).show(|ui| {
        for (name, colors) in sheetswaraq_engine::cmd::view::themes() {
            ui.horizontal(|ui| {
                for c in colors.iter().skip(4).take(6) {
                    let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                    ui.painter().rect_filled(r, 1.0, Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, *c as u8));
                }
                if ui.button(name).clicked() {
                    act(app, "pageLayout.theme", json!({"name": name}));
                }
            });
        }
    });
    sep(ui);
    let m = big_button(ui, Icon::Margins, "Margins", "Margins", true);
    for sequence in keytip_table::group_extension(app.keytips.prefix().unwrap_or_default(), &["pageLayout.margins", "dialog:pageSetup"]) {
        keytip(app, ui, sequence, m.rect.center_bottom());
    }
    egui::Popup::menu(&m).show(|ui| {
        margin_presets(app, ui);
        menu_items(app, ui, &[("-", "", json!({})), ("Custom Margins…", "dialog:pageSetup", json!({"tab": "Margins"}))]);
    });
    let o = big_button(ui, Icon::Orient, "Page Layout|Orientation", "Page Layout|Orientation", true);
    control_keytip(app, ui, &o, "pageLayout.orientation");
    egui::Popup::menu(&o).show(|ui| {
        menu_items(
            app,
            ui,
            &[
                ("Portrait", "pageLayout.orientation", json!({"orientation": "portrait"})),
                ("Landscape", "pageLayout.orientation", json!({"orientation": "landscape"})),
            ],
        );
    });
    let s = big_button(ui, Icon::Paper, "Size", "Paper Size", true);
    control_keytip(app, ui, &s, "pageLayout.size");
    egui::Popup::menu(&s).show(|ui| {
        paper_sizes(app, ui);
    });
    let pa = big_button(ui, Icon::PrintArea, "Print\nArea", "Print Area", true);
    anchor_keytip(app, ui, &pa, &["pageLayout.printArea"]);
    egui::Popup::menu(&pa).show(|ui| {
        menu_items(
            app,
            ui,
            &[("Set Print Area", "pageLayout.printArea", json!({})), ("Clear Print Area", "pageLayout.printArea", json!({"clear": true}))],
        );
    });
    let br = big_button(ui, Icon::PageBreak, "Breaks", "Page Breaks", true);
    for sequence in keytip_table::group_extension(app.keytips.prefix().unwrap_or_default(), &["pageLayout.breaks"]) {
        keytip(app, ui, sequence, br.rect.center_bottom());
    }
    egui::Popup::menu(&br).show(|ui| {
        menu_items(
            app,
            ui,
            &[
                ("Insert Page Break", "pageLayout.breaks", json!({"insert": true})),
                ("Remove Page Break", "pageLayout.breaks", json!({"remove": true})),
                ("Reset All Page Breaks", "pageLayout.breaks", json!({"reset": true})),
            ],
        );
    });
    let __k = big_button(ui, Icon::Sheet, "Print\nTitles", "Print Titles", false);
    control_keytip(app, ui, &__k, "pageLayout.printTitles");
    if __k.clicked() {
        app.open_dialog("pageSetup", json!({"tab": "Sheet"}));
    }
    sep(ui);
    let sh = app
        .session
        .active()
        .and_then(|d| d.wb.active().map(|s| (s.show_gridlines, s.show_headings, s.print.gridlines, s.print.headings)))
        .unwrap_or((true, true, false, false));
    // These two checkboxes mean the screen view vs. the printed page. English shows "View" (as in
    // Excel), but the key is distinct from the "View" tab so languages can word them apart.
    let screen = app.ui.language.tr("Sheet Options|View");
    let print = app.ui.language.tr("Print");
    crate::rtl::vertical(ui, |ui| {
        ui.label(egui::RichText::new(app.ui.language.tr("Gridlines")).strong().small());
        let mut v = sh.0;
        let resp = ui.checkbox(&mut v, screen);
        control_keytip(app, ui, &resp, "view.gridlines");
        if resp.changed() || invoke(app, "view.gridlines") {
            act(app, "view.gridlines", json!({"on": checkbox_on(resp.changed(), v)}));
        }
        let mut p = sh.2;
        let resp = ui.checkbox(&mut p, print);
        control_keytip(app, ui, &resp, "pageLayout.printGridlines");
        if resp.changed() || invoke(app, "pageLayout.printGridlines") {
            act(app, "pageLayout.printGridlines", json!({"on": checkbox_on(resp.changed(), p)}));
        }
    });
    // Excel keeps the two columns apart, so their titles do not read as one.
    ui.add_space(14.0);
    crate::rtl::vertical(ui, |ui| {
        ui.label(egui::RichText::new(app.ui.language.tr("Headings")).strong().small());
        let mut v = sh.1;
        let resp = ui.checkbox(&mut v, screen);
        control_keytip(app, ui, &resp, "view.headings");
        if resp.changed() || invoke(app, "view.headings") {
            act(app, "view.headings", json!({"on": checkbox_on(resp.changed(), v)}));
        }
        let mut p = sh.3;
        let resp = ui.checkbox(&mut p, print);
        control_keytip(app, ui, &resp, "pageLayout.printHeadings");
        if resp.changed() || invoke(app, "pageLayout.printHeadings") {
            act(app, "pageLayout.printHeadings", json!({"on": checkbox_on(resp.changed(), p)}));
        }
    });
    let rtl = app.session.active().and_then(|d| d.wb.active()).is_some_and(|s| s.right_to_left);
    let r = big_button(ui, Icon::SheetRtl, "Sheet\nRight-to-Left", "Sheet Right-to-Left", false);
    if rtl {
        let t = Tokens::get(ui.ctx());
        ui.painter().rect_stroke(r.rect, 5.0, egui::Stroke::new(1.0, t.separator), egui::StrokeKind::Inside);
    }
    if r.clicked() {
        act(app, "view.rightToLeft", json!({"on": !rtl}));
    }
}

/// Page Layout › Size as Excel shows it: each paper with its page (or envelope) picture, its name and
/// its size in grey below, in the interface language and reading direction (rule M7). B4/B5/B6 are
/// the JIS sizes Japanese Excel uses; the ISO ones stay selectable by name.
const PAPER_SIZES: &[(&str, f32, f32)] = &[
    ("Letter", 21.59, 27.94),
    ("Legal", 21.59, 35.56),
    ("Tabloid", 27.94, 43.18),
    ("Executive", 18.41, 26.67),
    ("A0", 84.1, 118.9),
    ("A1", 59.4, 84.1),
    ("A2", 42.0, 59.4),
    ("A3", 29.7, 42.0),
    ("A4", 21.0, 29.7),
    ("A5", 14.8, 21.0),
    ("A6", 10.5, 14.8),
    ("B4", 25.7, 36.4),
    ("B5", 18.2, 25.7),
    ("B6", 12.8, 18.2),
    ("Japanese Postcard", 10.0, 14.8),
    ("Japanese Double Postcard", 20.0, 14.8),
    ("Japanese Envelope #3", 12.0, 23.5),
    ("Japanese Envelope #4", 9.0, 20.5),
    ("Japanese Envelope Kaku #2", 24.0, 33.2),
    ("Japanese Envelope Kaku #3", 21.6, 27.7),
    ("B4 (ISO)", 25.0, 35.3),
    ("B5 (ISO)", 17.6, 25.0),
    ("B6 (ISO)", 12.5, 17.6),
];

/// A length in centimetres as Excel writes it: no padded zeros ("21 cm", "29.7 cm").
fn cm(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// The Margins presets as the engine sets them (inches: left, right, top, bottom, header, footer).
const MARGIN_PRESETS: &[(&str, &str, Icon, [f32; 6])] = &[
    ("Normal", "normal", Icon::MarginsNormal, [0.7, 0.7, 0.75, 0.75, 0.3, 0.3]),
    ("Wide", "wide", Icon::MarginsWide, [1.0, 1.0, 1.0, 1.0, 0.5, 0.5]),
    ("Narrow", "narrow", Icon::MarginsNarrow, [0.25, 0.25, 0.75, 0.75, 0.3, 0.3]),
];

/// Page Layout › Margins as Excel shows it: each preset with its picture, its name and its six
/// margins in grey below (top and bottom, left and right, header and footer, in centimetres), the
/// sheet's own preset marked; in the interface language and reading direction (rule M7).
fn margin_presets(app: &mut SheetApp, ui: &mut Ui) {
    let lang = crate::i18n::current(ui.ctx());
    let t = Tokens::get(ui.ctx());
    let rtl = crate::rtl::on(ui.ctx());
    let unit = lang.tr("cm");
    let current = app.session.active().and_then(|d| d.wb.active()).map(|s| s.print.margins);
    ui.spacing_mut().item_spacing.y = 0.0;
    for &(name, preset, icon, m) in MARGIN_PRESETS {
        let shown = lang.tr(name);
        let pair = |a: &str, x: f32, b: &str, y: f32| format!("{}: {} {unit}    {}: {} {unit}", lang.tr(a), cm((x * 254.0).round() / 100.0), lang.tr(b), cm((y * 254.0).round() / 100.0));
        let lines = [pair("Top", m[2], "Bottom", m[3]), pair("Left", m[0], "Right", m[1]), pair("Header", m[4], "Footer", m[5])];
        let (rect, row) = ui.allocate_exact_size(egui::vec2(280.0, 70.0), egui::Sense::click());
        let marked = current.is_some_and(|c| c.iter().zip(m).all(|(a, b)| (a - b).abs() < 1e-3));
        if marked {
            ui.painter().rect_filled(rect, 3.0, t.accent_soft);
        }
        if row.hovered() {
            ui.painter().rect_filled(rect, 3.0, t.hover);
        }
        let (icon_x, text_x, align) = if rtl {
            (rect.right() - 22.0, rect.right() - 48.0, egui::Align2::RIGHT_CENTER)
        } else {
            (rect.left() + 22.0, rect.left() + 48.0, egui::Align2::LEFT_CENTER)
        };
        crate::icons::paint(ui.painter(), egui::Rect::from_center_size(egui::pos2(icon_x, rect.center().y), egui::vec2(32.0, 32.0)), icon, t.text);
        ui.painter().text(egui::pos2(text_x, rect.top() + 13.0), align, shown, crate::theme::ui_bold(12.5), t.text);
        for (i, line) in lines.iter().enumerate() {
            ui.painter().text(egui::pos2(text_x, rect.top() + 30.0 + 14.0 * i as f32), align, line, crate::theme::ui_font(11.0), t.text_dim);
        }
        row.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, marked, shown));
        if row.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            act(app, "pageLayout.margins", json!({"preset": preset}));
            ui.close();
        }
    }
}

fn paper_sizes(app: &mut SheetApp, ui: &mut Ui) {
    let lang = crate::i18n::current(ui.ctx());
    let t = Tokens::get(ui.ctx());
    let rtl = crate::rtl::on(ui.ctx());
    let unit = lang.tr("cm");
    // Whole rows only (eleven of them), so none shows cut off and faded at the bottom.
    egui::ScrollArea::vertical().max_height(11.0 * 40.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for &(paper, w, h) in PAPER_SIZES {
            let name = lang.tr(paper);
            let size = format!("{} {unit} × {} {unit}", cm(w), cm(h));
            let (rect, row) = ui.allocate_exact_size(egui::vec2(250.0, 40.0), egui::Sense::click());
            if row.hovered() {
                ui.painter().rect_filled(rect, 3.0, t.hover);
            }
            let icon = if paper.contains("Envelope") { Icon::Envelope } else { Icon::Paper };
            let (icon_x, text_x, align) = if rtl {
                (rect.right() - 20.0, rect.right() - 42.0, egui::Align2::RIGHT_CENTER)
            } else {
                (rect.left() + 20.0, rect.left() + 42.0, egui::Align2::LEFT_CENTER)
            };
            crate::icons::paint(ui.painter(), egui::Rect::from_center_size(egui::pos2(icon_x, rect.center().y), egui::vec2(24.0, 24.0)), icon, t.text);
            ui.painter().text(egui::pos2(text_x, rect.top() + 12.0), align, name, crate::theme::ui_bold(12.5), t.text);
            ui.painter().text(egui::pos2(text_x, rect.top() + 28.0), align, &size, crate::theme::ui_font(11.0), t.text_dim);
            row.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
            if row.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                act(app, "pageLayout.size", json!({"paper": paper}));
                ui.close();
            }
        }
    });
}
