//! Sentences about «it»: «غيّر الشارت», «اختار نمط آخر», «غيره», «ثاني», «غير اللون». They act on
//! the thing named, else the selected chart, else what the advisor last made, else the table the
//! cursor is in.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use serde_json::json;
use waraq_advisor::{Follow, normalize::fold};

use super::{catalogue, discover, history, tools};
use crate::SheetApp;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Object {
    Chart,
    Table,
}

fn set(list: &str) -> BTreeSet<String> {
    list.split_whitespace().map(|w| tools::bare(&fold(w))).collect()
}

static CHANGE: LazyLock<BTreeSet<String>> = LazyLock::new(|| {
    set("غير اغير أغير غيرو غيره غيرها غيريه بدل بدله بدلها بدلو ابدل حول اختار اختر ختار نقي جرب change switch swap choose pick try")
});
static MORE: LazyLock<BTreeSet<String>> =
    LazyLock::new(|| set("ثاني ثانيه تاني تانيه اخر اخري غيره مختلف مختلفه another other next else different"));
static STYLE: LazyLock<BTreeSet<String>> = LazyLock::new(|| set("نمط انماط ستايل شكل شكله اشكال ديزاين تصميم style look design"));
static TYPE: LazyLock<BTreeSet<String>> = LazyLock::new(|| set("نوع نوعه type"));
static COLOR: LazyLock<BTreeSet<String>> = LazyLock::new(|| set("لون لونه الوان الوانه كلر color colour colors colours"));
static CHART: LazyLock<BTreeSet<String>> =
    LazyLock::new(|| set("مخطط رسم رسمه بياني شارت جارت تشارت چارت جراف قراف غراف chart graph"));
static TABLE: LazyLock<BTreeSet<String>> = LazyLock::new(|| set("جدول تيبل table"));
/// Words that may go with any of the above without changing what is asked.
static NOISE: LazyLock<BTreeSet<String>> = LazyLock::new(|| {
    set("هذا هذي هالشي الشي ذا ذي ده اللي لي ليي ابي ابغي ابغا ودي اريد عايز شوي مب مو لا زين بعد كمان ايضا ماله مالته حقه حقت مال خل خله خليه خليها سو سوي سويه ممكن لو سمحت واحد وحده يالله طيب اوكي it the this that to a an one more please me make for of ok")
});

struct Asked {
    object: Option<Object>,
    aspect: Aspect,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Aspect {
    Type,
    Style,
    Color,
}

fn read(sentence: &str) -> Option<Asked> {
    let words = tools::words(sentence);
    let has = |list: &BTreeSet<String>| words.iter().any(|w| list.contains(w));
    let known = [&CHANGE, &MORE, &STYLE, &TYPE, &COLOR, &CHART, &TABLE, &NOISE];
    if words.is_empty() || !words.iter().all(|w| known.iter().any(|list| list.contains(w))) || !(has(&CHANGE) || has(&MORE)) {
        return None;
    }
    let object = if has(&CHART) {
        Some(Object::Chart)
    } else if has(&TABLE) {
        Some(Object::Table)
    } else {
        None
    };
    let aspect = if has(&COLOR) {
        Aspect::Color
    } else if has(&TYPE) || (object == Some(Object::Chart) && !has(&MORE) && !has(&STYLE)) {
        // «غيّر الشارت»: its type.
        Aspect::Type
    } else {
        Aspect::Style
    };
    Some(Asked { object, aspect })
}

fn tool(name: &str) -> Option<Follow> {
    tools::named(name).map(Follow::Open)
}

fn unsure(app: &SheetApp, ids: &[&str]) -> Follow {
    let mut actions: Vec<_> = ids.iter().filter_map(|id| catalogue::CATALOGUE.get(id)).collect();
    for more in discover::suggestions(&app.session) {
        if actions.len() < 3 && !actions.iter().any(|a| a.id == more.id) {
            actions.push(more);
        }
    }
    Follow::Unsure(actions)
}

pub(super) fn follow_up(app: &mut SheetApp, done: &history::Done, sentence: &str) -> Option<Follow> {
    let asked = read(sentence)?;
    let sheet = app.session.active().and_then(|d| d.wb.active().map(|s| (d, s)))?;
    let (doc, sheet) = sheet;
    let cursor = doc.selection.active;
    let selected = app.selected_chart().filter(|id| sheet.charts.iter().any(|c| c.id == *id));
    let chart = selected.or_else(|| sheet.charts.last().map(|c| c.id));
    let here = sheet.table_at(cursor).map(|t| t.range.start);
    let table = here.or_else(|| sheet.tables.last().map(|t| t.range.start));
    let object = asked.object.or_else(|| {
        if selected.is_some() {
            return Some(Object::Chart);
        }
        match done.last {
            Some(Object::Chart) if chart.is_some() => Some(Object::Chart),
            Some(Object::Table) if table.is_some() => Some(Object::Table),
            _ if here.is_some() => Some(Object::Table),
            _ => chart.map(|_| Object::Chart),
        }
    });
    Some(match object {
        Some(Object::Chart) => {
            let Some(id) = chart else { return Some(unsure(app, &["chart_create", "chart_recommend"])) };
            app.select_object_id(Some(id));
            match asked.aspect {
                Aspect::Type => return tool("Change Chart Type"),
                Aspect::Style => Follow::Run(catalogue::CATALOGUE.get("chart_next_style")?),
                Aspect::Color => Follow::Run(catalogue::CATALOGUE.get("chart_next_color")?),
            }
        }
        Some(Object::Table) => {
            let Some(at) = table else { return Some(unsure(app, &["format_as_table"])) };
            if here.is_none() {
                app.run_or_alert("selection.set", json!({"cell": at.a1()}));
            }
            return tool("Table Styles");
        }
        // Nothing to speak of: the cells.
        None => match asked.aspect {
            Aspect::Color => return tool("Fill Color"),
            Aspect::Style if says_style(sentence) => return tool("Cell Styles"),
            _ => unsure(app, &[]),
        },
    })
}

fn says_style(sentence: &str) -> bool {
    tools::words(sentence).iter().any(|w| STYLE.contains(w))
}
