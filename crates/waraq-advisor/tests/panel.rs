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
        panel(ui, advisor, &mut Fake, lang, style, "Ctrl+K", true);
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
