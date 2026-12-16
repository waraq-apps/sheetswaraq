//! «وين البوردر؟»: every ribbon button, menu and dialog by the names people call it (`tools.tsv`,
//! written by tools/advisor/tools_data.py), found from a sentence and opened where it lives.
//! The matching mirrors tools/advisor/tool_match.py.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use serde_json::json;
use waraq_advisor::normalize::{distance, fold, stem};
use waraq_advisor::{Found, L, Tool, said_key};

use crate::SheetApp;
use crate::i18n::Language;
use crate::widgets::{Spot, spot_id};

pub(super) struct Entry {
    pub tab: &'static str,
    group_ar: &'static str,
    group_en: &'static str,
    /// The English tooltip of the ribbon button (the parent button's, for a menu item).
    pub anchor: &'static str,
    /// `P` open its list, `H` point at it, `D:` a dialog, `C:` a command, `B:` a File page, `N:` keys.
    pub open: &'static str,
    name_ar: &'static str,
    pub name_en: &'static str,
    phrases: Vec<Vec<String>>,
}

pub(super) static TOOLS: LazyLock<Vec<Entry>> = LazyLock::new(|| include_str!("tools.tsv").lines().filter_map(parse).collect());

fn parse(line: &'static str) -> Option<Entry> {
    let mut f = line.split('\t');
    let (tab, group_ar, group_en, anchor) = (f.next()?, f.next()?, f.next()?, f.next()?);
    let (open, name_ar, name_en, synonyms) = (f.next()?, f.next()?, f.next()?, f.next()?);
    let phrases = [name_ar, name_en].into_iter().chain(synonyms.split(',')).map(words).collect();
    Some(Entry { tab, group_ar, group_en, anchor, open, name_ar, name_en, phrases })
}

/// The article and endings off, until nothing changes: «الالتفاف» and «التفاف» come out the same.
pub(super) fn bare(word: &str) -> String {
    let mut w = word.to_string();
    loop {
        let shorter = stem(&w);
        if shorter == w {
            return w;
        }
        w = shorter;
    }
}

fn is_latin(word: &str) -> bool {
    word.chars().any(|c| c.is_ascii_lowercase())
}

fn has_arabizi_digit(word: &str) -> bool {
    word.chars().any(|c| ('2'..='9').contains(&c))
}

pub(super) fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for token in text.to_lowercase().split(|c: char| c.is_whitespace() || "،,.؟?!:؛;«»\"'()[]/\\_-".contains(c)) {
        // Arabizi («7dod») is one word; anything else is folded as the actions are.
        if is_latin(token) && has_arabizi_digit(token) && token.chars().all(char::is_alphanumeric) {
            out.push(token.to_string());
        } else {
            out.extend(fold(token).split_whitespace().map(bare));
        }
    }
    out
}

fn set(list: &str) -> BTreeSet<String> {
    list.split_whitespace().map(|w| bare(&fold(w))).collect()
}

/// Words that ask where a tool is, or to open it.
static MARKERS: LazyLock<BTreeSet<String>> = LazyLock::new(|| {
    set("وين فين أين اين وينه وينها مكان موقع أداة اداه اده زر أزرار منيو افتح فتح ورني وريني دلني ألقى القى ألاقي القي الاقي كيف شلون اشلون طريقة where wain weyn wen open show button menu tool how")
});

/// Words that carry nothing.
static FILLERS: LazyLock<BTreeSet<String>> = LazyLock::new(|| {
    set("ابي ابغى ابغا اريد أريد عايز عاوز بغيت ودي ممكن لو سمحت لي ليي هو هي في من على عن حق حقه حقت مال مالت مالته ماله تبع شنو ايش وش اللي هذا هذي خيار شي please pls plz the a an is me i to can of for my find where's get want need abi abgha 7ag 7g al")
});

/// Verbs that are only noise once the sentence has asked where or how.
static HOW_VERBS: LazyLock<BTreeSet<String>> = LazyLock::new(|| set("اسوي سوي أعمل اعمل أضيف اضيف أحط احط ادخل أدخل استخدم أستخدم do make add use insert"));

/// Words that order something done: such a sentence is for the advisor's actions first.
static ORDERS: LazyLock<BTreeSet<String>> = LazyLock::new(|| set("احذف امسح شيل وسع غير رتب اعمل سو سوي ضيف أضف اضف حط خل اجمع احسب اخف أظهر اظهر make add delete"));

/// Latin letters for the Arabic consonants, to read «tajmeed» as «تجميد».
fn skeleton(word: &str) -> String {
    let mut out = String::new();
    if is_latin(word) {
        let mut latin = String::new();
        for c in word.chars() {
            match c {
                '2' | '3' => {}
                '5' => latin.push_str("kh"),
                '6' => latin.push('t'),
                '7' => latin.push('h'),
                '8' => latin.push_str("gh"),
                '9' => latin.push('s'),
                _ => latin.push(c),
            }
        }
        let latin = latin.replace("ch", "sh");
        let mut last = None;
        for c in latin.chars() {
            let vowel = "aeiouwy".contains(c);
            if !vowel && last != Some(c) {
                out.push(c);
            }
            last = Some(c);
        }
    } else {
        for c in word.chars() {
            out.push_str(match c {
                'ب' => "b",
                'ت' | 'ط' => "t",
                'ث' => "th",
                'ج' => "j",
                'ح' | 'ه' => "h",
                'خ' => "kh",
                'د' | 'ذ' | 'ض' => "d",
                'ر' => "r",
                'ز' | 'ظ' => "z",
                'س' | 'ص' => "s",
                'ش' => "sh",
                'غ' => "gh",
                'ف' => "f",
                'ق' => "q",
                'ك' => "k",
                'ل' => "l",
                'م' => "m",
                'ن' => "n",
                _ => "",
            });
        }
    }
    out
}

/// How alike a said word and a word of a tool's name are, 0 to 1.
fn similar(said: &str, name: &str) -> f64 {
    if said == name {
        return 1.0;
    }
    let short = said.chars().count().min(name.chars().count());
    // Arabic words of four letters are often different words one letter apart («ريال», «رياض»).
    if short >= if is_latin(said) { 4 } else { 5 } && distance(said, name, 1) <= 1 {
        return 0.8;
    }
    if short >= 7 && distance(said, name, 2) <= 2 {
        return 0.75;
    }
    if is_latin(said) {
        let (a, b) = (skeleton(said), skeleton(name));
        let digits = has_arabizi_digit(said);
        let least = if digits || (!is_latin(name) && short >= 4) { 2 } else { 3 };
        if a == b && a.len() >= least && (!is_latin(name) || digits || short >= 4) {
            return 0.7;
        }
    }
    0.0
}

/// The score of a name for what was said, and whether every word on both sides matched.
fn score(said: &[String], name: &[String]) -> (f64, bool) {
    if said.is_empty() || name.is_empty() {
        return (0.0, false);
    }
    if said == name {
        return (1.0 + 0.02 * name.len() as f64, true);
    }
    let (joined_said, joined_name) = (said.concat(), name.concat());
    if joined_said == joined_name {
        return (1.0, true);
    }
    let mut used = vec![false; said.len()];
    let (mut got, mut count) = (0.0, 0);
    for word in name {
        let mut best = (0.0, None);
        for (i, other) in said.iter().enumerate() {
            if !used[i] {
                let x = similar(other, word);
                if x > best.0 {
                    best = (x, Some(i));
                }
            }
        }
        if let Some(i) = best.1 {
            used[i] = true;
            got += best.0;
            count += 1;
        }
    }
    let (of_name, of_said) = (got / name.len() as f64, got / said.len() as f64);
    let value = if of_name >= 0.5 { 0.55 * of_name + 0.45 * of_said } else { 0.0 };
    if joined_name.chars().count() >= 6 && distance(&joined_said, &joined_name, 1) <= 1 && value < 0.9 {
        return (0.9, true);
    }
    (value, count == name.len() && count == said.len())
}

struct Hit {
    tool: &'static Entry,
    score: f64,
    full: bool,
}

/// Every tool that fits the sentence at all, best first, and whether it asked where something is.
fn rank(sentence: &str, memory: &BTreeMap<String, u32>) -> (Vec<Hit>, bool, Vec<String>) {
    let raw = words(sentence);
    let marked = raw.iter().any(|w| MARKERS.contains(w));
    let said: Vec<String> =
        raw.iter().filter(|w| !MARKERS.contains(*w) && !FILLERS.contains(*w) && !(marked && HOW_VERBS.contains(*w))).cloned().collect();
    let mut hits: Vec<Hit> = TOOLS
        .iter()
        .filter_map(|tool| {
            // A name may hold a filler or a marker («فتح ملف», «text to columns»): both readings count.
            let (mut value, full) = tool
                .phrases
                .iter()
                .flat_map(|p| {
                    let plain: Vec<String> = p.iter().filter(|w| !FILLERS.contains(*w)).cloned().collect();
                    [score(&said, &plain), score(&raw, p)]
                })
                .fold((0.0, false), |best, x| if x.0 > best.0 || (x.0 == best.0 && x.1) { x } else { best });
            if memory.contains_key(&said_key(sentence, &id(tool))) {
                value += 0.5;
            }
            (value > 0.0).then_some(Hit { tool, score: value, full })
        })
        .collect();
    // Stable: equal scores keep the index's order, the common tools first.
    hits.sort_by(|a, b| b.score.total_cmp(&a.score));
    (hits, marked, said)
}

fn id(tool: &Entry) -> String {
    format!("tool:{}", tool.name_en)
}

fn described(tool: &Entry) -> Tool {
    let tab = |lang: Language| match tool.tab {
        "File" => lang.tr("File").to_string(),
        "Title" => String::new(),
        tab => lang.tr_tab(tab).to_string(),
    };
    let path = |arrow: &str, lang: Language, group: &str, name: &str| {
        let mut parts = vec![tab(lang)];
        if tool.tab != "File" {
            parts.push(group.to_string());
        }
        parts.push(name.to_string());
        parts.retain(|p| !p.is_empty());
        parts.join(arrow)
    };
    Tool {
        id: id(tool),
        name: L::new(tool.name_ar, tool.name_en),
        path: L::new(path(" ← ", Language::Ar, tool.group_ar, tool.name_ar), path(" → ", Language::En, tool.group_en, tool.name_en)),
    }
}

/// Offered when nothing in the sentence is like any tool.
const COMMON: [&str; 3] = ["Filter", "Format as Table", "Borders"];

pub(super) fn find(sentence: &str, strict: bool, memory: &BTreeMap<String, u32>) -> Option<Found> {
    let (hits, marked, said) = rank(sentence, memory);
    let best = hits.first();
    let sure = best.is_some_and(|h| h.score >= 0.6);
    if strict {
        let named = best.is_some_and(|h| h.full && h.score >= 0.7);
        let ordered = !marked && said.iter().any(|w| ORDERS.contains(w));
        if !(sure && (marked || (named && !ordered))) {
            return None;
        }
    }
    let opened = best.filter(|_| sure).map(|h| described(h.tool));
    let floor = if opened.is_some() { 0.5 } else { 0.35 };
    let mut others: Vec<Tool> = hits.iter().skip(usize::from(opened.is_some())).filter(|h| h.score >= floor).take(3).map(|h| described(h.tool)).collect();
    if opened.is_none() {
        for name in COMMON {
            if others.len() < 3
                && let Some(tool) = TOOLS.iter().find(|t| t.name_en == name)
                && !others.iter().any(|o| o.id == id(tool))
            {
                others.push(described(tool));
            }
        }
    }
    Some(Found { opened, others, note: None })
}

/// The tool of that English name, to be opened.
pub(super) fn named(name: &str) -> Option<Found> {
    let tool = TOOLS.iter().find(|t| t.name_en == name)?;
    Some(Found { opened: Some(described(tool)), others: Vec::new(), note: None })
}

/// Shows where the tool is and opens it; says what it did.
pub(super) fn open(app: &mut SheetApp, tool_id: &str) -> Option<L> {
    let tool = TOOLS.iter().find(|t| id(t) == tool_id)?;
    let (kind, arg) = tool.open.split_once(':').unwrap_or((tool.open, ""));
    match kind {
        "B" => {
            if let Some(page) = crate::backstage::Page::parse(arg) {
                app.open_backstage(page);
            }
            return Some(L::new("فتحتها لك.", "I opened it for you."));
        }
        "N" => return Some(L::new(format!("زرها أعلى النافذة، أو اضغط {arg}."), format!("Its button is at the top of the window, or press {arg}."))),
        _ => {}
    }
    // A contextual tab is there only while its object is selected.
    if matches!(tool.tab, "Table Design" | "Chart Design") && !crate::ribbon::contextual_tabs(app).contains(&tool.tab) {
        return Some(if tool.tab == "Table Design" {
            L::new("تظهر لما تقف داخل جدول. حدد خلية في الجدول وأعد الطلب.", "It appears when you are inside a table: select a cell of it and ask again.")
        } else {
            L::new("تظهر لما تحدد المخطط. اضغط على المخطط وأعد الطلب.", "It appears when a chart is selected: click the chart and ask again.")
        });
    }
    if !tool.anchor.is_empty() {
        app.ui.ribbon_tab = tool.tab.to_string();
        app.ui.ribbon_collapsed = false;
        let ctx_open = kind == "P";
        app.tool_spot = Some(Spot { anchor: tool.anchor.to_string(), open: ctx_open, ..Spot::default() });
    }
    Some(match (kind, arg) {
        ("D", dialog) => {
            app.open_dialog(dialog, if tool.name_en == "Replace" { json!({"replace": true}) } else { json!({}) });
            L::new("فتحت لك نافذتها.", "I opened its window.")
        }
        ("C", "data.filter") if app.session.active().and_then(|d| d.wb.active()).is_some_and(|s| s.autofilter.is_some()) => {
            L::new("الفلتر شغّال من قبل؛ أشرت لك على زره.", "The filter is already on; I pointed at its button.")
        }
        ("C", command) => {
            app.run_or_alert(command, json!({}));
            if command == "data.filter" {
                L::new("شغّلت لك الفلتر وأشرت على زره.", "I turned the filter on and pointed at its button.")
            } else {
                L::new("نفّذتها لك.", "Done.")
            }
        }
        ("P", _) => L::new("فتحت لك قائمتها.", "I opened its list."),
        _ => L::new("أشرت لك على زرها.", "I pointed at its button."),
    })
}

/// Puts the pointer where the ribbon reads it, at the start of a frame.
pub fn hand_over(app: &mut SheetApp, ctx: &egui::Context) {
    if let Some(spot) = app.tool_spot.take() {
        ctx.data_mut(|d| d.insert_temp(spot_id(), spot));
    }
}
