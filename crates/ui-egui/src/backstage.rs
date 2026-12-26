//! File tab Backstage view (#174): a full-window page that replaces the ribbon, formula bar, grid
//! and sheet tabs until Esc or the back arrow returns to the sheet.
//!
//! A navigation column on the left picks a page (Home, New, Open, Info, Save As, Print, Export,
//! Options, Account); Save and Close act at once. Every action runs an existing command through
//! [`SheetApp::run`] or an existing dialog through [`SheetApp::open_dialog`]; the state here is
//! UI-only and never saved. Recent workbooks are listed by path, with when each was last changed:
//! that is asked of the file system on a thread of its own, never while drawing, and only the
//! files' metadata is read. No workbook is opened until the user picks one.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use egui::{Align2, Color32, Key, Modifiers, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::{Value as Json, json};

use sheetswaraq_engine::core::CellRef;

use crate::SheetApp;
use crate::i18n::{self, Language};
use crate::icons::{self, Icon};
use crate::theme::{self, Tokens};

mod options;
mod print;

use options::{options, platform};
use print::print;

/// Width of the navigation column.
const NAV_W: f32 = 196.0;
/// Widest the content column grows on a large window.
const CONTENT_W: f32 = 1200.0;

/// A Backstage page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    New,
    Open,
    Info,
    SaveAs,
    Print,
    Export,
    Options,
    Account,
}

impl Page {
    pub const ALL: [Page; 9] = [Page::Home, Page::New, Page::Open, Page::Info, Page::SaveAs, Page::Print, Page::Export, Page::Options, Page::Account];

    /// The id `ui.backstage` and `ui.dialog {"name": "backstage", "page": …}` take.
    pub fn id(self) -> &'static str {
        match self {
            Page::Home => "home",
            Page::New => "new",
            Page::Open => "open",
            Page::Info => "info",
            Page::SaveAs => "saveAs",
            Page::Print => "print",
            Page::Export => "export",
            Page::Options => "options",
            Page::Account => "account",
        }
    }

    pub fn parse(id: &str) -> Option<Page> {
        let id = id.trim();
        Page::ALL.into_iter().find(|p| p.id().eq_ignore_ascii_case(id))
    }

    /// English label (navigation entry and page heading); translated when drawn.
    pub fn label(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::New => "New",
            Page::Open => "Open",
            Page::Info => "Info",
            Page::SaveAs => "Save As",
            Page::Print => "Print",
            Page::Export => "Export",
            Page::Options => "Options",
            Page::Account => "Account",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Page::Home => Icon::Home,
            Page::New => Icon::NewFile,
            Page::Open => Icon::OpenFolder,
            Page::Info => Icon::Info,
            Page::SaveAs => Icon::Save,
            Page::Print => Icon::Print,
            Page::Export => Icon::Share,
            Page::Options => Icon::Settings,
            Page::Account => Icon::Person,
        }
    }
}

/// What a print preview was built for: document, revision, scope, the selection when it is
/// the scope, and fit to page.
type PreviewKey = (u64, u64, PrintScope, String, bool);

/// What File › Print › Settings prints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrintScope {
    ActiveSheets,
    EntireWorkbook,
    /// The selected cells of the active sheet.
    Selection,
}

impl PrintScope {
    const ALL: [PrintScope; 3] = [PrintScope::ActiveSheets, PrintScope::EntireWorkbook, PrintScope::Selection];

    fn label(self) -> &'static str {
        match self {
            PrintScope::ActiveSheets => "Print Active Sheets",
            PrintScope::EntireWorkbook => "Print Entire Workbook",
            PrintScope::Selection => "Print Selection",
        }
    }
}

/// Document properties shown on the Info page: (`file.properties` key, label).
const PROPERTIES: [(&str, &str); 6] = [
    ("title", "Title"),
    ("subject", "Subject"),
    ("author", "Author"),
    ("company", "Company"),
    ("keywords", "Keywords"),
    ("description", "Description"),
];

/// The open Backstage view.
#[derive(Clone, Debug)]
pub struct Backstage {
    pub page: Page,
    /// Info: property drafts while a field is being edited (committed when it loses focus).
    props: [String; 6],
    /// Focus at the end of the previous frame, before egui clears it on Esc.
    text_edit_focused: bool,
    /// Print: what to print (the Settings menu's first choice).
    pub print_scope: PrintScope,
    /// Print: fit each sheet on one page.
    pub fit_to_page: bool,
    /// Print: the previewed page (0-based).
    preview_page: usize,
    /// Print: the preview for (document, revision, scope, the selection when it is the scope, fit to page).
    preview: Option<(PreviewKey, Json)>,
    /// Save As: the chosen file type (an extension from [`SAVE_TYPES`]).
    pub save_format: &'static str,
    /// Home and Open: when the recent workbooks were last changed.
    recent: RecentFiles,
    /// Home and Open: the text the recent list is filtered by.
    search: String,
    /// Home and Open: show the pinned workbooks instead of the recent ones.
    pinned_tab: bool,
}

/// Save As file types: (extension, label). The first is the workbook itself; the others are
/// exports that leave the workbook's own file and unsaved state alone.
pub const SAVE_TYPES: [(&str, &str); 4] =
    [("xlsx", "Workbook (*.xlsx)"), ("csv", "CSV UTF-8 (Comma delimited) (*.csv)"), ("html", "Web Page (*.html)"), ("pdf", "PDF (*.pdf)")];

impl Backstage {
    pub fn new(page: Page) -> Backstage {
        Backstage {
            page,
            props: Default::default(),
            text_edit_focused: false,
            print_scope: PrintScope::ActiveSheets,
            fit_to_page: false,
            preview_page: 0,
            preview: None,
            save_format: "xlsx",
            recent: RecentFiles::default(),
            search: String::new(),
            pinned_tab: false,
        }
    }
}

/// What a click asked for, applied after drawing.
#[derive(Default)]
struct Outcome {
    close: bool,
    page: Option<Page>,
}

/// Draws the Backstage view in place of the ribbon, formula bar, grid and sheet tabs.
pub fn show(app: &mut SheetApp, ui: &mut Ui) {
    let Some(mut bs) = app.backstage.take() else { return };
    let ctx = ui.ctx().clone();
    if app.session.active().is_none() && matches!(bs.page, Page::Info | Page::SaveAs | Page::Print | Page::Export) {
        bs.page = Page::Home;
    }
    // Esc inside a text field leaves the field; it closes the view only from outside one.
    let typing = bs.text_edit_focused;
    let t = Tokens::get(&ctx);
    let lang = app.ui.language;
    let mut out = Outcome::default();
    let (nav_bg, nav_text, nav_sel) =
        if t.dark { (t.accent_soft, t.text, Color32::from_white_alpha(30)) } else { (t.accent, Color32::WHITE, Color32::from_black_alpha(46)) };
    (if crate::rtl::on(ui.ctx()) { egui::Panel::right("backstage_nav") } else { egui::Panel::left("backstage_nav") })
        .exact_size(NAV_W)
        .resizable(false)
        .frame(egui::Frame::NONE.fill(nav_bg).inner_margin(egui::Margin { left: 0, right: 0, top: 10, bottom: 10 }))
        .show(ui, |ui| {crate::rtl::scope(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if nav_item(ui, Icon::Back, lang.tr("Back"), false, nav_text, nav_sel).clicked() {
                out.close = true;
            }
            ui.add_space(10.0);
            for page in [Page::Home, Page::New, Page::Open] {
                if nav_item(ui, page.icon(), lang.tr(page.label()), bs.page == page, nav_text, nav_sel).clicked() {
                    out.page = Some(page);
                }
            }
            // What needs an open workbook is left out when there is none.
            if app.session.active().is_some() {
                nav_separator(ui, nav_text);
                if nav_item(ui, Page::Info.icon(), lang.tr("Info"), bs.page == Page::Info, nav_text, nav_sel).clicked() {
                    out.page = Some(Page::Info);
                }
                if nav_item(ui, Icon::Save, lang.tr("Save"), false, nav_text, nav_sel).clicked() {
                    save(app, &mut out);
                }
                for page in [Page::SaveAs, Page::Print, Page::Export] {
                    if nav_item(ui, page.icon(), lang.tr(page.label()), bs.page == page, nav_text, nav_sel).clicked() {
                        out.page = Some(page);
                    }
                }
                if nav_item(ui, Icon::Close, lang.tr("Close"), false, nav_text, nav_sel).clicked() {
                    // A cell still being edited is part of the workbook; Close keeps the unsaved prompt.
                    if app.commit_edit(0, 0, false, false) {
                        app.run_or_alert("file.close", json!({}));
                        out.close = true;
                    }
                }
            }
            // Bottom up: Account, Options, About, then the other Waraq programs.
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                if nav_item(ui, Icon::Link, lang.tr("Waraq apps"), false, nav_text, nav_sel).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab("https://waraqapps.com"));
                }
                if nav_item(ui, Icon::Info, lang.tr("About"), false, nav_text, nav_sel).clicked() {
                    app.open_dialog("about", json!({}));
                    out.close = true;
                }
                for page in [Page::Options, Page::Account] {
                    if nav_item(ui, page.icon(), lang.tr(page.label()), bs.page == page, nav_text, nav_sel).clicked() {
                        out.page = Some(page);
                    }
                }
            });
        }).inner});
    egui::CentralPanel::default().frame(egui::Frame::NONE.fill(if t.dark { t.window } else { t.grid_bg })).show(ui, |ui| {crate::rtl::scope(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::NONE.inner_margin(egui::Margin { left: 44, right: 32, top: 26, bottom: 32 }).show(ui, |ui| {
                // Never wider than the window: rows end at the visible edge.
                ui.set_max_width(ui.available_width().min(CONTENT_W));
                ui.label(RichText::new(lang.tr(bs.page.label())).font(theme::ui_font(28.0)).color(t.text));
                ui.add_space(18.0);
                match bs.page {
                    Page::Home => home(app, ui, &mut bs, &mut out),
                    Page::New => new_page(app, ui, &mut out),
                    Page::Open => open_page(app, ui, &mut bs, &mut out),
                    Page::Info => info(app, ui, &mut bs),
                    Page::SaveAs => save_as(app, ui, &mut bs, &mut out),
                    Page::Print => print(app, ui, &mut bs, &mut out),
                    Page::Export => export(app, ui, &mut out),
                    Page::Options => options(app, ui),
                    Page::Account => account(app, ui),
                }
            });
        });
    }).inner});
    bs.text_edit_focused = ctx.text_edit_focused();
    if !typing && app.dialog.is_none() && app.message.is_none() && !egui::Popup::is_any_open(&ctx) && crate::framework::consume_escape(&ctx) {
        out.close = true;
    }
    if let Some(page) = out.page {
        bs.page = page;
    }
    // A command run from a page may itself have opened (or replaced) the view; keep that.
    if out.close {
        app.backstage = None;
    } else if app.backstage.is_none() {
        app.backstage = Some(bs);
    }
}

/// Save: saves a workbook that has a file and returns to the sheet; a new workbook goes to the
/// Save As page first, like Excel's.
fn save(app: &mut SheetApp, out: &mut Outcome) {
    if !app.commit_edit(0, 0, false, false) {
        return;
    }
    if app.session.active().is_some_and(|d| d.path.is_some()) {
        app.run_or_alert("file.save", json!({}));
        out.close = true;
    } else {
        out.page = Some(Page::SaveAs);
    }
}

// ---------------------------------------------------------------- navigation

/// Allocates and paints one Backstage navigation row: selected or hover fill, icon, label and button semantics. Returns the row's click response.
fn nav_item(ui: &mut Ui, icon: Icon, label: &str, selected: bool, text: Color32, sel: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(NAV_W, 38.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, label));
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 0.0, sel);
        let edge = if crate::rtl::on(ui.ctx()) { Rect::from_min_size(pos2(rect.right() - 4.0, rect.top()), vec2(4.0, rect.height())) } else { Rect::from_min_size(rect.min, vec2(4.0, rect.height())) };
        p.rect_filled(edge, 0.0, text);
    } else if resp.hovered() {
        p.rect_filled(rect, 0.0, sel.gamma_multiply(0.55));
    }
    if crate::rtl::on(ui.ctx()) {
        icons::paint_on_accent(p, Rect::from_center_size(pos2(rect.right() - 30.0, rect.center().y), vec2(17.0, 17.0)), icon);
        p.text(pos2(rect.right() - 50.0, rect.center().y), Align2::RIGHT_CENTER, label, theme::ui_font(14.0), text);
    } else {
        icons::paint_on_accent(p, Rect::from_center_size(pos2(rect.left() + 30.0, rect.center().y), vec2(17.0, 17.0)), icon);
        p.text(pos2(rect.left() + 50.0, rect.center().y), Align2::LEFT_CENTER, label, theme::ui_font(14.0), text);
    }
    resp
}

fn nav_separator(ui: &mut Ui, text: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(NAV_W, 17.0), Sense::hover());
    let y = rect.center().y;
    ui.painter().line_segment([pos2(rect.left() + 20.0, y), pos2(rect.right() - 20.0, y)], Stroke::new(1.0, text.gamma_multiply(0.35)));
}

// ---------------------------------------------------------------- shared pieces

fn section(ui: &mut Ui, lang: Language, title: &str) {
    let t = Tokens::get(ui.ctx());
    ui.add_space(6.0);
    ui.label(RichText::new(lang.tr(title)).font(theme::ui_bold(15.0)).color(t.text));
    ui.add_space(8.0);
}

/// A label and its value on one row, the label in a column of its own at the starting edge.
fn field(ui: &mut Ui, label: &str, value: &str) {
    let t = Tokens::get(ui.ctx());
    ui.horizontal(|ui| {
        let shown = ui.label(RichText::new(label).color(t.text_dim));
        ui.add_space((160.0 - shown.rect.width()).max(12.0));
        ui.label(value);
    });
}

fn dim(ui: &mut Ui, text: &str) {
    let t = Tokens::get(ui.ctx());
    ui.label(RichText::new(text).font(theme::ui_font(12.5)).color(t.text_dim));
}

/// Width of a new-workbook tile.
const TILE_W: f32 = 190.0;

/// The first cells of a template, for its thumbnail.
#[derive(Debug)]
struct Preview {
    rows: Vec<Vec<String>>,
    rtl: bool,
}

/// Builds a template once and keeps the first cells of its first sheet.
fn preview(name: &'static str) -> Option<Arc<Preview>> {
    static CACHE: Mutex<Vec<(&str, Arc<Preview>)>> = Mutex::new(Vec::new());
    let mut cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, p)) = cache.iter().find(|(n, _)| *n == name) {
        return Some(p.clone());
    }
    let wb = sheetswaraq_engine::sample::build(name)?;
    let sheet = wb.sheets.first()?;
    let at = |r: u32, c: u32| sheetswaraq_engine::display::cell_text(&wb, sheet, CellRef::new(r, c));
    // The first row and column with something in them.
    let top = (0..20).find(|r| (0..10).any(|c| !at(*r, c).is_empty()))?;
    let left = (0..10).find(|c| (top..top + 20).any(|r| !at(r, *c).is_empty()))?;
    let rows = (top..top + 8).map(|r| (left..left + 5).map(|c| at(r, c)).collect()).collect();
    let p = Arc::new(Preview { rows, rtl: sheet.right_to_left });
    cache.push((name, p.clone()));
    Some(p)
}

/// A new-workbook tile: the template's first cells (an empty grid for a blank book) over its name.
fn tile(ui: &mut Ui, label: &str, sample: Option<&'static str>) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(TILE_W, 166.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let p = ui.painter();
    let thumb = Rect::from_min_size(rect.min, vec2(rect.width(), 128.0));
    // The sheet stays white in both themes, so its picture keeps the light colours.
    let l = Tokens::light();
    p.rect_filled(thumb, 4.0, l.grid_bg);
    let edge = if resp.hovered() { Stroke::new(2.0, t.accent) } else { Stroke::new(1.0, t.ribbon_border) };
    let inner = thumb.shrink(8.0);
    let (rows, cols) = (8, 5);
    let rh = inner.height() / rows as f32;
    let preview = sample.and_then(preview);
    let rtl = preview.as_ref().map_or(crate::rtl::on(ui.ctx()), |p| p.rtl);
    let p = ui.painter();
    let wide = |t: &str, size: f32| p.layout_no_wrap(t.to_string(), theme::ui_font(size), l.text).size().x;
    // At most 18 characters, in whole words (a single longer word stays whole).
    let cell_text = |v: &str| -> String {
        let mut out = String::new();
        for word in v.split_whitespace() {
            if !out.is_empty() && out.chars().count() + 1 + word.chars().count() > 18 {
                break;
            }
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(word);
        }
        out
    };
    fn is_alone(row: &[String]) -> bool {
        row.iter().filter(|v| !v.is_empty()).count() == 1
    }
    // As Excel's AutoFit would: each column as wide as its widest value, so every word shows
    // whole. A value too long for the picture shows its first words only, never part of a word,
    // and the columns that do not fit are left out of the picture rather than shrunk to specks.
    const BASE: f32 = 7.5;
    let first_word = |v: &str| -> String { v.split_whitespace().next().unwrap_or_default().to_string() };
    let needs = |size: f32| -> Vec<f32> {
        let mut need = vec![14.0_f32; cols];
        if let Some(preview) = &preview {
            for row in preview.rows.iter().filter(|r| !is_alone(r)) {
                for (c, value) in row.iter().enumerate().take(cols).filter(|(_, v)| !v.is_empty()) {
                    let whole = wide(&cell_text(value), size);
                    let least = wide(&first_word(value), size);
                    need[c] = need[c].max(if whole <= 64.0 { whole } else { least } + 5.0);
                }
            }
        }
        need
    };
    let fit = |need: &[f32]| need.iter().scan(0.0, |sum, w| { *sum += w; Some(*sum) }).take_while(|sum| *sum <= inner.width()).count();
    let (size, need) = {
        let at_base = needs(BASE);
        if fit(&at_base) >= cols.min(4) { (BASE, at_base) } else { (6.5, needs(6.5)) }
    };
    let shown = fit(&need).max(1);
    let total: f32 = need[..shown].iter().sum();
    let extra = (inner.width() - total).max(0.0) / shown as f32;
    let widths: Vec<f32> = need[..shown].iter().map(|w| w + extra).collect();
    let cols = shown;
    // Column `c`'s left edge and width, mirrored when the sheet is.
    let mut edges = vec![0.0_f32];
    for w in &widths {
        edges.push(edges.last().copied().unwrap_or(0.0) + w);
    }
    let column = |c: usize| {
        let (a, b) = (edges[c.min(cols)], edges[(c + 1).min(cols)]);
        if rtl { (inner.right() - b, b - a) } else { (inner.left() + a, b - a) }
    };
    if let Some(preview) = &preview {
        // The header is the first row that fills at least three columns.
        let header = preview.rows.iter().position(|r| r.iter().filter(|v| !v.is_empty()).count() >= 3);
        if let Some(h) = header {
            p.rect_filled(Rect::from_min_size(pos2(inner.left(), inner.top() + h as f32 * rh), vec2(inner.width(), rh)), 0.0, l.accent_soft);
        }
        for (r, row) in preview.rows.iter().enumerate() {
            let alone = is_alone(row);
            for (c, value) in row.iter().enumerate().take(cols).filter(|(_, v)| !v.is_empty()) {
                let (cx, cw) = column(c);
                let cell = Rect::from_min_size(pos2(cx, inner.top() + r as f32 * rh), vec2(cw, rh));
                // A title (alone in its row) may run over its neighbours; other cells keep to their own.
                let clip = if alone { inner } else { cell.shrink(1.0) };
                let (x, align) = if rtl { (cell.right() - 2.0, Align2::RIGHT_CENTER) } else { (cell.left() + 2.0, Align2::LEFT_CENTER) };
                // The picture's small UI font draws an em dash as two short ones: a plain dash reads better.
                let value = value.replace('\u{2014}', "-");
                let mut text: String = if alone { value.chars().take(40).collect() } else { cell_text(&value) };
                let size = if alone { 9.5 } else { size };
                // Whole words only: drop the last word until the rest fits.
                while !alone && text.contains(' ') && wide(&text, size) > cw - 3.0 {
                    text = text.rsplit_once(' ').map(|(head, _)| head.trim_end().to_string()).unwrap_or_default();
                }
                p.with_clip_rect(clip.intersect(p.clip_rect())).text(pos2(x, cell.center().y), align, text, theme::ui_font(size), l.text);
            }
        }
    }
    for r in 0..=rows {
        let y = inner.top() + r as f32 * rh;
        p.line_segment([pos2(inner.left(), y), pos2(inner.right(), y)], Stroke::new(1.0, l.gridline));
    }
    // A title runs over the empty cells beside it, and as in Excel no gridline crosses it: the
    // inner column lines skip the rows that hold one.
    let title_rows: Vec<usize> =
        preview.as_ref().map(|pv| pv.rows.iter().enumerate().filter(|(_, r)| is_alone(r)).map(|(i, _)| i).collect()).unwrap_or_default();
    for (i, e) in edges.iter().enumerate() {
        let x = if rtl { inner.right() - e } else { inner.left() + e };
        let outer = i == 0 || i == edges.len() - 1;
        for r in 0..rows {
            if !outer && title_rows.contains(&r) {
                continue;
            }
            let y = inner.top() + r as f32 * rh;
            p.line_segment([pos2(x, y), pos2(x, y + rh)], Stroke::new(1.0, l.gridline));
        }
    }
    p.rect_stroke(thumb, 4.0, edge, StrokeKind::Inside);
    let galley = p.layout(label.to_string(), theme::ui_font(13.0), t.text, rect.width());
    let x = if crate::rtl::on(ui.ctx()) { rect.right() - galley.size().x } else { rect.left() };
    p.galley(pos2(x, thumb.bottom() + 8.0), galley, t.text);
    resp
}

/// The templates offered in this language: Arabic ones for an Arabic interface.
fn templates(lang: Language) -> &'static [(&'static str, &'static str)] {
    if lang == Language::Ar { sheetswaraq_engine::sample::SAMPLES_AR } else { sheetswaraq_engine::sample::SAMPLES }
}

/// Blank workbook and the built-in templates (at most `limit` of them).
fn new_tiles(app: &mut SheetApp, ui: &mut Ui, out: &mut Outcome, limit: usize) {
    let lang = app.ui.language;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(18.0, 14.0);
        if tile(ui, lang.tr("Blank workbook"), None).clicked() {
            app.run_or_alert("file.new", json!({}));
            out.close = true;
        }
        for (name, title) in templates(lang).iter().take(limit) {
            if tile(ui, lang.tr(title), Some(name)).clicked() {
                app.run_or_alert("file.new", json!({"sample": name}));
                out.close = true;
            }
        }
    });
}

/// File name and folder of a recent path, split as text.
fn split_path(path: &str) -> (String, String) {
    let p = std::path::Path::new(path);
    let name = p.file_name().and_then(std::ffi::OsStr::to_str).unwrap_or(path).to_string();
    let folder = p.parent().and_then(std::path::Path::to_str).unwrap_or("").to_string();
    // The user's own folder reads «~», as in a file manager: «~/Documents», not the whole path.
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default();
    let folder = match folder.strip_prefix(home.as_str()) {
        Some(rest) if !home.is_empty() && (rest.is_empty() || rest.starts_with(['/', '\\'])) => format!("~{rest}"),
        _ => folder,
    };
    (name, folder)
}

/// The well-known folders under «~» by their Arabic names in an Arabic interface.
fn folder_words(lang: Language, folder: String) -> String {
    if lang != Language::Ar {
        return folder;
    }
    for (english, arabic) in [("~/Documents", "المستندات"), ("~/Desktop", "سطح المكتب"), ("~/Downloads", "التنزيلات")] {
        if let Some(rest) = folder.strip_prefix(english) {
            return format!("{arabic}{rest}");
        }
    }
    folder
}

/// Width of the column that tells when a recent workbook was last changed.
const MODIFIED_W: f32 = 150.0;

/// A pin drawn in code: a head on a needle, filled when the workbook is pinned.
fn pin_mark(p: &egui::Painter, c: egui::Pos2, filled: bool, color: Color32) {
    let head = pos2(c.x, c.y - 3.0);
    if filled {
        p.circle_filled(head, 4.5, color);
    } else {
        p.circle_stroke(head, 4.0, Stroke::new(1.3, color));
    }
    p.line_segment([pos2(c.x - 5.0, c.y + 2.0), pos2(c.x + 5.0, c.y + 2.0)], Stroke::new(1.3, color));
    p.line_segment([pos2(c.x, c.y + 2.0), pos2(c.x, c.y + 8.0)], Stroke::new(1.3, color));
}

/// The Recent and Pinned tabs and the search box above the list.
fn recent_header(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    ui.horizontal(|ui| {
        for (pinned, label) in [(false, "Recent"), (true, "Pinned")] {
            let color = if bs.pinned_tab == pinned { t.accent } else { t.text_dim };
            let tab = ui.add(egui::Button::new(RichText::new(lang.tr(label)).font(theme::ui_bold(15.0)).color(color)).frame(false));
            if tab.clicked() {
                bs.pinned_tab = pinned;
            }
            if bs.pinned_tab == pinned {
                let y = tab.rect.bottom() + 3.0;
                ui.painter().line_segment([pos2(tab.rect.left(), y), pos2(tab.rect.right(), y)], Stroke::new(2.0, t.accent));
            }
            ui.add_space(14.0);
        }
        ui.add_space(16.0);
        let align = if crate::rtl::on(ui.ctx()) { egui::Align::Max } else { egui::Align::Min };
        ui.add(egui::TextEdit::singleline(&mut bs.search).hint_text(lang.tr("Search")).horizontal_align(align).desired_width(240.0));
    });
    ui.add_space(12.0);
}

/// Recent (or pinned) workbooks, newest first, each with its folder, when it was last changed, a
/// pin and a remove button. Opening one is the user's explicit choice.
fn recent_list(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome, limit: usize) {
    recent_header(app, ui, bs);
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let rtl = crate::rtl::on(ui.ctx());
    let needle = bs.search.trim().to_lowercase();
    let list = if bs.pinned_tab { &app.ui.pinned } else { &app.ui.recent };
    let shown: Vec<String> = list.iter().filter(|p| needle.is_empty() || split_path(p).0.to_lowercase().contains(&needle)).take(limit).cloned().collect();
    if shown.is_empty() {
        let text = if !needle.is_empty() {
            "No workbook matches the search."
        } else if bs.pinned_tab {
            "No pinned workbooks yet."
        } else {
            "No recent workbooks yet."
        };
        dim(ui, lang.tr(text));
        return;
    }
    let width = ui.available_width().min(CONTENT_W);
    // What the file system has said so far; the rest arrives in later frames (see `RecentFiles`).
    let mut every = app.ui.recent.clone();
    every.extend(app.ui.pinned.iter().filter(|p| !app.ui.recent.contains(p)).cloned());
    let known = bs.recent.known(ui.ctx(), &every);
    // The web build has no files to ask about, and a narrow window leaves the names their room.
    let modified_w = if cfg!(target_arch = "wasm32") || width < 420.0 { 0.0 } else { MODIFIED_W };
    let now = crate::now_ms() / 1000.0;
    for path in shown {
        let (name, folder) = split_path(&path);
        let folder = folder_words(lang, folder);
        let (rect, resp) = ui.allocate_exact_size(vec2(width, 46.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
        // A distance `d` from the row's start edge (the right one in Arabic).
        let x = |d: f32| if rtl { rect.right() - d } else { rect.left() + d };
        let align = if rtl { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER };
        let missing = matches!(known.get(&path), Some(Modified::Unknown));
        let pinned = app.ui.pinned.contains(&path);
        let button = |d: f32| Rect::from_center_size(pos2(x(width - d), rect.center().y), vec2(28.0, 28.0));
        let (remove_rect, pin_rect) = (button(18.0), button(50.0));
        let remove = ui.interact(remove_rect, resp.id.with(("remove", &path)), Sense::click());
        remove.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, lang.tr("Remove from list")));
        let pin = ui.interact(pin_rect, resp.id.with(("pin", &path)), Sense::click());
        pin.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, lang.tr(if pinned { "Unpin" } else { "Pin" })));
        let p = ui.painter();
        if resp.hovered() || remove.hovered() || pin.hovered() {
            p.rect_filled(rect, 4.0, t.hover);
        }
        let ink = if missing { t.text_disabled } else { t.text };
        icons::paint(p, Rect::from_center_size(pos2(x(20.0), rect.center().y), vec2(20.0, 20.0)), Icon::Book, if missing { ink } else { t.accent });
        // A long name or folder stops short of the columns at the other end.
        let room = width - 72.0 - modified_w;
        let clip = Rect::from_x_y_ranges(if rtl { x(room)..=rect.right() } else { rect.left()..=x(room) }, rect.y_range());
        let text = p.with_clip_rect(clip.intersect(p.clip_rect()));
        text.text(pos2(x(42.0), rect.center().y - 8.0), align, &name, theme::ui_font(13.5), ink);
        text.text(pos2(x(42.0), rect.center().y + 10.0), align, &folder, theme::ui_font(11.5), t.text_dim);
        if modified_w > 0.0 {
            let (words, color) = match known.get(&path) {
                Some(Modified::At(seconds)) => (age(lang, now - seconds), t.text_dim),
                Some(Modified::Unknown) => (lang.tr("Not found").to_string(), t.text_disabled),
                None => (String::new(), t.text_dim),
            };
            p.text(pos2(x(width - 72.0 - modified_w), rect.center().y), align, words, theme::ui_font(12.0), color);
        }
        pin_mark(p, pin_rect.center(), pinned, if pinned { t.accent } else { t.text_dim });
        icons::paint(p, Rect::from_center_size(remove_rect.center(), vec2(12.0, 12.0)), Icon::Close, t.text_dim);
        if pin.clicked() {
            if pinned {
                app.ui.pinned.retain(|q| q != &path);
            } else {
                app.ui.pinned.insert(0, path.clone());
            }
        } else if remove.clicked() {
            app.ui.pinned.retain(|q| q != &path);
            if !bs.pinned_tab {
                app.ui.recent.retain(|q| q != &path);
            }
        } else if resp.on_hover_text(&path).clicked() && !missing {
            app.open_path(&path);
            if app.session.active().and_then(|d| d.path.as_deref()) == Some(path.as_str()) {
                out.close = true;
            }
        }
    }
}

/// What the file system said about a recent workbook.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Modified {
    /// When it was last changed, in seconds since 1970.
    At(f64),
    /// It can't be reached: moved, deleted, or on a drive that is away.
    Unknown,
}

/// One thread at a time asks about recent workbooks, so a drive that never answers holds up one
/// thread, not one for every time the view is opened.
static ASKING: AtomicBool = AtomicBool::new(false);

/// When the listed workbooks were last changed, as far as the file system has answered.
///
/// Asking can take long (a network drive that is asleep, a share that is away), so it is never
/// done while drawing: a thread asks, and the list shows each answer as it comes back. Only the
/// files' metadata is read. A view opened anew asks anew.
#[derive(Clone, Debug, Default)]
pub struct RecentFiles {
    /// The list the answers are for.
    asked: Vec<String>,
    found: Arc<Mutex<HashMap<String, Modified>>>,
}

impl RecentFiles {
    /// What is known this frame about the files in `recent`; starts asking when the list is new.
    fn known(&mut self, ctx: &egui::Context, recent: &[String]) -> HashMap<String, Modified> {
        if self.asked != recent && !ASKING.swap(true, Ordering::SeqCst) {
            self.asked = recent.to_vec();
            if !ask(ctx.clone(), recent.to_vec(), self.found.clone()) {
                ASKING.store(false, Ordering::SeqCst);
            }
        }
        self.found.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// Starts the thread that asks. Returns whether it started.
#[cfg(not(target_arch = "wasm32"))]
fn ask(ctx: egui::Context, paths: Vec<String>, found: Arc<Mutex<HashMap<String, Modified>>>) -> bool {
    /// Lets the next list ask, however the thread ends.
    struct Done;
    impl Drop for Done {
        fn drop(&mut self) {
            ASKING.store(false, Ordering::SeqCst);
        }
    }
    let asking = std::thread::Builder::new().name("sheetswaraq-recent-files".into()).spawn(move || {
        let _done = Done;
        for path in paths {
            let changed = std::fs::metadata(&path).and_then(|m| m.modified()).ok().and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok());
            let answer = changed.map_or(Modified::Unknown, |since| Modified::At(since.as_secs_f64()));
            found.lock().unwrap_or_else(PoisonError::into_inner).insert(path, answer);
            ctx.request_repaint();
        }
    });
    asking.is_ok()
}

/// The web build has no file system to ask.
#[cfg(target_arch = "wasm32")]
fn ask(_ctx: egui::Context, _paths: Vec<String>, _found: Arc<Mutex<HashMap<String, Modified>>>) -> bool {
    false
}

/// How long ago, in words. The clock's time zone isn't known here, so the list tells ages rather
/// than dates, which could be a day out. From two days on the counts are never one, so each
/// language needs one form of "days", "weeks", "months" and "years".
fn age(lang: Language, seconds: f64) -> String {
    const DAY: f64 = 86_400.0;
    let s = if seconds.is_finite() { seconds.max(0.0) } else { 0.0 };
    let counted = |pattern: &str, n: f64| lang.tr(pattern).replace("{n}", &(n.floor() as u64).to_string());
    if s < 60.0 {
        lang.tr("Just now").to_string()
    } else if s < 3600.0 {
        counted("{n} min ago", s / 60.0)
    } else if s < DAY {
        counted("{n} h ago", s / 3600.0)
    } else if s < 2.0 * DAY {
        lang.tr("Yesterday").to_string()
    } else if s < 14.0 * DAY {
        counted("{n} days ago", s / DAY)
    } else if s < 61.0 * DAY {
        counted("{n} weeks ago", s / (7.0 * DAY))
    } else if s < 731.0 * DAY {
        counted("{n} months ago", s / (30.44 * DAY))
    } else {
        counted("{n} years ago", s / (365.25 * DAY))
    }
}

/// A large clickable row (icon, title, one-line description).
fn action_row(ui: &mut Ui, icon: Icon, title: &str, detail: &str) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    // The row takes the line's whole width and keeps its content at the reading start: in Arabic a
    // row narrower than the page sat at the page's left, leaving a gap before its right edge.
    let rtl = crate::rtl::on(ui.ctx());
    let width = ui.available_width().min(CONTENT_W);
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
    let rect = if rtl {
        Rect::from_min_max(pos2(line.right() - width, line.top()), line.max)
    } else {
        Rect::from_min_size(line.min, vec2(width, line.height()))
    };
    let resp = ui.interact(rect, ui.id().with(("action_row", title)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title));
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, 4.0, t.hover);
    }
    // The icon at the reading start (the right edge in Arabic), its title and detail beside it.
    let icon_x = if rtl { rect.right() - 24.0 } else { rect.left() + 24.0 };
    icons::paint(p, Rect::from_center_size(pos2(icon_x, rect.center().y), vec2(24.0, 24.0)), icon, t.text);
    // The title through the shared line layout, so a file type's "(.html)" reads right in Arabic.
    let heading = crate::rtl::line_as(ui, title, waraq_ui::style::TypeRole::BodyStrong);
    let p = ui.painter();
    let (text_x, align) = if rtl { (rect.right() - 52.0, Align2::RIGHT_CENTER) } else { (rect.left() + 52.0, Align2::LEFT_CENTER) };
    let heading_left = if rtl { text_x - heading.size().x } else { text_x };
    p.galley(pos2(heading_left, rect.center().y - 9.0 - heading.size().y / 2.0), heading, t.text);
    p.text(pos2(text_x, rect.center().y + 10.0), align, detail, theme::ui_font(12.0), t.text_dim);
    resp
}

/// A bordered square command button (Browse…, Print, Protect Workbook).
/// The square on an account row: just its picture (the row's title beside it names it, and the
/// button carries that name for assistive technology), so no name wraps or is cut inside it.
fn card_icon(ui: &mut Ui, icon: Icon, label: &str) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let p = ui.painter();
    p.rect_filled(rect, 6.0, if resp.hovered() { t.hover } else { t.ribbon });
    p.rect_stroke(rect, 6.0, Stroke::new(1.0, if resp.hovered() { t.accent } else { t.ribbon_border }), StrokeKind::Inside);
    icons::paint(p, Rect::from_center_size(rect.center(), vec2(30.0, 30.0)), icon, t.text);
    resp
}

/// A bordered square command button (Browse…, Print, Protect Workbook).
fn square_button(ui: &mut Ui, icon: Icon, label: &str) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(96.0, 88.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let p = ui.painter();
    p.rect_filled(rect, 6.0, if resp.hovered() { t.hover } else { t.ribbon });
    p.rect_stroke(rect, 6.0, Stroke::new(1.0, if resp.hovered() { t.accent } else { t.ribbon_border }), StrokeKind::Inside);
    icons::paint(p, Rect::from_center_size(pos2(rect.center().x, rect.top() + 32.0), vec2(30.0, 30.0)), icon, t.text);
    let galley = p.layout(label.to_string(), theme::ui_font(12.0), t.text, rect.width() - 8.0);
    p.galley(pos2(rect.center().x - galley.size().x / 2.0, rect.top() + 56.0), galley, t.text);
    resp
}

// ---------------------------------------------------------------- pages

fn home(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome) {
    let lang = app.ui.language;
    section(ui, lang, "New");
    new_tiles(app, ui, out, 3);
    ui.add_space(6.0);
    if ui.link(lang.tr("More templates")).clicked() {
        out.page = Some(Page::New);
    }
    ui.add_space(22.0);
    let count = app.ui.recent.len();
    recent_list(app, ui, bs, out, 8);
    if count > 8 {
        ui.add_space(6.0);
        if ui.link(lang.tr("More workbooks")).clicked() {
            out.page = Some(Page::Open);
        }
    }
}

fn new_page(app: &mut SheetApp, ui: &mut Ui, out: &mut Outcome) {
    new_tiles(app, ui, out, usize::MAX);
}

fn open_page(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome) {
    let lang = app.ui.language;
    if square_button(ui, Icon::OpenFolder, lang.tr("Browse…")).clicked() {
        let before = app.session.active().map(|d| d.uid);
        app.open_dialog("open", json!({}));
        // Desktop pickers return at once; the web picker delivers later (see `SheetApp::logic`).
        if app.session.active().map(|d| d.uid) != before {
            out.close = true;
        }
    }
    ui.add_space(22.0);
    recent_list(app, ui, bs, out, usize::MAX);
}

/// Review › Protect Workbook and File › Info › Protect Workbook: the protect dialog (with an
/// optional password) when the structure is open; when it's locked, the password prompt if one
/// was set, else unprotect right away.
pub fn protect_workbook(app: &mut SheetApp) {
    let (on, password) = app.session.active().map(|d| (d.wb.protected_structure, d.wb.structure_password.is_some())).unwrap_or((false, false));
    if !on {
        app.open_dialog("protectWorkbook", json!({}));
    } else if password {
        app.open_dialog("unprotectWorkbook", json!({}));
    } else {
        app.run_or_alert("review.protectWorkbook", json!({"on": false}));
    }
}

/// Shows the workbook title, path, sheet count and structure protection, plus editable document properties. Committing a changed field after it loses focus runs `file.properties`.
fn info(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let Some(d) = app.session.active() else {
        dim(ui, lang.tr("No workbook is open."));
        return;
    };
    let title = d.display_title();
    let path = d.path.clone();
    let sheets = d.wb.sheets.len();
    let protected = d.wb.protected_structure;
    let current: Vec<String> = {
        let pr = &d.wb.props;
        vec![pr.title.clone(), pr.subject.clone(), pr.author.clone(), pr.company.clone(), pr.keywords.clone(), pr.description.clone()]
    };
    ui.horizontal(|ui| {
        icons::paint(ui.painter(), Rect::from_min_size(ui.cursor().min, vec2(28.0, 28.0)), Icon::Book, t.text);
        ui.add_space(38.0);
        crate::rtl::vertical(ui, |ui| {
            ui.label(RichText::new(&title).font(theme::ui_bold(16.0)).color(t.text));
            match &path {
                Some(p) => dim(ui, p),
                None => dim(ui, lang.tr("Not saved yet")),
            }
        });
    });
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        if square_button(ui, Icon::Lock, lang.tr("Protect Workbook")).clicked() {
            protect_workbook(app);
        }
        ui.add_space(12.0);
        crate::rtl::vertical(ui, |ui| {
            ui.add_space(14.0);
            ui.label(RichText::new(lang.tr("Protect Workbook")).font(theme::ui_bold(13.5)).color(t.text));
            let text = if protected {
                "Sheet structure is locked: sheets can't be added, moved, renamed or deleted."
            } else {
                "Lock the sheet structure so sheets can't be added, moved, renamed or deleted."
            };
            dim(ui, lang.tr(text));
        });
    });
    ui.add_space(22.0);
    section(ui, lang, "Properties");
    // Rows in the reading direction: in Arabic each label starts at the page's right edge with its
    // 360-point field to its left (egui's Grid always lays out from the left, which put the Arabic
    // labels mid-page and narrowed the fields).
    crate::rtl::scope(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        let label_w = 110.0;
        let row = |ui: &mut Ui, text: &str, add: &mut dyn FnMut(&mut Ui, egui::Id)| {
            // A row of its own height: `with_layout` alone would hand the row the page's whole remaining
            // height, centring it there over the rows below (0.20.28's first try).
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 24.0), crate::rtl::start(ui.ctx(), egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                let label = ui
                    .allocate_ui_with_layout(vec2(label_w, 22.0), crate::rtl::start(ui.ctx(), egui::Align::Center), |ui| {
                        ui.set_min_width(label_w);
                        ui.label(RichText::new(text).color(t.text_dim))
                    })
                    .inner;
                add(ui, label.id);
            });
        };
        row(ui, lang.tr("Location"), &mut |ui, _| {
            ui.label(path.as_deref().unwrap_or(lang.tr("Not saved yet")));
        });
        row(ui, lang.tr("Sheets"), &mut |ui, _| {
            ui.label(sheets.to_string());
        });
        for (i, (key, label)) in PROPERTIES.iter().enumerate() {
            let (Some(draft), Some(saved)) = (bs.props.get_mut(i), current.get(i)) else { continue };
            let mut edited = None;
            row(ui, lang.tr(label), &mut |ui, label_id| {
                let id = ui.make_persistent_id(("backstage_prop", *key));
                // Show the workbook's value unless the field is being edited (undo, another window).
                if !ui.ctx().memory(|m| m.has_focus(id)) {
                    draft.clone_from(saved);
                }
                let resp = ui.add(egui::TextEdit::singleline(draft).id(id).desired_width(360.0)).labelled_by(label_id);
                if resp.lost_focus() && draft != saved {
                    edited = Some(draft.clone());
                }
            });
            if let Some(value) = edited {
                let mut params = serde_json::Map::new();
                params.insert((*key).to_string(), json!(value));
                app.run_or_alert("file.properties", Json::Object(params));
            }
        }
    });
}

/// Draws the Save As type picker and action: xlsx opens the `saveAs` dialog, other types export, and the page closes when the save/export succeeds (or a web download handles it).
fn save_as(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome) {
    let lang = app.ui.language;
    dim(ui, lang.tr("Save the workbook under another name or in another folder."));
    ui.add_space(14.0);
    let fmt = bs.save_format;
    let current = SAVE_TYPES.iter().find(|(ext, _)| *ext == fmt).map_or("Workbook (*.xlsx)", |(_, label)| *label);
    ui.horizontal(|ui| {
        let label = ui.label(lang.tr("Save as type"));
        egui::ComboBox::from_id_salt("backstage_save_type")
            .width(280.0)
            // Through the shared line layout, so a type's "(.xlsx)" reads right in Arabic.
            .selected_text(crate::rtl::line(ui, lang.tr(current)))
            .show_ui(ui, |ui| {
                crate::rtl::list(ui, |ui| {
                    for (ext, label) in SAVE_TYPES {
                        if ui.selectable_label(fmt == ext, crate::rtl::line(ui, lang.tr(label))).clicked() {
                            bs.save_format = ext;
                        }
                    }
                })
            })
            .response
            .labelled_by(label.id);
    });
    ui.add_space(14.0);
    // Desktop: the system Save dialog. Web: the file downloads.
    let web = app.services.pick_save.is_none() && app.services.download.is_some();
    let label = if web { format!("{} (.{fmt})", lang.tr("Download")) } else { lang.tr("Browse…").to_string() };
    if square_button(ui, Icon::OpenFolder, &label).clicked() && app.commit_edit(0, 0, false, false) {
        if fmt == "xlsx" {
            let before = app.session.active().map(|d| (d.path.clone(), d.is_dirty()));
            app.open_dialog("saveAs", json!({}));
            let after = app.session.active().map(|d| (d.path.clone(), d.is_dirty()));
            // A question about what the save would lose shows over the sheet.
            let asking = app.dialog.as_ref().is_some_and(|d| d.name() == "saveLoss");
            if after != before || asking || app.services.pick_save.is_none() {
                out.close = true;
            }
        } else if export_as(app, fmt) {
            out.close = true;
        }
    }
    ui.add_space(18.0);
    dim(ui, lang.tr("A CSV file, web page or PDF is a copy: the workbook keeps its own file."));
}

fn export(app: &mut SheetApp, ui: &mut Ui, out: &mut Outcome) {
    let lang = app.ui.language;
    if action_row(ui, Icon::Paper, lang.tr("Create PDF"), lang.tr("Save the sheet as a PDF document that keeps its page layout.")).clicked()
        && export_as(app, "pdf")
    {
        out.close = true;
    }
    ui.add_space(14.0);
    section(ui, lang, "Change File Type");
    for (fmt, icon, title, detail) in [
        ("csv", Icon::TextColumns, "CSV (Comma delimited)", "Save the active sheet as comma-separated text."),
        ("html", Icon::Link, "Web Page (.html)", "Save the workbook as a web page."),
    ] {
        if action_row(ui, icon, lang.tr(title), lang.tr(detail)).clicked() && export_as(app, fmt) {
            out.close = true;
        }
    }
}

/// Exports the active workbook as `pdf`, `csv` or `html`: through the save picker on the desktop,
/// as a browser download on the web. Returns whether a file was written or handed over.
pub fn export_as(app: &mut SheetApp, fmt: &str) -> bool {
    if !app.commit_edit(0, 0, false, false) {
        return false;
    }
    let id = match fmt {
        "pdf" => "file.exportPdf",
        "csv" => "file.exportCsv",
        "html" => "file.exportHtml",
        _ => return false,
    };
    let title = app.session.active().map(|d| d.display_title()).unwrap_or_else(|| "Book1".into());
    let stem = std::path::Path::new(&title).file_stem().and_then(std::ffi::OsStr::to_str).unwrap_or("Book1").to_string();
    if let Some(pick) = &app.services.pick_save {
        let Some(path) = pick(&format!("{stem}.{fmt}")) else { return false };
        // The picker may suggest a workbook extension; the export writes the chosen format.
        let path = std::path::Path::new(&path).with_extension(fmt).to_string_lossy().into_owned();
        return match app.run(id, json!({"path": path})) {
            Ok(_) => true,
            Err(e) => {
                app.message = Some(("SheetsWaraq".into(), crate::clean_error(&e)));
                false
            }
        };
    }
    if app.services.download.is_none() {
        app.message = Some(("SheetsWaraq".into(), "Exporting needs a file picker, which this window doesn't have.".into()));
        return false;
    }
    if fmt == "pdf" {
        // Without a path the PDF comes back as bytes, which `SheetApp::run` hands to the browser.
        return match app.run(id, json!({})) {
            Ok(_) => true,
            Err(e) => {
                app.message = Some(("SheetsWaraq".into(), crate::clean_error(&e)));
                false
            }
        };
    }
    app.store_view_state();
    match app.session.run("file.saveBytes", json!({"format": fmt})) {
        Ok(r) => {
            let bytes = r.get("base64").and_then(Json::as_str).and_then(sheetswaraq_engine::io::base64_decode);
            let name = r.get("name").and_then(Json::as_str).map_or_else(|| format!("{stem}.{fmt}"), str::to_string);
            match (bytes, &app.services.download) {
                (Some(b), Some(dl)) => {
                    dl(&name, &b);
                    true
                }
                _ => false,
            }
        }
        Err(e) => {
            app.message = Some(("SheetsWaraq".into(), crate::clean_error(&e)));
            false
        }
    }
}

/// Excel's File › Account: product information and the About window.
fn account(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    if let Some(l) = app.licence.clone() {
        section(ui, lang, "Account");
            let unknown = lang.tr("Not signed in").to_string();
            let days = if l.owner {
                lang.tr("Unlimited").to_string()
            } else {
                match (l.days_left, &l.end) {
                    (Some(n), Some(end)) => format!("{n} ({end})"),
                    (Some(n), None) => n.to_string(),
                    (None, _) if l.signed_in => lang.tr("Unlimited").to_string(),
                    _ => "—".to_string(),
                }
            };
            for (label, value) in [
                ("Name", if l.signed_in { l.name.clone() } else { unknown.clone() }),
                ("E-mail", if l.signed_in { l.email.clone() } else { unknown.clone() }),
                ("Days left", days),
            ] {
                field(ui, lang.tr(label), &value);
            }
        ui.add_space(10.0);
        if ui.button(lang.tr(if l.signed_in { "Sign out" } else { "Sign in" })).clicked() {
            // The licence window signs in, and asks before signing out.
            app.licence_requested = true;
        }
        ui.add_space(18.0);
    }
    section(ui, lang, "Product Information");
    ui.label(RichText::new(lang.tr(crate::channel::name())).font(theme::ui_bold(16.0)).color(t.text));
    ui.add_space(8.0);
    for (label, value) in [("Version", crate::channel::version().to_string()), ("Platform", platform())] {
        field(ui, lang.tr(label), &value);
    }
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        if card_icon(ui, Icon::Info, lang.tr("About SheetsWaraq")).clicked() {
            app.open_dialog("about", json!({}));
        }
        ui.add_space(12.0);
        crate::rtl::vertical(ui, |ui| {
            ui.add_space(14.0);
            ui.label(RichText::new(lang.tr("About SheetsWaraq")).font(theme::ui_bold(13.5)).color(t.text));
            dim(ui, lang.tr("Version and website"));
        });
    });
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        if card_icon(ui, Icon::Key, lang.tr("Subscription")).clicked() {
            app.licence_requested = true;
        }
        ui.add_space(12.0);
        crate::rtl::vertical(ui, |ui| {
            ui.add_space(14.0);
            ui.label(RichText::new(lang.tr("Subscription")).font(theme::ui_bold(13.5)).color(t.text));
            dim(ui, lang.tr("Your plan, its end date and your account"));
        });
    });
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        if card_icon(ui, Icon::Paper, lang.tr("Licences and Notices")).clicked() {
            app.open_dialog("notices", json!({}));
        }
        ui.add_space(12.0);
        crate::rtl::vertical(ui, |ui| {
            ui.add_space(14.0);
            ui.label(RichText::new(lang.tr("Licences and Notices")).font(theme::ui_bold(13.5)).color(t.text));
            dim(ui, lang.tr("The open-source components in this program"));
        });
    });
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        if card_icon(ui, Icon::Keyboard, lang.tr("Keyboard Shortcuts")).clicked() {
            app.open_dialog("shortcuts", json!({}));
        }
        ui.add_space(12.0);
        crate::rtl::vertical(ui, |ui| {
            ui.add_space(14.0);
            ui.label(RichText::new(lang.tr("Keyboard Shortcuts")).font(theme::ui_bold(13.5)).color(t.text));
            dim(ui, lang.tr("Search the keyboard shortcuts"));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ages_are_told_in_words() {
        const DAY: f64 = 86_400.0;
        for (seconds, words) in [
            (0.0, "Just now"),
            (59.9, "Just now"),
            (60.0, "1 min ago"),
            (150.0, "2 min ago"),
            (3600.0, "1 h ago"),
            (23.9 * 3600.0, "23 h ago"),
            (DAY, "Yesterday"),
            (1.99 * DAY, "Yesterday"),
            // From here on a count is never one.
            (2.0 * DAY, "2 days ago"),
            (13.9 * DAY, "13 days ago"),
            (14.0 * DAY, "2 weeks ago"),
            (60.9 * DAY, "8 weeks ago"),
            (61.0 * DAY, "2 months ago"),
            (730.9 * DAY, "24 months ago"),
            (731.0 * DAY, "2 years ago"),
            (4000.0 * DAY, "10 years ago"),
            // A clock that is behind the file's, or a number that isn't one.
            (-5.0, "Just now"),
            (f64::NAN, "Just now"),
            (f64::NEG_INFINITY, "Just now"),
            (f64::INFINITY, "Just now"),
        ] {
            assert_eq!(age(Language::En, seconds), words, "{seconds}");
        }
        assert!(age(Language::En, f64::MAX).ends_with(" years ago"));
        // Other languages put the count where their own words want it.
        for lang in Language::ALL {
            assert!(age(lang, 3.0 * DAY).contains('3'), "{lang:?}: {}", age(lang, 3.0 * DAY));
            for seconds in [10.0, 600.0, 7200.0, 1.5 * DAY, 5.0 * DAY, 30.0 * DAY, 200.0 * DAY, 2000.0 * DAY] {
                let words = age(lang, seconds);
                assert!(!words.is_empty() && !words.contains('{'), "{lang:?} {seconds}: {words}");
            }
        }
    }

    #[test]
    fn the_recent_list_learns_when_its_files_were_last_changed() {
        let dir = std::env::temp_dir().join(format!("sheetswaraq-recent-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let there = dir.join("There.xlsx").to_string_lossy().into_owned();
        let gone = dir.join("Gone.xlsx").to_string_lossy().into_owned();
        std::fs::write(&there, b"a file, if not a workbook").unwrap();
        let ctx = egui::Context::default();
        let recent = vec![there.clone(), gone.clone()];
        let mut files = RecentFiles::default();
        // Nothing is read while drawing: the answers arrive from a thread, in later frames.
        let mut known = HashMap::new();
        for _ in 0..2_000 {
            known = files.known(&ctx, &recent);
            if known.len() == recent.len() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(matches!(known.get(&there), Some(Modified::At(seconds)) if *seconds > 1.0e9), "{known:?}");
        assert_eq!(known.get(&gone), Some(&Modified::Unknown));
        // The same list is not asked about twice; an empty one is never asked about.
        assert_eq!(files.known(&ctx, &recent), known);
        assert!(RecentFiles::default().known(&ctx, &[]).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn page_ids_round_trip_and_unknown_ids_are_refused() {
        for page in Page::ALL {
            assert_eq!(Page::parse(page.id()), Some(page));
        }
        assert_eq!(Page::parse(" SAVEAS "), Some(Page::SaveAs));
        assert_eq!(Page::parse("feedback"), None);
        assert_eq!(Page::parse(""), None);
    }

    #[test]
    fn recent_paths_split_without_touching_the_disk() {
        assert_eq!(split_path("/home/me/Budget.xlsx"), ("Budget.xlsx".into(), "/home/me".into()));
        assert_eq!(split_path("Budget.xlsx"), ("Budget.xlsx".into(), "".into()));
    }
}
