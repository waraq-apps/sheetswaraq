//! Understand, ask what is missing, propose, apply, undo.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::matcher::{ActionDef, Catalogue, Match, contenders, said_key};
use crate::slots::{Column, Slots};
use crate::suggest::{Index, LIMIT, Typing};
use crate::text::L;

/// What is known so far about the chosen action, by parameter name.
pub type Answers = BTreeMap<String, Value>;

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub value: Value,
    pub label: L,
}

impl Choice {
    pub fn new(value: impl Into<Value>, label: L) -> Choice {
        Choice { value: value.into(), label }
    }
}

/// What the user may type instead of picking a choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Free {
    Number,
    /// A file size; answered in bytes. A bare number means megabytes.
    Size,
    Text,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub param: String,
    pub text: L,
    pub choices: Vec<Choice>,
    pub free: Option<Free>,
}

/// A few rows of the result.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// One way of doing what was asked.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    pub title: L,
    /// What it will do, or the expected result ("12 rows removed", "about 340 KB").
    pub estimate: L,
    pub preview: Option<Table>,
    /// The app's own description of the work; the advisor only hands it back.
    pub payload: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Applied {
    pub summary: L,
    /// Whether the app can take it back with one click.
    pub undoable: bool,
}

/// A tool of the app's own interface: a button, a menu or a dialog.
#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    pub id: String,
    pub name: L,
    /// Where it lives («الرئيسية ← الخط ← الحدود»).
    pub path: L,
}

/// The tools a sentence may mean.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    /// The one asked for, when it is clear: it is opened at once.
    pub opened: Option<Tool>,
    /// Others it may be, best first.
    pub others: Vec<Tool>,
    /// What opening it did.
    pub note: Option<L>,
}

/// What a sentence about «it» asks for: «غيّر الشارت», «نمط آخر», «غيره».
#[derive(Clone, Debug)]
pub enum Follow {
    Run(&'static ActionDef),
    Open(Found),
    /// Not sure enough: these are offered.
    Unsure(Vec<&'static ActionDef>),
}

/// What an app gives the advisor.
pub trait Host {
    fn catalogue(&self) -> &'static Catalogue;
    /// The kinds of data in hand ("number", "date", "text"): they make some actions likelier.
    fn kinds(&mut self) -> Vec<&'static str> {
        Vec::new()
    }
    /// How often the user chose each action before. Kept on this computer only.
    fn memory(&self) -> BTreeMap<String, u32> {
        BTreeMap::new()
    }
    fn remember(&mut self, _action: &str) {}
    /// The columns of the data in hand, for reading column names out of a sentence.
    fn columns(&mut self) -> Vec<Column> {
        Vec::new()
    }
    /// The answers the sentence already gave for this action.
    fn prefill(&mut self, _action: &ActionDef, _slots: &Slots) -> Answers {
        Answers::new()
    }
    /// The next thing to ask, or `None` when the action can be proposed. An error says why the
    /// action can't run here (no data, a protected sheet).
    fn question(&mut self, action: &ActionDef, answers: &Answers) -> Result<Option<Question>, L>;
    /// Two or three ways of doing it.
    fn proposals(&mut self, action: &ActionDef, answers: &Answers) -> Result<Vec<Proposal>, L>;
    /// What the advisor says above the proposals («وجدت ٣ مدن… كيف تبغاه؟»).
    fn lead(&mut self, _action: &ActionDef, _answers: &Answers) -> Option<L> {
        None
    }
    /// Things worth doing with what is selected, offered as chips.
    fn suggestions(&mut self) -> Vec<&'static ActionDef> {
        ["chart_create", "remove_duplicates", "sort_by_date", "summary_by_group"].iter().filter_map(|id| self.catalogue().get(id)).collect()
    }
    /// What a suggestion may take as said: the column the user is on.
    fn context_slots(&mut self) -> Slots {
        Slots::default()
    }
    /// Grouped example sentences for «ماذا أستطيع أن أفعل؟».
    fn gallery(&mut self) -> Vec<(L, Vec<L>)> {
        Vec::new()
    }
    /// The advisor's own actions that can still be taken back, newest first.
    fn history(&mut self) -> Vec<L> {
        Vec::new()
    }
    /// Takes back entry `index` of [`Host::history`] and everything done after it.
    fn undo_to(&mut self, _index: usize) -> Result<(), L> {
        Ok(())
    }
    /// What is selected, as text: a change of it brings back the suggestions for the selection.
    fn context(&mut self) -> String {
        String::new()
    }
    /// What usually follows an action.
    fn next_steps(&mut self, _action: &ActionDef) -> Vec<&'static ActionDef> {
        Vec::new()
    }
    /// For an action that explains rather than changes: the lines to show.
    fn explain(&mut self, _action: &ActionDef) -> Option<Result<Vec<L>, L>> {
        None
    }
    /// A sentence about the thing in hand or the last one touched, without saying what to make.
    fn follow_up(&mut self, _sentence: &str) -> Option<Follow> {
        None
    }
    /// The tool a sentence asks for. With `strict`, only a sentence that names a tool or asks
    /// where it is (it then goes before the actions); without, the closest ones, never none.
    fn find_tool(&mut self, _sentence: &str, _strict: bool) -> Option<Found> {
        None
    }
    /// Shows the tool in the app's interface and opens it; says what it did.
    fn open_tool(&mut self, _id: &str) -> Option<L> {
        None
    }
    /// What is suggested while a sentence is typed (see [`crate::suggest`]).
    fn index(&mut self) -> Option<&'static Index> {
        None
    }
    fn apply(&mut self, action: &ActionDef, proposal: &Proposal) -> Result<Applied, L>;
    fn undo(&mut self) -> Result<(), L>;
}

#[derive(Clone, Debug, Default)]
pub enum Stage {
    /// Waiting for a sentence.
    #[default]
    Idle,
    /// The sentence fits more than one action.
    Choose(Vec<Match>),
    Ask {
        action: &'static ActionDef,
        question: Question,
    },
    /// Several ways that each write a file: a click on one runs it.
    Options {
        action: &'static ActionDef,
        proposals: Vec<Proposal>,
        lead: Option<L>,
    },
    /// The app has no single command for it: the steps to do it by hand.
    Guide {
        action: &'static ActionDef,
        lines: Vec<L>,
        /// Other things the sentence may mean that can be run.
        near: Vec<Match>,
    },
    Done {
        action: &'static ActionDef,
        /// What could have been run; `selected` is what was.
        proposals: Vec<Proposal>,
        selected: usize,
        applied: Applied,
        undone: bool,
        lead: Option<L>,
        /// What usually follows, offered until the selection moves on from `context`.
        next: Vec<&'static ActionDef>,
        context: String,
    },
    /// Something read out, such as a formula.
    Explain {
        action: &'static ActionDef,
        lines: Vec<L>,
    },
    /// A tool of the interface, asked for by name.
    Tool(Found),
    /// «ماذا أستطيع أن أفعل؟»
    Gallery(Vec<(L, Vec<L>)>),
}

/// Memory key: the first-time introduction has been seen.
pub const INTRO_SEEN: &str = "intro_seen";

/// Sentences that ask what the advisor can do.
const HELP: [&str; 9] = ["ماذا", "وش تقدر", "ايش تقدر", "ماذا تستطيع", "ساعدني", "مساعدة", "وش تسوي انت", "help", "what can you do"];

fn asks_for_help(sentence: &str) -> bool {
    let said = sentence.trim().trim_end_matches(['؟', '?']).to_lowercase();
    HELP.iter().skip(1).any(|h| said == *h) || said.starts_with("ماذا أستطيع")
        || said.starts_with("ماذا تقدر")
        || ["what can i do", "what can you do", "what else can", "what do you do", "help me"].iter().any(|h| said.starts_with(h))
}

/// The conversation so far.
#[derive(Debug, Default)]
pub struct Advisor {
    /// The sentence being typed.
    pub input: String,
    /// The last sentence sent, shown as what the user said.
    pub asked: String,
    /// What is typed in answer to a question.
    pub reply: String,
    pub stage: Stage,
    /// The last thing that went wrong, or that was not understood.
    pub problem: Option<L>,
    /// The suggestions under the box.
    pub typing: Typing,
    answers: Answers,
    slots: Slots,
    matches: Vec<Match>,
}

impl Advisor {
    pub fn new() -> Advisor {
        Advisor::default()
    }

    pub fn reset(&mut self) {
        *self = Advisor::default();
    }

    pub fn answers(&self) -> &Answers {
        &self.answers
    }

    /// Sends `sentence`, as typing it and pressing Enter would.
    pub fn ask(&mut self, sentence: &str, host: &mut dyn Host) {
        self.input = sentence.to_string();
        self.submit(host);
    }

    /// Reads the sentence in [`Advisor::input`].
    pub fn submit(&mut self, host: &mut dyn Host) {
        self.typing = Typing::default();
        let sentence = self.input.trim().to_string();
        self.problem = None;
        self.answers.clear();
        self.stage = Stage::Idle;
        if sentence.is_empty() {
            return;
        }
        self.input.clear();
        host.remember(INTRO_SEEN);
        if asks_for_help(&sentence) {
            self.asked = sentence;
            self.matches.clear();
            self.show_gallery(host);
            return;
        }
        if let Some(follow) = host.follow_up(&sentence) {
            self.asked = sentence;
            self.matches.clear();
            self.slots = host.context_slots();
            match follow {
                Follow::Run(action) => self.begin(action, host),
                Follow::Open(found) => self.show_tool(found, host),
                Follow::Unsure(actions) => self.stage = Stage::Choose(actions.into_iter().take(LIMIT).map(|action| Match { action, score: 0.0 }).collect()),
            }
            return;
        }
        if let Some(found) = host.find_tool(&sentence, true) {
            self.asked = sentence;
            self.matches.clear();
            self.show_tool(found, host);
            return;
        }
        self.slots = Slots::read(&sentence, &host.columns());
        self.matches = host.catalogue().rank(&sentence, &host.kinds(), &host.memory());
        self.asked = sentence;
        let close = contenders(&self.matches);
        match close.as_slice() {
            // Not an action it knows well: a tool it clearly names, else the three closest
            // actions, else the closest tools. There is always an answer.
            [] => match host.find_tool(&self.asked.clone(), false) {
                Some(found) if found.opened.is_some() => self.show_tool(found, host),
                _ if !self.matches.is_empty() => self.stage = Stage::Choose(self.matches.iter().take(LIMIT).copied().collect()),
                Some(found) => self.show_tool(found, host),
                None => {
                    self.problem = Some(L::new(
                        "ما فهمت طلبك. قلها بطريقة ثانية، مثل: لخّص المبيعات حسب المدينة.",
                        "I didn't understand that. Try other words, for example: summarize sales by city.",
                    ));
                }
            },
            [only] => self.begin(only.action, host),
            // Two actions that fit about as well: the user says which.
            _ => self.stage = Stage::Choose(close),
        }
    }

    fn show_tool(&mut self, mut found: Found, host: &mut dyn Host) {
        if let Some(tool) = &found.opened {
            found.note = host.open_tool(&tool.id);
        }
        self.stage = Stage::Tool(found);
    }

    /// One of the tools offered was clicked: it is opened, and remembered for this sentence.
    pub fn open_tool(&mut self, id: &str, host: &mut dyn Host) {
        let Stage::Tool(found) = &self.stage else { return };
        let mut found = found.clone();
        let Some(at) = found.others.iter().position(|t| t.id == id) else {
            // The one already open, asked for again.
            host.open_tool(id);
            return;
        };
        host.remember(&said_key(&self.asked, id));
        let tool = found.others.remove(at);
        if let Some(before) = found.opened.replace(tool) {
            found.others.insert(0, before);
        }
        self.problem = None;
        self.show_tool(found, host);
    }

    /// Starts an action the user picked (from the matches or a suggestion).
    pub fn pick(&mut self, action: &'static ActionDef, host: &mut dyn Host) {
        self.problem = None;
        self.answers.clear();
        host.remember(&action.id);
        // The same sentence next time goes straight to what was picked for it (kept on this computer).
        if !self.matches.is_empty() {
            host.remember(&said_key(&self.asked, &action.id));
        }
        self.begin(action, host);
    }

    /// A suggestion chip: the action by its own name, with nothing read from a sentence.
    pub fn suggest(&mut self, action: &'static ActionDef, host: &mut dyn Host) {
        self.asked = action.title.ar.clone();
        host.remember(INTRO_SEEN);
        self.slots = host.context_slots();
        self.matches.clear();
        self.problem = None;
        self.answers.clear();
        self.begin(action, host);
    }

    /// Runs line `at` of the suggestions.
    pub fn take_hint(&mut self, at: usize, host: &mut dyn Host) {
        let Some(hint) = self.typing.hints.get(at).cloned() else { return };
        let typed = self.input.trim().to_string();
        self.input.clear();
        self.typing = Typing::default();
        self.problem = None;
        self.answers.clear();
        self.stage = Stage::Idle;
        host.remember(INTRO_SEEN);
        // The same words sent whole go straight to what was picked for them.
        host.remember(&said_key(&typed, &hint.id));
        if hint.id.starts_with("tool:") {
            self.asked = typed;
            self.matches.clear();
            let tool = Tool { id: hint.id, name: hint.name, path: hint.place };
            self.show_tool(Found { opened: Some(tool), others: Vec::new(), note: None }, host);
        } else if let Some(action) = host.catalogue().get(&hint.id) {
            host.remember(&action.id);
            self.suggest(action, host);
        }
    }

    /// Opens the gallery of examples.
    pub fn show_gallery(&mut self, host: &mut dyn Host) {
        host.remember(INTRO_SEEN);
        self.problem = None;
        self.stage = Stage::Gallery(host.gallery());
    }

    fn begin(&mut self, action: &'static ActionDef, host: &mut dyn Host) {
        match host.explain(action) {
            Some(Ok(lines)) => {
                self.stage = Stage::Explain { action, lines };
                return;
            }
            Some(Err(why)) => {
                self.stage = Stage::Idle;
                self.problem = Some(why);
                return;
            }
            None => {}
        }
        if let Some(lines) = action.guide() {
            let near = self.matches.iter().filter(|m| m.action.id != action.id && m.action.guide().is_none()).take(3).copied().collect();
            self.stage = Stage::Guide { action, lines, near };
            return;
        }
        self.answers = host.prefill(action, &self.slots);
        self.advance(action, host);
    }

    fn advance(&mut self, action: &'static ActionDef, host: &mut dyn Host) {
        self.reply.clear();
        let problem = match host.question(action, &self.answers) {
            // A question already answered would be asked for ever.
            Ok(Some(question)) if !self.answers.contains_key(&question.param) => {
                self.stage = Stage::Ask { action, question };
                return;
            }
            Ok(_) => match host.proposals(action, &self.answers) {
                Ok(proposals) if !proposals.is_empty() => {
                    let lead = host.lead(action, &self.answers);
                    // Exports each write a file, so which one is the user's to say.
                    if proposals.len() > 1 && proposals[0].payload.get("undoable").and_then(Value::as_bool) == Some(false) {
                        self.stage = Stage::Options { action, proposals, lead };
                    } else {
                        self.execute(action, proposals, 0, lead, host);
                    }
                    return;
                }
                Ok(_) => L::new("ما فيه شيء أسويه على هذي البيانات.", "There is nothing to do on this data."),
                Err(why) => why,
            },
            Err(why) => why,
        };
        self.stage = Stage::Idle;
        self.problem = Some(problem);
    }

    fn execute(&mut self, action: &'static ActionDef, proposals: Vec<Proposal>, selected: usize, lead: Option<L>, host: &mut dyn Host) {
        let Some(proposal) = proposals.get(selected) else { return };
        match host.apply(action, proposal) {
            Ok(applied) => {
                host.remember(&action.id);
                self.problem = None;
                let next = host.next_steps(action);
                let context = host.context();
                self.stage = Stage::Done { action, proposals, selected, applied, undone: false, lead, next, context };
            }
            Err(why) => {
                self.stage = Stage::Idle;
                self.problem = Some(why);
            }
        }
    }

    /// Runs one of the choices offered ([`Stage::Options`]).
    pub fn choose(&mut self, index: usize, host: &mut dyn Host) {
        let Stage::Options { action, proposals, lead } = &self.stage else { return };
        let (action, proposals, lead) = (*action, proposals.clone(), lead.clone());
        self.execute(action, proposals, index, lead, host);
    }

    /// Takes the result back and runs another of the choices instead.
    pub fn swap(&mut self, index: usize, host: &mut dyn Host) {
        let Stage::Done { action, proposals, applied, undone, lead, .. } = &self.stage else { return };
        let (action, proposals, lead) = (*action, proposals.clone(), lead.clone());
        if applied.undoable
            && !*undone
            && let Err(why) = host.undo()
        {
            self.problem = Some(why);
            return;
        }
        self.problem = None;
        self.execute(action, proposals, index, lead, host);
    }

    /// Answers the current question.
    pub fn answer(&mut self, value: Value, host: &mut dyn Host) {
        let Stage::Ask { action, question } = &self.stage else { return };
        let (action, param) = (*action, question.param.clone());
        self.problem = None;
        self.answers.insert(param, value);
        self.advance(action, host);
    }

    /// Answers the current question with what was typed in [`Advisor::reply`].
    pub fn answer_typed(&mut self, host: &mut dyn Host) {
        let Stage::Ask { question, .. } = &self.stage else { return };
        let Some(free) = question.free else { return };
        let typed = self.reply.trim().to_string();
        let slots = Slots::read(&typed, &[]);
        let value = match free {
            Free::Text => (!typed.is_empty()).then(|| Value::from(typed)),
            Free::Number => slots.number.map(Value::from),
            Free::Size => slots.size_bytes.or_else(|| slots.number.filter(|n| *n > 0.0).map(|n| (n * 1024.0 * 1024.0) as u64)).map(Value::from),
        };
        match value {
            Some(v) => self.answer(v, host),
            None => self.problem = Some(L::new("اكتب رقمًا من فضلك.", "Please type a number.")),
        }
    }

    /// Takes the applied proposal back.
    pub fn undo(&mut self, host: &mut dyn Host) {
        let Stage::Done { applied, undone, .. } = &mut self.stage else { return };
        if !applied.undoable || *undone {
            return;
        }
        match host.undo() {
            Ok(()) => *undone = true,
            Err(why) => self.problem = Some(why),
        }
    }

    /// «تراجع» in the history: that action and the ones after it.
    pub fn undo_to(&mut self, index: usize, host: &mut dyn Host) {
        match host.undo_to(index) {
            Ok(()) => {
                self.problem = None;
                // The result on show is the newest action, so it went too.
                if let Stage::Done { applied, undone, .. } = &mut self.stage
                    && applied.undoable
                {
                    *undone = true;
                }
            }
            Err(why) => self.problem = Some(why),
        }
    }

    /// Back to the sentence box.
    pub fn back(&mut self) {
        self.stage = Stage::Idle;
        self.problem = None;
        self.answers.clear();
    }
}
