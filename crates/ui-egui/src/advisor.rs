//! «المستشار»: the side panel where the user says what they want, and the SheetsWaraq actions
//! behind it (the engine and panel are the `waraq-advisor` crate). Offline; no model.

mod actions;
mod catalogue;
mod data;
mod plan;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use serde_json::{Value as Json, json};
use sheetswaraq_engine::model::Workbook;
use waraq_advisor::{ActionDef, Advisor, Answers, Applied, Column, Host, L, Lang, Proposal, Question, Slots, ui::Style};

use crate::SheetApp;
use crate::theme::{self, Tokens};

/// The panel's state, one per app.
#[derive(Default)]
pub struct State {
    pub open: bool,
    focus: bool,
    advisor: Advisor,
    mark: Option<Mark>,
}

/// The workbook as the last applied proposal left it: what one-click undo may take back.
struct Mark {
    doc: u64,
    after: Arc<Workbook>,
}

impl SheetApp {
    /// Opens or closes the advisor (the «المستشار» button and Ctrl+K).
    pub fn toggle_advisor(&mut self) {
        self.advisor.open = !self.advisor.open;
        self.advisor.focus = self.advisor.open;
    }

    pub fn advisor_open(&self) -> bool {
        self.advisor.open
    }

    /// Opens the advisor and reads `sentence`, as typing it and pressing Enter would.
    pub fn ask_advisor(&mut self, sentence: &str) {
        let mut state = std::mem::take(&mut self.advisor);
        state.open = true;
        state.advisor.input = sentence.to_string();
        state.advisor.submit(&mut SheetsHost { app: self, mark: &mut state.mark });
        self.advisor = state;
    }
}

struct SheetsHost<'a> {
    app: &'a mut SheetApp,
    mark: &'a mut Option<Mark>,
}

impl Host for SheetsHost<'_> {
    fn actions(&self) -> &'static [ActionDef] {
        &catalogue::CATALOGUE
    }

    fn columns(&mut self) -> Vec<Column> {
        data::read(&self.app.session).map(|d| d.columns()).unwrap_or_default()
    }

    fn prefill(&mut self, action: &str, slots: &Slots) -> Answers {
        actions::prefill(&self.app.session, action, slots)
    }

    fn question(&mut self, action: &str, answers: &Answers) -> Result<Option<Question>, L> {
        actions::question(&mut self.app.session, action, answers)
    }

    fn proposals(&mut self, action: &str, answers: &Answers) -> Result<Vec<Proposal>, L> {
        actions::proposals(&mut self.app.session, action, answers)
    }

    fn apply(&mut self, _action: &str, proposal: &Proposal) -> Result<Applied, L> {
        let text = |key: &str| proposal.payload[key].as_str().unwrap_or_default().to_string();
        let summary = L::new(text("done_ar"), text("done_en"));
        let steps = proposal.payload["steps"].as_array().cloned().unwrap_or_default();
        if !proposal.payload["undoable"].as_bool().unwrap_or(false) {
            run(self.app, &steps)?;
            return Ok(Applied { summary, undoable: false });
        }
        // All the steps are one Undo.
        let token = self.app.session.group_begin("Advisor").map_err(|e| plan::failed(&e.to_string()))?;
        if let Err(why) = run(self.app, &steps) {
            if let Err(e) = self.app.session.group_rollback(token) {
                log::warn!("advisor: rollback failed: {e}");
            }
            return Err(why);
        }
        let changed = self.app.session.group_end(token).map_err(|e| plan::failed(&e.to_string()))?;
        *self.mark = self.app.session.active().filter(|_| changed).map(|d| Mark { doc: d.uid, after: d.wb.clone() });
        Ok(Applied { summary, undoable: self.mark.is_some() })
    }

    fn undo(&mut self) -> Result<(), L> {
        let untouched = self.mark.as_ref().zip(self.app.session.active()).is_some_and(|(m, d)| m.doc == d.uid && Arc::ptr_eq(&m.after, &d.wb));
        if !untouched {
            return Err(L::new("تغيّر الملف بعدها؛ استخدم تراجع (Ctrl+Z).", "The file changed since; use Undo (Ctrl+Z)."));
        }
        self.app.run("edit.undo", json!({})).map_err(|e| plan::failed(&e))?;
        *self.mark = None;
        Ok(())
    }
}

fn run(app: &mut SheetApp, steps: &[Json]) -> Result<(), L> {
    for s in steps {
        let id = s["id"].as_str().unwrap_or_default();
        app.run(id, s["params"].clone()).map_err(|e| plan::failed(&e))?;
    }
    Ok(())
}

/// The «المستشار» button at the end of the ribbon's tab row.
pub(crate) fn tab_button(app: &mut SheetApp, ui: &mut egui::Ui) {
    let t = Tokens::get(ui.ctx());
    let label = app.ui.language.tr("Advisor").to_string();
    let open = app.advisor.open;
    let text = egui::RichText::new(label).font(if open { theme::ui_bold(13.5) } else { theme::ui_font(13.5) }).color(t.accent);
    ui.add_space(10.0);
    let tip = if ui.ctx().os() == egui::os::OperatingSystem::Mac { "⌘K" } else { "Ctrl+K" };
    if ui.add(egui::Button::new(text).stroke(egui::Stroke::new(1.0, t.accent)).corner_radius(6.0).selected(open)).on_hover_text(tip).clicked() {
        app.toggle_advisor();
    }
}

pub(crate) fn show(app: &mut SheetApp, ui: &mut egui::Ui) {
    if !app.advisor.open {
        return;
    }
    // Ctrl+K also closes it while its own text box has the keyboard. Taken here so that neither
    // the box nor the grid sees the key.
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
        app.advisor.open = false;
        return;
    }
    let lang = if crate::rtl::on(ui.ctx()) { Lang::Ar } else { Lang::En };
    let style = if ui.visuals().dark_mode { Style::dark() } else { Style::light() };
    // At the reading end, like the task panes.
    let panel = if lang == Lang::Ar { egui::Panel::left("advisor_pane") } else { egui::Panel::right("advisor_pane") };
    let max = (ui.available_width() / 2.0).max(320.0);
    let mut state = std::mem::take(&mut app.advisor);
    let focus = std::mem::take(&mut state.focus);
    let frame = egui::Frame::NONE.fill(style.panel).inner_margin(12);
    let events = panel
        .default_size(320.0)
        .max_size(max)
        .resizable(true)
        .frame(frame)
        .show(ui, |ui| waraq_advisor::ui::panel(ui, &mut state.advisor, &mut SheetsHost { app, mark: &mut state.mark }, lang, &style, focus))
        .inner;
    if events.close {
        state.open = false;
    }
    app.advisor = state;
}
