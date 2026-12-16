//! «المستشار», the Advisor of the Waraq apps.
//!
//! The user types what they want in Arabic or English. The advisor maps it to one of the app's own
//! commands, asks for what is missing, shows options with a preview, applies one on a click and
//! offers to undo it. Everything here is offline: no model, no network.
//!
//! An app supplies a catalogue of [`ActionDef`]s and implements [`Host`]. [`Advisor`] is the flow,
//! and [`ui::panel`] (feature `ui`) draws it.

mod flow;
mod matcher;
pub mod normalize;
pub mod suggest;
mod slots;
mod text;
#[cfg(feature = "ui")]
pub mod ui;

pub use flow::{Advisor, Answers, Applied, Choice, Follow, Found, Free, Host, Tool, Proposal, Question, Stage, Table, INTRO_SEEN};
pub use matcher::{ActionDef, Catalogue, Match, contenders, said_key};
pub use slots::{COLORS, Column, Slots};
pub use suggest::{Hint, Index, Item, Kind, LIMIT, Section, Typing};
pub use text::{L, Lang};
