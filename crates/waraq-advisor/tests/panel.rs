//! The panel draws every stage in both languages without panicking.
#![cfg(feature = "ui")]

use waraq_advisor::ui::{Style, panel};
use waraq_advisor::{ActionDef, Advisor, Applied, Host, L, Lang, Proposal, Question, Stage, Table};

static CATALOGUE: [ActionDef; 1] = [ActionDef { id: "sort", title_ar: "ترتيب", title_en: "Sort", phrases: &["sort"], keywords: &[] }];

struct Fake;

impl Host for Fake {
    fn actions(&self) -> &'static [ActionDef] {
        &CATALOGUE
    }
    fn question(&mut self, _: &str, _: &waraq_advisor::Answers) -> Result<Option<Question>, L> {
        Ok(None)
    }
    fn proposals(&mut self, _: &str, _: &waraq_advisor::Answers) -> Result<Vec<Proposal>, L> {
        let table = Table { header: vec!["a".into(), "b".into()], rows: vec![vec!["1".into(), "2".into()]] };
        Ok(vec![Proposal { title: L::same("t"), estimate: L::same("e"), preview: Some(table), payload: serde_json::Value::Null }])
    }
    fn apply(&mut self, _: &str, _: &Proposal) -> Result<Applied, L> {
        Ok(Applied { summary: L::same("done"), undoable: true })
    }
    fn undo(&mut self) -> Result<(), L> {
        Ok(())
    }
}

fn draw(advisor: &mut Advisor, lang: Lang, style: &Style) {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        panel(ui, advisor, &mut Fake, lang, style, true);
    });
    // egui panics if a texture update is dropped unhandled.
    output.textures_delta.clear();
}

#[test]
fn every_stage_draws() {
    for (lang, style) in [(Lang::Ar, Style::light()), (Lang::En, Style::dark())] {
        let mut advisor = Advisor::new();
        draw(&mut advisor, lang, &style);
        advisor.input = "sort".into();
        advisor.submit(&mut Fake);
        assert!(matches!(advisor.stage, Stage::Options { .. }));
        draw(&mut advisor, lang, &style);
        advisor.apply(0, &mut Fake);
        draw(&mut advisor, lang, &style);
        advisor.undo(&mut Fake);
        draw(&mut advisor, lang, &style);
    }
}
