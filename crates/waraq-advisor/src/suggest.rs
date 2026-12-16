//! Suggestions while the sentence is being typed: the tools and actions it is heading for, their
//! relatives, and names that sound like it. Offline and quick enough to run on each pause.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::matcher::Catalogue;
use crate::normalize::{distance, fold, skeleton, stem};
use crate::text::L;

/// The most that is ever listed.
pub const LIMIT: usize = 8;
/// How many of those may be related items rather than matches.
const RELATED: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Tool,
    Action,
}

/// Something that can be suggested.
#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub name: L,
    /// Where it lives in the menus, or who does it.
    pub place: L,
    pub kind: Kind,
    /// Ways of asking for it.
    pub phrases: Vec<String>,
    /// Ids that go with it.
    pub related: Vec<String>,
    /// Items of one family (a ribbon group) are related too.
    pub family: String,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Section {
    Tools,
    Actions,
    Related,
}

#[derive(Clone, Debug)]
pub struct Hint {
    pub id: String,
    pub name: L,
    pub place: L,
    pub section: Section,
}

/// The actions of a catalogue as suggestions. Ones that are only planned are left out.
pub fn actions(catalogue: &Catalogue, by_advisor: &L) -> Vec<Item> {
    catalogue
        .actions
        .iter()
        .filter(|a| !a.planned)
        .map(|a| Item {
            id: a.id.clone(),
            name: a.title.clone(),
            place: by_advisor.clone(),
            kind: Kind::Action,
            phrases: [a.title.ar.clone(), a.title.en.clone()].into_iter().chain(a.ar.iter().cloned()).chain(a.en.iter().cloned()).collect(),
            related: Vec::new(),
            family: String::new(),
        })
        .collect()
}

/// Words that say "I want", "where is" and the like.
const FILLERS: &str = "ابي ابغي ابغا اريد عايز عاوز بغيت ودي ممكن لو سمحت لي ليي هو هي في من على عن حق حقه حقت مال مالت مالته ماله تبع شنو ايش وش اللي هذا هذي وين فين اين وينه سو سوي اسوي كيف شلون please pls plz the a an is me to of for my where want need how do i add tool button";

fn bare(word: &str) -> String {
    let mut w = word.to_string();
    loop {
        let shorter = stem(&w);
        if shorter == w {
            return w;
        }
        w = shorter;
    }
}

/// The words of a text, folded and stemmed. Arabic typed in Latin letters keeps its digits.
fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for token in text.to_lowercase().split(|c: char| c.is_whitespace() || "،,.؟?!:؛;«»\"'()[]/\\_-".contains(c)) {
        let arabizi = token.chars().any(|c| c.is_ascii_lowercase()) && token.chars().any(|c| ('2'..='9').contains(&c));
        if arabizi && token.chars().all(char::is_alphanumeric) {
            out.push(token.to_string());
        } else {
            out.extend(fold(token).split_whitespace().map(bare));
        }
    }
    out
}

/// How well a typed word points at a known one, 0 to 1. A word still being typed counts.
fn alike(said: &str, sound: &str, name: &str, name_sound: &str) -> f32 {
    if said == name {
        return 1.0;
    }
    let (said_len, name_len) = (said.chars().count(), name.chars().count());
    if name.starts_with(said) && said_len >= 2 {
        return 0.75 + 0.2 * said_len as f32 / name_len as f32;
    }
    if said_len >= 4 && name_len >= 4 {
        if distance(said, name, 1) <= 1 {
            return 0.7;
        }
        // A slip in a word not yet finished.
        let head: String = name.chars().take(said_len).collect();
        if name_len > said_len && distance(said, &head, 1) <= 1 {
            return 0.55;
        }
    }
    if sound.len() >= 2 && sound == name_sound && said.is_ascii() {
        return 0.65;
    }
    0.0
}

pub struct Index {
    items: Vec<Item>,
    /// Every word of every phrase, once, with its consonant sounds.
    vocabulary: Vec<(String, String)>,
    /// Each item's phrases as places in the vocabulary.
    phrases: Vec<Vec<Vec<u32>>>,
    /// Words that mean the same.
    synonyms: HashMap<String, Vec<String>>,
}

impl Index {
    pub fn new(items: Vec<Item>) -> Index {
        let mut vocabulary = Vec::new();
        let mut known: HashMap<String, u32> = HashMap::new();
        let phrases = items
            .iter()
            .map(|item| {
                item.phrases
                    .iter()
                    .map(|p| {
                        words(p)
                            .into_iter()
                            .map(|w| {
                                *known.entry(w.clone()).or_insert_with(|| {
                                    vocabulary.push((w.clone(), skeleton(&w)));
                                    u32::try_from(vocabulary.len() - 1).unwrap_or(u32::MAX)
                                })
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();
        let lexicon: Value = serde_json::from_str(include_str!("lexicon.json")).unwrap_or_default();
        let mut synonyms: HashMap<String, Vec<String>> = HashMap::new();
        for group in lexicon["synonyms"].as_array().into_iter().flatten() {
            let group: Vec<String> = group.as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(words).collect();
            for word in &group {
                synonyms.entry(word.clone()).or_default().extend(group.iter().filter(|w| *w != word).cloned());
            }
        }
        Index { items, vocabulary, phrases, synonyms }
    }

    /// Up to `limit` suggestions for what has been typed so far: matches first, then relatives.
    pub fn suggest(&self, typed: &str, limit: usize) -> Vec<Hint> {
        let mut said = words(typed);
        let meaningful: Vec<String> = said.iter().filter(|w| !FILLERS.split_whitespace().any(|f| bare(&fold(f)) == **w)).cloned().collect();
        if !meaningful.is_empty() {
            said = meaningful;
        }
        said.truncate(8);
        if said.iter().map(|w| w.chars().count()).sum::<usize>() < 2 {
            return Vec::new();
        }
        // For each typed word, how well every known word fits it.
        let fits: Vec<HashMap<u32, f32>> = said
            .iter()
            .map(|word| {
                let sound = skeleton(word);
                let same = self.synonyms.get(word);
                let mut fit = HashMap::new();
                for (i, (name, name_sound)) in self.vocabulary.iter().enumerate() {
                    let mut x = alike(word, &sound, name, name_sound);
                    if x < 0.85 && same.is_some_and(|s| s.contains(name)) {
                        x = 0.85;
                    }
                    if x > 0.0 {
                        fit.insert(u32::try_from(i).unwrap_or(u32::MAX), x);
                    }
                }
                fit
            })
            .collect();
        let mut ranked: Vec<(f32, usize)> = self
            .phrases
            .iter()
            .enumerate()
            .filter_map(|(at, phrases)| {
                let score = phrases
                    .iter()
                    .enumerate()
                    .map(|(n, phrase)| {
                        let mut got = 0.0;
                        for fit in &fits {
                            got += phrase.iter().filter_map(|w| fit.get(w)).copied().fold(0.0, f32::max);
                        }
                        let of_said = got / fits.len() as f32;
                        // A short name that was said whole beats a long sentence holding it; the
                        // first phrases are the item's own name.
                        let of_name = (fits.len() as f32 / phrase.len().max(1) as f32).min(1.0);
                        of_said * (0.8 + 0.2 * of_name) + if n < 2 { 0.02 } else { 0.0 }
                    })
                    .fold(0.0, f32::max);
                (score >= 0.45).then_some((score, at))
            })
            .collect();
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        self.arrange(&ranked, limit)
    }

    fn arrange(&self, ranked: &[(f32, usize)], limit: usize) -> Vec<Hint> {
        let Some(&(_, first)) = ranked.first() else { return Vec::new() };
        // Relatives are a matter of the menus: take them from the best tool.
        let top = ranked.iter().find(|(_, at)| self.items[*at].kind == Kind::Tool).map_or(first, |(_, at)| *at);
        let top = &self.items[top];
        // Relatives of the best match: the ones it names, then its family.
        let named = top.related.iter().filter_map(|id| self.items.iter().position(|i| &i.id == id));
        let family = self.items.iter().enumerate().filter(|(_, i)| !top.family.is_empty() && i.family == top.family).map(|(at, _)| at);
        let relatives: Vec<usize> = named.chain(family).collect();
        let room = RELATED.min(relatives.len()).min(limit / 2);
        let mut seen = HashSet::new();
        let mut names = HashSet::new();
        let mut out: Vec<Hint> = Vec::new();
        let mut counts = [0usize; 2];
        let mut add = |at: usize, section: Section, out: &mut Vec<Hint>| {
            let item = &self.items[at];
            if !names.insert((item.kind == Kind::Tool, item.name.ar.clone())) || !seen.insert(at) {
                return false;
            }
            out.push(Hint { id: item.id.clone(), name: item.name.clone(), place: item.place.clone(), section });
            true
        };
        // Tools and actions share what is left; neither takes more than it needs to leave the other two places.
        let matches = limit - room;
        let kind_of = |at: usize| usize::from(self.items[at].kind == Kind::Action);
        let waiting = |kind: usize| ranked.iter().filter(|(_, at)| kind_of(*at) == kind).count();
        let caps = [matches - waiting(1).min(2), matches - waiting(0).min(2)];
        for &(_, at) in ranked {
            let kind = kind_of(at);
            if out.len() == matches {
                break;
            }
            if counts[kind] < caps[kind] && add(at, if kind == 0 { Section::Tools } else { Section::Actions }, &mut out) {
                counts[kind] += 1;
            }
        }
        for at in relatives {
            if out.len() == limit {
                break;
            }
            add(at, Section::Related, &mut out);
        }
        out.sort_by_key(|h| h.section);
        out
    }
}

/// The list under the box: what it shows and which line the arrows are on.
#[derive(Debug, Default)]
pub struct Typing {
    pub hints: Vec<Hint>,
    pub picked: Option<usize>,
    seen: String,
    since: f64,
    listed: String,
}

/// The pause after a keystroke before the list is made again, in seconds.
const PAUSE: f64 = 0.15;

impl Typing {
    /// Follows what is in the box at time `now`. Returns how long to wait before calling again,
    /// while a new list is due.
    pub fn follow(&mut self, input: &str, now: f64, index: Option<&Index>) -> Option<f64> {
        if input != self.seen {
            self.seen = input.to_string();
            self.since = now;
            self.picked = None;
            if input.trim().is_empty() {
                self.hints.clear();
                self.listed = input.to_string();
            }
        }
        if self.listed == self.seen {
            return None;
        }
        let left = PAUSE - (now - self.since);
        if left > 0.001 {
            return Some(left);
        }
        self.listed.clone_from(&self.seen);
        self.picked = None;
        self.hints = index.map(|i| i.suggest(&self.seen, LIMIT)).unwrap_or_default();
        None
    }

    /// Puts the list away until the text changes.
    pub fn close(&mut self) {
        self.hints.clear();
        self.picked = None;
        self.listed.clone_from(&self.seen);
    }

    /// Up or down one line, around the ends.
    pub fn step(&mut self, down: bool) {
        let n = self.hints.len();
        if n == 0 {
            return;
        }
        self.picked = Some(match self.picked {
            None if down => 0,
            None => n - 1,
            Some(at) if down => (at + 1) % n,
            Some(at) => (at + n - 1) % n,
        });
    }
}
