//! What the advisor suggests while a sentence is typed: the ribbon's tools and its own actions.

use std::sync::LazyLock;

use waraq_advisor::{Index, L, suggest};

use super::{catalogue, tools};

pub(super) static INDEX: LazyLock<Index> = LazyLock::new(|| {
    let mut items = tools::items();
    items.extend(suggest::actions(&catalogue::CATALOGUE, &L::new("ينفّذه المستشار", "The Advisor does it")));
    Index::new(items)
});
