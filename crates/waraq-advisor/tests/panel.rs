//! The panel draws every stage in both languages without panicking.
#![cfg(feature = "ui")]

use std::sync::LazyLock;

use waraq_advisor::ui::{Style, panel, toast};
use waraq_advisor::{ActionDef, Advisor, Answers, Applied, Catalogue, Host, L, Lang, Proposal, Question, Stage, Table};

static CATALOGUE: LazyLock<Catalogue> = LazyLock::new(|| {
    Catalogue::parse(r#"{"schema":1,"actions":[{"id":"sort","title":{"ar":"ترتيب","en":"Sort"},"ar":["رتب"],"en":["sort"],"run":{"builtin":"sort"}}]}"#)
        .expect("catalogue")
});

struct Fake;

impl Host for Fake {
    fn catalogue(&self) -> &'static Catalogue {
        &CATALOGUE
    }
    fn question(&mut self, _: &ActionDef, _: &Answers) -> Result<Option<Question>, L> {
        Ok(None)
    }
    fn proposals(&mut self, _: &ActionDef, _: &Answers) -> Result<Vec<Proposal>, L> {
        let table = Table { header: vec!["a".into(), "b".into()], rows: vec![vec!["1".into(), "2".into()]] };
        Ok(vec![Proposal { title: L::same("t"), estimate: L::same("e"), preview: Some(table), payload: serde_json::Value::Null }])
    }
    fn apply(&mut self, _: &ActionDef, _: &Proposal) -> Result<Applied, L> {
        Ok(Applied { summary: L::same("done"), undoable: true })
    }
    fn undo(&mut self) -> Result<(), L> {
        Ok(())
    }
}

fn draw(advisor: &mut Advisor, lang: Lang, style: &Style) {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        panel(ui, advisor, &mut Fake, lang, style, "Alt+Q", true);
        let over = ui.available_rect_before_wrap();
        toast(ui.ctx(), over, advisor, &mut Fake, lang, style);
    });
    // egui panics if a texture update is dropped unhandled.
    output.textures_delta.clear();
}

#[test]
fn every_stage_draws() {
    for (lang, style) in [(Lang::Ar, Style::light()), (Lang::En, Style::dark())] {
        let mut advisor = Advisor::new();
        draw(&mut advisor, lang, &style);
        advisor.ask("sort", &mut Fake);
        assert!(matches!(advisor.stage, Stage::Options { .. }));
        advisor.toggle_preview();
        draw(&mut advisor, lang, &style);
        advisor.apply(&mut Fake);
        draw(&mut advisor, lang, &style);
        advisor.undo(&mut Fake);
        draw(&mut advisor, lang, &style);
    }
}

/// Every part of the panel is on screen: the cards, «نفّذ» and the sentence box under them.
#[test]
fn nothing_is_pushed_off_the_panel() {
    for lang in [Lang::Ar, Lang::En] {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 600.0));
        let mut advisor = Advisor::new();
        advisor.ask("sort", &mut Fake);
        let mut texts: Vec<egui::Rect> = Vec::new();
        // Panels take their size from the frame before, so only the settled frame counts.
        for _ in 0..4 {
            let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| {
                panel(ui, &mut advisor, &mut Fake, lang, &Style::light(), "Alt+Q", false);
            });
            texts = output.shapes.iter().filter(|s| matches!(s.shape, egui::Shape::Text(_))).map(|s| s.shape.visual_bounding_rect()).filter(|r| r.is_finite()).collect();
            output.textures_delta.clear();
        }
        for r in &texts {
            assert!(r.bottom() <= screen.bottom(), "{lang:?}: text below the panel at {r:?}");
        }
        let lowest = texts.iter().fold(0.0f32, |low, r| low.max(r.bottom()));
        // The badge under the sentence box sits at the foot, not in the middle.
        assert!(lowest > screen.bottom() - 40.0, "{lang:?}: the foot ends at {lowest}");
    }
}
