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
    /// A file size ("2 ميجا", "500KB") in bytes.
    pub size_bytes: Option<u64>,
    /// Largest or newest first (`true`), or smallest or oldest first (`false`).
    pub descending: Option<bool>,
    /// The key of the column named by its header or as "column B".
    pub column: Option<String>,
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
        let number = raw.iter().find_map(|w| w.parse::<f64>().ok()).filter(|n| n.is_finite());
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
        Slots { number, size_bytes, descending, column: column_named(&raw, &words, columns), words }
    }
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
