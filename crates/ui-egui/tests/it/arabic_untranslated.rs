//! The Arabic interface shows no English words in its menus: the Share menu once listed its
//! Save a Copy and Export items in English while the rest of the window was Arabic.

use egui_kittest::kittest::{NodeT as _, Queryable as _};
use sheetswaraq_ui_egui::i18n::Language;
use serde_json::json;


/// Latin words a menu item may keep in Arabic: file formats, which are names, not English.
const KEPT: &[&str] = &["PDF", "CSV", "xlsx", "html"];

fn english_words(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| w.len() > 1 && !KEPT.contains(w)).collect()
}

#[test]
fn the_arabic_share_menu_has_no_english_items() {
    let mut h = crate::support::blank_harness(4);
    h.state_mut().run("app.language.set", json!({"language": "ar"})).unwrap();
    h.run_steps(4);
    let labels = |h: &egui_kittest::Harness<'static, sheetswaraq_ui_egui::SheetApp>| -> std::collections::BTreeSet<String> {
        // Plain buttons, and the shared menu rows (menu items) the Share menu is made of.
        [egui::accesskit::Role::Button, egui::accesskit::Role::MenuItem]
            .into_iter()
            .flat_map(|role| h.query_all_by_role(role).filter_map(|n| n.accesskit_node().label().map(|l| l.to_string())).collect::<Vec<_>>())
            .collect()
    };
    // The menu's items are the buttons it adds: the ribbon under the popup stays out of it.
    let before = labels(&h);
    h.get_by_label(Language::Ar.tr("Share")).click();
    h.run_steps(4);
    let mut items = 0;
    for label in labels(&h).difference(&before) {
        items += 1;
        assert!(english_words(label).is_empty(), "Share menu item in English: {label}");
    }
    assert!(items >= 4, "the Share menu showed {items} items");
    assert!(h.query_by_label("حفظ نسخة كمصنّف (\u{200e}.xlsx)…").is_some());
}
