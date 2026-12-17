//! «آخر ما نفّذه المستشار»: each entry remembers the workbook as it was before the action. Its
//! place in the program's own undo stack says how many steps lead back there, so «تراجع» and
//! Ctrl+Z are the same history.

use std::sync::Arc;

use serde_json::json;
use sheetswaraq_engine::Session;
use sheetswaraq_engine::model::Workbook;
use waraq_advisor::L;

use super::plan::failed;
use crate::SheetApp;

const SHOWN: usize = 10;

struct Entry {
    doc: u64,
    before: Arc<Workbook>,
    what: L,
}

/// Newest last.
#[derive(Default)]
pub struct Done {
    entries: Vec<Entry>,
    /// The action whose result the panel is showing.
    latest: Option<Arc<Workbook>>,
    /// The kind of thing the last action made or changed, for «غيره».
    pub(super) last: Option<super::follow::Object>,
}

/// Where the action that started from `before` sits in the undo stack, if it is still there.
fn place(session: &Session, doc: u64, before: &Arc<Workbook>) -> Option<usize> {
    let d = session.active().filter(|d| d.uid == doc)?;
    d.undo.iter().rposition(|e| Arc::ptr_eq(&e.wb, before))
}

/// Keeps the step the program just added to its undo stack.
pub(super) fn record(session: &Session, done: &mut Done, what: L) {
    let Some(d) = session.active() else { return };
    let Some(before) = d.undo.last().map(|e| e.wb.clone()) else { return };
    // Entries of this file that were undone and then written over are gone for good.
    done.entries.retain(|e| e.doc != d.uid || (!Arc::ptr_eq(&e.before, &before) && place(session, e.doc, &e.before).is_some()));
    done.entries.push(Entry { doc: d.uid, before: before.clone(), what });
    done.latest = Some(before);
}

pub(super) fn titles(session: &Session, done: &Done) -> Vec<L> {
    done.entries.iter().rev().filter(|e| place(session, e.doc, &e.before).is_some()).take(SHOWN).map(|e| e.what.clone()).collect()
}

fn back_to(app: &mut SheetApp, doc: u64, before: &Arc<Workbook>) -> Result<(), L> {
    let Some(at) = place(&app.session, doc, before) else {
        return Err(L::new("سبق التراجع عنه.", "That was already undone."));
    };
    let steps = app.session.active().map_or(0, |d| d.undo.len() - at);
    app.run("edit.undo", json!({"steps": steps})).map_err(|e| failed(&e))?;
    Ok(())
}

pub(super) fn undo_to(app: &mut SheetApp, done: &mut Done, index: usize) -> Result<(), L> {
    let session = &app.session;
    let found = done.entries.iter().rev().filter(|e| place(session, e.doc, &e.before).is_some()).nth(index);
    let Some((doc, before)) = found.map(|e| (e.doc, e.before.clone())) else {
        return Err(L::new("سبق التراجع عنه.", "That was already undone."));
    };
    back_to(app, doc, &before)
}

/// «تراجع» under the result and on the toast: that action, not whatever came before it.
pub(super) fn undo_latest(app: &mut SheetApp, done: &mut Done) -> Result<(), L> {
    let (Some(before), Some(doc)) = (done.latest.clone(), app.session.active().map(|d| d.uid)) else {
        return Err(L::new("ما فيه شيء أرجّعه.", "There is nothing to take back."));
    };
    back_to(app, doc, &before)
}
