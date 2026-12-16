//! The plain panel, in Waraq Design System tokens. The host puts it in a side panel.
//!
//! The look is provisional: it is restyled when the approved mockup arrives.

use egui::{Align, Button, Color32, Frame, Key, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit, Ui};

use crate::flow::{Advisor, Host, Proposal, Stage};
use crate::text::{L, Lang};

/// The Waraq tokens the panel uses (`tokens.json`, `color.light` and `color.dark`).
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub panel: Color32,
    pub line: Color32,
    pub ink: Color32,
    pub mute: Color32,
    pub blue: Color32,
    pub blue_ink: Color32,
    pub hover: Color32,
    pub success: Color32,
    pub success_bg: Color32,
    pub warn: Color32,
    pub warn_bg: Color32,
}

impl Style {
    pub fn light() -> Style {
        let c = Color32::from_rgb;
        Style {
            panel: c(0xff, 0xff, 0xff),
            line: c(0xe1, 0xe1, 0xe1),
            ink: c(0x2c, 0x2c, 0x2c),
            mute: c(0x5e, 0x5e, 0x5e),
            blue: c(0x14, 0x73, 0xe6),
            blue_ink: c(0xff, 0xff, 0xff),
            hover: c(0xeb, 0xeb, 0xeb),
            success: c(0x1e, 0x6b, 0x3a),
            success_bg: c(0xe1, 0xf2, 0xe6),
            warn: c(0x8a, 0x5a, 0x00),
            warn_bg: c(0xfb, 0xef, 0xd0),
        }
    }

    pub fn dark() -> Style {
        let c = Color32::from_rgb;
        Style {
            panel: c(0x17, 0x1b, 0x26),
            line: c(0x26, 0x2c, 0x3a),
            ink: c(0xe6, 0xe9, 0xf2),
            mute: c(0xa3, 0xab, 0xc0),
            blue: c(0x14, 0x73, 0xe6),
            blue_ink: c(0xff, 0xff, 0xff),
            hover: c(0x21, 0x27, 0x36),
            success: c(0x7f, 0xd4, 0x9a),
            success_bg: c(0x17, 0x33, 0x26),
            warn: c(0xe0, 0xb0, 0x4a),
            warn_bg: c(0x33, 0x29, 0x1a),
        }
    }
}

/// What the user asked of the panel itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Events {
    pub close: bool,
}

enum Act {
    Submit,
    Pick(&'static crate::ActionDef),
    Answer(serde_json::Value),
    Typed,
    Apply(usize),
    Undo,
    Back,
}

/// The panel's title, also the label of the button that opens it.
pub fn title() -> L {
    L::new("المستشار", "Advisor")
}

fn t(lang: Lang, ar: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Ar => ar,
        Lang::En => en,
    }
}

/// A row in reading order.
fn row(lang: Lang) -> Layout {
    match lang {
        Lang::Ar => Layout::right_to_left(Align::Center),
        Lang::En => Layout::left_to_right(Align::Center),
    }
}

fn column(lang: Lang) -> Layout {
    match lang {
        Lang::Ar => Layout::top_down(Align::Max),
        Lang::En => Layout::top_down(Align::Min),
    }
}

/// Draws the advisor. `focus` puts the cursor in the sentence box (when the panel opens).
pub fn panel(ui: &mut Ui, advisor: &mut Advisor, host: &mut dyn Host, lang: Lang, style: &Style, focus: bool) -> Events {
    let mut events = Events::default();
    let mut act = None;
    ui.with_layout(column(lang), |ui| {
        header(ui, lang, style, &mut events);
        ui.separator();
        let box_ = TextEdit::singleline(&mut advisor.input)
            .id_salt("waraq_advisor_input")
            .hint_text(t(lang, "اكتب وش تبغى… مثل: رتّب حسب التاريخ", "What do you want? e.g. sort by date"))
            .align(if lang == Lang::Ar { egui::Align2::RIGHT_TOP } else { egui::Align2::LEFT_TOP })
            .desired_width(f32::INFINITY);
        let typed = ui.add(box_);
        if focus {
            typed.request_focus();
        }
        if typed.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            act = Some(Act::Submit);
        }
        ui.with_layout(row(lang).with_main_wrap(true), |ui| {
            if primary(ui, style, t(lang, "تنفيذ", "Go")).clicked() {
                act = Some(Act::Submit);
            }
            if !matches!(advisor.stage, Stage::Idle) && ui.button(t(lang, "من جديد", "Start over")).clicked() {
                act = Some(Act::Back);
            }
        });
        if let Some(problem) = &advisor.problem {
            note(ui, lang, style.warn, style.warn_bg, problem.get(lang));
        }
        ui.add_space(8.0);
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.with_layout(column(lang), |ui| stage(ui, advisor, host, lang, style, &mut act));
        });
    });
    match act {
        Some(Act::Submit) => advisor.submit(host),
        Some(Act::Pick(a)) => advisor.pick(a, host),
        Some(Act::Answer(v)) => advisor.answer(v, host),
        Some(Act::Typed) => advisor.answer_typed(host),
        Some(Act::Apply(i)) => advisor.apply(i, host),
        Some(Act::Undo) => advisor.undo(host),
        Some(Act::Back) => advisor.back(),
        None => {}
    }
    events
}

fn header(ui: &mut Ui, lang: Lang, style: &Style, events: &mut Events) {
    ui.with_layout(row(lang), |ui| {
        ui.label(RichText::new(title().get(lang)).size(16.0).strong().color(style.ink));
        ui.label(RichText::new(t(lang, "بدون إنترنت", "offline")).size(11.0).color(style.mute));
        let end = if lang == Lang::Ar { Layout::left_to_right(Align::Center) } else { Layout::right_to_left(Align::Center) };
        ui.with_layout(end, |ui| {
            if ui.button("✕").on_hover_text(t(lang, "إغلاق", "Close")).clicked() {
                events.close = true;
            }
        });
    });
}

fn stage(ui: &mut Ui, advisor: &mut Advisor, host: &mut dyn Host, lang: Lang, style: &Style, act: &mut Option<Act>) {
    match &advisor.stage {
        Stage::Idle => {
            ui.label(RichText::new(t(lang, "أقدر أساعدك في:", "I can help with:")).color(style.mute));
            for action in host.actions() {
                if wide(ui, style, action.name(lang)).clicked() {
                    *act = Some(Act::Pick(action));
                }
            }
        }
        Stage::Choose(matches) => {
            ui.label(RichText::new(t(lang, "تقصد أي واحد؟", "Which do you mean?")).color(style.ink));
            for m in matches {
                if wide(ui, style, m.action.name(lang)).clicked() {
                    *act = Some(Act::Pick(m.action));
                }
            }
        }
        Stage::Ask { action, question } => {
            ui.label(RichText::new(action.name(lang)).strong().color(style.ink));
            ui.label(RichText::new(question.text.get(lang)).color(style.ink));
            for choice in &question.choices {
                if wide(ui, style, choice.label.get(lang)).clicked() {
                    *act = Some(Act::Answer(choice.value.clone()));
                }
            }
            if question.free.is_some() {
                let other = TextEdit::singleline(&mut advisor.reply)
                    .id_salt("waraq_advisor_reply")
                    .hint_text(t(lang, "أو اكتب…", "or type…"))
                    .align(if lang == Lang::Ar { egui::Align2::RIGHT_TOP } else { egui::Align2::LEFT_TOP })
                    .desired_width(f32::INFINITY);
                let r = ui.add(other);
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    *act = Some(Act::Typed);
                }
                if ui.button(t(lang, "متابعة", "Continue")).clicked() {
                    *act = Some(Act::Typed);
                }
            }
        }
        Stage::Options { action, proposals } => {
            ui.label(RichText::new(action.name(lang)).strong().color(style.ink));
            for (i, p) in proposals.iter().enumerate() {
                if card(ui, lang, style, i, p) {
                    *act = Some(Act::Apply(i));
                }
            }
        }
        Stage::Done { applied, undone } => {
            if *undone {
                note(ui, lang, style.warn, style.warn_bg, t(lang, "رجّعنا التغيير.", "The change was undone."));
            } else {
                note(ui, lang, style.success, style.success_bg, applied.summary.get(lang));
                if applied.undoable && ui.button(t(lang, "↩ تراجع", "↩ Undo")).clicked() {
                    *act = Some(Act::Undo);
                }
            }
            if ui.button(t(lang, "طلب جديد", "New request")).clicked() {
                *act = Some(Act::Back);
            }
        }
    }
}

/// One proposal: title, estimate, a preview and the apply button. Returns whether it was clicked.
fn card(ui: &mut Ui, lang: Lang, style: &Style, index: usize, p: &Proposal) -> bool {
    let mut clicked = false;
    let frame = Frame::NONE.stroke(Stroke::new(1.0, style.line)).corner_radius(8).inner_margin(Margin::same(10));
    frame.show(ui, |ui| {
        ui.with_layout(column(lang), |ui| {
            ui.label(RichText::new(p.title.get(lang)).strong().color(style.ink));
            ui.label(RichText::new(p.estimate.get(lang)).size(12.0).color(style.mute));
            if let Some(table) = &p.preview {
                ScrollArea::horizontal().id_salt(("waraq_advisor_scroll", index)).show(ui, |ui| {
                    egui::Grid::new(("waraq_advisor_preview", index)).striped(true).show(ui, |ui| {
                        let cells = |ui: &mut Ui, cells: &[String], head: bool| {
                            // A grid fills left to right; Arabic reads the first column on the right.
                            let ordered: Vec<&String> = if lang == Lang::Ar { cells.iter().rev().collect() } else { cells.iter().collect() };
                            for cell in ordered {
                                let text = RichText::new(cell).size(11.0).color(style.ink);
                                ui.label(if head { text.strong() } else { text });
                            }
                            ui.end_row();
                        };
                        if !table.header.is_empty() {
                            cells(ui, &table.header, true);
                        }
                        for r in &table.rows {
                            cells(ui, r, false);
                        }
                    });
                });
            }
            clicked = primary(ui, style, t(lang, "طبّق", "Apply")).clicked();
        });
    });
    ui.add_space(6.0);
    clicked
}

fn primary(ui: &mut Ui, style: &Style, label: &str) -> egui::Response {
    ui.add(Button::new(RichText::new(label).color(style.blue_ink)).fill(style.blue).corner_radius(6))
}

fn wide(ui: &mut Ui, style: &Style, label: &str) -> egui::Response {
    let button = Button::new(RichText::new(label).color(style.ink)).fill(style.hover).corner_radius(6);
    ui.add_sized([ui.available_width(), 28.0], button)
}

fn note(ui: &mut Ui, lang: Lang, ink: Color32, fill: Color32, text: &str) {
    Frame::NONE.fill(fill).corner_radius(6).inner_margin(Margin::same(8)).show(ui, |ui| {
        ui.with_layout(column(lang), |ui| ui.label(RichText::new(text).color(ink)));
    });
}
