//! Which of the app's actions a sentence asks for, by phrases and keywords. No model.

use crate::normalize::{close, tokens};
use crate::text::{L, Lang};

/// One thing the app can do, as the catalogue declares it.
#[derive(Clone, Copy, Debug)]
pub struct ActionDef {
    pub id: &'static str,
    pub title_ar: &'static str,
    pub title_en: &'static str,
    /// Ways of asking for it, in either language. A whole phrase found in the sentence counts most.
    pub phrases: &'static [&'static str],
    /// Words that support the action without asking for it by themselves.
    pub keywords: &'static [&'static str],
}

impl ActionDef {
    pub fn title(&self) -> L {
        L::new(self.title_ar, self.title_en)
    }

    pub fn name(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Ar => self.title_ar,
            Lang::En => self.title_en,
        }
    }
}

/// An action and how well the sentence fits it.
#[derive(Clone, Copy, Debug)]
pub struct Match {
    pub action: &'static ActionDef,
    pub score: f32,
}

/// Below this a sentence asks for nothing in particular.
const ENOUGH: f32 = 1.0;

/// The weight of `word` in the sentence: 1 as written, less with a typo, 0 when it is not there.
fn found(word: &str, sentence: &[String]) -> f32 {
    if sentence.iter().any(|w| w == word) {
        1.0
    } else if sentence.iter().any(|w| close(w, word)) {
        0.8
    } else {
        0.0
    }
}

fn phrase_score(phrase: &str, sentence: &[String]) -> f32 {
    let words = tokens(phrase);
    let n = words.len() as f32;
    let hits: Vec<f32> = words.iter().map(|w| found(w, sentence)).filter(|h| *h > 0.0).collect();
    let sum: f32 = hits.iter().sum();
    if words.is_empty() || hits.is_empty() {
        0.0
    } else if hits.len() == words.len() {
        // A longer phrase says more than a single word.
        (2.0 * n + 1.0) * sum / n
    } else if hits.len() >= 2 {
        sum * sum / n
    } else {
        0.0
    }
}

fn score(action: &ActionDef, sentence: &[String]) -> f32 {
    let best = action.phrases.iter().map(|p| phrase_score(p, sentence)).fold(0.0, f32::max);
    let support: f32 = action.keywords.iter().flat_map(|k| tokens(k)).map(|k| found(&k, sentence) * 0.6).sum();
    best + support
}

/// The actions the sentence asks for, the best first. Empty when none fits.
pub fn rank(catalogue: &'static [ActionDef], sentence: &str) -> Vec<Match> {
    let words = tokens(sentence);
    let mut out: Vec<Match> = catalogue.iter().map(|action| Match { action, score: score(action, &words) }).filter(|m| m.score >= ENOUGH).collect();
    out.sort_by(|a, b| b.score.total_cmp(&a.score));
    out
}
