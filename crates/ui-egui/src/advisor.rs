//! «المستشار»: the side panel where the user says what they want, and the SheetsWaraq actions
//! behind it (the engine and panel are the `waraq-advisor` crate). Offline; no model.

mod actions;
mod catalogue;
mod data;
mod discover;
mod follow;
mod hints;
mod history;
mod generic;
mod plan;
mod tafqit;
mod tools;
pub(crate) use tools::hand_over;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde_json::{Value as Json, json};
use waraq_advisor::{ActionDef, Advisor, Answers, Applied, Catalogue, Column, Follow, Found, Host, Index, L, Lang, Proposal, Question, Slots, ui::Style};

use crate::SheetApp;
use crate::theme::{self, Tokens};

/// The panel's state, one per app.
#[derive(Default)]
pub struct State {
    pub open: bool,
    focus: bool,
    advisor: Advisor,
    done: history::Done,
}

impl SheetApp {
    /// Opens or closes the advisor (the «المستشار» button and Alt+Q).
    pub fn toggle_advisor(&mut self) {
        self.advisor.open = !self.advisor.open;
        self.advisor.focus = self.advisor.open;
    }

    pub fn advisor_open(&self) -> bool {
        self.advisor.open
    }

    /// Opens the advisor with `text` in its box, not yet sent.
    pub fn advisor_type(&mut self, text: &str) {
        self.advisor.open = true;
        self.advisor.focus = true;
        self.advisor.advisor.input = text.to_string();
    }

    /// Opens the advisor and reads `sentence`, as typing it and pressing Enter would.
    pub fn ask_advisor(&mut self, sentence: &str) {
        let mut state = std::mem::take(&mut self.advisor);
        state.open = true;
        state.advisor.ask(sentence, &mut SheetsHost { app: self, done: &mut state.done });
        self.advisor = state;
    }
}

struct SheetsHost<'a> {
    app: &'a mut SheetApp,
    done: &'a mut history::Done,
}

impl SheetsHost<'_> {
    fn run_proposal(&mut self, proposal: &Proposal) -> Result<Applied, L> {
        let text = |key: &str| proposal.payload[key].as_str().unwrap_or_default().to_string();
        let summary = L::new(text("done_ar"), text("done_en"));
        if let Some(dialog) = proposal.payload["dialog"].as_str() {
            self.app.open_dialog(dialog, proposal.payload["params"].clone());
            return Ok(Applied { summary, undoable: false });
        }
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
        if changed {
            history::record(&self.app.session, self.done, summary.clone());
        }
        Ok(Applied { summary, undoable: changed })
    }
}

impl Host for SheetsHost<'_> {
    fn catalogue(&self) -> &'static Catalogue {
        &catalogue::CATALOGUE
    }

    fn kinds(&mut self) -> Vec<&'static str> {
        let Ok(d) = data::read(&self.app.session) else { return Vec::new() };
        let at = self.app.session.active().map(|x| x.selection.active.col);
        d.cols.iter().filter(|c| Some(c.index) == at).map(|c| c.kind.name()).collect()
    }

    fn memory(&self) -> BTreeMap<String, u32> {
        self.app.ui.advisor_memory.clone()
    }

    fn remember(&mut self, action: &str) {
        let n = self.app.ui.advisor_memory.entry(action.to_string()).or_insert(0);
        *n = n.saturating_add(1);
    }

    fn columns(&mut self) -> Vec<Column> {
        data::read(&self.app.session).map(|d| d.columns()).unwrap_or_default()
    }

    fn prefill(&mut self, action: &ActionDef, slots: &Slots) -> Answers {
        let mut answers = actions::prefill(&self.app.session, action, slots);
        if action.id.starts_with("chart_next")
            && let Some(id) = self.app.selected_chart()
        {
            answers.insert("chart".into(), json!(id));
        }
        answers
    }

    fn question(&mut self, action: &ActionDef, answers: &Answers) -> Result<Option<Question>, L> {
        actions::question(&mut self.app.session, action, answers)
    }

    fn proposals(&mut self, action: &ActionDef, answers: &Answers) -> Result<Vec<Proposal>, L> {
        actions::proposals(&mut self.app.session, action, answers)
    }

    fn lead(&mut self, action: &ActionDef, answers: &Answers) -> Option<L> {
        actions::lead(&self.app.session, action, answers)
    }

    fn suggestions(&mut self) -> Vec<&'static ActionDef> {
        discover::suggestions(&self.app.session)
    }

    fn context_slots(&mut self) -> Slots {
        discover::context_slots(&self.app.session)
    }

    fn gallery(&mut self) -> Vec<(L, Vec<L>)> {
        discover::gallery()
    }

    fn next_steps(&mut self, action: &ActionDef) -> Vec<&'static ActionDef> {
        discover::next_steps(&self.app.session, &action.id)
    }

    fn history(&mut self) -> Vec<L> {
        history::titles(&self.app.session, self.done)
    }

    fn undo_to(&mut self, index: usize) -> Result<(), L> {
        history::undo_to(self.app, self.done, index)
    }

    fn context(&mut self) -> String {
        discover::context(&self.app.session)
    }

    fn follow_up(&mut self, sentence: &str) -> Option<Follow> {
        follow::follow_up(self.app, self.done, sentence)
    }

    fn find_tool(&mut self, sentence: &str, strict: bool) -> Option<Found> {
        tools::find(sentence, strict, &self.app.ui.advisor_memory)
    }

    fn open_tool(&mut self, id: &str) -> Option<L> {
        tools::open(self.app, id)
    }

    fn index(&mut self) -> Option<&'static Index> {
        Some(&hints::INDEX)
    }

    fn explain(&mut self, action: &ActionDef) -> Option<Result<Vec<L>, L>> {
        (action.id == "explain_formula_guide").then(|| discover::explain(&self.app.session))
    }

    fn apply(&mut self, action: &ActionDef, proposal: &Proposal) -> Result<Applied, L> {
        let applied = self.run_proposal(proposal)?;
        self.done.last = if action.id.starts_with("chart") {
            Some(follow::Object::Chart)
        } else if action.id.contains("table") && !action.id.starts_with("pivot") {
            Some(follow::Object::Table)
        } else {
            None
        };
        Ok(applied)
    }

    fn undo(&mut self) -> Result<(), L> {
        history::undo_latest(self.app, self.done)
    }
}

fn run(app: &mut SheetApp, steps: &[Json]) -> Result<(), L> {
    for s in steps {
        let id = s["id"].as_str().unwrap_or_default();
        app.run(id, s["params"].clone()).map_err(|e| plan::failed(&e))?;
    }
    Ok(())
}

/// As Office's own «tell me» box; Ctrl+K stays Insert Link.
fn shortcut_name(ctx: &egui::Context) -> &'static str {
    if ctx.os() == egui::os::OperatingSystem::Mac { "⌥Q" } else { "Alt+Q" }
}

/// The «المستشار» button at the end of the ribbon's tab row.
pub(crate) fn tab_button(app: &mut SheetApp, ui: &mut egui::Ui) {
    let t = Tokens::get(ui.ctx());
    let label = app.ui.language.tr("Advisor").to_string();
    let open = app.advisor.open;
    let text = egui::RichText::new(label).font(if open { theme::ui_bold(13.5) } else { theme::ui_font(13.5) }).color(t.accent);
    ui.add_space(10.0);
    let tip = shortcut_name(ui.ctx());
    let button = egui::Button::image_and_text(waraq_advisor::ui::mark(ui.ctx(), 16.0), text).stroke(egui::Stroke::new(1.0, t.accent)).corner_radius(6.0).selected(open);
    let hint = |ui: &mut egui::Ui| {
        ui.horizontal(|ui| {
            let leaf = waraq_advisor::ui::mark(ui.ctx(), 16.0);
            ui.add(leaf);
            ui.label(tip);
        });
    };
    if ui.add(button).on_hover_ui(hint).clicked() {
        app.toggle_advisor();
    }
}

/// The same button, small, in the status bar.
pub(crate) fn status_button(app: &mut SheetApp, ui: &mut egui::Ui) {
    let t = Tokens::get(ui.ctx());
    let label = egui::RichText::new(app.ui.language.tr("Advisor").to_string()).font(theme::ui_font(12.5)).color(t.text_dim);
    let leaf = waraq_advisor::ui::mark(ui.ctx(), 14.0);
    if ui.add(egui::Button::image_and_text(leaf, label).frame(false)).on_hover_text(shortcut_name(ui.ctx())).clicked() {
        app.toggle_advisor();
    }
}

pub(crate) fn show(app: &mut SheetApp, ui: &mut egui::Ui) {
    if !app.advisor.open {
        return;
    }
    let lang = if crate::rtl::on(ui.ctx()) { Lang::Ar } else { Lang::En };
    let style = if ui.visuals().dark_mode { Style::dark() } else { Style::light() };
    // At the start of the reading direction, as in the approved design: right in Arabic.
    // At the right in English, mirrored to the left in Arabic, as Excel's task pane is.
    let panel = if lang == Lang::Ar { egui::Panel::left("advisor_pane") } else { egui::Panel::right("advisor_pane") };
    let max = (ui.available_width() / 2.0).max(320.0);
    let mut state = std::mem::take(&mut app.advisor);
    let focus = std::mem::take(&mut state.focus);
    let frame = egui::Frame::NONE.fill(style.panel).inner_margin(12);
    let shortcut = shortcut_name(ui.ctx());
    let events = panel
        .default_size(320.0)
        .max_size(max)
        .resizable(true)
        .frame(frame)
        .show(ui, |ui| waraq_advisor::ui::panel(ui, &mut state.advisor, &mut SheetsHost { app, done: &mut state.done }, lang, &style, shortcut, focus))
        .inner;
    // What is left is the sheet's area: the «done, undo» note goes over its foot.
    let sheet = ui.available_rect_before_wrap();
    waraq_advisor::ui::toast(ui.ctx(), sheet, &mut state.advisor, &mut SheetsHost { app, done: &mut state.done }, lang, &style);
    if events.close {
        state.open = false;
    }
    app.advisor = state;
    // A tool to point at is picked up by the ribbon on the next frame.
    if app.tool_spot.is_some() {
        ui.ctx().request_repaint();
    }
}
