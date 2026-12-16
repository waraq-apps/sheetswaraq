//! A proposal is a list of the app's own commands. It is tried on a copy of the workbook for the
//! preview, and run on the real one when the user clicks Apply.

use serde_json::{Value as Json, json};
use sheetswaraq_engine::{DocState, Session};
use waraq_advisor::{L, Proposal, Table};

pub(super) fn step(id: &str, params: Json) -> Json {
    json!({"id": id, "params": params})
}

/// Runs `steps` on a copy of the open workbook. Returns the copy and what the last step answered.
pub(super) fn trial(session: &Session, steps: &[Json]) -> Result<(Session, Json), L> {
    let Some(doc) = session.active() else { return Err(super::data::no_data()) };
    let mut copy = Session::new();
    copy.add_document(DocState::from_saved((*doc.wb).clone(), None, "preview".to_string(), doc.trust));
    let mut last = Json::Null;
    // Commands with no range of their own work from the selection.
    if let Some(range) = doc.selection.ranges.last() {
        let select = json!({"range": range.a1(), "active": doc.selection.active.a1()});
        copy.execute("selection.set", select).map_err(|e| failed(&e.to_string()))?;
    }
    for s in steps {
        let id = s.get("id").and_then(Json::as_str).unwrap_or_default();
        let params = s.get("params").cloned().unwrap_or(Json::Null);
        last = copy.execute(id, params).map_err(|e| failed(&e.to_string()))?;
    }
    Ok((copy, last))
}

pub(super) fn failed(why: &str) -> L {
    L::new(format!("ما قدرت أنفّذها هنا: {why}"), format!("That can't be done here: {why}"))
}

/// What a proposal says and does.
pub(super) struct Plan {
    pub title: L,
    pub estimate: L,
    pub preview: Option<Table>,
    pub steps: Vec<Json>,
    pub done: L,
}

impl Plan {
    pub fn proposal(self) -> Proposal {
        let payload = json!({"steps": self.steps, "done_ar": self.done.ar, "done_en": self.done.en, "undoable": true});
        Proposal { title: self.title, estimate: self.estimate, preview: self.preview, payload }
    }

    /// For what Undo can't take back (a file written to disk).
    pub fn proposal_once(self) -> Proposal {
        let mut p = self.proposal();
        if let Some(flag) = p.payload.get_mut("undoable") {
            *flag = Json::Bool(false);
        }
        p
    }
}
