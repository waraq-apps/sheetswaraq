//! Understand, ask what is missing, propose, apply, undo.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::matcher::{ActionDef, Match, rank};
use crate::slots::{Column, Slots};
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
    pub param: &'static str,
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

/// What an app gives the advisor.
pub trait Host {
    fn actions(&self) -> &'static [ActionDef];
    /// The columns of the data in hand, for reading column names out of a sentence.
    fn columns(&mut self) -> Vec<Column> {
        Vec::new()
    }
    /// The answers the sentence already gave for this action.
    fn prefill(&mut self, _action: &str, _slots: &Slots) -> Answers {
        Answers::new()
    }
    /// The next thing to ask, or `None` when the action can be proposed. An error says why the
    /// action can't run here (no data, a protected sheet).
    fn question(&mut self, action: &str, answers: &Answers) -> Result<Option<Question>, L>;
    /// Two or three ways of doing it.
    fn proposals(&mut self, action: &str, answers: &Answers) -> Result<Vec<Proposal>, L>;
    fn apply(&mut self, action: &str, proposal: &Proposal) -> Result<Applied, L>;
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
    Options {
        action: &'static ActionDef,
        proposals: Vec<Proposal>,
    },
    Done {
        applied: Applied,
        undone: bool,
    },
}

/// The conversation so far.
#[derive(Debug, Default)]
pub struct Advisor {
    /// The sentence being typed.
    pub input: String,
    /// What is typed in answer to a question.
    pub reply: String,
    pub stage: Stage,
    /// The last thing that went wrong, or that was not understood.
    pub problem: Option<L>,
    answers: Answers,
    slots: Slots,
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

    /// Reads the sentence in [`Advisor::input`].
    pub fn submit(&mut self, host: &mut dyn Host) {
        let sentence = self.input.trim().to_string();
        self.problem = None;
        self.answers.clear();
        self.stage = Stage::Idle;
        if sentence.is_empty() {
            return;
        }
        self.slots = Slots::read(&sentence, &host.columns());
        let found = rank(host.actions(), &sentence);
        let Some(best) = found.first().copied() else {
            self.problem = Some(L::new(
                "ما فهمت طلبك. جرّب كلمات مثل: رتّب، صفِّ، جدول، مخطط، أو اختر من القائمة.",
                "I didn't understand that. Try words like sort, filter, table or chart, or pick from the list.",
            ));
            return;
        };
        // Two actions that fit about as well: the user says which.
        let close: Vec<Match> = found.iter().copied().filter(|m| m.score >= best.score * 0.85).take(3).collect();
        if close.len() > 1 {
            self.stage = Stage::Choose(close);
        } else {
            self.begin(best.action, host);
        }
    }

    /// Starts an action the user picked (from the matches or the list).
    pub fn pick(&mut self, action: &'static ActionDef, host: &mut dyn Host) {
        self.problem = None;
        self.answers.clear();
        self.begin(action, host);
    }

    fn begin(&mut self, action: &'static ActionDef, host: &mut dyn Host) {
        self.answers = host.prefill(action.id, &self.slots);
        self.advance(action, host);
    }

    fn advance(&mut self, action: &'static ActionDef, host: &mut dyn Host) {
        self.reply.clear();
        let next = match host.question(action.id, &self.answers) {
            // A question already answered would be asked for ever.
            Ok(Some(question)) if !self.answers.contains_key(question.param) => Ok(Stage::Ask { action, question }),
            Ok(_) => host.proposals(action.id, &self.answers).map(|proposals| Stage::Options { action, proposals }),
            Err(why) => Err(why),
        };
        match next {
            Ok(Stage::Options { proposals, .. }) if proposals.is_empty() => {
                self.stage = Stage::Idle;
                self.problem = Some(L::new("ما فيه شيء أسويه على هذي البيانات.", "There is nothing to do on this data."));
            }
            Ok(stage) => self.stage = stage,
            Err(why) => {
                self.stage = Stage::Idle;
                self.problem = Some(why);
            }
        }
    }

    /// Answers the current question.
    pub fn answer(&mut self, value: Value, host: &mut dyn Host) {
        let Stage::Ask { action, question } = &self.stage else { return };
        let (action, param) = (*action, question.param);
        self.problem = None;
        self.answers.insert(param.to_string(), value);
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

    /// Applies the proposal at `index`.
    pub fn apply(&mut self, index: usize, host: &mut dyn Host) {
        let Stage::Options { action, proposals } = &self.stage else { return };
        let Some(proposal) = proposals.get(index) else { return };
        match host.apply(action.id, proposal) {
            Ok(applied) => {
                self.problem = None;
                self.stage = Stage::Done { applied, undone: false };
            }
            Err(why) => self.problem = Some(why),
        }
    }

    /// Takes the applied proposal back.
    pub fn undo(&mut self, host: &mut dyn Host) {
        let Stage::Done { applied, undone } = &mut self.stage else { return };
        if !applied.undoable || *undone {
            return;
        }
        match host.undo() {
            Ok(()) => *undone = true,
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
