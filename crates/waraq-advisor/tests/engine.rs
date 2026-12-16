use serde_json::{Value, json};
use waraq_advisor::normalize::{close, fold, stem, tokens};
use waraq_advisor::{ActionDef, Advisor, Answers, Applied, Choice, Column, Free, Host, L, Proposal, Question, Slots, Stage, rank};

static CATALOGUE: [ActionDef; 4] = [
    ActionDef {
        id: "sort",
        title_ar: "ترتيب",
        title_en: "Sort",
        phrases: &["رتب", "ترتيب", "رتب حسب", "فرز", "sort", "order by"],
        keywords: &["تنازلي", "تصاعدي", "عمود"],
    },
    ActionDef {
        id: "shrink",
        title_ar: "تصغير الملف",
        title_en: "Reduce file size",
        phrases: &["صغر الملف", "أصغر الملف", "قلل حجم الملف", "الملف كبير", "reduce file size", "compress"],
        keywords: &["حجم", "ملف", "ميجا"],
    },
    ActionDef {
        id: "table",
        title_ar: "تنسيق كجدول",
        title_en: "Format as table",
        phrases: &["جدول", "سو جدول", "نسق كجدول", "format as table", "make a table"],
        keywords: &["ارقام", "بيانات"],
    },
    ActionDef {
        id: "pivot",
        title_ar: "جدول ملخص",
        title_en: "Pivot summary",
        phrases: &["جدول ملخص", "جدول محوري", "ملخص", "pivot", "pivot table", "summarise"],
        keywords: &["اجمالي"],
    },
];

fn best(sentence: &str) -> Option<&'static str> {
    rank(&CATALOGUE, sentence).first().map(|m| m.action.id)
}

#[test]
fn folding_unifies_arabic_spellings() {
    assert_eq!(fold("أُصغِّــر الإجماليّ آخر مئة"), "اصغر الاجمالي اخر ميه");
    assert_eq!(fold("الصفحةُ الأولى"), "الصفحه الاولي");
    assert_eq!(fold("٢٫٥ ميجا"), "2.5 ميجا");
    assert_eq!(fold("2MB, please!"), "2 mb please");
}

#[test]
fn stemming_takes_the_article_and_particles() {
    assert_eq!(stem("التاريخ"), "تاريخ");
    assert_eq!(stem("وبالعمود"), "عمود");
    assert_eq!(stem("ورتبها"), "رتب");
    assert_eq!(tokens("أبغى أصغّر الملف"), ["اصغر", "ملف"]);
}

#[test]
fn one_typo_is_forgiven_in_long_words_only() {
    assert!(close("فلتر", "فلاتر"));
    assert!(close("chart", "chatr"));
    assert!(!close("صغر", "صفر"));
    assert!(!close("sort", "chart"));
}

#[test]
fn sentences_in_both_languages_find_their_action() {
    assert_eq!(best("أبغى أصغّر الملف"), Some("shrink"));
    assert_eq!(best("الملف كبير مرة"), Some("shrink"));
    assert_eq!(best("سوّ جدول من هذي الأرقام"), Some("table"));
    assert_eq!(best("رتّب حسب التاريخ"), Some("sort"));
    assert_eq!(best("please sort by date"), Some("sort"));
    assert_eq!(best("I want a pivot table"), Some("pivot"));
    assert_eq!(best("سوي لي جدول ملخص"), Some("pivot"));
    assert_eq!(best("كيف الحال"), None);
}

#[test]
fn details_in_the_sentence_are_read() {
    let columns = [
        Column { key: "A".into(), name: "التاريخ".into() },
        Column { key: "B".into(), name: "المبلغ".into() },
        Column { key: "C".into(), name: "Customer name".into() },
    ];
    let s = Slots::read("رتّب حسب التاريخ من الأحدث", &columns);
    assert_eq!(s.column.as_deref(), Some("A"));
    assert_eq!(s.descending, Some(true));
    let s = Slots::read("صغّر الملف إلى ٢ ميجا", &columns);
    assert_eq!(s.size_bytes, Some(2 * 1024 * 1024));
    assert_eq!(s.number, Some(2.0));
    assert_eq!(Slots::read("sort by customer name ascending", &columns).column.as_deref(), Some("C"));
    assert_eq!(Slots::read("رتب العمود b", &columns).column.as_deref(), Some("B"));
}

#[derive(Default)]
struct Fake {
    applied: Vec<Value>,
    undone: u32,
}

impl Host for Fake {
    fn actions(&self) -> &'static [ActionDef] {
        &CATALOGUE
    }
    fn columns(&mut self) -> Vec<Column> {
        vec![Column { key: "A".into(), name: "التاريخ".into() }]
    }
    fn prefill(&mut self, action: &str, slots: &Slots) -> Answers {
        let mut a = Answers::new();
        if action == "sort"
            && let Some(c) = &slots.column
        {
            a.insert("column".into(), json!(c));
        }
        if action == "shrink"
            && let Some(n) = slots.size_bytes
        {
            a.insert("target".into(), json!(n));
        }
        a
    }
    fn question(&mut self, action: &str, answers: &Answers) -> Result<Option<Question>, L> {
        Ok(match action {
            "sort" if !answers.contains_key("column") => Some(Question {
                param: "column",
                text: L::new("أي عمود؟", "Which column?"),
                choices: vec![Choice::new("A", L::same("التاريخ"))],
                free: None,
            }),
            "shrink" if !answers.contains_key("target") => {
                Some(Question { param: "target", text: L::new("كم الحجم؟", "What size?"), choices: Vec::new(), free: Some(Free::Size) })
            }
            "pivot" => return Err(L::new("ما فيه بيانات", "No data")),
            _ => None,
        })
    }
    fn proposals(&mut self, action: &str, answers: &Answers) -> Result<Vec<Proposal>, L> {
        Ok(vec![Proposal { title: L::same(action), estimate: L::default(), preview: None, payload: json!(answers) }])
    }
    fn apply(&mut self, _action: &str, proposal: &Proposal) -> Result<Applied, L> {
        self.applied.push(proposal.payload.clone());
        Ok(Applied { summary: L::same("ok"), undoable: true })
    }
    fn undo(&mut self) -> Result<(), L> {
        self.undone += 1;
        Ok(())
    }
}

fn ask(sentence: &str) -> (Advisor, Fake) {
    let (mut advisor, mut host) = (Advisor::new(), Fake::default());
    advisor.input = sentence.into();
    advisor.submit(&mut host);
    (advisor, host)
}

#[test]
fn a_complete_sentence_goes_straight_to_the_options_then_applies_and_undoes_once() {
    let (mut advisor, mut host) = ask("رتب حسب التاريخ");
    assert!(matches!(&advisor.stage, Stage::Options { proposals, .. } if proposals.len() == 1));
    advisor.apply(0, &mut host);
    assert_eq!(host.applied, [json!({"column": "A"})]);
    advisor.undo(&mut host);
    advisor.undo(&mut host);
    assert_eq!(host.undone, 1);
    assert!(matches!(advisor.stage, Stage::Done { undone: true, .. }));
}

#[test]
fn a_missing_detail_is_asked_and_a_typed_size_is_understood() {
    let (mut advisor, mut host) = ask("أبغى أصغّر الملف");
    assert!(matches!(&advisor.stage, Stage::Ask { question, .. } if question.param == "target"));
    advisor.reply = "كثير".into();
    advisor.answer_typed(&mut host);
    assert!(advisor.problem.is_some());
    advisor.reply = "٣".into();
    advisor.answer_typed(&mut host);
    assert!(matches!(advisor.stage, Stage::Options { .. }));
    assert_eq!(advisor.answers().get("target"), Some(&json!(3 * 1024 * 1024)));
}

#[test]
fn what_is_not_understood_or_cannot_run_says_why() {
    let (advisor, _) = ask("كيف الحال");
    assert!(matches!(advisor.stage, Stage::Idle));
    assert!(advisor.problem.is_some());
    let (advisor, _) = ask("pivot table");
    assert!(matches!(advisor.stage, Stage::Idle));
    assert_eq!(advisor.problem, Some(L::new("ما فيه بيانات", "No data")));
}
