//! The engine on its own: folding, matching (against the Sheets catalogue and its phrasing sets),
//! details read from a sentence, and the flow.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde_json::{Value, json};
use waraq_advisor::normalize::{distance, fold, stem, tokens};
use waraq_advisor::{ActionDef, Advisor, Answers, Applied, Catalogue, Choice, Column, Host, L, Proposal, Question, Slots, Stage};

/// The largest catalogue there is, so it is the one matching is measured on.
static SHEETS: LazyLock<Catalogue> = LazyLock::new(|| Catalogue::parse(include_str!("../../ui-egui/src/advisor/sheets.json")).expect("sheets.json"));

fn best(sentence: &str) -> Option<&'static str> {
    SHEETS.rank(sentence, &[], &BTreeMap::new()).first().map(|m| m.action.id.as_str())
}

/// (first guess right, right one among the first three), in percent, with the misses printed.
fn hit_rate(set: &str, show: bool) -> (f64, f64) {
    let (mut n, mut one, mut three) = (0.0, 0.0, 0.0);
    for line in set.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let (sentence, wanted) = line.split_once('\t').expect("a tab between sentence and ids");
        let wanted: Vec<&str> = wanted.split('|').collect();
        for id in &wanted {
            assert!(SHEETS.get(id).is_some(), "no action {id}");
        }
        let got: Vec<&str> = SHEETS.rank(sentence, &[], &BTreeMap::new()).iter().take(3).map(|m| m.action.id.as_str()).collect();
        n += 1.0;
        let first = got.first().is_some_and(|g| wanted.contains(g));
        one += f64::from(u8::from(first));
        three += f64::from(u8::from(got.iter().any(|g| wanted.contains(g))));
        if show && !first {
            println!("{sentence} -> {got:?}");
        }
    }
    (100.0 * one / n, 100.0 * three / n)
}

#[test]
fn everyday_phrasings_are_understood() {
    let (one, three) = hit_rate(include_str!("sheets_phrasings.tsv"), true);
    println!("phrasings: top-1 {one:.1}%, top-3 {three:.1}%");
    assert!(one >= 90.0 && three >= 98.0, "top-1 {one:.1}%, top-3 {three:.1}%");
}

/// Sentences the rules were not tuned on. The floor only stops it getting worse.
#[test]
fn unseen_phrasings_do_not_get_worse() {
    let (one, three) = hit_rate(include_str!("sheets_blind.tsv"), false);
    println!("blind: top-1 {one:.1}%, top-3 {three:.1}%");
    assert!(one >= 70.0 && three >= 85.0, "top-1 {one:.1}%, top-3 {three:.1}%");
}

#[test]
fn every_action_finds_itself_by_its_title() {
    let lost: Vec<&str> = SHEETS
        .actions
        .iter()
        .filter(|a| a.core)
        .filter(|a| !SHEETS.rank(&a.title.ar, &[], &BTreeMap::new()).iter().take(3).any(|m| m.action.id == a.id))
        .map(|a| a.id.as_str())
        .collect();
    assert!(lost.len() <= SHEETS.actions.len() / 50, "{lost:?}");
}

#[test]
fn folding_unifies_arabic_spellings() {
    assert_eq!(fold("أُصغِّــر الإجماليّ آخر مئة"), "اصغر الاجمالي اخر ميه");
    assert_eq!(fold("الصفحةُ الأولى"), "الصفحه الاولي");
    assert_eq!(fold("٢٫٥ ميجا"), "2.5 ميجا");
    assert_eq!(fold("2MB, please!"), "2 mb please");
    assert_eq!(fold("طالعة ####"), "طالعه hashes");
}

#[test]
fn stemming_takes_the_article_and_particles() {
    assert_eq!(stem("التاريخ"), "تاريخ");
    assert_eq!(stem("وبالعمود"), "عمود");
    assert_eq!(stem("هالعمود"), "عمود");
    assert_eq!(stem("ورتبها"), "رتب");
    assert_eq!(tokens("أبغى أصغّر الملف"), ["اصغر", "ملف"]);
}

#[test]
fn typing_slips_are_measured() {
    assert_eq!(distance("chart", "chatr", 2), 1);
    assert_eq!(distance("فلتر", "فلاتر", 2), 1);
    assert_eq!(distance("sort", "table", 2), 3);
    assert_eq!(best("remve duplicates"), Some("remove_duplicates"));
}

#[test]
fn the_demo_sentences_land() {
    for (sentence, id) in [
        ("لخّص المبيعات حسب المدينة", "summary_by_group"),
        ("رتّب حسب التاريخ", "sort_by_date"),
        ("احذف المكرر", "remove_duplicates"),
        ("صفي المبلغ أكبر من 1000", "filter_data"),
        ("أبغى أصغّر الملف", "shrink_file"),
        ("سوّ جدول من هذي الأرقام", "format_as_table"),
    ] {
        assert_eq!(best(sentence), Some(id), "{sentence}");
    }
}

#[test]
fn details_are_read_from_the_sentence() {
    let columns = [Column { key: "A".into(), name: "التاريخ".into() }, Column { key: "C".into(), name: "المبلغ".into() }];
    let s = Slots::read("لوّن المبلغ الأقل من ٥٠ بالأحمر", &columns);
    assert_eq!((s.numbers.clone(), s.color, s.columns.clone()), (vec![50.0], Some("#FFC7CE"), vec!["C".to_string()]));
    assert_eq!(Slots::read("رتب حسب التاريخ من الأحدث", &columns).descending, Some(true));
    assert_eq!(Slots::read("بدل «جده» بكلمة", &[]).quoted.as_deref(), Some("جده"));
    assert_eq!(Slots::read("صغره الى 2 ميجا", &[]).size_bytes, Some(2 * 1024 * 1024));
}

static SMALL: LazyLock<Catalogue> = LazyLock::new(|| {
    Catalogue::parse(
        &json!({"schema": 1, "actions": [
            {"id": "sort", "title": {"ar": "ترتيب", "en": "Sort"}, "ar": ["رتب"], "en": ["sort"], "run": {"builtin": "sort"}},
            {"id": "join", "title": {"ar": "ربط جدولين", "en": "Join two tables"}, "ar": ["اربط جدولين"], "en": ["join tables"], "planned": true,
             "run": {"guide": {"ar": ["الخطوة الأولى"], "en": ["Step one"]}}}
        ]})
        .to_string(),
    )
    .expect("catalogue")
});

#[derive(Default)]
struct Fake {
    chosen: Vec<String>,
    applied: usize,
    asks: bool,
}

impl Host for Fake {
    fn catalogue(&self) -> &'static Catalogue {
        &SMALL
    }
    fn confirm(&mut self, _: &ActionDef, _: &Proposal) -> Option<L> {
        self.asks.then(|| L::same("sure?"))
    }
    fn remember(&mut self, action: &str) {
        self.chosen.push(action.to_string());
    }
    fn question(&mut self, _: &ActionDef, answers: &Answers) -> Result<Option<Question>, L> {
        Ok((!answers.contains_key("column")).then(|| Question {
            param: "column".into(),
            text: L::same("which?"),
            choices: vec![Choice::new("A", L::same("A"))],
            free: None,
        }))
    }
    fn proposals(&mut self, _: &ActionDef, _: &Answers) -> Result<Vec<Proposal>, L> {
        let one = Proposal { title: L::same("t"), estimate: L::same("e"), preview: None, payload: Value::Null };
        Ok(vec![one.clone(), one])
    }
    fn apply(&mut self, _: &ActionDef, _: &Proposal) -> Result<Applied, L> {
        self.applied += 1;
        Ok(Applied { summary: L::same("done"), undoable: true })
    }
    fn undo(&mut self) -> Result<(), L> {
        Ok(())
    }
}

#[test]
fn the_flow_asks_proposes_applies_and_undoes() {
    let (mut advisor, mut host) = (Advisor::new(), Fake::default());
    advisor.ask("sort", &mut host);
    assert!(matches!(advisor.stage, Stage::Ask { .. }), "{:?}", advisor.stage);
    assert_eq!(advisor.asked, "sort");
    assert!(advisor.input.is_empty());
    advisor.answer(json!("A"), &mut host);
    // Nothing to lose, so it ran at once.
    assert!(matches!(&advisor.stage, Stage::Done { selected: 0, proposals, .. } if proposals.len() == 2), "{:?}", advisor.stage);
    assert_eq!((host.applied, host.chosen.as_slice()), (1, ["sort".to_string()].as_slice()));
    advisor.swap(1, &mut host);
    assert!(matches!(advisor.stage, Stage::Done { selected: 1, .. }), "{:?}", advisor.stage);
    advisor.undo(&mut host);
    assert!(matches!(&advisor.stage, Stage::Done { undone: true, .. }));
}

#[test]
fn what_cannot_be_run_is_explained() {
    let (mut advisor, mut host) = (Advisor::new(), Fake::default());
    advisor.ask("join tables", &mut host);
    assert!(matches!(&advisor.stage, Stage::Guide { lines, .. } if lines.len() == 1), "{:?}", advisor.stage);
    advisor.ask("zzzz qqqq", &mut host);
    assert!(advisor.problem.is_some());
}

/// A match that isn't clearly ahead is asked about, and the answer is remembered for that sentence.
#[test]
fn a_close_call_is_asked_and_remembered() {
    let catalogue: &'static Catalogue = Box::leak(Box::new(
        Catalogue::parse(
            r#"{"schema": 1, "actions": [
                {"id": "a", "title": {"ar": "لون الخلايا", "en": "colour cells"}, "phrases": {"ar": ["لون"], "en": ["colour"]}, "run": {}},
                {"id": "b", "title": {"ar": "لون الخط", "en": "colour text"}, "phrases": {"ar": ["لون"], "en": ["colour"]}, "run": {}}
            ]}"#,
        )
        .expect("catalogue"),
    ));
    let mut memory = std::collections::BTreeMap::new();
    let ranked = catalogue.rank("لون", &[], &memory);
    assert_eq!(waraq_advisor::contenders(&ranked).len(), 2, "two equals are both offered");
    memory.insert(waraq_advisor::said_key("لون", "b"), 1);
    let ranked = catalogue.rank("لون", &[], &memory);
    let close = waraq_advisor::contenders(&ranked);
    assert_eq!(close.first().map(|m| m.action.id.as_str()), Some("b"));
    assert_eq!(close.len(), 1, "the remembered pick is clearly ahead");
}

#[test]
fn what_would_lose_data_is_asked_first() {
    let (mut advisor, mut host) = (Advisor::new(), Fake { asks: true, ..Fake::default() });
    advisor.ask("sort", &mut host);
    advisor.answer(json!("A"), &mut host);
    assert!(matches!(&advisor.stage, Stage::Confirm { .. }), "{:?}", advisor.stage);
    assert_eq!(host.applied, 0);
    advisor.apply(&mut host);
    assert_eq!(host.applied, 1);
    assert!(matches!(advisor.stage, Stage::Done { .. }));
}
