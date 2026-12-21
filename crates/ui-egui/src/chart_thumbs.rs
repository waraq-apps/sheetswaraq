//! Chart thumbnails for the Insert › chart menus: each type is built by the engine from a small
//! sample workbook and painted by the chart renderer, so a thumbnail is the real chart in the
//! workbook's theme colours, not a drawing of one.

use std::cell::RefCell;
use std::collections::HashMap;

use egui::{Painter, Rect};
use serde_json::json;
use sheetswaraq_engine::Session;
use sheetswaraq_engine::model::{Chart, LegendPos};

/// One chart type in a menu: its name, and the engine's `type` and `subtype`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ChartType {
    pub label: &'static str,
    pub kind: &'static str,
    pub subtype: &'static str,
}

const fn t(label: &'static str, kind: &'static str, subtype: &'static str) -> ChartType {
    ChartType { label, kind, subtype }
}

/// A menu's sections, as Excel groups them: a heading and its chart types.
pub(crate) type Sections = &'static [(&'static str, &'static [ChartType])];

pub(crate) const COLUMN_BAR: Sections = &[
    ("2-D Column", &[t("Clustered Column", "column", ""), t("Stacked Column", "column", "stacked"), t("100% Stacked Column", "column", "stacked100")]),
    ("2-D Bar", &[t("Clustered Bar", "bar", ""), t("Stacked Bar", "bar", "stacked"), t("100% Stacked Bar", "bar", "stacked100")]),
];
pub(crate) const LINE_AREA: Sections = &[
    (
        "2-D Line",
        &[
            t("Line", "line", ""),
            t("Stacked Line", "line", "stacked"),
            t("100% Stacked Line", "line", "stacked100"),
            t("Line with Markers", "line", "markers"),
            t("100% Stacked Line with Markers", "line", "stacked100Markers"),
        ],
    ),
    ("2-D Area", &[t("Area", "area", ""), t("Stacked Area", "area", "stacked"), t("100% Stacked Area", "area", "stacked100")]),
];
pub(crate) const PIE: Sections = &[("2-D Pie", &[t("Pie", "pie", "")]), ("Doughnut", &[t("Doughnut", "doughnut", "")])];
pub(crate) const SCATTER: Sections =
    &[("Scatter", &[t("Scatter", "scatter", ""), t("Scatter with Lines", "scatter", "lines")]), ("Bubble", &[t("Bubble", "bubble", "")])];
pub(crate) const STATISTIC: Sections =
    &[("Histogram", &[t("Histogram", "histogram", ""), t("Pareto", "pareto", "")]), ("Box and Whisker", &[t("Box & Whisker", "boxWhisker", "")])];
pub(crate) const HIERARCHY: Sections = &[
    ("Hierarchy", &[t("Treemap", "treemap", ""), t("Sunburst", "sunburst", "")]),
    ("Waterfall and Funnel", &[t("Waterfall", "waterfall", ""), t("Funnel", "funnel", "")]),
    ("Other", &[t("Radar", "radar", ""), t("Stock", "stock", ""), t("Combo", "combo", "")]),
];

/// The block of the sample sheet a chart type is drawn from.
fn sample_range(kind: &str) -> &'static str {
    match kind {
        "scatter" | "bubble" => "F1:H6",
        "stock" => "J1:N6",
        "waterfall" | "funnel" => "P1:Q6",
        "histogram" | "pareto" | "boxWhisker" => "S1:S13",
        "pie" | "doughnut" | "treemap" | "sunburst" => "A1:B6",
        _ => "A1:D6",
    }
}

fn sample_session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    let blocks = [
        ("A1", json!([["", "A", "B", "C"], ["1", 4, 2.4, 2], ["2", 2.5, 4.4, 2], ["3", 3.5, 1.8, 3], ["4", 4.5, 2.8, 5], ["5", 3, 3.5, 4]])),
        ("F1", json!([["X", "Y", "Size"], [1, 2, 3], [2, 4.5, 6], [3, 3, 2], [4, 5.5, 5], [5, 4, 4]])),
        ("J1", json!([["Day", "Open", "High", "Low", "Close"], [1, 20, 26, 18, 24], [2, 24, 28, 21, 22], [3, 22, 25, 17, 19], [4, 19, 27, 18, 26], [5, 26, 30, 24, 28]])),
        ("P1", json!([["Step", "Value"], ["a", 10], ["b", 7], ["c", 5], ["d", 3], ["e", 2]])),
        ("S1", json!([["Value"], [2], [3], [3], [4], [4], [4], [5], [5], [6], [7], [8], [10]])),
    ];
    for (at, values) in blocks {
        let _ = s.run("range.setValues", json!({"range": at, "values": values}));
    }
    s
}

thread_local! {
    static SAMPLE: Session = sample_session();
    static CHARTS: RefCell<HashMap<(&'static str, &'static str), Option<(usize, Chart)>>> = RefCell::new(HashMap::new());
}

/// The chart `ty` builds from the sample sheet, without title, legend or axis titles.
fn chart(ty: ChartType) -> Option<(usize, Chart)> {
    CHARTS.with(|cache| {
        cache
            .borrow_mut()
            .entry((ty.kind, ty.subtype))
            .or_insert_with(|| {
                SAMPLE.with(|s| {
                    let params = json!({"type": ty.kind, "subtype": ty.subtype, "range": sample_range(ty.kind), "width": 160, "height": 120});
                    let (sheet, mut chart) = sheetswaraq_engine::cmd::insert::build_chart(s, &params).ok()?;
                    chart.title = None;
                    chart.legend = LegendPos::None;
                    chart.x_title = None;
                    chart.y_title = None;
                    Some((sheet, chart))
                })
            })
            .clone()
    })
}

/// Paints the thumbnail of `ty` in `rect`; `false` when the engine could not build it.
pub(crate) fn paint(p: &Painter, rect: Rect, ty: ChartType) -> bool {
    let Some((sheet, chart)) = chart(ty) else { return false };
    SAMPLE.with(|s| match s.active() {
        Some(doc) => {
            crate::chartview::paint_chart_thumb(p, rect, &doc.wb, sheet, &chart);
            true
        }
        None => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every chart type in the menus builds from the sample sheet: a thumbnail is never blank.
    #[test]
    fn every_menu_chart_type_builds_from_the_sample() {
        for sections in [COLUMN_BAR, LINE_AREA, PIE, SCATTER, STATISTIC, HIERARCHY] {
            for (_, types) in sections {
                for ty in *types {
                    assert!(chart(*ty).is_some(), "no thumbnail for {}", ty.label);
                }
            }
        }
    }
}
