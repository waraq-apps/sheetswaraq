use super::controls::{act, anchor_keytip, control_keytip, invoke, popup_command, sep};
use super::{
    Icon, Sense, SheetApp, Stroke, StrokeKind, Tokens, Ui, big_button, big_split_button, icons, json, small_button, small_toggle_button, vec2,
};

/// Draws the Insert tab: PivotTable, Table, Pictures, Shapes, Icons, charts, slicer, sparklines, form controls (button, slider, spin button), checkbox, links, comments, text box, header/footer and symbols.
pub(super) fn insert(app: &mut SheetApp, ui: &mut Ui) {
    let __k = big_button(ui, Icon::PivotTable, "PivotTable", "PivotTable", false);
    control_keytip(app, ui, &__k, "insert.pivotTable");
    if __k.clicked() {
        act(app, "insert.pivotTable", json!({}));
    }
    let __k = big_button(ui, Icon::Table, "Table", "Table", false);
    control_keytip(app, ui, &__k, "insert.table");
    if __k.clicked() {
        act(app, "insert.table", json!({}));
    }
    sep(ui);
    let pic = big_button(ui, Icon::Picture, "Pictures", "Insert a picture", true);
    anchor_keytip(app, ui, &pic, &["insert.picture"]);
    pic.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), "Pictures"));
    egui::Popup::menu(&pic).show(|ui| {
        for (label, placement, icon) in [("Place in Cell", "cell", Icon::PlaceInCell), ("Place over Cells", "overCells", Icon::PlaceOverCells)] {
            if crate::grid::menus::menu_row(ui, Some(icon), label).clicked() {
                app.open_dialog("insertPicture", json!({"placement": placement}));
                ui.close();
            }
        }
    });
    let shapes = big_button(ui, Icon::Shapes, "Shapes", "Shapes", true);
    anchor_keytip(app, ui, &shapes, &["insert.shape"]);
    egui::Popup::menu(&shapes).show(|ui| shapes_gallery(app, ui));
    let icn = big_button(ui, Icon::Theme, "Icons", "Insert an icon", true);
    anchor_keytip(app, ui, &icn, &["insert.icons"]);
    egui::Popup::menu(&icn).show(|ui| {
        ui.set_width(260.0);
        egui::Grid::new("icon_lib").show(ui, |ui| {
            for (i, (name, icon)) in icons::LIBRARY.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
                if resp.hovered() {
                    ui.painter().rect_filled(r, 4.0, Tokens::get(ui.ctx()).hover);
                }
                icons::paint(ui.painter(), r.shrink(6.0), *icon, Tokens::get(ui.ctx()).text);
                if resp.on_hover_text(*name).clicked() {
                    act(app, "insert.icons", json!({"name": name}));
                    ui.close();
                }
                if (i + 1) % 6 == 0 {
                    ui.end_row();
                }
            }
        });
    });
    sep(ui);
    let __k = big_button(ui, Icon::Chart, "Recommended\nCharts", "Recommended Charts", false);
    control_keytip(app, ui, &__k, "insert.recommendedCharts");
    if __k.clicked() {
        // Menu-style: with no chart type, run_or_alert opens the Insert Chart dialog.
        act(app, "insert.recommendedCharts", json!({}));
    }
    crate::rtl::vertical(ui, |ui| {
        ui.horizontal(|ui| {
            for (icon, tip, cid, subs) in [
                (
                    Icon::ChartBar,
                    "Column or Bar",
                    "insert.chart.column",
                    crate::chart_thumbs::COLUMN_BAR,
                ),
                (
                    Icon::ChartLine,
                    "Line or Area",
                    "insert.chart.line",
                    crate::chart_thumbs::LINE_AREA,
                ),
                (Icon::ChartPie, "Pie or Doughnut", "insert.chart.pie", crate::chart_thumbs::PIE),
            ] {
                let r = small_button(ui, icon, "", tip, true);
                control_keytip(app, ui, &r, cid);
                let forced_c = invoke(app, cid);
                egui::Popup::menu(&r).open_memory(popup_command(forced_c, r.clicked())).show(|ui| chart_gallery(app, ui, tip, subs));
            }
        });
        ui.horizontal(|ui| {
            for (icon, tip, cid, subs) in [
                (
                    Icon::ChartScatter,
                    "Scatter or Bubble",
                    "insert.chart.scatter",
                    crate::chart_thumbs::SCATTER,
                ),
                (
                    Icon::Chart,
                    "Statistic",
                    "insert.chart.statistic",
                    crate::chart_thumbs::STATISTIC,
                ),
                (
                    Icon::Theme,
                    "Hierarchy & more",
                    "insert.chart.hierarchy",
                    crate::chart_thumbs::HIERARCHY,
                ),
            ] {
                let r = small_button(ui, icon, "", tip, true);
                control_keytip(app, ui, &r, cid);
                let forced_c = invoke(app, cid);
                egui::Popup::menu(&r).open_memory(popup_command(forced_c, r.clicked())).show(|ui| chart_gallery(app, ui, tip, subs));
            }
        });
    });
    sep(ui);
    if big_button(ui, Icon::Filter, "Slicer", "Insert a slicer to filter a table", false).clicked() {
        act(app, "insert.slicer", json!({}));
    }
    sep(ui);
    let sp = big_button(ui, Icon::Sparkline, "Sparklines", "Sparklines", true);
    anchor_keytip(app, ui, &sp, &["dialog:sparkline"]);
    egui::Popup::menu(&sp).show(|ui| {
        for (label, kind) in [("Line", "line"), ("Column", "column"), ("Win/Loss", "winLoss")] {
            if ui.button(label).clicked() {
                app.open_dialog("sparkline", json!({"type": kind}));
            }
        }
    });
    sep(ui);
    // Form controls: draw a button, slider or spin button on the sheet (a click places it at its
    // default size). Their key tips run the command at the active cell.
    use sheetswaraq_engine::model::ControlKind;
    let placing = app.grid.placing;
    crate::rtl::vertical(ui, |ui| {
        for (icon, kind, label, tip, id) in [
            (Icon::Button, ControlKind::Button, "Button", "Draw a button that runs a macro or a command", "insert.button"),
            (Icon::Slider, ControlKind::Slider, "Slider", "Draw a slider that sets a whole number in a linked cell", "insert.slider"),
            (Icon::Spin, ControlKind::Spin, "Spin Button", "Draw a spin button that steps a whole number in a linked cell", "insert.spinButton"),
        ] {
            let on = placing == Some(kind);
            let r = small_toggle_button(ui, icon, label, tip, on);
            control_keytip(app, ui, &r, id);
            if r.clicked() {
                app.grid.placing = if placing == Some(kind) { None } else { Some(kind) };
                app.selected_object = None;
            }
        }
    });
    sep(ui);
    // Cell Controls.
    if big_button(ui, Icon::Checkbox, "Checkbox", "Insert checkboxes in the selected cells", false).clicked() {
        act(app, "insert.checkbox", json!({}));
    }
    sep(ui);
    let __k = big_button(ui, Icon::Link, "Link", "Insert Link", false);
    control_keytip(app, ui, &__k, "dialog:insertLink");
    if __k.clicked() {
        app.open_dialog("insertLink", json!({}));
    }
    let __k = big_button(ui, Icon::Comment, "Comment", "New Comment", false);
    control_keytip(app, ui, &__k, "dialog:comment");
    if __k.clicked() {
        app.open_dialog("comment", json!({"threaded": true}));
    }
    sep(ui);
    let __k = big_button(ui, Icon::TextBox, "Text\nBox", "Text Box", false);
    control_keytip(app, ui, &__k, "insert.textBox");
    if __k.clicked() {
        act(app, "insert.textBox", json!({}));
    }
    // Two lines like its neighbours, so the Insert tab stays as wide as before; the translated label is split, the catalog key is one line.
    let label = app.ui.language.tr("Decorative Text").replacen(' ', "\n", 1);
    let wa = big_button(ui, Icon::WordArt, &label, "Decorative Text", true);
    anchor_keytip(app, ui, &wa, &["insert.wordArt"]);
    // Menu invocation shows the style gallery; the command itself never opens a dialog.
    egui::Popup::menu(&wa).show(|ui| crate::wordart::gallery(app, ui));
    let __k = big_button(ui, Icon::PageLayout, "Header &\nFooter", "Header & Footer", false);
    control_keytip(app, ui, &__k, "dialog:headerFooter");
    if __k.clicked() {
        // As in Excel: Page Layout view, editing the header in place (the dialog is under Page Setup).
        crate::paper_view::start_editing(app);
    }
    // Symbols: Equation, then Symbol.
    sep(ui);
    let (eq, eq_menu) = big_split_button(ui, Icon::Equation, "Equation", "Insert an equation, or pick one from the gallery");
    control_keytip(app, ui, &eq, "dialog:equation");
    if eq.clicked() {
        app.open_dialog("equation", json!({}));
    }
    egui::Popup::menu(&eq_menu).show(|ui| {
        ui.set_width(300.0);
        if ui.add(egui::Button::new(app.ui.language.tr("Insert New Equation...")).frame(false).min_size(vec2(290.0, 24.0))).clicked() {
            app.open_dialog("equation", json!({}));
            ui.close();
        }
        ui.separator();
        if let Some(latex) = crate::equation::gallery(ui) {
            act(app, "insert.equation", json!({"latex": latex}));
            ui.close();
        }
    });
    let sym = big_button(ui, Icon::Symbol, "Symbol", "Symbol", true);
    control_keytip(app, ui, &sym, "insert.symbol");
    // Opened by its key tip too (Alt+I, S): the gallery picks the symbol, nothing is inserted before.
    let forced = invoke(app, "insert.symbol");
    egui::Popup::menu(&sym).open_memory(popup_command(forced, sym.clicked())).show(|ui| {
        ui.set_width(260.0);
        ui.horizontal_wrapped(|ui| {
            for ch in [
                "€", "£", "¥", "©", "®", "™", "±", "≠", "≤", "≥", "÷", "×", "∞", "µ", "α", "β", "π", "Σ", "Ω", "°", "•", "…", "→", "←", "↑", "↓",
                "✓", "★", "½", "¼",
            ] {
                // No bundled face has ✓: the button paints a code-drawn check instead of a tofu box.
                if crate::widgets::glyph_button(ui, ch.chars().next().unwrap_or('?'), &format!("Insert {ch}")).clicked() {
                    act(app, "insert.symbol", json!({"char": ch}));
                }
            }
        });
    });
}

pub(super) fn draw(app: &mut SheetApp, ui: &mut Ui) {
    let tool = app.session.draw_tool.clone();
    let __k = big_button(ui, Icon::Lasso, "Select\nObjects", "Select and move ink and shapes", false);
    control_keytip(app, ui, &__k, "draw.lasso");
    if __k.clicked() {
        act(app, "draw.lasso", json!({}));
    }
    sep(ui);
    for (label, color) in [("Pen\nBlue", "#1F5FC9"), ("Pen\nBlack", "#000000"), ("Pen\nRed", "#D13B2F"), ("Highlighter", "#F2E33A")] {
        let on = tool == "pen" && app.session.draw_color.eq_ignore_ascii_case(color);
        let icon = if label == "Highlighter" { Icon::Highlighter } else { Icon::Ink(egui::Color32::from_hex(color).unwrap_or(egui::Color32::BLACK)) };
        let r = big_button(ui, icon, label, "Draw with ink", false);
        if on {
            ui.painter().rect_stroke(r.rect, 5.0, Stroke::new(2.0, Tokens::get(ui.ctx()).accent), StrokeKind::Inside);
        }
        if r.clicked() {
            let width = if label == "Highlighter" { 12.0 } else { 2.0 };
            act(app, "draw.pen", json!({"on": !on, "color": color, "width": width}));
        }
    }
    let er = big_button(ui, Icon::Eraser, "Eraser", "Erase ink strokes", false);
    if tool == "eraser" {
        ui.painter().rect_stroke(er.rect, 5.0, Stroke::new(2.0, Tokens::get(ui.ctx()).accent), StrokeKind::Inside);
    }
    if er.clicked() {
        act(app, "draw.eraser", json!({}));
    }
    sep(ui);
    let __k = big_button(ui, Icon::InkToShape, "Ink to\nShape", "Convert the last ink stroke to a shape", false);
    control_keytip(app, ui, &__k, "draw.inkToShape");
    if __k.clicked() {
        act(app, "draw.inkToShape", json!({}));
    }
}

/// Excel's Shapes gallery: the shapes themselves, drawn as they will appear, in sections.
pub(super) const SHAPE_SECTIONS: &[(&str, &[(&str, &str)])] = &[
    ("Lines", &[("Line", "line"), ("Arrow", "arrow")]),
    ("Rectangles", &[("Rectangle", "rectangle"), ("Rounded Rectangle", "roundedRectangle")]),
    (
        "Basic Shapes",
        &[
            ("Text Box", "textBox"),
            ("Oval", "ellipse"),
            ("Triangle", "triangle"),
            ("Right Triangle", "rightTriangle"),
            ("Parallelogram", "parallelogram"),
            ("Trapezoid", "trapezoid"),
            ("Diamond", "diamond"),
            ("Pentagon", "pentagon"),
            ("Hexagon", "hexagon"),
            ("Octagon", "octagon"),
            ("Cross", "plus"),
        ],
    ),
    (
        "Block Arrows",
        &[("Arrow: Right", "rightArrow"), ("Arrow: Left", "leftArrow"), ("Arrow: Up", "upArrow"), ("Arrow: Down", "downArrow"), ("Chevron", "chevron")],
    ),
    ("Stars and Banners", &[("Star: 5 Points", "star5")]),
];

/// An Insert › chart menu as Excel has it: sections of thumbnails, each the real chart drawn by the
/// renderer from a sample sheet, then More Charts…, which opens Insert Chart.
/// The chart galleries' picture side (the gallery holds itself to its cards' width).
const THUMB_SIDE: f32 = 56.0;
/// A chart card with the gap after it, and the gap alone (measured on the 0.20.21 gate shots).
const CARD_PITCH: f32 = 63.0;
const CARD_GAP: f32 = 4.5;

fn chart_gallery(app: &mut SheetApp, ui: &mut Ui, name: &str, sections: crate::chart_thumbs::Sections) {
    use waraq_ui::menu::{GalleryEntry, GallerySection, MenuGallery};
    use waraq_ui::primitives::ContentPainterCx;
    type Paint = Box<dyn Fn(&ContentPainterCx<'_>, egui::Rect)>;
    let lang = app.ui.language;
    let painters: Vec<Vec<Paint>> = sections
        .iter()
        .map(|(_, types)| {
            types
                .iter()
                .map(|ty| {
                    let ty = *ty;
                    Box::new(move |cx: &ContentPainterCx<'_>, rect: egui::Rect| {
                        crate::chart_thumbs::paint(&cx.painter, rect, ty);
                    }) as Paint
                })
                .collect()
        })
        .collect();
    let entries: Vec<Vec<GalleryEntry<'_>>> = sections
        .iter()
        .zip(&painters)
        .map(|((_, types), paints)| types.iter().zip(paints).map(|(ty, paint)| GalleryEntry::new(lang.tr(ty.label).to_owned(), paint.as_ref())).collect())
        .collect();
    let parts: Vec<GallerySection<'_>> =
        sections.iter().zip(&entries).map(|((heading, _), row)| GallerySection::new(lang.tr(heading).to_owned(), row.as_slice())).collect();
    // Small tiles, at most three a row (Pie and Scatter only as wide as their longest section),
    // each named in its tooltip and as its accessible name.
    let columns = sections.iter().map(|(_, types)| types.len()).max().unwrap_or(1).clamp(1, 3);
    // TEMPORARY (until waraq-libs sizes the popup in Arabic): the shared gallery is as wide as its
    // cards, or as its widest heading or "More Charts…" row (text plus 56 points), but the Arabic
    // popup around it still stretches to about 600 points. Hold the menu to that same width.
    let font = egui::TextStyle::Body.resolve(ui.style());
    let widest = sections
        .iter()
        .map(|(heading, _)| lang.tr(heading))
        .chain(std::iter::once(lang.tr("More Charts…")))
        .map(|text| ui.painter().layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::WHITE).size().x.ceil() + 56.0)
        .fold(0.0_f32, f32::max);
    ui.set_max_width((columns as f32 * CARD_PITCH - CARD_GAP).max(widest));
    let out = MenuGallery::new(lang.tr(name).to_owned(), &parts)
        .columns(columns)
        .thumb_side(THUMB_SIDE)
        .captions_as_tooltips()
        .more(lang.tr("More Charts…").to_owned())
        .show(ui);
    if let Some((section, entry)) = out.picked
        && let Some(ty) = sections.get(section).and_then(|(_, types)| types.get(entry))
    {
        act(app, "insert.chart", json!({"type": ty.kind, "subtype": ty.subtype}));
        ui.close();
    }
    if out.more {
        act(app, "insert.recommendedCharts", json!({}));
        ui.close();
    }
}

fn shapes_gallery(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    ui.set_width(250.0);
    for (title, items) in SHAPE_SECTIONS {
        crate::rtl::scope(ui, |ui| {
            ui.label(egui::RichText::new(lang.tr(title)).strong().small());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
                for (name, key) in *items {
                    let label = lang.tr(name);
                    let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::click());
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                    if resp.hovered() {
                        ui.painter().rect_filled(rect, 3.0, t.hover);
                    }
                    paint_shape_thumb(ui.painter(), rect.shrink(5.0), key, t.text);
                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(label);
                    if resp.clicked() {
                        act(app, "insert.shape", json!({"kind": key}));
                        ui.close();
                    }
                }
            });
        });
        ui.add_space(4.0);
    }
}

/// A shape as the gallery shows it: its outline in the text colour, unfilled.
fn paint_shape_thumb(p: &egui::Painter, r: egui::Rect, key: &str, ink: egui::Color32) {
    use sheetswaraq_engine::model::ShapeKind;
    let stroke = Stroke::new(1.3, ink);
    match key {
        "line" => {
            p.line_segment([r.left_top(), r.right_bottom()], stroke);
        }
        "arrow" => {
            p.line_segment([r.left_top(), r.right_bottom()], stroke);
            let d = (r.right_bottom() - r.left_top()).normalized();
            let n = vec2(-d.y, d.x);
            let tip = r.right_bottom();
            p.add(egui::epaint::PathShape::convex_polygon(vec![tip, tip - d * 5.0 + n * 3.0, tip - d * 5.0 - n * 3.0], ink, Stroke::NONE));
        }
        "rectangle" => {
            p.rect_stroke(r, 0.0, stroke, StrokeKind::Inside);
        }
        "roundedRectangle" => {
            p.rect_stroke(r, 4.0, stroke, StrokeKind::Inside);
        }
        "textBox" => {
            p.rect_stroke(r, 0.0, stroke, StrokeKind::Inside);
            p.text(r.center(), egui::Align2::CENTER_CENTER, "A", crate::theme::ui_font(10.0), ink);
        }
        "ellipse" => {
            p.add(egui::Shape::ellipse_stroke(r.center(), r.size() / 2.0, stroke));
        }
        "triangle" => {
            p.add(egui::epaint::PathShape::closed_line(vec![egui::pos2(r.center().x, r.top()), r.right_bottom(), r.left_bottom()], stroke));
        }
        other => {
            if let Some(kind) = ShapeKind::from_key(other) {
                crate::chartview::paint_outline_shape(p, r, kind, egui::Color32::TRANSPARENT, stroke);
            }
        }
    }
}
