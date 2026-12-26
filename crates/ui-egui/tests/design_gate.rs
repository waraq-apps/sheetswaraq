//! Waraq design gate: the screenshot set every build comes with, checked against
//! `design-gate-checklist.md` before anything is published.
//!
//! Home, settings, account, About, the save prompt and the grid with the advisor open, each in
//! Arabic and English, light and dark, at 100% and 150%. Ignored by default; the build workflow
//! runs it with `WARAQ_OUT` set and uploads the PNGs.

use egui::{Key, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::{Value, json};
use sheetswaraq_engine::Session;
use sheetswaraq_ui_egui::SheetApp;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn workbook(arabic: bool) -> Session {
    let mut s = Session::new();
    // What the app does at start-up in an Arabic interface: names and direction first.
    if arabic {
        s.prefs.new_workbook_name = "مصنف {n}".into();
        s.prefs.new_sheets_rtl = true;
    }
    s.new_workbook();
    let rows: Value = if arabic {
        json!([
            ["الشهر", "المدينة", "المبلغ"],
            ["مارس", "الرياض", 1200],
            ["يناير", "جدة", 450],
            ["فبراير", "الدمام", 3100],
            ["فبراير", "الرياض", 800],
            ["يناير", "جدة", 90]
        ])
    } else {
        json!([
            ["Month", "City", "Amount"],
            ["March", "Riyadh", 1200],
            ["January", "Jeddah", 450],
            ["February", "Dammam", 3100],
            ["February", "Riyadh", 800],
            ["January", "Jeddah", 90]
        ])
    };
    s.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
    s.execute("selection.set", json!({"cell": "B2"})).unwrap();
    s
}

fn harness(s: Session, scale: f32) -> Harness {
    let mut h = egui_kittest::Harness::builder()
        .with_context_setup(sheetswaraq_ui_egui::framework::install_headless)
        .with_size(vec2(1400.0, 820.0))
        .with_pixels_per_point(scale)
        .wgpu()
        .build_ui_state(
            |ui, app: &mut SheetApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            SheetApp::new(s, Default::default()),
        );
    root_env(&mut h);
    h.run_steps(8);
    h
}

/// The root values the desktop app gives the shared components before each frame (theme mode,
/// direction): without them they draw light and left to right in every shot. Between frames, as
/// `raw_input_hook` does; they last until the next call.
fn root_env(h: &mut Harness) {
    let ctx = h.ctx.clone();
    h.state_mut().before_input(&ctx);
}

/// The ribbon's drop-downs, as `sheets-menu-inventory.md` lists them: (shot name, tab, label).
/// The contextual tabs (Table Design, Chart Design, Header & Footer) are shot with their objects.
const MENUS: &[(&str, &str, &str)] = &[
    ("menu-home-paste", "Home", "Paste"),
    ("menu-home-underline", "Home", "Underline"),
    ("menu-home-borders", "Home", "Border presets"),
    ("menu-home-fill-color", "Home", "Fill Color"),
    ("menu-home-font-color", "Home", "Font Color"),
    ("menu-home-orientation", "Home", "Orientation"),
    ("menu-home-merge-center", "Home", "Merge & Center"),
    ("menu-home-accounting", "Home", "Accounting Number Format"),
    ("menu-home-number-format", "Home", "Number Format"),
    ("menu-home-conditional-formatting", "Home", "Conditional Formatting"),
    ("menu-home-format-as-table", "Home", "Format as Table"),
    ("menu-home-cell-styles", "Home", "Cell Styles"),
    ("menu-home-insert", "Home", "Insert"),
    ("menu-home-delete", "Home", "Delete"),
    ("menu-home-format", "Home", "Format"),
    ("menu-home-autosum", "Home", "AutoSum"),
    ("menu-home-fill", "Home", "Fill"),
    ("menu-home-clear", "Home", "Clear"),
    ("menu-home-sort-filter", "Home", "Sort & Filter"),
    ("menu-home-find-select", "Home", "Find & Select"),
    ("menu-insert-pictures", "Insert", "Pictures"),
    ("menu-insert-shapes", "Insert", "Shapes"),
    ("menu-insert-icons", "Insert", "Icons"),
    ("menu-insert-column-bar", "Insert", "Column or Bar"),
    ("menu-insert-line-area", "Insert", "Line or Area"),
    ("menu-insert-pie-doughnut", "Insert", "Pie or Doughnut"),
    ("menu-insert-scatter-bubble", "Insert", "Scatter or Bubble"),
    ("menu-insert-statistic", "Insert", "Statistic"),
    ("menu-insert-hierarchy-more", "Insert", "Hierarchy & more"),
    ("menu-insert-sparklines", "Insert", "Sparklines"),
    ("menu-insert-decorative-text", "Insert", "Decorative Text"),
    ("menu-insert-equation", "Insert", "Equation"),
    ("menu-insert-symbol", "Insert", "Symbol"),
    ("menu-page-layout-themes", "Page Layout", "Themes"),
    ("menu-page-layout-margins", "Page Layout", "Margins"),
    ("menu-page-layout-orientation", "Page Layout", "Page Layout|Orientation"),
    ("menu-page-layout-size", "Page Layout", "Size"),
    ("menu-page-layout-print-area", "Page Layout", "Print Area"),
    ("menu-page-layout-breaks", "Page Layout", "Breaks"),
    ("menu-formulas-autosum", "Formulas", "AutoSum"),
    ("menu-formulas-recently-used", "Formulas", "Recently Used"),
    ("menu-formulas-financial", "Formulas", "Financial"),
    ("menu-formulas-logical", "Formulas", "Logical"),
    ("menu-formulas-text", "Formulas", "Text"),
    ("menu-formulas-date-time", "Formulas", "Date & Time"),
    ("menu-formulas-lookup-reference", "Formulas", "Lookup & Reference"),
    ("menu-formulas-math-trig", "Formulas", "Math & Trig"),
    ("menu-formulas-more-functions", "Formulas", "More Functions"),
    ("menu-formulas-use-in-formula", "Formulas", "Use in Formula"),
    ("menu-formulas-error-checking", "Formulas", "Error Checking"),
    ("menu-formulas-calculation-options", "Formulas", "Calculation Options"),
    ("menu-data-get-data", "Data", "Get Data\n(Text/CSV)"),
    ("menu-data-data-validation", "Data", "Data Validation"),
    ("menu-data-what-if-analysis", "Data", "What-If Analysis"),
    ("menu-review-notes", "Review", "Notes"),
    ("menu-view-freeze-panes", "View", "Freeze Panes"),
    ("menu-view-switch-windows", "View", "Switch Windows"),
    ("menu-view-display-theme", "View", "Display theme"),
    ("menu-view-interface-size", "View", "Interface size"),
    ("menu-view-interface-language", "View", "Interface language"),
    ("menu-automate-run-macro", "Automate", "Run\nMacro"),
    ("menu-title-bar-undo-list", "Home", "Undo list"),
    ("menu-title-bar-more-commands", "Home", "More commands"),
    ("menu-title-bar-share", "Home", "Share"),
];

/// Opens a ribbon drop-down by its (translated) name: a split button's arrow ("… options")
/// when it has one, else the button. Returns whether one was found.
fn open_menu(h: &mut Harness, tab: &str, label: &str) -> bool {
    h.state_mut().run("ui.ribbonTab", json!({"tab": tab})).unwrap();
    h.run_steps(6);
    let lang = h.state().ui.language;
    let name = lang.tr(label).replace('\n', " ");
    let options = format!("{name} options");
    let pick = |h: &Harness, text: &str| {
        h.query_all_by_label(text)
            .filter(|n| !matches!(n.accesskit_node().role(), egui::accesskit::Role::Tab | egui::accesskit::Role::Label))
            .map(|n| n.rect().center())
            .next()
    };
    let at = pick(h, &options).or_else(|| pick(h, &name)).or_else(|| pick(h, label));
    let Some(at) = at else { return false };
    // Paste's options open on a right-click, as in Excel; every other menu on a click.
    let button = if label == "Paste" { egui::PointerButton::Secondary } else { egui::PointerButton::Primary };
    h.hover_at(at);
    h.run_steps(2);
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::PointerButton { pos: at, button, pressed, modifiers: Default::default() });
        h.step();
    }
    h.run_steps(6);
    true
}

fn shot(h: &mut Harness, name: &str) {
    let out = std::path::PathBuf::from(std::env::var("WARAQ_OUT").expect("WARAQ_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    // No mouse pointer over the picture (it hid the Accounting arrow), except where a tooltip is
    // the point of the shot and the pointer has to stay on its tile.
    if !name.contains("tooltip") {
        h.input_mut().events.push(egui::Event::PointerGone);
        h.step();
    }
    h.render().expect("render").save(out.join(format!("{name}.png"))).expect("save");
}

/// Every layer on screen at this moment, top first (sampled on an 8 px grid, the only way the
/// layer list is reachable here), each with its order, id and area rect, plus every widget named
/// `label` (the tile and its tooltip): for the popup library when a tooltip covers a tile.
fn layers(h: &Harness, label: &str, name: &str) {
    let out = std::path::PathBuf::from(std::env::var("WARAQ_OUT").expect("WARAQ_OUT"));
    let screen = h.ctx.content_rect();
    let mut seen: Vec<egui::LayerId> = Vec::new();
    let mut y = screen.top();
    while y < screen.bottom() {
        let mut x = screen.left();
        while x < screen.right() {
            if let Some(l) = h.ctx.layer_id_at(egui::pos2(x, y))
                && !seen.contains(&l)
            {
                seen.push(l);
            }
            x += 8.0;
        }
        y += 8.0;
    }
    let mut lines = vec![format!("screen {screen:?}"), "layers found under the pointer grid (order, id, area rect):".to_owned()];
    for l in &seen {
        let rect = h.ctx.memory(|m| m.area_rect(l.id));
        lines.push(format!("  {:?}\t{:?}\t{rect:?}", l.order, l.id));
    }
    lines.push(format!("widgets named «{label}» (accessibility rects):"));
    for node in h.query_all_by_label(label) {
        lines.push(format!("  {:?}\t{:?}", node.accesskit_node().role(), node.rect()));
    }
    std::fs::write(out.join(format!("{name}-layers.txt")), lines.join("\n")).expect("save layers");
}

#[test]
#[ignore = "writes screenshots; run by the build workflow"]
fn design_gate_screens() {
    // A folder under the user's home, shown as «~/Documents» (no build-machine path on screen).
    let home = std::env::var("HOME").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    let dir = home.join("Documents");
    std::fs::create_dir_all(&dir).unwrap();
    for arabic in [true, false] {
        for dark in [false, true] {
            for scale in [1.0_f32, 1.5] {
                let tag = format!("{}-{}-{}", if arabic { "ar" } else { "en" }, if dark { "dark" } else { "light" }, (scale * 100.0) as u32);
                let mut h = harness(workbook(arabic), scale);
                h.state_mut().run("app.language.set", json!({"language": if arabic { "ar" } else { "en" }})).unwrap();
                h.state_mut().run("view.theme", json!({"mode": if dark { "dark" } else { "light" }})).unwrap();
                // A frame works out the theme the setting asks for; then the root values follow it.
                h.run_steps(2);
                root_env(&mut h);
                if arabic {
                    h.state_mut().session.execute("view.rightToLeft", json!({"on": true})).unwrap();
                }
                h.run_steps(10);
                // Something on the Home page, and a signed-in subscriber on the Account page.
                let name = if arabic { "تقرير المبيعات.xlsx" } else { "Sales report.xlsx" };
                let there = dir.join(name).to_string_lossy().into_owned();
                std::fs::write(&there, b"not a workbook").unwrap();
                h.state_mut().ui.recent = vec![there.clone()];
                h.state_mut().ui.pinned = vec![there];
                h.state_mut().licence = Some(sheetswaraq_ui_egui::LicenceSummary {
                    name: if arabic { "عبدالرحمن بن عبدالله المحمدي" } else { "Abdulrahman Al-Mohammadi" }.into(),
                    email: "abdulrahman.almohammadi.long.address@example.com".into(),
                    signed_in: true,
                    owner: false,
                    days_left: Some(23),
                    end: Some("2027-01-08".into()),
                });
                for (page, id, params) in [
                    ("home", "ui.backstage", json!({"page": "home"})),
                    ("settings", "ui.backstage", json!({"page": "options"})),
                    ("account", "ui.backstage", json!({"page": "account"})),
                    ("save-as", "ui.backstage", json!({"page": "saveAs"})),
                    ("info", "ui.backstage", json!({"page": "info"})),
                    ("export", "ui.backstage", json!({"page": "export"})),
                    ("print", "ui.backstage", json!({"page": "print"})),
                    ("about", "ui.dialog", json!({"name": "about"})),
                ] {
                    if let Err(e) = h.state_mut().run(id, params) {
                        println!("SCREEN SKIPPED {page}-{tag}: {e}");
                        continue;
                    }
                    h.run_steps(8);
                    std::thread::sleep(std::time::Duration::from_millis(250));
                    h.run_steps(4);
                    if page == "print" {
                        // The message after a job is sent, in the interface language (the exe shows it in
                        // Arabic only, its printer run being Arabic).
                        let lang = h.state().ui.language;
                        let sent = lang.tr("Sent to the printer (pages: {n}).").replace("{n}", "4");
                        h.state_mut().toast = Some((sent, sheetswaraq_ui_egui::now_ms()));
                        h.run_steps(4);
                    }
                    shot(&mut h, &format!("{page}-{tag}"));
                    if page == "save-as" {
                        // The file-type list open, to see each type's "(.xlsx)" in the reading order.
                        let opened = h.query_all_by_role(egui::accesskit::Role::ComboBox).next().map(|types| types.click()).is_some();
                        if opened {
                            h.run_steps(8);
                            shot(&mut h, &format!("save-as-types-{tag}"));
                            h.key_press(Key::Escape);
                            h.run_steps(4);
                        } else {
                            println!("SCREEN SKIPPED save-as-types-{tag}: no file-type list");
                        }
                    }
                    if id == "ui.backstage" {
                        let _ = h.state_mut().run("ui.backstage", json!({"page": "close"}));
                    } else {
                        h.key_press(Key::Escape);
                    }
                    h.run_steps(4);
                }
                // The save prompt: a changed workbook asked about on the way out.
                h.state_mut().session.execute("range.setValues", json!({"range": "E1", "values": [[if arabic { "المجموع" } else { "Total" }]]})).unwrap();
                h.state_mut().open_dialog("saveChanges", json!({"title": if arabic { "مصنف 1" } else { "Book1" }, "quit": false}));
                h.run_steps(8);
                shot(&mut h, &format!("save-prompt-{tag}"));
                h.key_press(Key::Escape);
                h.run_steps(4);
                // Every ribbon tab, to see each icon of the shared set in place.
                for tab in ["Home", "Insert", "Draw", "Page Layout", "Formulas", "Data", "Review", "View", "Automate"] {
                    h.state_mut().run("ui.ribbonTab", json!({"tab": tab})).unwrap();
                    h.run_steps(40);
                    shot(&mut h, &format!("tab-{}-{tag}", tab.to_lowercase().replace(' ', "-")));
                }
                // Every drop-down of the ribbon, opened (rule M10: the list is
                // `sheets-menu-inventory.md`); a missing one is printed and fails the gate.
                let mut missing = Vec::new();
                for (slug, tab, label) in MENUS {
                    if !open_menu(&mut h, tab, label) {
                        missing.push(format!("{slug}-{tag}"));
                        continue;
                    }
                    shot(&mut h, &format!("{slug}-{tag}"));
                    // A chart tile's name shows in its tooltip.
                    if *slug == "menu-insert-column-bar" {
                        let name = sheetswaraq_ui_egui::i18n::current(&h.ctx).tr("Clustered Column").to_owned();
                        if let Some(tile) = h.query_by_label(&name) {
                            tile.hover();
                        }
                        h.run_steps(4);
                        std::thread::sleep(std::time::Duration::from_millis(700));
                        h.run_steps(6);
                        shot(&mut h, &format!("{slug}-tooltip-{tag}"));
                        layers(&h, &name, &format!("{slug}-tooltip-{tag}"));
                    }
                    h.key_press(Key::Escape);
                    h.run_steps(3);
                    h.key_press(Key::Escape);
                    h.run_steps(3);
                }
                println!("MENU SHOTS MISSING ({}): {missing:?}", missing.len());
                // Fill Color with More Colors… open: the palette may then be wider than its swatches.
                if open_menu(&mut h, "Home", "Fill Color") {
                    let more = sheetswaraq_ui_egui::i18n::current(&h.ctx).tr("More Colors…").to_owned();
                    let more = h.query_by_label(&more).or_else(|| h.query_by_label("More Colors…")).map(|n| n.rect().center());
                    match more {
                        Some(at) => {
                            h.hover_at(at);
                            h.run_steps(2);
                            for pressed in [true, false] {
                                h.input_mut().events.push(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
                                h.step();
                            }
                            h.run_steps(8);
                            shot(&mut h, &format!("menu-home-fill-color-more-colors-{tag}"));
                        }
                        None => println!("SCREEN SKIPPED menu-home-fill-color-more-colors-{tag}: no More Colors entry"),
                    }
                    h.key_press(Key::Escape);
                    h.run_steps(3);
                    h.key_press(Key::Escape);
                    h.run_steps(3);
                }
                // The dialogs with number fields (rule D5): margins, indent and orientation, font size,
                // row height and column width.
                for (shot_name, dialog, params) in [
                    ("dialog-page-setup-page", "pageSetup", json!({"tab": "Page"})),
                    ("dialog-page-setup-margins", "pageSetup", json!({"tab": "Margins"})),
                    ("dialog-page-setup-sheet", "pageSetup", json!({"tab": "Sheet"})),
                    ("dialog-format-cells-alignment", "formatCells", json!({"tab": "Alignment"})),
                    ("dialog-format-cells-font", "formatCells", json!({"tab": "Font"})),
                    ("dialog-row-height", "rowHeight", json!({})),
                    ("dialog-column-width", "columnWidth", json!({})),
                ] {
                    h.state_mut().open_dialog(dialog, params);
                    h.run_steps(8);
                    shot(&mut h, &format!("{shot_name}-{tag}"));
                    h.key_press(Key::Escape);
                    h.run_steps(4);
                }
                h.state_mut().run("ui.ribbonTab", json!({"tab": "Home"})).unwrap();
                h.run_steps(4);
                // The cell's right-click menu with Excel's mini toolbar above it.
                if let Some(grid) = h.state().grid.rect {
                    let x = if arabic { grid.right() - 420.0 } else { grid.left() + 260.0 };
                    h.state_mut().grid.context_menu = Some(egui::pos2(x, grid.top() + 150.0));
                    h.run_steps(8);
                    shot(&mut h, &format!("context-menu-{tag}"));
                    h.key_press(Key::Escape);
                    h.run_steps(4);
                }
                // Flash Fill: names in G, the first letter typed beside the first; typing the second
                // shows the rest of the column in grey, Enter fills it and offers its options button.
                let names: &[&str] = if arabic { &["عارف", "حنان", "محمد", "سلمان", "حنان"] } else { &["aaref", "hanan", "mohammed", "salman", "hanan"] };
                let rows: Vec<serde_json::Value> = names.iter().map(|n| json!([n])).collect();
                h.state_mut().session.execute("range.setValues", json!({"range": "G1", "values": rows})).unwrap();
                h.state_mut().session.execute("cell.set", json!({"cell": "H1", "input": if arabic { "ع" } else { "a" }})).unwrap();
                h.state_mut().session.execute("selection.set", json!({"cell": "H2"})).unwrap();
                h.run_steps(4);
                h.input_mut().events.push(egui::Event::Text(if arabic { "ح" } else { "h" }.into()));
                h.run_steps(6);
                println!("FLASH PREVIEW {tag}: {:?}", h.state().editor.as_ref().and_then(|e| e.flash.as_ref()).map(Vec::len));
                shot(&mut h, &format!("flash-fill-preview-{tag}"));
                h.key_press(Key::Enter);
                h.run_steps(6);
                let options = sheetswaraq_ui_egui::i18n::current(&h.ctx).tr("Flash Fill Options").to_owned();
                if let Some(button) = h.query_by_label(&options) {
                    button.click();
                    h.run_steps(6);
                }
                shot(&mut h, &format!("flash-fill-options-{tag}"));
                h.key_press(Key::Escape);
                h.run_steps(4);
                // Alt+Down on a plain cell: Pick From Drop-down List, the column's entries.
                h.state_mut().session.execute("selection.set", json!({"cell": "G6"})).unwrap();
                h.run_steps(2);
                for pressed in [true, false] {
                    h.input_mut().events.push(egui::Event::Key { key: Key::ArrowDown, physical_key: Some(Key::ArrowDown), pressed, repeat: false, modifiers: egui::Modifiers::ALT });
                }
                h.run_steps(6);
                shot(&mut h, &format!("pick-list-{tag}"));
                h.key_press(Key::Escape);
                h.run_steps(4);
                // Packed rows lower than the default, full of marked Arabic and Latin text: where a mark may
                // now reach a third of the font size into the row above or below (to compare with Excel).
                let packed: Vec<serde_json::Value> = (0..12)
                    .map(|i| json!([if i % 2 == 0 { "مِن بِلادِ العِلمِ" } else { "شكراً جزيلاً" }, if i % 3 == 0 { "Ågård Éclair" } else { "Typography" }, "مرحباً بالعالم"]))
                    .collect();
                h.state_mut().session.execute("range.setValues", json!({"range": "J1", "values": packed})).unwrap();
                h.state_mut().session.execute("home.rowHeight", json!({"rows": "1:12", "height": 12})).unwrap();
                h.state_mut().session.execute("selection.set", json!({"cell": "N14"})).unwrap();
                h.run_steps(8);
                shot(&mut h, &format!("packed-rows-{tag}"));
                h.state_mut().session.execute("home.rowHeight", json!({"rows": "1:12", "height": 15})).unwrap();
                h.run_steps(4);
                // The main tool panel: the grid under the ribbon with the advisor open.
                h.state_mut().toggle_advisor();
                h.run_steps(6);
                h.state_mut().ask_advisor(if arabic { "ماذا أستطيع أن أفعل؟" } else { "What can I do?" });
                h.run_steps(8);
                shot(&mut h, &format!("grid-advisor-{tag}"));
                h.state_mut().toggle_advisor();
                h.run_steps(4);
                // A workbook exported from Google Sheets, opened: no message box and no info bar
                // (Google's own custom data is left out silently, as Excel does).
                let google = dir.join(if arabic { "مصنّف مُصدَّر.xlsx" } else { "Exported workbook.xlsx" });
                let rows: &[&[&str]] = if arabic {
                    &[&["المدينة", "المبلغ"], &["الرياض", "1200"], &["جدة", "450"], &["الدمام", "3100"]]
                } else {
                    &[&["City", "Amount"], &["Riyadh", "1200"], &["Jeddah", "450"], &["Dammam", "3100"]]
                };
                std::fs::write(&google, sheetswaraq_xlsx::testing::google_sheets_export(rows)).unwrap();
                h.state_mut().open_path(&google.to_string_lossy());
                h.run_steps(10);
                println!(
                    "GOOGLE FILE {tag}: message={:?} notice={:?}",
                    h.state().message,
                    h.state().notice.as_ref().map(|n| n.text.clone())
                );
                assert!(h.state().message.is_none() && h.state().notice.is_none(), "a Google Sheets export opens quietly");
                shot(&mut h, &format!("google-sheets-file-{tag}"));
            }
        }
    }
}
