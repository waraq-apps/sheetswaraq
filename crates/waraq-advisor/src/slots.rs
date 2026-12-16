//! The details a sentence already gives (a size, a column, a direction), so they are not asked.

use crate::normalize::{fold, stem, tokens};

/// A column the app can offer: its key in commands ("B") and the name the user knows it by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub key: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slots {
    /// The sentence's words, folded and stemmed.
    pub words: Vec<String>,
    /// The first number written.
    pub number: Option<f64>,
    /// Every number written, in order.
    pub numbers: Vec<f64>,
    /// A colour named («بالأحمر», "green") as "#RRGGBB".
    pub color: Option<&'static str>,
    /// Text given in quotes.
    pub quoted: Option<String>,
    /// The keys of the columns named, in the order they appear.
    pub columns: Vec<String>,
    /// A file size ("2 ميجا", "500KB") in bytes.
    pub size_bytes: Option<u64>,
    /// Largest or newest first (`true`), or smallest or oldest first (`false`).
    pub descending: Option<bool>,
    /// The key of the column named by its header or as "column B".
    pub column: Option<String>,
}

/// The colours a sentence or an answer may name.
pub const COLORS: [(&str, &str, &str, [&str; 4]); 6] = [
    ("#FFC7CE", "أحمر", "Red", ["احمر", "حمرا", "حمراء", "red"]),
    ("#C6EFCE", "أخضر", "Green", ["اخضر", "خضرا", "خضراء", "green"]),
    ("#FFEB9C", "أصفر", "Yellow", ["اصفر", "صفرا", "صفراء", "yellow"]),
    ("#BDD7EE", "أزرق", "Blue", ["ازرق", "زرقا", "زرقاء", "blue"]),
    ("#F8CBAD", "برتقالي", "Orange", ["برتقالي", "برتقاليه", "orange", "برتقال"]),
    ("#D9D9D9", "رمادي", "Grey", ["رمادي", "رماديه", "grey", "gray"]),
];

fn quoted(sentence: &str) -> Option<String> {
    for (open, close) in [('«', '»'), ('“', '”'), ('"', '"'), ('\'', '\'')] {
        if let Some((_, rest)) = sentence.split_once(open)
            && let Some((inner, _)) = rest.split_once(close)
            && !inner.trim().is_empty()
        {
            return Some(inner.trim().to_string());
        }
    }
    None
}

const DESCENDING: [&str; 9] = ["تنازلي", "تنازليا", "اكبر", "اعلي", "احدث", "descending", "newest", "largest", "highest"];
const ASCENDING: [&str; 9] = ["تصاعدي", "تصاعديا", "اصغر", "اقل", "اقدم", "ascending", "oldest", "smallest", "lowest"];

fn unit(word: &str) -> Option<u64> {
    match word {
        "kb" | "k" | "كيلو" | "كيلوبايت" | "kilobytes" => Some(1024),
        "mb" | "m" | "ميجا" | "ميغا" | "ميقا" | "ميجابايت" | "ميغابايت" | "megabytes" | "meg" => Some(1024 * 1024),
        "gb" | "g" | "جيجا" | "قيقا" | "غيغا" | "جيجابايت" => Some(1024 * 1024 * 1024),
        _ => None,
    }
}

impl Slots {
    pub fn read(sentence: &str, columns: &[Column]) -> Slots {
        let folded = fold(sentence);
        let raw: Vec<&str> = folded.split(' ').collect();
        let words = tokens(sentence);
        let has = |list: &[&str]| words.iter().any(|w| list.iter().any(|x| stem(x) == *w));
        let numbers: Vec<f64> = raw.iter().filter_map(|w| w.parse::<f64>().ok()).filter(|n| n.is_finite()).collect();
        let number = numbers.first().copied();
        let color = COLORS.iter().find(|c| has(&c.3)).map(|c| c.0);
        let size_bytes = raw.windows(2).find_map(|w| {
            let n: f64 = w.first()?.parse().ok()?;
            let bytes = n * unit(w.get(1)?)? as f64;
            (bytes.is_finite() && bytes > 0.0).then_some(bytes as u64)
        });
        let descending = if has(&DESCENDING) {
            Some(true)
        } else if has(&ASCENDING) {
            Some(false)
        } else {
            None
        };
        let named = columns_named(&words, columns);
        Slots { number, numbers, color, quoted: quoted(sentence), columns: named, size_bytes, descending, column: column_named(&raw, &words, columns), words }
    }
}

/// Every column whose header's words are all in the sentence, in the order they are said.
fn columns_named(words: &[String], columns: &[Column]) -> Vec<String> {
    let mut found: Vec<(usize, &Column)> = columns
        .iter()
        .filter_map(|c| {
            let name = tokens(&c.name);
            if name.is_empty() || !name.iter().all(|n| words.contains(n)) {
                return None;
            }
            words.iter().position(|w| name.first() == Some(w)).map(|at| (at, c))
        })
        .collect();
    found.sort_by_key(|(at, _)| *at);
    found.into_iter().map(|(_, c)| c.key.clone()).collect()
}

fn column_named(raw: &[&str], words: &[String], columns: &[Column]) -> Option<String> {
    // "column C" / «العمود C»
    let by_letter = raw.windows(2).find_map(|w| {
        let (label, key) = (stem(w.first()?), w.get(1)?);
        (label == "عمود" || label == "column").then(|| columns.iter().find(|c| c.key.eq_ignore_ascii_case(key))).flatten()
    });
    if let Some(c) = by_letter {
        return Some(c.key.clone());
    }
    // The header whose words are all in the sentence; the longest such header wins.
    columns
        .iter()
        .map(|c| (c, tokens(&c.name)))
        .filter(|(_, name)| !name.is_empty() && name.iter().all(|n| words.contains(n)))
        .max_by_key(|(_, name)| name.len())
        .map(|(c, _)| c.key.clone())
}
