//! Which of the app's actions a sentence asks for. No model: ways of asking from the catalogue,
//! groups of words that mean the same, spelling slips, and a few rules over meanings.
//! The reference implementation is `tools/advisor/score.py`; the two must agree.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::Value;

use crate::normalize::{distance, fold, stem};
use crate::text::{L, Lang};

/// Words that mean the same, words that carry little, and verbs that are each other's opposite.
const LEXICON: &str = include_str!("lexicon.json");

/// Below this a sentence asks for nothing in particular.
const ENOUGH: f32 = 0.45;
/// An action runs straight to its options only when it fits well and leads the next one clearly;
/// anything less is put to the user, so a miss is never what gets proposed.
const SURE: f32 = 1.0;
const LEAD: f32 = 0.24;
/// What the user picked for this very sentence last time.
const SAID: f32 = 1.0;

/// One thing the app can do, as the catalogue declares it.
#[derive(Clone, Debug, Default)]
pub struct ActionDef {
    pub id: String,
    pub title: L,
    /// Ways of asking for it.
    pub ar: Vec<String>,
    pub en: Vec<String>,
    /// Words that support the action without asking for it by themselves.
    pub kw: Vec<String>,
    /// Kinds of data ("number", "date", "text") that make it more likely.
    pub context: Vec<String>,
    /// Meanings that together ask for it: each entry's words must all be in the sentence.
    pub all: Vec<String>,
    /// The app has no command for it yet: it is explained, not run.
    pub planned: bool,
    /// One of the everyday actions.
    pub core: bool,
    /// What it does, for the app (or the guide's steps).
    pub run: Value,
}

impl ActionDef {
    pub fn name(&self, lang: Lang) -> &str {
        self.title.get(lang)
    }

    /// The steps to do it by hand, for an action the app only explains.
    pub fn guide(&self) -> Option<Vec<L>> {
        let guide = self.run.get("guide")?;
        let lines = |key: &str| strings(guide.get(key));
        let (ar, en) = (lines("ar"), lines("en"));
        Some((0..ar.len().max(en.len())).map(|i| L::new(ar.get(i).cloned().unwrap_or_default(), en.get(i).cloned().unwrap_or_default())).collect())
    }
}

/// An action and how well the sentence fits it.
#[derive(Clone, Copy, Debug)]
pub struct Match {
    pub action: &'static ActionDef,
    pub score: f32,
}

/// The matches to ask about: the best one when it is clearly ahead, otherwise the best few.
pub fn contenders(ranked: &[Match]) -> Vec<Match> {
    let Some(best) = ranked.first() else { return Vec::new() };
    if best.score >= SURE && ranked.get(1).is_none_or(|second| best.score - second.score >= LEAD) {
        return vec![*best];
    }
    ranked.iter().copied().take(crate::suggest::LIMIT).collect()
}

/// The key under which the memory keeps a pick made for one sentence.
pub fn said_key(sentence: &str, action: &str) -> String {
    format!("said:{}\n{action}", sentence.trim().to_lowercase())
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

#[derive(Debug, Default)]
struct Lexicon {
    fillers: HashSet<String>,
    synonyms: HashMap<String, String>,
    weak: HashSet<String>,
    opposites: Vec<(String, String)>,
}

impl Lexicon {
    fn load() -> Lexicon {
        let json: Value = serde_json::from_str(LEXICON).unwrap_or_default();
        let mut lex = Lexicon { fillers: strings(json.get("fillers")).iter().map(|w| fold(w)).collect(), ..Lexicon::default() };
        for group in json["synonyms"].as_array().into_iter().flatten() {
            let group = strings(Some(group));
            let Some(head) = group.first().map(|w| stem(&fold(w))) else { continue };
            for word in &group {
                lex.synonyms.entry(stem(&fold(word))).or_insert_with(|| head.clone());
            }
        }
        lex.weak = strings(json.get("weak")).iter().map(|w| lex.canon(&stem(&fold(w)))).collect();
        lex.opposites = json["opposites"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|pair| {
                let pair = strings(Some(pair));
                Some((lex.canon(&stem(&fold(pair.first()?))), lex.canon(&stem(&fold(pair.get(1)?)))))
            })
            .collect();
        lex
    }

    /// The word that stands for `word`'s group.
    fn canon(&self, word: &str) -> String {
        if let Some(head) = self.synonyms.get(word) {
            return head.clone();
        }
        // An object pronoun or feminine ending on a command ("عدله", "فكها").
        for end in ["ها", "هم", "ه"] {
            if let Some(rest) = word.strip_suffix(end).filter(|r| r.chars().count() >= 2)
                && let Some(head) = self.synonyms.get(rest)
            {
                return head.clone();
            }
        }
        // The joined "with / by" letter ("برقم").
        if word.chars().count() >= 4
            && let Some(head) = word.strip_prefix('ب').and_then(|rest| self.synonyms.get(rest))
        {
            return head.clone();
        }
        word.to_string()
    }

    fn words(&self, text: &str, keep: bool) -> Vec<String> {
        fold(text).split(' ').filter(|w| !w.is_empty() && (keep || !self.fillers.contains(*w))).map(stem).collect()
    }
}

#[derive(Debug)]
struct Phrase {
    action: usize,
    /// The words' group heads, each once.
    meaning: Vec<String>,
    /// The words as written.
    written: Vec<String>,
}

/// An app's actions, ready to be searched.
#[derive(Debug, Default)]
pub struct Catalogue {
    pub actions: Vec<ActionDef>,
    lex: Lexicon,
    phrases: Vec<Phrase>,
    /// In how many actions each meaning appears.
    df: HashMap<String, usize>,
    /// Every word of every way of asking, with its meaning.
    vocab: BTreeMap<String, String>,
    kw: Vec<HashSet<String>>,
    /// The meanings in each action's titles.
    named: Vec<HashSet<String>>,
    /// Each rule's meanings, and whether it settles the matter on its own ("!verb").
    rules: Vec<Vec<(bool, HashSet<String>)>>,
}

fn action(a: &Value) -> Option<ActionDef> {
    let text = |key: &str| a["title"][key].as_str().unwrap_or_default().to_string();
    Some(ActionDef {
        id: a["id"].as_str()?.to_string(),
        title: L::new(text("ar"), text("en")),
        ar: strings(a.get("ar")),
        en: strings(a.get("en")),
        kw: strings(a.get("kw")),
        context: strings(a.get("context")),
        all: strings(a.get("all")),
        planned: a["planned"].as_bool().unwrap_or(false),
        core: a["core"].as_bool().unwrap_or(false),
        run: a.get("run")?.clone(),
    })
}

fn once<T: PartialEq>(items: impl IntoIterator<Item = T>) -> Vec<T> {
    let mut out = Vec::new();
    for item in items {
        if !out.contains(&item) {
            out.push(item);
        }
    }
    out
}

impl Catalogue {
    /// Reads the catalogue file (see `CATALOGUE.md`).
    pub fn parse(json: &str) -> Result<Catalogue, String> {
        let file: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if file["schema"].as_u64() != Some(1) {
            return Err("unknown catalogue schema".into());
        }
        let entries = file["actions"].as_array().ok_or("no actions")?;
        let actions = entries.iter().map(|a| action(a).ok_or_else(|| format!("bad action: {a}"))).collect::<Result<Vec<_>, _>>()?;
        Ok(Catalogue::new(actions))
    }

    pub fn new(actions: Vec<ActionDef>) -> Catalogue {
        let mut c = Catalogue { lex: Lexicon::load(), ..Catalogue::default() };
        for (i, a) in actions.iter().enumerate() {
            let mut mine = HashSet::new();
            for text in a.ar.iter().chain(&a.en).chain([&a.title.ar, &a.title.en]) {
                let written = c.lex.words(text, false);
                for w in &written {
                    let head = c.lex.canon(w);
                    c.vocab.entry(w.clone()).or_insert(head);
                }
                let meaning = once(written.iter().map(|w| c.lex.canon(w)));
                if !meaning.is_empty() {
                    mine.extend(meaning.iter().cloned());
                    c.phrases.push(Phrase { action: i, meaning, written });
                }
            }
            let heads = |lex: &Lexicon, text: &str, keep: bool| -> HashSet<String> { lex.words(text, keep).iter().map(|w| lex.canon(w)).collect() };
            c.rules.push(a.all.iter().map(|rule| (rule.starts_with('!'), heads(&c.lex, rule, true))).collect());
            c.named.push(heads(&c.lex, &a.title.ar, false).into_iter().chain(heads(&c.lex, &a.title.en, false)).collect());
            c.kw.push(a.kw.iter().flat_map(|k| heads(&c.lex, k, false)).collect());
            for head in mine {
                *c.df.entry(head).or_insert(0) += 1;
            }
        }
        c.actions = actions;
        c
    }

    pub fn get(&self, id: &str) -> Option<&ActionDef> {
        self.actions.iter().find(|a| a.id == id)
    }

    /// How much a meaning says about which action is meant.
    fn weight(&self, head: &str) -> f32 {
        let mut v = (1.0 + self.actions.len() as f32 / self.df.get(head).copied().unwrap_or(1) as f32).ln();
        if self.lex.weak.contains(head) {
            v *= 0.7;
        }
        if number(head) {
            v *= 0.2;
        }
        v
    }

    /// The meanings a typed word may have, with how sure.
    fn hits(&self, word: &str) -> Vec<(String, f32)> {
        let mut out: Vec<(String, f32)> = Vec::new();
        let head = self.lex.canon(word);
        if self.df.contains_key(&head) {
            out.push((head, 1.0));
        }
        let length = word.chars().count();
        if !self.vocab.contains_key(word) && length >= 4 && !number(word) {
            let limit = if length >= 7 { 2 } else { 1 };
            for (known, head) in &self.vocab {
                if known.chars().count() < 3 {
                    continue;
                }
                let d = distance(word, known, limit);
                if d > limit {
                    continue;
                }
                let sure = if d <= 1 { 0.85 } else { 0.65 };
                match out.iter_mut().find(|(h, _)| h == head) {
                    Some((_, q)) => *q = q.max(sure),
                    None => out.push((head.clone(), sure)),
                }
            }
        }
        out
    }

    /// Each action's best way of asking, against the typed words.
    fn by_phrase(&self, typed: &[String], hits: &[Vec<(String, f32)>]) -> Vec<f32> {
        let weights: Vec<f32> = typed
            .iter()
            .zip(hits)
            .map(|(word, h)| {
                let surest = h.iter().fold(None::<&(String, f32)>, |best, x| if best.is_none_or(|b| x.1 > b.1) { Some(x) } else { best });
                match surest {
                    Some((head, _)) => self.weight(head),
                    None if number(word) => 0.6,
                    None => 2.5,
                }
            })
            .collect();
        let total: f32 = weights.iter().sum();
        let order: Vec<String> = typed.iter().map(|w| self.lex.canon(w)).collect();
        let mut best = vec![0.0f32; self.actions.len()];
        let mut used = vec![0.0f32; typed.len()];
        for phrase in &self.phrases {
            used.fill(0.0);
            let (mut found, mut of) = (0.0, 0.0);
            for head in &phrase.meaning {
                let (mut q, mut who) = (0.0f32, None);
                for (k, h) in hits.iter().enumerate() {
                    if let Some((_, sure)) = h.iter().find(|(x, _)| x == head)
                        && *sure > q
                    {
                        (q, who) = (*sure, Some(k));
                    }
                }
                let w = self.weight(head);
                found += w * q;
                of += w;
                if let Some(u) = who.and_then(|k| used.get_mut(k)) {
                    *u = u.max(q);
                }
            }
            if found == 0.0 {
                continue;
            }
            let recall = found / of;
            let precision = weights.iter().zip(&used).map(|(w, u)| w * u).sum::<f32>() / total;
            let mut s = if precision + recall > 0.0 { 2.2 * precision * recall / (1.2 * precision + recall) } else { 0.0 };
            s += 0.07 * used.iter().filter(|u| **u > 0.0).count().min(4) as f32;
            if phrase.meaning == order {
                s += 0.15;
            }
            if phrase.written == typed {
                s += 0.1;
            }
            if let Some(b) = best.get_mut(phrase.action) {
                *b = b.max(s);
            }
        }
        best
    }

    /// The actions the sentence asks for, the best first. Empty when none fits.
    /// `kinds` are the kinds of data in hand; `memory` counts what the user chose before.
    pub fn rank(&'static self, sentence: &str, kinds: &[&str], memory: &BTreeMap<String, u32>) -> Vec<Match> {
        let typed = once(self.lex.words(sentence, false));
        if typed.is_empty() {
            return Vec::new();
        }
        let hits: Vec<Vec<(String, f32)>> = typed.iter().map(|w| self.hits(w)).collect();
        let phrase = self.by_phrase(&typed, &hits);
        let have: HashSet<&str> = hits.iter().flatten().map(|(h, _)| h.as_str()).collect();
        // Rules see every word of the sentence, fillers too («بس», «من», «كل»).
        let mut every = HashSet::new();
        for w in self.lex.words(sentence, true) {
            every.insert(self.lex.canon(&w));
            every.extend(self.hits(&w).into_iter().map(|(h, _)| h));
        }
        let mut out = Vec::new();
        for (i, a) in self.actions.iter().enumerate() {
            let mut s = phrase.get(i).copied().unwrap_or(0.0);
            let met = self
                .rules
                .get(i)
                .into_iter()
                .flatten()
                .filter(|(_, r)| !r.is_empty() && r.is_subset(&every))
                .map(|(strong, r)| if *strong { 3 } else { r.len() })
                .max()
                .unwrap_or(0);
            if met > 0 {
                // Two ideas together say far more than one.
                s = s.max(0.42 + 0.2 * met.min(3) as f32) + 0.12 * met as f32;
            }
            if s <= 0.0 {
                continue;
            }
            // The sentence asks to merge; this action splits.
            if let Some(named) = self.named.get(i) {
                for (x, y) in &self.lex.opposites {
                    for (said, other) in [(x, y), (y, x)] {
                        if have.contains(said.as_str()) && !have.contains(other.as_str()) && named.contains(other) && !named.contains(said) {
                            s -= 0.35;
                        }
                    }
                }
            }
            let support = self.kw.get(i).map_or(0, |k| k.iter().filter(|w| have.contains(w.as_str())).count());
            s += 0.05 * support.min(2) as f32;
            if a.context.iter().any(|c| kinds.contains(&c.as_str())) {
                s += 0.04;
            }
            if a.core {
                s += 0.1;
            }
            if a.planned {
                s -= 0.05;
            } else if a.run.get("guide").is_none() {
                s += 0.02;
            }
            // What the user picked before ranks a little higher, never enough to override the words.
            s += memory.get(&a.id).map_or(0.0, |n| (*n as f32 * 0.02).min(0.08));
            if memory.contains_key(&said_key(sentence, &a.id)) {
                s += SAID;
            }
            if s >= ENOUGH {
                out.push(Match { action: a, score: s });
            }
        }
        // A stable sort keeps the catalogue's order between equals.
        out.sort_by(|a, b| b.score.total_cmp(&a.score));
        out
    }
}

fn number(word: &str) -> bool {
    !word.is_empty() && word.chars().any(char::is_numeric) && word.chars().all(|c| c.is_numeric() || c == '.')
}
