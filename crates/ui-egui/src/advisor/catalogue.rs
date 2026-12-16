//! What the advisor can do in SheetsWaraq, and the ways people ask for it: `sheets.json`, written
//! by `tools/advisor/build_catalogue.py`.

use std::sync::LazyLock;

use waraq_advisor::Catalogue;

/// A test makes sure the file parses; a broken one would only leave the advisor knowing nothing.
pub(super) static CATALOGUE: LazyLock<Catalogue> = LazyLock::new(|| {
    Catalogue::parse(include_str!("sheets.json")).unwrap_or_else(|e| {
        log::error!("advisor catalogue: {e}");
        Catalogue::default()
    })
});
