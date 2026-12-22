//! Menu and gallery text stays readable in the dark theme: every text on an open menu's surface
//! is at least 4.5:1 against it (WCAG AA). The chart galleries once drew their headings and names
//! at about 1.3:1 in dark, because the shared components were not told the theme.

use egui::epaint::{ClippedShape, Shape};
use egui::{Color32, Event, Key, Modifiers, Rect};
use egui_kittest::kittest::Queryable as _;
use sheetswaraq_engine::Session;
use sheetswaraq_ui_egui::SheetApp;
use sheetswaraq_ui_egui::i18n::Language;
use serde_json::json;

type H = egui_kittest::Harness<'static, SheetApp>;

fn harness(language: &str) -> H {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Quarter", "North", "South"], ["Q1", 10, 30], ["Q2", 30, 10]]})).unwrap();
    s.execute("selection.set", json!({"range": "A1:C3"})).unwrap();
    let mut h = egui_kittest::Harness::builder()
        .with_context_setup(sheetswaraq_ui_egui::framework::install_headless)
        .with_size(egui::vec2(1400.0, 820.0))
        .build_ui_state(
            |ui, app: &mut SheetApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            SheetApp::new(s, Default::default()),
        );
    h.state_mut().run("app.language.set", json!({"language": language})).unwrap();
    h.state_mut().run("view.theme", json!({"mode": "dark"})).unwrap();
    // The root values (theme mode, direction) go in between frames, as `raw_input_hook` gives them,
    // once a frame has worked out the theme the setting asks for.
    h.run_steps(2);
    let ctx = h.ctx.clone();
    h.state_mut().before_input(&ctx);
    h.run_steps(12);
    h
}

fn luminance(c: Color32) -> f64 {
    let ch = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
}

fn contrast(a: Color32, b: Color32) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// `fg` drawn over the opaque `bg`, as it shows on screen.
fn over(fg: Color32, bg: Color32) -> Color32 {
    let fg = egui::Rgba::from(fg);
    let a = fg.a();
    let unmul = |c: f32| if a > 0.0 { c / a } else { 0.0 };
    let bg = egui::Rgba::from(bg);
    let mix = |f: f32, b: f32| f * a + b * (1.0 - a);
    Color32::from(egui::Rgba::from_rgb(mix(unmul(fg.r()), bg.r()), mix(unmul(fg.g()), bg.g()), mix(unmul(fg.b()), bg.b())))
}

fn flatten<'a>(shape: &'a Shape, out: &mut Vec<&'a Shape>) {
    match shape {
        Shape::Vec(v) => v.iter().for_each(|s| flatten(s, out)),
        Shape::PaintChunk(chunk) => chunk.iter().for_each(|cs| flatten(&cs.shape, out)),
        s => out.push(s),
    }
}

/// Every text on the open menu around `inside` with its contrast against the menu's surface.
fn menu_texts(h: &H, inside: egui::Pos2) -> Vec<(String, f64)> {
    let layer = h.ctx.layer_id_at(inside).expect("the menu's layer");
    let area = h.ctx.memory(|m| m.area_rect(layer.id)).expect("the menu's area");
    let clipped: &Vec<ClippedShape> = &h.output().shapes;
    let mut shapes = Vec::new();
    clipped.iter().for_each(|cs| flatten(&cs.shape, &mut shapes));
    // The menu's surface: the last opaque rectangle covering it, in paint order.
    let (at, surface) = shapes
        .iter()
        .enumerate()
        .filter_map(|(i, s)| match s {
            Shape::Rect(r) if r.fill.a() == 255 && r.rect.contains_rect(area.shrink(6.0)) => Some((i, r.fill)),
            _ => None,
        })
        .last()
        .expect("the menu's surface");
    let mut texts = Vec::new();
    for s in &shapes[at + 1..] {
        let Shape::Text(t) = s else { continue };
        let rect = Rect::from_min_size(t.pos, t.galley.size());
        if !area.expand(1.0).contains_rect(rect) || t.galley.text().trim().is_empty() {
            continue;
        }
        for section in &t.galley.job.sections {
            let text = &t.galley.job.text[section.byte_range.start.0..section.byte_range.end.0];
            if text.trim().is_empty() {
                continue;
            }
            let color = t.override_text_color.unwrap_or(if section.format.color == Color32::PLACEHOLDER { t.fallback_color } else { section.format.color });
            let color = color.gamma_multiply(t.opacity_factor);
            texts.push((text.to_string(), contrast(over(color, surface), surface)));
        }
    }
    texts
}

fn assert_readable(texts: &[(String, f64)], what: &str) {
    assert!(texts.len() >= 3, "{what}: only {} texts found", texts.len());
    let low: Vec<_> = texts.iter().filter(|(_, c)| *c < 4.5).map(|(t, c)| format!("{t:?} {c:.2}:1")).collect();
    assert!(low.is_empty(), "{what}: text under 4.5:1 in dark: {low:?}");
}

/// The chart galleries are compact: small tiles named in tooltips, not pictures stretched across
/// the menu (they once grew to about 190 px and pushed Hierarchy over the ribbon).
#[test]
fn chart_gallery_tiles_are_small() {
    for (language, lang) in [("en", Language::En), ("ar", Language::Ar)] {
        let mut h = harness(language);
        open_column_gallery(&mut h);
        let tile = h.get_by_label(lang.tr("Clustered Column")).rect();
        assert!(tile.width() <= 72.0 && tile.height() <= 72.0, "{language}: a tile is {:?}", tile.size());
    }
}

/// The menu is as wide as its tiles (no empty band beside them), and in Arabic the tiles start
/// on the right, under their headings.
#[test]
fn chart_gallery_menu_fits_its_tiles() {
    for (language, lang) in [("en", Language::En), ("ar", Language::Ar)] {
        let mut h = harness(language);
        open_column_gallery(&mut h);
        let more = h.get_by_label(lang.tr("More Charts…")).rect();
        let first = h.get_by_label(lang.tr("Clustered Column")).rect();
        let last = h.get_by_label(lang.tr("100% Stacked Column")).rect();
        let tiles = first.union(last);
        assert!(more.width() <= tiles.width() + 40.0, "{language}: menu row {:?} for tiles {:?}", more, tiles);
        let gap = if language == "ar" { more.right() - tiles.right() } else { tiles.left() - more.left() };
        assert!(gap.abs() <= 16.0, "{language}: tiles {:?} start {gap} from the menu's reading edge {:?}", tiles, more);
    }
}

fn open_column_gallery(h: &mut H) {
    let keys = [(Key::F10, None), (Key::N, Some("n")), (Key::C, Some("c")), (Key::Num1, Some("1"))];
    for (k, t) in keys {
        h.input_mut().events.push(Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
        if let Some(t) = t {
            h.input_mut().events.push(Event::Text(t.into()));
        }
        h.input_mut().events.push(Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE });
        h.run_steps(2);
    }
    h.run_steps(4);
}

#[test]
fn chart_gallery_text_is_readable_in_dark() {
    for (language, lang) in [("en", Language::En), ("ar", Language::Ar)] {
        let mut h = harness(language);
        open_column_gallery(&mut h);
        let tile = h.get_by_label(lang.tr("Clustered Column")).rect().center();
        let texts = menu_texts(&h, tile);
        assert_readable(&texts, &format!("Column or Bar gallery ({language})"));
    }
}

#[test]
fn share_menu_text_is_readable_in_dark() {
    for (language, lang) in [("en", Language::En), ("ar", Language::Ar)] {
        let mut h = harness(language);
        h.get_by_label(lang.tr("Share")).click();
        h.run_steps(6);
        let item = h.get_by_label(lang.tr("Export as CSV…")).rect().center();
        let texts = menu_texts(&h, item);
        assert_readable(&texts, &format!("Share menu ({language})"));
    }
}
