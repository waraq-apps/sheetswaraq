//! The panel of the approved mockup, in Waraq Design System tokens: header, what the user said,
//! the advisor's question, option cards, «نفّذ» and «معاينة», suggestion chips, the sentence box
//! and the offline badge. The host puts it in a side panel at the start of the reading direction.

use std::time::Duration;

use egui::text::{CCursor, CCursorRange};
use egui::{
    Align, Align2, Button, Color32, Context, CornerRadius, Frame, Id, Key, Label, Layout, Margin, Modifiers, Order, Rect, RichText, ScrollArea, Sense, Stroke,
    TextEdit, Ui, pos2, vec2,
};

use crate::flow::{Advisor, Host, INTRO_SEEN, Proposal, Stage};
use crate::matcher::{ActionDef, Match};
use crate::suggest::Section;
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
    /// The user's bubble and the picked card.
    pub blue_soft: Color32,
    pub hover: Color32,
    pub success: Color32,
    pub warn: Color32,
    pub warn_bg: Color32,
    pub toast: Color32,
    pub toast_ink: Color32,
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
            blue_soft: c(0xe8, 0xf1, 0xfd),
            hover: c(0xeb, 0xeb, 0xeb),
            success: c(0x1e, 0x6b, 0x3a),
            warn: c(0x8a, 0x5a, 0x00),
            warn_bg: c(0xfb, 0xef, 0xd0),
            toast: c(0x2c, 0x2c, 0x2c),
            toast_ink: c(0xff, 0xff, 0xff),
        }
    }

    pub fn dark() -> Style {
        let c = Color32::from_rgb;
        Style {
            panel: c(0x25, 0x25, 0x25),
            line: c(0x3a, 0x3a, 0x3a),
            ink: c(0xea, 0xea, 0xea),
            mute: c(0xa8, 0xa8, 0xa8),
            blue: c(0x14, 0x73, 0xe6),
            blue_ink: c(0xff, 0xff, 0xff),
            blue_soft: c(0x2b, 0x36, 0x47),
            hover: c(0x30, 0x30, 0x30),
            success: c(0x7f, 0xd4, 0x9a),
            warn: c(0xe0, 0xb0, 0x4a),
            warn_bg: c(0x33, 0x29, 0x1a),
            toast: c(0xea, 0xea, 0xea),
            toast_ink: c(0x25, 0x25, 0x25),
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
    Pick(&'static ActionDef),
    Suggest(&'static ActionDef),
    Answer(serde_json::Value),
    Typed,
    Choose(usize),
    Swap(usize),
    Undo,
    UndoTo(usize),
    Back,
    Gallery,
    Tool(String),
    Example(String),
    Intro,
    Hint(usize),
}

struct Look<'a> {
    lang: Lang,
    style: &'a Style,
}

impl Look<'_> {
    fn t(&self, ar: &'static str, en: &'static str) -> &'static str {
        match self.lang {
            Lang::Ar => ar,
            Lang::En => en,
        }
    }

    /// A row in reading order.
    fn row(&self) -> Layout {
        match self.lang {
            Lang::Ar => Layout::right_to_left(Align::Center),
            Lang::En => Layout::left_to_right(Align::Center),
        }
    }

    /// A row from the far end of the reading order.
    fn end(&self) -> Layout {
        match self.lang {
            Lang::Ar => Layout::left_to_right(Align::Center),
            Lang::En => Layout::right_to_left(Align::Center),
        }
    }

    fn column(&self) -> Layout {
        match self.lang {
            Lang::Ar => Layout::top_down(Align::Max),
            Lang::En => Layout::top_down(Align::Min),
        }
    }

    fn text_align(&self) -> Align2 {
        match self.lang {
            Lang::Ar => Align2::RIGHT_CENTER,
            Lang::En => Align2::LEFT_CENTER,
        }
    }
}

/// The panel's title, also the label of the button that opens it.
pub fn title() -> L {
    L::new("المستشار", "Advisor")
}

/// The advisor's mark: the sparkle leaf of the Waraq identity, as the identity ships it.
const MARK: &[u8] = include_bytes!("../assets/spare-sparkle-96.png");

/// The mark at `size` points. It is only scaled, to the exact pixels it will cover.
pub fn mark(ctx: &Context, size: f32) -> egui::Image<'static> {
    let pixels = (size * ctx.pixels_per_point()).round().max(1.0) as u32;
    let id = Id::new(("waraq_advisor_mark", pixels));
    let texture = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap_or_else(|| {
        let picture = image::load_from_memory(MARK).map_or_else(|_| image::RgbaImage::new(1, 1), |i| i.to_rgba8());
        let scaled = image::imageops::resize(&picture, pixels, pixels, image::imageops::FilterType::Lanczos3);
        let shown = egui::ColorImage::from_rgba_unmultiplied([pixels as usize, pixels as usize], scaled.as_raw());
        let texture = ctx.load_texture("waraq advisor mark", shown, egui::TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
        texture
    });
    egui::Image::from_texture((texture.id(), vec2(size, size)))
}

fn leaf(ui: &mut Ui, size: f32) {
    let image = mark(ui.ctx(), size);
    ui.add(image);
}

/// Draws the advisor. `focus` puts the cursor in the sentence box (when the panel opens);
/// `shortcut` is the key that opens it, as this system writes it.
pub fn panel(ui: &mut Ui, advisor: &mut Advisor, host: &mut dyn Host, lang: Lang, style: &Style, shortcut: &str, focus: bool) -> Events {
    let look = Look { lang, style };
    let mut events = Events::default();
    let mut act = None;
    let intro = !host.memory().contains_key(INTRO_SEEN);
    let done = host.history();
    ui.with_layout(look.column(), |ui| {
        header(ui, &look, shortcut, &mut events);
        ui.separator();
        egui::Panel::bottom("waraq_advisor_foot").frame(Frame::NONE).resizable(false).show_separator_line(false).show(ui, |ui| {
            ui.with_layout(look.column(), |ui| foot(ui, &look, advisor, host, focus, &mut act));
        });
        egui::CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
            // The suggestion list can take the whole panel: no conversation rather than a sliver behind the box.
            if ui.available_height() < 64.0 {
                return;
            }
            let out = ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.with_layout(look.column(), |ui| {
                    conversation(ui, &look, advisor, intro, &mut act);
                    history(ui, &look, &done, &mut act);
                });
            });
            // More below the edge: fade the last row out so a cut item reads as «scrolls», not «broken».
            if out.state.offset().y + out.inner_rect.height() + 1.0 < out.content_size.y {
                let r = out.inner_rect;
                let fade = egui::Rect::from_min_max(egui::pos2(r.left(), r.bottom() - 26.0), r.max);
                let (clear, solid) = (look.style.panel.gamma_multiply(0.0), look.style.panel);
                let mut mesh = egui::Mesh::default();
                mesh.colored_vertex(fade.left_top(), clear);
                mesh.colored_vertex(fade.right_top(), clear);
                mesh.colored_vertex(fade.right_bottom(), solid);
                mesh.colored_vertex(fade.left_bottom(), solid);
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                ui.painter().add(egui::Shape::mesh(mesh));
            }
        });
    });
    match act {
        Some(Act::Submit) => advisor.submit(host),
        Some(Act::Pick(a)) => advisor.pick(a, host),
        Some(Act::Suggest(a)) => advisor.suggest(a, host),
        Some(Act::Answer(v)) => advisor.answer(v, host),
        Some(Act::Typed) => advisor.answer_typed(host),
        Some(Act::Choose(i)) => advisor.choose(i, host),
        Some(Act::Swap(i)) => advisor.swap(i, host),
        Some(Act::UndoTo(i)) => advisor.undo_to(i, host),
        Some(Act::Undo) => advisor.undo(host),
        Some(Act::Back) => advisor.back(),
        Some(Act::Gallery) => advisor.show_gallery(host),
        Some(Act::Tool(id)) => advisor.open_tool(&id, host),
        Some(Act::Example(sentence)) => advisor.ask(&sentence, host),
        Some(Act::Intro) => host.remember(INTRO_SEEN),
        Some(Act::Hint(at)) => advisor.take_hint(at, host),
        None => {}
    }
    events
}

fn header(ui: &mut Ui, look: &Look<'_>, shortcut: &str, events: &mut Events) {
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 26.0), look.row(), |ui| {
        leaf(ui, 20.0);
        ui.label(RichText::new(title().get(look.lang)).size(17.0).strong().color(look.style.ink));
        ui.with_layout(look.end(), |ui| {
            if ui.add(Button::new(RichText::new("✕").color(look.style.mute)).frame(false)).on_hover_text(look.t("إغلاق", "Close")).clicked() {
                events.close = true;
            }
            Frame::NONE.stroke(Stroke::new(1.0, look.style.line)).corner_radius(5).inner_margin(Margin::symmetric(6, 2)).show(ui, |ui| {
                ui.label(RichText::new(shortcut).size(11.0).color(look.style.mute));
            });
        });
    });
}

/// Suggestion chips, the sentence box and the offline badge.
fn foot(ui: &mut Ui, look: &Look<'_>, advisor: &mut Advisor, host: &mut dyn Host, focus: bool, act: &mut Option<Act>) {
    // After a result the chips are what follows it, until the selection moves on.
    let (followed, chips) = match &advisor.stage {
        Stage::Done { undone: false, next, context, .. } if !next.is_empty() && *context == host.context() => (true, next.clone()),
        _ => (false, host.suggestions()),
    };
    let id = Id::new("waraq_advisor_input");
    let now = ui.input(|i| i.time);
    let index = host.index();
    if let Some(wait) = advisor.typing.follow(&advisor.input, now, index) {
        ui.ctx().request_repaint_after(Duration::from_secs_f64(wait));
    }
    // Keys for the list are taken before the box sees them.
    let listing = !advisor.typing.hints.is_empty();
    if listing && ui.memory(|m| m.has_focus(id)) {
        let pressed = |ui: &mut Ui, key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
        if pressed(ui, Key::ArrowDown) {
            advisor.typing.step(true);
        }
        if pressed(ui, Key::ArrowUp) {
            advisor.typing.step(false);
        }
        if pressed(ui, Key::Tab)
            && let Some(hint) = advisor.typing.hints.get(advisor.typing.picked.unwrap_or(0))
        {
            advisor.input = hint.name.get(look.lang).to_string();
            if let Some(mut state) = TextEdit::load_state(ui.ctx(), id) {
                let end = CCursor::new(advisor.input.chars().count());
                state.cursor.set_char_range(Some(CCursorRange::one(end)));
                state.store(ui.ctx(), id);
            }
            ui.ctx().request_repaint();
        }
    }
    if listing && ui.input(|i| i.key_pressed(Key::Escape)) {
        advisor.typing.close();
    }
    ui.add_space(6.0);
    // While a question is open its answers are the only choices, and while a list is shown it is.
    if !matches!(advisor.stage, Stage::Ask { .. }) && advisor.typing.hints.is_empty() {
        if followed {
            ui.label(RichText::new(look.t("وبعدها؟", "What next?")).size(12.0).color(look.style.mute));
        }
        one_line(ui, look.row().with_main_wrap(true), |ui| {
            for action in chips {
                chip(ui, look, action, act);
            }
        });
        let gallery = Button::new(RichText::new(look.t("ماذا أستطيع أن أفعل؟", "What can you do?")).color(look.style.blue)).frame(false);
        if ui.add(gallery).clicked() {
            *act = Some(Act::Gallery);
        }
        ui.add_space(6.0);
    }
    Frame::NONE.stroke(Stroke::new(1.0, look.style.line)).corner_radius(8).inner_margin(Margin::symmetric(8, 4)).show(ui, |ui| {
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 28.0), look.end(), |ui| {
            let send = ui.add(Button::new(RichText::new(look.t("إرسال", "Send")).color(look.style.blue)).frame(false));
            let box_ = TextEdit::singleline(&mut advisor.input)
                .id(id)
                .lock_focus(!advisor.typing.hints.is_empty())
                .hint_text(look.t("اكتب ما تريد…", "Type what you want…"))
                .frame(Frame::NONE)
                .align(look.text_align())
                .desired_width(f32::INFINITY);
            let typed = ui.add(box_);
            if focus {
                typed.request_focus();
            }
            if typed.changed() {
                ui.ctx().request_repaint();
            }
            let entered = typed.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if let Some(at) = advisor.typing.picked.filter(|_| entered) {
                *act = Some(Act::Hint(at));
            } else if send.clicked() || entered {
                *act = Some(Act::Submit);
            }
        });
    });
    if !advisor.typing.hints.is_empty() {
        // On a small window the list scrolls; the arrows bring their line into view.
        let most = (ui.ctx().content_rect().height() - 320.0).max(120.0);
        ScrollArea::vertical().id_salt("waraq_advisor_hints").max_height(most).show(ui, |ui| hints(ui, look, advisor, act));
    }
    ui.add_space(4.0);
    one_line(ui, look.row(), |ui| {
        let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
        ui.painter().circle_filled(dot.center(), 4.0, look.style.success);
        ui.label(RichText::new(look.t("يعمل بدون إنترنت", "Works offline")).size(11.0).color(look.style.mute));
    });
}

/// The list under the box: tools, actions and what goes with them.
fn hints(ui: &mut Ui, look: &Look<'_>, advisor: &Advisor, act: &mut Option<Act>) {
    let mut section = None;
    for (at, hint) in advisor.typing.hints.iter().enumerate() {
        if section != Some(hint.section) {
            section = Some(hint.section);
            let title = match hint.section {
                Section::Tools => look.t("أدوات", "Tools"),
                Section::Actions => look.t("إجراءات", "Actions"),
                Section::Related => look.t("مرتبط", "Related"),
            };
            ui.add_space(4.0);
            ui.label(RichText::new(title).size(11.0).strong().color(look.style.mute));
        }
        let picked = advisor.typing.picked == Some(at);
        let fill = if picked { look.style.blue_soft } else { look.style.panel };
        let row = Frame::NONE.fill(fill).corner_radius(6).inner_margin(Margin::symmetric(8, 2)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.with_layout(look.column(), |ui| {
                let name = RichText::new(hint.name.get(look.lang)).size(12.5).color(look.style.ink);
                ui.add(Label::new(name).truncate().selectable(false));
                let place = RichText::new(hint.place.get(look.lang)).size(10.0).color(look.style.mute);
                ui.add(Label::new(place).truncate().selectable(false));
            });
        });
        if picked {
            row.response.scroll_to_me(None);
        }
        if row.response.interact(Sense::click()).clicked() {
            *act = Some(Act::Hint(at));
        }
        ui.add_space(2.0);
    }
}

/// One line of widgets. A sideways layout given the whole height would centre itself in it, so the
/// line starts one widget high and grows only if it wraps.
fn one_line(ui: &mut Ui, layout: Layout, add: impl FnOnce(&mut Ui)) {
    let size = vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, layout, add);
}

fn chip(ui: &mut Ui, look: &Look<'_>, action: &'static ActionDef, act: &mut Option<Act>) {
    let button = Button::new(RichText::new(action.name(look.lang)).size(12.0).color(look.style.ink))
        .fill(look.style.panel)
        .stroke(Stroke::new(1.0, look.style.line))
        .corner_radius(12);
    if ui.add(button).clicked() {
        *act = Some(Act::Suggest(action));
    }
}

/// Shown until the user has done anything with the advisor once.
fn introduction(ui: &mut Ui, look: &Look<'_>, act: &mut Option<Act>) {
    Frame::NONE.fill(look.style.blue_soft).corner_radius(10).inner_margin(Margin::same(10)).show(ui, |ui| {
        ui.with_layout(look.column(), |ui| {
            let text = look.t(
                "قل لي وش تبغى بكلامك، وأنفّذه على طول، وأي شيء سوّيته ترجعه بضغطة «تراجع» أو Ctrl+Z.",
                "Say what you want in your own words and it is done at once. Whatever I did, Undo or Ctrl+Z takes it back.",
            );
            ui.label(RichText::new(text).color(look.style.ink));
            ui.add_space(6.0);
            let show = Button::new(RichText::new(look.t("ورني أمثلة", "Show me examples")).color(look.style.blue_ink)).fill(look.style.blue).corner_radius(6);
            if ui.add(show).clicked() {
                *act = Some(Act::Gallery);
            }
            if ui.add(Button::new(RichText::new(look.t("فهمت", "Got it")).color(look.style.blue)).frame(false)).clicked() {
                *act = Some(Act::Intro);
            }
        });
    });
    ui.add_space(10.0);
}

/// What the advisor says.
fn says(ui: &mut Ui, look: &Look<'_>, text: &str) {
    one_line(ui, look.row().with_main_wrap(true), |ui| {
        leaf(ui, 16.0);
        ui.label(RichText::new(text).color(look.style.ink));
    });
    ui.add_space(6.0);
}

fn conversation(ui: &mut Ui, look: &Look<'_>, advisor: &mut Advisor, intro: bool, act: &mut Option<Act>) {
    if intro && matches!(advisor.stage, Stage::Idle) && advisor.asked.is_empty() {
        ui.add_space(6.0);
        introduction(ui, look, act);
    }
    if !advisor.asked.is_empty() {
        ui.add_space(6.0);
        Frame::NONE.fill(look.style.blue_soft).corner_radius(10).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
            ui.label(RichText::new(&advisor.asked).color(look.style.ink));
        });
        ui.add_space(10.0);
    }
    if let Some(problem) = &advisor.problem {
        Frame::NONE.fill(look.style.warn_bg).corner_radius(6).inner_margin(Margin::same(8)).show(ui, |ui| {
            ui.label(RichText::new(problem.get(look.lang)).color(look.style.warn));
        });
    }
    match &advisor.stage {
        Stage::Idle => {
            if advisor.problem.is_none() {
                says(ui, look, look.t("وش تبغى تسوي بالجدول؟", "What do you want to do with the sheet?"));
            }
        }
        Stage::Choose(matches) => {
            says(ui, look, look.t("هل تقصد…؟", "Did you mean…?"));
            offers(ui, look, matches, act);
        }
        Stage::Ask { action, question } => {
            says(ui, look, question.text.get(look.lang));
            ui.label(RichText::new(action.name(look.lang)).size(12.0).color(look.style.mute));
            for choice in &question.choices {
                if wide(ui, look.style, choice.label.get(look.lang)).clicked() {
                    *act = Some(Act::Answer(choice.value.clone()));
                }
            }
            if question.free.is_some() {
                let other = TextEdit::singleline(&mut advisor.reply)
                    .id_salt("waraq_advisor_reply")
                    .hint_text(look.t("أو اكتب…", "or type…"))
                    .align(look.text_align())
                    .desired_width(f32::INFINITY);
                let r = ui.add(other);
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    *act = Some(Act::Typed);
                }
                if ui.button(look.t("متابعة", "Continue")).clicked() {
                    *act = Some(Act::Typed);
                }
            }
        }
        Stage::Options { action, proposals, lead } => {
            says(ui, look, lead.as_ref().map_or_else(|| look.t("أي واحد؟", "Which one?"), |l| l.get(look.lang)));
            ui.label(RichText::new(action.name(look.lang)).size(12.0).color(look.style.mute));
            for (i, proposal) in proposals.iter().enumerate() {
                if card(ui, look, i, proposal) {
                    *act = Some(Act::Choose(i));
                }
            }
        }
        Stage::Guide { action, lines, near } => {
            let how = if action.planned {
                look.t("ما أقدر أسويها بضغطة للحين، وهذي خطواتها:", "I can't do this in one click yet. Here are the steps:")
            } else {
                look.t("هذي خطواتها:", "Here are the steps:")
            };
            says(ui, look, how);
            ui.label(RichText::new(action.name(look.lang)).strong().color(look.style.ink));
            for (i, line) in lines.iter().enumerate() {
                one_line(ui, look.row().with_main_wrap(true), |ui| {
                    ui.label(RichText::new(format!("{}.", i + 1)).color(look.style.mute));
                    ui.label(RichText::new(line.get(look.lang)).color(look.style.ink));
                });
            }
            if !near.is_empty() {
                ui.add_space(8.0);
                says(ui, look, look.t("وأقرب شيء أقدر أنفّذه:", "The closest I can run:"));
                offers(ui, look, near, act);
            }
        }
        Stage::Explain { action, lines } => {
            says(ui, look, action.name(look.lang));
            for line in lines {
                one_line(ui, look.row().with_main_wrap(true), |ui| {
                    ui.label(RichText::new(line.get(look.lang)).color(look.style.ink));
                });
                ui.add_space(4.0);
            }
        }
        Stage::Tool(found) => {
            if let Some(tool) = &found.opened {
                says(ui, look, &format!("{}: {}", tool.name.get(look.lang), tool.path.get(look.lang)));
                if let Some(note) = &found.note {
                    ui.label(RichText::new(note.get(look.lang)).size(12.0).color(look.style.mute));
                }
                if wide(ui, look.style, look.t("ورّني مرة ثانية", "Show me again")).clicked() {
                    *act = Some(Act::Tool(tool.id.clone()));
                }
            }
            if !found.others.is_empty() {
                if found.opened.is_some() {
                    ui.add_space(8.0);
                    ui.label(RichText::new(look.t("أو تقصد:", "Or did you mean:")).size(12.0).color(look.style.mute));
                } else {
                    says(ui, look, look.t("هل تقصد…؟", "Did you mean…?"));
                }
                for tool in &found.others {
                    if wide(ui, look.style, tool.name.get(look.lang)).on_hover_text(tool.path.get(look.lang)).clicked() {
                        *act = Some(Act::Tool(tool.id.clone()));
                    }
                }
            }
        }
        Stage::Gallery(groups) => {
            says(ui, look, look.t("اضغط أي مثال لأجربه لك، أو اكتب بكلامك:", "Press any example, or type your own words:"));
            for (group, sentences) in groups {
                ui.add_space(6.0);
                ui.label(RichText::new(group.get(look.lang)).strong().color(look.style.ink));
                for sentence in sentences {
                    if wide(ui, look.style, sentence.get(look.lang)).clicked() {
                        *act = Some(Act::Example(sentence.get(look.lang).to_string()));
                    }
                }
            }
        }
        Stage::Done { proposals, selected, applied, undone, lead, .. } => {
            if let Some(lead) = lead {
                says(ui, look, lead.get(look.lang));
            }
            if *undone {
                says(ui, look, look.t("رجّعت التغيير.", "The change was undone."));
            } else {
                says(ui, look, applied.summary.get(look.lang));
                if applied.undoable {
                    let undo = Button::new(RichText::new(look.t("تراجع", "Undo")).size(15.0).color(look.style.blue_ink)).fill(look.style.blue).corner_radius(8);
                    if ui.add_sized([ui.available_width(), 32.0], undo).clicked() {
                        *act = Some(Act::Undo);
                    }
                }
            }
            if proposals.len() > 1 && (applied.undoable || *undone) {
                ui.add_space(8.0);
                ui.label(RichText::new(look.t("أو بدلها:", "Or instead:")).size(12.0).color(look.style.mute));
                for (i, proposal) in proposals.iter().enumerate() {
                    if i != *selected && wide(ui, look.style, proposal.title.get(look.lang)).on_hover_text(proposal.estimate.get(look.lang)).clicked() {
                        *act = Some(Act::Swap(i));
                    }
                }
            }
        }
    }
}

/// «آخر ما نفّذه المستشار»: the latest ten, each with its own «تراجع».
fn history(ui: &mut Ui, look: &Look<'_>, done: &[L], act: &mut Option<Act>) {
    if done.is_empty() {
        return;
    }
    ui.add_space(14.0);
    ui.separator();
    ui.label(RichText::new(look.t("آخر ما نفّذه المستشار", "Done by the Advisor")).strong().color(look.style.ink));
    if done.len() > 1 {
        let note = look.t("التراجع عن قديم يلغي كل ما بعده، ومنه تعديلاتك.", "Undoing an older one also undoes everything after it, your edits included.");
        ui.label(RichText::new(note).size(11.0).color(look.style.mute));
    }
    for (i, what) in done.iter().enumerate() {
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 22.0), look.row(), |ui| {
            let link = Button::new(RichText::new(look.t("تراجع", "Undo")).size(12.0).color(look.style.blue)).frame(false);
            ui.with_layout(look.end(), |ui| {
                if ui.add(link).clicked() {
                    *act = Some(Act::UndoTo(i));
                }
                ui.with_layout(look.row(), |ui| {
                    ui.add(egui::Label::new(RichText::new(what.get(look.lang)).size(12.0).color(look.style.ink)).truncate());
                });
            });
        });
    }
}

fn offers(ui: &mut Ui, look: &Look<'_>, matches: &[Match], act: &mut Option<Act>) {
    for m in matches {
        if wide(ui, look.style, m.action.name(look.lang)).clicked() {
            *act = Some(Act::Pick(m.action));
        }
    }
}

/// One of several exports: its title and a line of what it gives. Returns whether it was clicked.
fn card(ui: &mut Ui, look: &Look<'_>, index: usize, p: &Proposal) -> bool {
    let style = look.style;
    let frame = Frame::NONE.stroke(Stroke::new(1.0, style.line)).fill(style.panel).corner_radius(CornerRadius::same(8)).inner_margin(Margin::same(10));
    let shown = frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.with_layout(look.column(), |ui| {
            ui.label(RichText::new(p.title.get(look.lang)).strong().color(style.ink));
            ui.add(egui::Label::new(RichText::new(p.estimate.get(look.lang)).size(12.0).color(style.mute)).truncate());
        });
    });
    ui.add_space(6.0);
    ui.interact(shown.response.rect, Id::new(("waraq_advisor_card", index)), Sense::click()).clicked()
}

fn wide(ui: &mut Ui, style: &Style, label: &str) -> egui::Response {
    let button = Button::new(RichText::new(label).color(style.ink)).fill(style.hover).corner_radius(6);
    ui.add_sized([ui.available_width(), 28.0], button)
}

/// «تم — تراجع» over the sheet after a change. `over` is the sheet's area.
pub fn toast(ctx: &Context, over: Rect, advisor: &mut Advisor, host: &mut dyn Host, lang: Lang, style: &Style) {
    if !matches!(&advisor.stage, Stage::Done { applied, undone: false, .. } if applied.undoable) {
        return;
    }
    let look = Look { lang, style };
    let mut undo = false;
    let at = pos2(over.center().x, over.bottom() - 16.0);
    egui::Area::new(Id::new("waraq_advisor_toast")).fixed_pos(at).pivot(Align2::CENTER_BOTTOM).order(Order::Foreground).show(ctx, |ui| {
        Frame::NONE.fill(style.toast).corner_radius(8).inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| {
            // A fixed width: an area gives its content no width to lay a row out in.
            ui.allocate_ui_with_layout(vec2(150.0, 22.0), look.row(), |ui| {
                ui.label(RichText::new(look.t("تم —", "Done —")).color(style.toast_ink));
                let link = Button::new(RichText::new(look.t("تراجع", "Undo")).strong().color(style.toast_ink)).frame(false);
                undo = ui.add(link).clicked();
            });
        });
    });
    if undo {
        advisor.undo(host);
    }
}
