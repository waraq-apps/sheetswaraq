use super::editor::popup_dismissed;
use super::geo::Geo;
use super::tables::filter_table_range;
use crate::icons::Icon;
use super::{Arc, Drag, FillTag, RangeRef, Rect, Sense, Sheet, SheetApp, Stroke, Tokens, col_to_letters, json, pos2, vec2};

/// Draws the filter-header popup: sort, search/select-all, apply/clear, a lazily installed table autofilter, new-open search focus and dismissal.
pub(super) fn filter_menu(app: &mut SheetApp, ui: &mut egui::Ui, geo: &Geo, was_open: bool) {
    let Some((col, row, at)) = app.grid.filter_menu else { return };
    let Some(d) = app.session.active() else { return };
    let wb = d.wb.clone();
    let si = wb.active_sheet();
    let Some(sh) = wb.sheet(si) else { return };
    let _ = geo;
    // Tables get an autofilter on demand.
    let table_range = filter_table_range(sh, col, row);
    if sh.autofilter.is_none()
        && let Some(r) = table_range
    {
        let _ = app.session.run("data.filter", json!({"range": r.a1()}));
        let _ = app.session.run("data.filter", json!({"range": r.a1()}));
        if let Some(sh2) = app.session.active().and_then(|d| d.wb.active()).map(|s| s.autofilter.is_some())
            && !sh2
        {
            let d = app.session.active_mut();
            if let Some(d) = d {
                let wbm = Arc::make_mut(&mut d.wb);
                if let Some(s) = wbm.sheet_mut(si) {
                    s.autofilter = Some(sheetswaraq_engine::model::AutoFilter { range: r, criteria: vec![] });
                }
            }
        }
    }
    let wb = app.session.active().map(|d| d.wb.clone()).unwrap_or(wb);
    // Enter is the menu's OK, as in Excel: taken before the search box (which would only drop its
    // focus) and the value checkboxes (which would toggle) see it. A focused button keeps it as its click.
    let on_button = ui.ctx().memory(|m| m.focused()).is_some_and(|f| app.grid.filter_buttons.contains(&f));
    let enter = !on_button && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
    let mut close = false;
    let area = egui::Area::new(egui::Id::unique("filter_menu")).fixed_pos(at + vec2(-180.0, 10.0)).order(egui::Order::Foreground);
    let response = area.show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_width(230.0);
            let ascending = ui.button(crate::i18n::current(ui.ctx()).tr("↑  Sort Ascending"));
            if ascending.clicked() {
                let _ = app.run("data.sortAscending", json!({"column": col_to_letters(col)}));
                close = true;
            }
            let descending = ui.button(crate::i18n::current(ui.ctx()).tr("↓  Sort Descending"));
            if descending.clicked() {
                let _ = app.run("data.sortDescending", json!({"column": col_to_letters(col)}));
                close = true;
            }
            ui.separator();
            ui.label(egui::RichText::new(crate::i18n::current(ui.ctx()).tr("Filter")).strong());
            let mut checks = app.grid.filter_checks.clone().unwrap_or_else(|| sheetswaraq_engine::cmd::data::filter_choices(&wb, si, col));
            // A search narrows the list; Select All and Apply then only cover the matches.
            let mut search = app.grid.filter_search.clone();
            let field = ui.add(egui::TextEdit::singleline(&mut search).hint_text(crate::i18n::current(ui.ctx()).tr("Search")).desired_width(f32::INFINITY));
            if !was_open {
                field.request_focus();
            }
            let needle = search.trim().to_lowercase();
            let matches = |v: &str| needle.is_empty() || v.to_lowercase().contains(&needle);
            let all = checks.iter().filter(|c| matches(&c.label)).all(|c| c.checked);
            let mut all_new = all;
            let label = if needle.is_empty() { "(Select All)" } else { "(Select All Search Results)" };
            if ui.checkbox(&mut all_new, label).changed() {
                for c in checks.iter_mut().filter(|c| matches(&c.label)) {
                    c.checked = all_new;
                }
            }
            // Full width: shrunk to the longest value, the scroll bar sat mid-menu and the wheel only
            // worked over the values themselves (#432).
            egui::ScrollArea::vertical().max_height(220.0).auto_shrink([false, true]).show(ui, |ui| {
                for c in checks.iter_mut().filter(|c| matches(&c.label)) {
                    ui.checkbox(&mut c.checked, c.label.as_str());
                }
            });
            app.grid.filter_checks = Some(checks.clone());
            app.grid.filter_search.clone_from(&search);
            let visible_checks: Vec<sheetswaraq_engine::cmd::data::FilterChoice> = checks
                .iter()
                .cloned()
                .map(|mut c| {
                    c.checked &= matches(&c.label);
                    c
                })
                .collect();
            ui.separator();
            ui.horizontal(|ui| {
                let clear = ui.button(crate::i18n::current(ui.ctx()).tr("Clear Filter"));
                if clear.clicked() {
                    let _ = app.run("data.filterBy", json!({"column": col_to_letters(col), "clear": true}));
                    close = true;
                }
                // Nothing checked would hide every row, so Enter (unlike a click on Apply) does nothing then.
                let any = visible_checks.iter().any(|c| c.checked);
                let apply = ui.button(crate::i18n::current(ui.ctx()).tr("Apply"));
                app.grid.filter_buttons = vec![ascending.id, descending.id, clear.id, apply.id];
                if apply.clicked() || (enter && any) {
                    let mut merged = sheetswaraq_engine::cmd::data::filter_choices_selection(&wb, si, col, &visible_checks);
                    for c in &mut merged {
                        c.checked &= matches(&c.label);
                    }
                    let active_checks: Vec<_> = merged.iter().map(|c| (c, c.checked)).collect();
                    let p = sheetswaraq_engine::cmd::data::filter_choices_params(&col_to_letters(col), &active_checks);
                    let _ = app.run("data.filterBy", p);
                    close = true;
                }
            });
        });
    });
    if close || popup_dismissed(&response.response, was_open) {
        app.grid.filter_checks = None;
        app.grid.filter_search.clear();
        app.grid.filter_buttons.clear();
        app.grid.filter_menu = None;
    }
}

/// Excel's Paste Options row on the cell menu: what each icon pastes, its tip, and its face (an
/// icon, or the "123" of Paste Values until the icon set has that picture).
const PASTE_OPTIONS: [(&str, &str, Option<Icon>); 6] = [
    ("Paste", "all", Some(Icon::Paste)),
    ("Paste Values", "values", None),
    ("Paste Formulas", "formulas", Some(Icon::Fx)),
    ("Transpose", "transpose", Some(Icon::Orient)),
    ("Paste Formatting", "formats", Some(Icon::Brush)),
    ("Paste Link", "link", Some(Icon::Link)),
];

/// The picture beside each cell menu item, as Excel draws one (None leaves the column empty).
fn menu_icon(id: &str) -> Option<Icon> {
    Some(match id {
        "edit.cut" => Icon::Cut,
        "edit.copy" => Icon::Copy,
        "edit.copyMarkdown" => Icon::Table,
        "edit.paste" | "ui:pasteSpecial" | "ui:pasteData" => Icon::Paste,
        "ui:insertCells" | "ui:insertPaste" => Icon::Insert,
        "ui:deleteCells" => Icon::Delete,
        "edit.clearContents" | "edit.clearHyperlinks" => Icon::Eraser,
        "ui:filterValue" => Icon::Filter,
        "data.sortAscending" => Icon::SortAsc,
        "data.sortDescending" => Icon::SortDesc,
        "pivot.showDetails" => Icon::PivotTable,
        "ui:newComment" => Icon::Comment,
        "ui:newNote" => Icon::Note,
        "ui:formatCells" => Icon::Format,
        "ui:pickList" => Icon::Validation,
        "ui:defineName" => Icon::Name,
        "ui:insertLink" | "ui:openLink" => Icon::Link,
        _ => return None,
    })
}

/// One row of the cell menu: the icon column at the start edge, then the label, as in Excel.
pub(crate) fn menu_row(ui: &mut egui::Ui, icon: Option<Icon>, label: &str) -> egui::Response {
    menu_row_at_least(ui, icon, label, 0.0)
}

/// The width a menu row needs for its label: past the icon column, with room at the far edge.
pub(crate) fn menu_row_width(ui: &egui::Ui, label: &str) -> f32 {
    let lang = crate::i18n::current(ui.ctx());
    (36.0 + crate::rtl::line(ui, lang.tr(label)).size().x + 18.0).max(236.0)
}

/// A menu row at least `min_width` wide: the rows of one menu share the widest one's width, so
/// their labels start at the same edge (the right one in Arabic).
pub(crate) fn menu_row_at_least(ui: &mut egui::Ui, icon: Option<Icon>, label: &str, min_width: f32) -> egui::Response {
    let lang = crate::i18n::current(ui.ctx());
    let shown = lang.tr(label);
    let t = Tokens::get(ui.ctx());
    let galley = crate::rtl::line(ui, shown);
    // As wide as its text needs past the icon column, with room at the far edge: no label touches it.
    let width = (36.0 + galley.size().x + 18.0).max(236.0).max(min_width);
    let row = ui.add(egui::Button::new("").frame_when_inactive(false).min_size(vec2(width, 24.0)));
    row.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, shown.to_string()));
    let rtl = crate::rtl::on(ui.ctx());
    let y = row.rect.center().y;
    let (icon_x, text_x) = if rtl { (row.rect.right() - 16.0, row.rect.right() - 36.0) } else { (row.rect.left() + 16.0, row.rect.left() + 36.0) };
    if let Some(icon) = icon {
        crate::icons::paint(ui.painter(), Rect::from_center_size(pos2(icon_x, y), vec2(16.0, 16.0)), icon, t.text);
    }
    crate::rtl::paint_line(ui.painter(), text_x, y, galley, t.text);
    row.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One button of the Paste Options row.
fn paste_face(ui: &mut egui::Ui, face: Option<Icon>, tip: &str) -> egui::Response {
    let lang = crate::i18n::current(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 28.0), Sense::click());
    let t = Tokens::get(ui.ctx());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 3.0, t.hover);
    }
    match face {
        Some(icon) => crate::icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(20.0, 20.0)), icon, t.text),
        None => {
            crate::icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(20.0, 20.0)), Icon::Paste, t.text);
            let badge = Rect::from_min_size(pos2(rect.center().x - 1.0, rect.center().y + 1.0), vec2(14.0, 10.0));
            ui.painter().rect_filled(badge, 1.0, t.window);
            ui.painter().text(badge.center(), egui::Align2::CENTER_CENTER, "123", crate::theme::ui_bold(7.5), t.accent);
        }
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, lang.tr(tip).to_string()));
    resp.on_hover_text(lang.tr(tip)).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Draws and dispatches the cell context menu as Excel 365 does: the mini toolbar above it, a
/// search box, an icon column, the Paste Options as icons, then clipboard, insert and format
/// actions (Show Details when offered); closes on Esc or an outside press.
pub(super) fn context_menu(app: &mut SheetApp, ui: &mut egui::Ui) {
    let Some(at) = app.grid.context_menu else { return };
    let mut close = false;
    let opened_now = app.grid.context_menu_frame == ui.ctx().cumulative_frame_nr();
    let search_id = egui::Id::unique("cell_context_search");
    if opened_now {
        ui.data_mut(|d| d.remove::<String>(search_id));
    }
    // Where the menu and the mini toolbar go: the menu opens at the pointer (to its left in
    // Arabic) and rises when the screen has no room below; the toolbar sits just above the menu,
    // or under it when the menu reaches the top of the screen. Sizes are last frame's.
    let screen = ui.ctx().content_rect();
    let rtl = crate::rtl::on(ui.ctx());
    let size_id = egui::Id::unique("cell_context_sizes");
    let (menu_size, bar_size) = ui.data(|d| d.get_temp::<(egui::Vec2, egui::Vec2)>(size_id)).unwrap_or((vec2(250.0, 540.0), vec2(380.0, 70.0)));
    let menu_top = at.y.min(screen.bottom() - menu_size.y - 2.0).max(screen.top() + 2.0);
    let menu_x = if rtl { (at.x - menu_size.x).max(screen.left() + 2.0) } else { at.x.min(screen.right() - menu_size.x - 2.0) };
    let bar_x = if rtl { (at.x - bar_size.x).max(screen.left() + 2.0) } else { at.x.min(screen.right() - bar_size.x - 2.0) };
    let bar_y = if menu_top - 6.0 - bar_size.y >= screen.top() { menu_top - 6.0 - bar_size.y } else { menu_top + menu_size.y + 6.0 };
    // The mini toolbar: a command run from it closes both, as a menu item does.
    let before = (app.session.active().map(|d| d.revision), app.session.format_painter.is_some());
    let bar = egui::Area::new(egui::Id::unique("cell_mini_toolbar"))
        .fixed_pos(pos2(bar_x, bar_y))
        .constrain(false)
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            crate::rtl::scope(ui, |ui| {
                egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
                    ui.set_max_width(400.0);
                    crate::ribbon::mini_toolbar(app, ui)
                });
            })
        });
    if (app.session.active().map(|d| d.revision), app.session.format_painter.is_some()) != before {
        close = true;
    }
    let resp = egui::Area::new(egui::Id::unique("cell_context")).fixed_pos(pos2(menu_x, menu_top)).constrain(false).order(egui::Order::Foreground).show(ui.ctx(), |ui| {crate::rtl::scope(ui, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_min_width(236.0);
            ui.set_max_width(236.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            let words = crate::i18n::current(ui.ctx());
            // Excel 365's "Search the menus" box at the top.
            let mut query = ui.data_mut(|d| d.get_temp::<String>(search_id)).unwrap_or_default();
            ui.add(egui::TextEdit::singleline(&mut query).id(search_id.with("field")).hint_text(words.tr("Search the menus")).desired_width(224.0).margin(vec2(6.0, 4.0)));
            ui.data_mut(|d| d.insert_temp(search_id, query.clone()));
            let query = query.trim().to_lowercase();
            ui.add_space(4.0);
            let insert_copied = insert_copied_item(app);
            // On a cell with a link Excel offers to edit, open or remove it (#2120).
            let link =
                app.session.active().and_then(|d| d.wb.active().and_then(|sh| sh.hyperlinks.get(&d.selection.active)).map(|l| l.target.clone()));
            let mut items: Vec<(&str, &str)> = vec![
                ("Cut", "edit.cut"),
                ("Copy", "edit.copy"),
                ("Paste", "edit.paste"),
                ("Paste Special…", "ui:pasteSpecial"),
                ("Copy as Markdown Table", "edit.copyMarkdown"),
                ("Paste Data…", "ui:pasteData"),
                ("-", ""),
                ("Insert…", "ui:insertCells"),
                ("Delete…", "ui:deleteCells"),
                ("Clear Contents", "edit.clearContents"),
                ("-", ""),
                ("Filter by Selected Cell's Value", "ui:filterValue"),
                ("Sort A to Z", "data.sortAscending"),
                ("Sort Z to A", "data.sortDescending"),
                ("-", ""),
                ("New Comment", "ui:newComment"),
                ("New Note", "ui:newNote"),
                ("-", ""),
                ("Format Cells…", "ui:formatCells"),
                ("Pick From Drop-down List…", "ui:pickList"),
                ("Define Name…", "ui:defineName"),
                ("Link…", "ui:insertLink"),
            ];
            if let Some(item) = insert_copied
                && let Some(i) = items.iter().position(|(_, id)| *id == "ui:insertCells")
            {
                items.insert(i + 1, item);
            }
            if link.is_some()
                && let Some(i) = items.iter().position(|(_, id)| *id == "ui:insertLink")
            {
                items.splice(
                    i..=i,
                    [("Edit Hyperlink…", "ui:insertLink"), ("Open Hyperlink", "ui:openLink"), ("Remove Hyperlink", "edit.clearHyperlinks")],
                );
            }
            if show_details_offered(app)
                && let Some(i) = items.iter().position(|(_, id)| *id == "data.sortDescending")
            {
                items.insert(i + 1, ("-", ""));
                items.insert(i + 2, ("Show Details", "pivot.showDetails"));
            }
            let lang = words;
            let mut picked: Option<(&str, serde_json::Value)> = None;
            for (label, id) in items {
                if label == "-" {
                    if query.is_empty() {
                        ui.separator();
                    }
                    continue;
                }
                if id == "edit.paste" {
                    // Paste Options: one icon per way to paste, as in Excel; while searching,
                    // the ones whose name matches are rows like the rest.
                    if query.is_empty() {
                        let t = Tokens::get(ui.ctx());
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            ui.add_space(30.0);
                            ui.label(egui::RichText::new(lang.tr("Paste Options:")).font(crate::theme::ui_bold(12.0)).color(t.text_dim));
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(30.0);
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for (tip, what, face) in PASTE_OPTIONS {
                                if paste_face(ui, face, tip).clicked() {
                                    picked = Some(("paste", json!(what)));
                                }
                            }
                        });
                        ui.add_space(2.0);
                    } else {
                        for (tip, what, face) in PASTE_OPTIONS {
                            if lang.tr(tip).to_lowercase().contains(&query) && menu_row(ui, face.or(Some(Icon::Paste)), tip).clicked() {
                                picked = Some(("paste", json!(what)));
                            }
                        }
                    }
                    continue;
                }
                if !query.is_empty() && !lang.tr(label).to_lowercase().contains(&query) {
                    continue;
                }
                if menu_row(ui, menu_icon(id), label).clicked() {
                    picked = Some((id, json!(null)));
                }
            }
            let Some((id, what)) = picked else { return };
            close = true;
            match id {
                "paste" => match what.as_str() {
                    Some("all") | None => app.paste_from_clipboard(),
                    Some("transpose") => app.run_or_alert("edit.pasteSpecial", json!({"what": "all", "transpose": true})),
                    Some("link") => app.run_or_alert("edit.pasteSpecial", json!({"what": "all", "link": true})),
                    Some(w) => app.run_or_alert("edit.pasteSpecial", json!({"what": w})),
                },
                "ui:pasteSpecial" => app.open_dialog("pasteSpecial", json!({})),
                "ui:pasteData" => {
                    // Where Paste pastes: the selection's top-left cell.
                    let at = app.session.active().map(|d| d.selection.current().start.a1());
                    app.open_dialog("fromClipboard", json!({"at": at}));
                }
                "ui:insertPaste" => app.open_dialog("insertPaste", json!({})),
                "ui:insertCells" => app.open_dialog("insertCells", json!({})),
                "ui:deleteCells" => app.open_dialog("deleteCells", json!({})),
                "ui:formatCells" => app.open_dialog("formatCells", json!({})),
                "ui:newComment" => app.open_dialog("comment", json!({"threaded": true})),
                "ui:newNote" => app.open_dialog("comment", json!({"threaded": false})),
                "ui:defineName" => app.open_dialog("defineName", json!({})),
                "ui:insertLink" => app.open_dialog("insertLink", json!({})),
                "ui:openLink" => {
                    if let Some(target) = &link {
                        super::interact::follow_link(app, target);
                    }
                }
                "ui:pickList" => app.grid.list_picker = app.session.active().map(|d| d.selection.active),
                "ui:filterValue" => {
                    if let Some(d) = app.session.active() {
                        let a = d.selection.active;
                        let col = col_to_letters(a.col);
                        let params =
                            d.wb.active()
                                .map(|sh| sheetswaraq_engine::cmd::data::filter_by_cell_params(&d.wb, sh, a, &col))
                                .unwrap_or_else(|| json!({"column": col, "values": [], "blanks": true}));
                        let has = d.wb.active().is_some_and(|sh| sh.autofilter.is_some());
                        if !has {
                            let _ = app.run("data.filter", json!({}));
                        }
                        app.run_or_alert("data.filterBy", params);
                    }
                }
                "edit.copy" | "edit.cut" | "edit.copyMarkdown" => {
                    app.copy_to_clipboard(ui.ctx(), id);
                }
                other => app.run_or_alert(other, json!({})),
            }
        });
    }).inner});
    // A quick right-click presses and releases in one frame, and the menu's corner snaps to the
    // nearest physical pixel, which can put the pointer just outside it: that press opened the
    // menu, so it doesn't count as a click elsewhere. A press in the mini toolbar, or in one of
    // its dropdowns (font list, colours, borders), is not outside either.
    ui.data_mut(|d| d.insert_temp(size_id, (resp.response.rect.size(), bar.response.rect.size())));
    let inside = |p: egui::Pos2| resp.response.rect.contains(p) || bar.response.rect.contains(p);
    if close
        || crate::framework::escape_pressed(ui.ctx())
        || (!opened_now
            && !egui::Popup::is_any_open(ui.ctx())
            && ui.input(|i| i.pointer.any_pressed())
            && !resp.response.contains_pointer()
            && !resp.response.hovered()
            && !bar.response.contains_pointer()
            && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| !inside(p)))
    {
        app.grid.context_menu = None;
        ui.data_mut(|d| d.remove::<String>(search_id));
    }
}

/// Whether the cell menu offers Show Details (Excel's right-click › Show Details): the active cell
/// is a value, subtotal or grand total cell of a PivotTable, or a cell of a report that is out of
/// date, where running the command says so. Labels and headers of a current report don't offer it,
/// and no cell does while the PivotTable's Enable show details option is off.
fn show_details_offered(app: &mut SheetApp) -> bool {
    let Some(d) = app.session.active() else { return false };
    let (si, at) = (d.wb.active_sheet(), d.selection.active);
    let Some((pi, pt)) = d.wb.active().and_then(|sh| sh.pivots.iter().enumerate().find(|(_, pt)| pt.last_range.is_some_and(|r| r.contains(at))))
    else {
        return false;
    };
    if !pt.enable_show_details {
        return false;
    }
    let origin = pt.last_range.map(|r| r.start).unwrap_or_default();
    let cell = (at.row.saturating_sub(origin.row), at.col.saturating_sub(origin.col));
    let key = (d.uid, d.revision, si, pi);
    if let Some((k, cells)) = &app.grid.show_details_cells
        && *k == key
    {
        return cells.as_ref().is_none_or(|c| c.contains(&cell));
    }
    let cells = sheetswaraq_engine::pivot::detail_cells(&d.wb, pt, si).ok();
    let on = cells.as_ref().is_none_or(|c| c.contains(&cell));
    app.grid.show_details_cells = Some((key, cells));
    on
}

/// The ways to fill a dragged range, as the fill menu and the Auto Fill Options button list them.
const FILL_MODES: [(&str, &str); 4] =
    [("Copy Cells", "copy"), ("Fill Series", "extend"), ("Fill Formatting Only", "formats"), ("Fill Without Formatting", "values")];

/// The ways to fill from a date, which both menus add after [`FILL_MODES`] when the source starts
/// with one.
const DATE_FILL_MODES: [(&str, &str); 4] = [("Fill Days", "days"), ("Fill Weekdays", "weekdays"), ("Fill Months", "months"), ("Fill Years", "years")];

/// The fill modes the menus list for a fill from `src` on the active sheet.
fn fill_modes(app: &SheetApp, src: RangeRef) -> Vec<(&'static str, &'static str)> {
    let dates = app.session.active().is_some_and(|d| sheetswaraq_engine::fill::starts_with_date(&d.wb, d.wb.active_sheet(), src));
    FILL_MODES.into_iter().chain(DATE_FILL_MODES.into_iter().filter(|_| dates)).collect()
}

/// Linear Trend and Growth Trend, which the right-drag fill menu adds after the other fill modes
/// when they apply to a fill from `src` to `target` on the active sheet.
fn trend_fill_modes(app: &mut SheetApp, src: RangeRef, target: RangeRef) -> Vec<(&'static str, &'static str)> {
    let Some(d) = app.session.active() else { return Vec::new() };
    let key = (d.uid, d.revision, d.wb.active_sheet(), src, target);
    if let Some((k, modes)) = &app.grid.fill_menu_trends
        && *k == key
    {
        return modes.clone();
    }
    let (linear, growth) = sheetswaraq_engine::fill::trends_that_apply(&d.wb, d.wb.active_sheet(), src, target);
    let modes: Vec<(&'static str, &'static str)> = [("Linear Trend", "linearTrend", linear), ("Growth Trend", "growthTrend", growth)]
        .into_iter()
        .filter(|(_, _, applies)| *applies)
        .map(|(label, mode, _)| (label, mode))
        .collect();
    app.grid.fill_menu_trends = Some((key, modes.clone()));
    modes
}

/// Remembers the fill just made so the Auto Fill Options button can offer the other ways.
pub(super) fn set_fill_tag(app: &mut SheetApp, src: RangeRef, target: RangeRef) {
    app.grid.fill_tag =
        app.session.active().map(|d| FillTag { src, target, uid: d.uid, sheet: d.wb.active_sheet(), revision: d.revision, undo_len: d.undo.len() });
}

/// The Auto Fill Options button below the bottom-right corner of cells a left-drag of the fill
/// handle just filled. Its menu redoes that fill as Copy Cells, Fill Series, Fill Formatting Only
/// or Fill Without Formatting, and from a date also as Fill Days, Fill Weekdays, Fill Months or
/// Fill Years: it undoes the drag's fill, then runs `edit.autoFill` in that mode.
/// The button goes away as soon as anything else changes the workbook or the selection moves.
pub(super) fn fill_options_tag(app: &mut SheetApp, ui: &mut egui::Ui, geo: &Geo, sh: &Sheet) {
    let Some(tag) = app.grid.fill_tag.clone() else { return };
    let current = app.session.active().is_some_and(|d| {
        d.uid == tag.uid
            && d.wb.active_sheet() == tag.sheet
            && d.revision == tag.revision
            && d.undo.len() == tag.undo_len
            && d.selection.ranges.len() == 1
            && d.selection.ranges.first().is_some_and(|r| *r == tag.target)
    });
    if !current {
        app.grid.fill_tag = None;
        return;
    }
    if app.editor.is_some() || app.dialog.is_some() || app.grid.drag != Drag::None {
        return;
    }
    let size = vec2(18.0, 18.0);
    let corner = geo.range_rect(sh, tag.target).right_bottom();
    let button = geo.mirror_rect(Rect::from_min_size(corner + vec2(2.0, 2.0), size));
    // `button` is in screen space, so compare it with the mirrored cells area.
    if !geo.mirror_rect(geo.cells).contains_rect(button) {
        return;
    }
    let lang = crate::i18n::current(ui.ctx());
    let resp = ui.interact(button, egui::Id::unique("sheetswaraq.fill_options_tag"), Sense::click()).on_hover_text(lang.tr("Auto Fill Options"));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, lang.tr("Auto Fill Options")));
    let t = Tokens::get(ui.ctx());
    let p = ui.painter();
    p.rect_filled(button, 3.0, if resp.hovered() { t.hover } else { t.window });
    p.rect_stroke(button, 3.0, Stroke::new(1.0, t.separator), egui::StrokeKind::Inside);
    // Two small cells and a drop-down arrow.
    let c = button.center();
    p.rect_stroke(Rect::from_min_size(pos2(c.x - 6.0, c.y - 6.0), vec2(6.0, 6.0)), 0.0, Stroke::new(1.0, t.text), egui::StrokeKind::Inside);
    p.rect_stroke(Rect::from_min_size(pos2(c.x - 3.0, c.y - 3.0), vec2(6.0, 6.0)), 0.0, Stroke::new(1.0, t.text), egui::StrokeKind::Inside);
    p.add(egui::Shape::convex_polygon(
        vec![pos2(c.x + 1.0, c.y + 5.0), pos2(c.x + 7.0, c.y + 5.0), pos2(c.x + 4.0, c.y + 8.0)],
        t.text,
        Stroke::NONE,
    ));
    let mut chosen = None;
    let modes = fill_modes(app, tag.src);
    egui::Popup::menu(&resp).show(|ui| {
        ui.set_min_width(190.0);
        for (label, mode) in modes {
            if ui.add(egui::Button::new(lang.tr(label)).frame(false).min_size(vec2(180.0, 20.0))).clicked() {
                chosen = Some(mode);
                ui.close();
            }
        }
    });
    if let Some(mode) = chosen {
        if let Err(e) = app.run("edit.undo", json!({})) {
            app.grid.fill_tag = None;
            app.message = Some(("SheetsWaraq".into(), crate::clean_error(&e)));
            return;
        }
        match app.run("edit.autoFill", json!({"source": tag.src.a1(), "target": tag.target.a1(), "mode": mode})) {
            Ok(_) => set_fill_tag(app, tag.src, tag.target),
            Err(e) => {
                app.grid.fill_tag = None;
                app.message = Some(("SheetsWaraq".into(), crate::clean_error(&e)));
            }
        }
    }
}

/// The Flash Fill Options button below the last cell Flash Fill filled: Undo Flash Fill, Accept
/// Suggestions (puts the button away) and Select all N changed cells. It goes away as soon as
/// anything else changes the workbook.
pub(super) fn flash_options_tag(app: &mut SheetApp, ui: &mut egui::Ui, geo: &Geo, sh: &Sheet) {
    let Some(tag) = app.grid.flash_tag.clone() else { return };
    let current = app.session.active().is_some_and(|d| {
        d.uid == tag.uid && d.wb.active_sheet() == tag.sheet && d.revision == tag.revision && d.undo.len() == tag.undo_len
    });
    let (Some(first), Some(last)) = (tag.cells.first().copied(), tag.cells.last().copied()) else {
        app.grid.flash_tag = None;
        return;
    };
    // The button belongs to the filled column: moving the active cell out of it puts it away.
    let in_column = app.session.active().is_some_and(|d| d.selection.active.col == first.col);
    if !current || !in_column {
        app.grid.flash_tag = None;
        return;
    }
    if app.editor.is_some() || app.dialog.is_some() || app.grid.drag != Drag::None {
        return;
    }
    let size = vec2(18.0, 18.0);
    let corner = geo.cell_rect(sh, last).right_bottom();
    let button = geo.mirror_rect(Rect::from_min_size(corner + vec2(2.0, 2.0), size));
    if !geo.mirror_rect(geo.cells).contains_rect(button) {
        return;
    }
    let lang = crate::i18n::current(ui.ctx());
    let name = lang.tr("Flash Fill Options");
    let resp = ui
        .interact(button, egui::Id::unique("sheetswaraq.flash_options_tag"), Sense::click())
        .on_hover_text(name)
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let t = Tokens::get(ui.ctx());
    let p = ui.painter();
    p.rect_filled(button, 3.0, if resp.hovered() { t.hover } else { t.window });
    p.rect_stroke(button, 3.0, Stroke::new(1.0, t.separator), egui::StrokeKind::Inside);
    crate::icons::paint(p, Rect::from_center_size(button.center(), vec2(14.0, 14.0)), Icon::FlashFill, t.text);
    let range = RangeRef::new(first, last);
    let changed = lang.tr_fill("Select all {n} changed cells", &[("n", &tag.cells.len().to_string())]);
    let mut chosen = None;
    egui::Popup::menu(&resp).show(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, label) in [lang.tr("Undo Flash Fill").to_owned(), lang.tr("Accept suggestions").to_owned(), changed].into_iter().enumerate() {
            if menu_row(ui, None, &label).clicked() {
                chosen = Some(i);
                ui.close();
            }
        }
    });
    match chosen {
        Some(0) => {
            app.grid.flash_tag = None;
            app.run_or_alert("edit.undo", json!({}));
        }
        Some(1) => app.grid.flash_tag = None,
        Some(_) => {
            let _ = app.session.run("selection.set", json!({"range": range.a1()}));
            app.grid.ensure_visible = true;
        }
        None => {}
    }
}

/// The menu a right-drag of the fill handle opens on release, as in Excel.
pub(super) fn fill_menu(app: &mut SheetApp, ui: &mut egui::Ui, was_open: bool) {
    let Some((src, target, at)) = app.grid.fill_menu else { return };
    let mut close = false;
    let mut items = fill_modes(app, src);
    items.extend(trend_fill_modes(app, src, target));
    items.extend([("-", ""), ("Series…", "ui:series")]);
    let response = egui::Area::new(egui::Id::unique("fill_menu")).fixed_pos(at).order(egui::Order::Foreground).show(ui.ctx(), |ui| {crate::rtl::scope(ui, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_min_width(190.0);
            let lang = crate::i18n::current(ui.ctx());
            for (label, mode) in items {
                if label == "-" {
                    ui.separator();
                    continue;
                }
                if ui.add(egui::Button::new(lang.tr(label)).frame(false).min_size(vec2(180.0, 20.0))).clicked() {
                    close = true;
                    if mode == "ui:series" {
                        let _ = app.session.run("selection.set", json!({"range": target.union(&src).a1(), "active": src.start.a1()}));
                        let direction = if target.width() != src.width() { "rows" } else { "columns" };
                        app.open_dialog("series", json!({"direction": direction}));
                    } else if let Err(e) = app.run("edit.autoFill", json!({"source": src.a1(), "target": target.a1(), "mode": mode})) {
                        app.message = Some(("SheetsWaraq".into(), crate::clean_error(&e)));
                    }
                }
            }
        });
    }).inner});
    if close || popup_dismissed(&response.response, was_open) {
        app.grid.fill_menu = None;
    }
}

/// The right-click menu of a chart, picture, shape, slicer or form control (Edit Text and Assign
/// Action for a button, and Format Control, before Delete).
pub(super) fn object_menu(app: &mut SheetApp, ui: &mut egui::Ui) {
    let Some((at, kind, id)) = app.grid.object_menu else { return };
    let mut close = false;
    let resp = egui::Area::new(egui::Id::unique("object_context")).fixed_pos(at).order(egui::Order::Foreground).show(ui.ctx(), |ui| {crate::rtl::scope(ui, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_min_width(200.0);
            let mut items = vec![];
            if kind == "control" {
                if crate::control_ui::is_button(app, id) {
                    items.extend([("Edit Text", "ui:editText"), ("Assign Action…", "ui:assignAction")]);
                }
                items.extend([("Format Control…", "ui:formatControl"), ("-", "")]);
            }
            items.push(("Delete", "object.delete"));
            if kind == "chart" {
                items.extend([("-", ""), ("Select Data…", "ui:selectData"), ("Format Chart Area…", "ui:formatChart")]);
            }
            let lang = crate::i18n::current(ui.ctx());
            for (label, action) in items {
                if label == "-" {
                    ui.separator();
                    continue;
                }
                if ui.add(egui::Button::new(lang.tr(label)).frame(false).min_size(vec2(190.0, 20.0))).clicked() {
                    close = true;
                    match action {
                        "ui:selectData" => app.open_dialog("selectData", json!({"chart": id})),
                        "ui:formatChart" => app.grid.pane = Some("formatChart".into()),
                        "ui:editText" => app.open_dialog("formatControl", json!({"id": id, "textOnly": true})),
                        "ui:assignAction" => app.open_dialog("assignAction", json!({"id": id})),
                        "ui:formatControl" => app.open_dialog("formatControl", json!({"id": id})),
                        _ => {
                            app.run_or_alert("object.delete", json!({"kind": kind, "id": id}));
                            app.selected_object = None;
                        }
                    }
                }
            }
        });
    }).inner});
    if close
        || crate::framework::escape_pressed(ui.ctx())
        || (ui.input(|i| i.pointer.any_pressed())
            && !resp.response.contains_pointer()
            && !resp.response.hovered()
            && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| !resp.response.rect.contains(p)))
    {
        app.grid.object_menu = None;
    }
}

/// The warning button beside an active cell holding a number stored as text, as in Excel: its
/// menu names the problem and offers Convert to Number for the selection (#1994).
pub(super) fn error_check_tag(app: &mut SheetApp, ui: &mut egui::Ui, geo: &Geo, sh: &Sheet) {
    if app.editor.is_some() || app.dialog.is_some() || sh.show_formulas || app.grid.drag != Drag::None {
        return;
    }
    let Some(active) = app.session.active().map(|d| d.selection.active) else { return };
    if sh.cell(active).and_then(sheetswaraq_engine::cmd::formulas::number_stored_as_text).is_none() {
        return;
    }
    let cell = geo.cell_rect(sh, active);
    let size = vec2(18.0, 18.0);
    // Left of the cell, or right of it when that would cover the row headings.
    let left = if cell.left() - size.x - 2.0 >= geo.cells.left() { cell.left() - size.x - 2.0 } else { cell.right() + 2.0 };
    let tag = geo.mirror_rect(Rect::from_min_size(pos2(left, cell.top()), size));
    if !geo.cells.intersects(tag) {
        return;
    }
    let lang = crate::i18n::current(ui.ctx());
    let resp = ui.interact(tag, egui::Id::unique("sheetswaraq.error_check_tag"), Sense::click()).on_hover_text(lang.tr("Number Stored as Text"));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, lang.tr("Error checking options")));
    let t = Tokens::get(ui.ctx());
    let p = ui.painter();
    p.rect_filled(tag, 3.0, if resp.hovered() { t.hover } else { t.window });
    p.rect_stroke(tag, 3.0, Stroke::new(1.0, t.separator), egui::StrokeKind::Inside);
    // A warning sign: an amber diamond with an exclamation mark.
    let c = tag.center();
    let r = 6.0;
    p.add(egui::Shape::convex_polygon(
        vec![pos2(c.x, c.y - r), pos2(c.x + r, c.y), pos2(c.x, c.y + r), pos2(c.x - r, c.y)],
        t.warning_fill,
        Stroke::NONE,
    ));
    p.text(c, egui::Align2::CENTER_CENTER, "!", egui::FontId::proportional(10.0), t.warning_ink);
    egui::Popup::menu(&resp).show(|ui| {
        ui.label(egui::RichText::new(lang.tr("Number Stored as Text")).strong());
        ui.separator();
        if ui.button(lang.tr("Convert to Number")).clicked() {
            app.run_or_alert("formulas.convertToNumber", json!({}));
            ui.close();
        }
    });
}

/// Draws row/column header context menus with insert/delete, format, size, hide/unhide and group actions, plus Insert Copied Cells when available.
pub(super) fn header_menu(app: &mut SheetApp, ui: &mut egui::Ui, was_open: bool) {
    let Some((at, rows)) = app.grid.header_menu else { return };
    let mut close = false;
    let response = egui::Area::new(egui::Id::unique("header_menu")).fixed_pos(at).order(egui::Order::Foreground).show(ui.ctx(), |ui| {crate::rtl::scope(ui, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_min_width(190.0);
            let insert_copied = insert_copied_item(app);
            let mut items: Vec<(&str, &str)> = if rows {
                vec![
                    ("Cut", "edit.cut"),
                    ("Copy", "edit.copy"),
                    ("Paste", "edit.paste"),
                    ("-", ""),
                    ("Header Menu|Insert", "home.insertRows"),
                    ("Delete", "home.deleteRows"),
                    ("Clear Contents", "edit.clearContents"),
                    ("-", ""),
                    ("Format Cells…", "ui:formatCells"),
                    ("Row Height…", "ui:rowHeight"),
                    ("AutoFit Row Height", "home.autofitRowHeight"),
                    ("Hide", "home.hideRows"),
                    ("Unhide", "home.unhideRows"),
                    ("Group", "data.group"),
                ]
            } else {
                vec![
                    ("Cut", "edit.cut"),
                    ("Copy", "edit.copy"),
                    ("Paste", "edit.paste"),
                    ("-", ""),
                    ("Header Menu|Insert", "home.insertColumns"),
                    ("Delete", "home.deleteColumns"),
                    ("Clear Contents", "edit.clearContents"),
                    ("-", ""),
                    ("Format Cells…", "ui:formatCells"),
                    ("Column Width…", "ui:columnWidth"),
                    ("AutoFit Column Width", "home.autofitColumnWidth"),
                    ("Hide", "home.hideColumns"),
                    ("Unhide", "home.unhideColumns"),
                    ("Sort A to Z", "data.sortAscending"),
                    ("Group", "data.group"),
                ]
            };
            if let Some(item) = insert_copied {
                items.insert(5, item);
            }
            let lang = crate::i18n::current(ui.ctx());
            for (label, id) in items {
                if label == "-" {
                    ui.separator();
                    continue;
                }
                if ui.add(egui::Button::new(lang.tr(label)).frame_when_inactive(false).min_size(vec2(180.0, 20.0))).clicked() {
                    close = true;
                    match id {
                        "ui:insertPaste" => app.open_dialog("insertPaste", json!({})),
                        "ui:rowHeight" => app.open_dialog("rowHeight", json!({})),
                        "ui:formatCells" => app.open_dialog("formatCells", json!({})),
                        "ui:columnWidth" => app.open_dialog("columnWidth", json!({})),
                        "edit.copy" | "edit.cut" => {
                            app.copy_to_clipboard(ui.ctx(), id);
                        }
                        "edit.paste" => app.paste_from_clipboard(),
                        other => app.run_or_alert(other, json!({})),
                    }
                }
            }
        });
    }).inner});
    if close || popup_dismissed(&response.response, was_open) {
        app.grid.header_menu = None;
    }
}

/// The context-menu entry for Insert Copied Cells / Insert Cut Cells, when the clipboard holds a
/// copy or cut of this app: whole rows or columns insert at once, a block asks which way to shift
/// (Insert Paste). A cut block can only be pasted, so it gets no entry.
fn insert_copied_item(app: &SheetApp) -> Option<(&'static str, &'static str)> {
    let clip = app.session.clipboard.as_ref()?;
    let lines = clip.selected.is_full_rows() != clip.selected.is_full_cols();
    let cut = clip.cut && app.session.active().is_some_and(|d| d.uid == clip.doc_uid);
    match (cut, lines) {
        (true, true) => Some(("Insert Cut Cells", "home.insertCopiedCells")),
        (true, false) => None,
        (false, true) => Some(("Insert Copied Cells", "home.insertCopiedCells")),
        (false, false) => Some(("Insert Copied Cells…", "ui:insertPaste")),
    }
}

pub(super) fn is_checkbox(sh: &Sheet, app: &SheetApp) -> bool {
    let Some(d) = app.session.active() else { return false };
    d.wb.styles.get(sh.style_id(d.selection.active)).num_fmt.as_str() == "checkbox"
}
