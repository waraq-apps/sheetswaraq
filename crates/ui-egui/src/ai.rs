//! The AI assistants: the «AI» button at the end of the ribbon's tab row and a docked side panel (`waraq-ai`). The
//! panel is the provider's own web chat, where the person signs in with their own plan; cells go out on the clipboard
//! when they ask, and what comes back is what they copy from the chat. The advanced mode uses their own API key.
//! Nothing is sent before the person asks, and every change to the sheet is one Undo.

use std::collections::BTreeMap;
use std::sync::Arc;

use egui::Ui;
use serde_json::json;
use sheetswaraq_engine::display::cell_text;
use waraq_ai::{Context as AiContext, Host, KeyStore, Lang, Panel, Provider};

use crate::icons::Icon;
use crate::{SheetApp, i18n, theme};

/// The most cells of the sheet, or of the selection, that are ever put in one message.
const MOST_CELLS: u64 = 20_000;

#[derive(Default)]
pub(crate) struct AiState {
    /// The assistant shown, or none while the panel is closed.
    shown: Option<Provider>,
    panel: Option<Panel>,
}

/// Opens the panel on `provider`, or closes it when that assistant is already the one shown.
pub(crate) fn toggle(app: &mut SheetApp, provider: Provider) {
    if app.ai.shown == Some(provider) {
        app.ai.shown = None;
        return;
    }
    app.ai.shown = Some(provider);
    if let Some(panel) = app.ai.panel.as_mut() {
        panel.open(provider);
    }
}

/// The «AI» button at the end of the ribbon's tab row: a menu of the three assistants.
pub(crate) fn tab_button(app: &mut SheetApp, ui: &mut Ui) {
    let t = theme::Tokens::get(ui.ctx());
    let open = app.ai.shown.is_some();
    let font = if open { theme::ui_bold(13.5) } else { theme::ui_font(13.5) };
    let text = egui::RichText::new(app.ui.language.tr("AI").to_string()).font(font).color(t.accent);
    let button = match crate::icons::image(ui.ctx(), Icon::Sparkle, 16.0) {
        Some(mark) => egui::Button::image_and_text(mark, text),
        None => egui::Button::new(text),
    };
    ui.add_space(6.0);
    let button = button.stroke(egui::Stroke::new(1.0, t.accent)).corner_radius(6.0).selected(open);
    let mut picked = None;
    egui::containers::menu::MenuButton::from_button(button).ui(ui, |ui| {
        for provider in Provider::ALL {
            if ui.button(provider.name()).clicked() {
                picked = Some(provider);
            }
        }
    });
    if let Some(provider) = picked {
        toggle(app, provider);
    }
}

fn store() -> Arc<dyn KeyStore> {
    #[cfg(windows)]
    return Arc::new(waraq_ai::CredentialStore::new("SheetsWaraq"));
    #[cfg(not(windows))]
    return Arc::new(waraq_ai::MemoryStore::new());
}

/// What the panel reads and does in this window. The panel itself is taken out of the app while it draws.
struct SheetsHost<'a> {
    app: &'a mut SheetApp,
    settings: &'a mut BTreeMap<String, String>,
    allowed: bool,
    ctx: egui::Context,
}

/// The rows and columns `text` takes when pasted.
fn shape(text: &str) -> (u32, u32) {
    let text = text.trim_end_matches('\n');
    let rows = u32::try_from(text.split('\n').count()).unwrap_or(u32::MAX);
    let cols = text.split('\n').map(|l| l.split('\t').count()).max().unwrap_or(1);
    (rows, u32::try_from(cols).unwrap_or(u32::MAX))
}

impl SheetsHost<'_> {
    /// The text of the block from (`row0`, `col0`) to (`row1`, `col1`), tabs between cells.
    fn block(&self, (row0, col0): (u32, u32), (row1, col1): (u32, u32)) -> String {
        let Some(d) = self.app.session.active() else { return String::new() };
        let Some(sheet) = d.wb.active() else { return String::new() };
        let cols = u64::from(col1.saturating_sub(col0)) + 1;
        let rows = (u64::from(row1.saturating_sub(row0)) + 1).min(MOST_CELLS / cols.max(1));
        let mut out = String::new();
        for row in (row0..=row1).take(usize::try_from(rows).unwrap_or(0)) {
            let line: Vec<String> = (col0..=col1)
                .map(|col| {
                    let mut c = d.selection.active;
                    (c.row, c.col) = (row, col);
                    cell_text(&d.wb, sheet, c)
                })
                .collect();
            out.push_str(&line.join("\t"));
            out.push('\n');
        }
        out
    }

    /// The selection, cut to the cells in use so that a whole column does not mean a million rows.
    fn selection_box(&self) -> Option<((u32, u32), (u32, u32))> {
        let d = self.app.session.active()?;
        let used = d.wb.active()?.used_range()?;
        let r = d.selection.ranges.last()?;
        let from = (r.start.row.min(r.end.row), r.start.col.min(r.end.col));
        let to = (r.start.row.max(r.end.row).min(used.end.row), r.start.col.max(r.end.col).min(used.end.col));
        (from.0 <= to.0 && from.1 <= to.1).then_some((from, to))
    }

    fn a1(&self, row: u32, col: u32) -> Option<String> {
        let mut c = self.app.session.active()?.selection.active;
        (c.row, c.col) = (row, col);
        c.is_valid().then(|| c.a1())
    }

    /// Whether the sheet may be changed now: not after the licence ended, and not while a cell is being typed in.
    fn editable(&self) -> bool {
        !self.app.locked && self.app.editor.is_none()
    }

    fn paste(&mut self, text: &str) -> bool {
        self.app.session.run("edit.paste", json!({"text": text.trim_end_matches('\n')})).is_ok()
    }
}

impl Host for SheetsHost<'_> {
    fn app_name(&self) -> String {
        "SheetsWaraq".to_string()
    }
    fn context(&self) -> AiContext {
        let used = self.app.session.active().and_then(|d| d.wb.active()).and_then(|s| s.used_range());
        let document = used.map(|u| self.block((0, 0), (u.end.row, u.end.col))).unwrap_or_default();
        let selection = self.selection_box().map(|(a, b)| self.block(a, b)).unwrap_or_default();
        AiContext { document, selection }
    }
    fn insert(&mut self, text: &str) {
        if self.editable() {
            self.paste(text);
        }
    }
    /// The first empty room under the selection that the reply fits in, so nothing is written over.
    fn insert_after_selection(&mut self, text: &str) {
        if !self.editable() {
            return;
        }
        let Some(((_, col), (last, _))) = self.selection_box() else {
            self.insert(text);
            return;
        };
        let (rows, cols) = shape(text);
        let room = {
            let Some(d) = self.app.session.active() else { return };
            let Some(sheet) = d.wb.active() else { return };
            let end = sheet.used_range().map_or(0, |u| u.end.row);
            let mut c = d.selection.active;
            let mut row = last.saturating_add(1);
            // Move past the last filled row under `row`, until the block the reply needs is clear.
            loop {
                let hit = (row..=row.saturating_add(rows - 1).min(end)).rev().find(|r| {
                    (col..col.saturating_add(cols)).any(|x| {
                        (c.row, c.col) = (*r, x);
                        sheet.cell(c).is_some()
                    })
                });
                match hit {
                    Some(filled) => row = filled + 1,
                    None => break row,
                }
            }
        };
        let Some(cell) = self.a1(room, col) else { return };
        if self.app.session.run("selection.set", json!({"range": cell})).is_ok() {
            self.paste(text);
        }
    }
    /// The selected cells are emptied and the reply goes in from their first cell: one Undo.
    fn replace_selection(&mut self, text: &str) -> bool {
        if !self.editable() {
            return false;
        }
        let Some(((row, col), _)) = self.selection_box() else { return false };
        let Some(cell) = self.a1(row, col) else { return false };
        let Ok(token) = self.app.session.group_begin("AI") else { return false };
        let done = self.app.session.run("edit.clearContents", json!({})).is_ok()
            && self.app.session.run("selection.set", json!({"range": cell})).is_ok()
            && self.paste(text);
        if done {
            self.app.session.group_end(token).is_ok()
        } else {
            if let Err(e) = self.app.session.group_rollback(token) {
                log::warn!("ai: rollback failed: {e}");
            }
            false
        }
    }
    fn document_state(&mut self) -> (u64, u64) {
        self.app.session.active().map_or((0, 0), |d| (d.uid, d.revision))
    }
    fn undo(&mut self) {
        let _ = self.app.session.run("edit.undo", json!({}));
    }
    fn allowed(&self) -> bool {
        self.allowed
    }
    fn setting(&self, key: &str) -> Option<String> {
        self.settings.get(key).cloned()
    }
    fn set_setting(&mut self, key: &str, value: &str) {
        self.settings.insert(key.to_string(), value.to_string());
    }
    fn copy(&mut self, text: &str) {
        self.ctx.copy_text(text.to_string());
    }
    fn clipboard(&mut self) -> Option<String> {
        self.app.services.paste_text.as_mut().and_then(|read| read())
    }
    fn clipboard_is_private(&mut self) -> bool {
        #[cfg(windows)]
        return private_on_clipboard();
        #[cfg(not(windows))]
        false
    }
}

/// Whether the app that put the current text on the clipboard marked it private, as password managers do: the
/// "exclude from monitoring" format, or the history / cloud flags set to 0. Such text is never offered.
#[cfg(windows)]
fn private_on_clipboard() -> bool {
    use clipboard_win::{formats, get_clipboard, is_format_avail, register_format};
    let format = |name: &str| register_format(name).map(|f| f.get());
    if format("ExcludeClipboardContentFromMonitorProcessing").is_some_and(is_format_avail) {
        return true;
    }
    ["CanIncludeInClipboardHistory", "CanUploadToCloudClipboard"].iter().any(|name| {
        let Some(f) = format(name).filter(|f| is_format_avail(*f)) else { return false };
        let data: Result<Vec<u8>, _> = get_clipboard(formats::RawData(f));
        data.is_ok_and(|d| d.len() >= 4 && u32::from_le_bytes([d[0], d[1], d[2], d[3]]) == 0)
    })
}

/// The docked panel, at the right in English and the left in Arabic.
pub(crate) fn side(app: &mut SheetApp, ui: &mut Ui) {
    let Some(provider) = app.ai.shown else { return };
    let ar = app.ui.language == i18n::Language::Ar;
    let dark = ui.visuals().dark_mode;
    let allowed = app.gate.as_ref().is_none_or(|g| g.allows("ai"));
    let mut panel = app.ai.panel.take().unwrap_or_else(|| Panel::new(provider, Arc::new(waraq_ai::UreqTransport::new()), store()));
    let mut settings = std::mem::take(&mut app.ui.ai);
    let ctx = ui.ctx().clone();
    // This window's own handle, from the framework: `None` until the OS window is found.
    #[cfg(windows)]
    let handle = waraq_ui::runtime::windows::WindowHost::of(&ctx).raw_window_handle(ctx.viewport_id()).map(waraq_ai::Parent::new);
    let lang = if ar { Lang::Ar } else { Lang::En };
    let mut closed = false;
    let place = if ar { egui::Panel::left("waraq_ai_panel") } else { egui::Panel::right("waraq_ai_panel") };
    place.default_size(380.0).min_size(300.0).resizable(true).frame(egui::Frame::NONE.fill(waraq_ai::Skin::of(provider, dark).bg)).show(ui, |ui| {
        let mut host = SheetsHost { app: &mut *app, settings: &mut settings, allowed, ctx };
        #[cfg(windows)]
        let events = panel.ui_web(ui, &mut host, lang, dark, handle.as_ref());
        // Elsewhere the advanced mode (the person's own API key) is the panel.
        #[cfg(not(windows))]
        let events = panel.ui(ui, &mut host, lang, dark, false);
        closed = events.close;
    });
    app.ai.panel = Some(panel);
    app.ui.ai = settings;
    if closed {
        app.ai.shown = None;
    }
}
