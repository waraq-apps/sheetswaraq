//! The block of data the advisor works on: the selection, or the region around the active cell.

use sheetswaraq_engine::core::{CellRef, RangeRef, Value, col_to_letters};
use sheetswaraq_engine::model::{Sheet, Workbook};
use sheetswaraq_engine::{Session, display, selection};
use waraq_advisor::{Column, L, Table};

/// Rows looked at to tell what a column holds.
const SAMPLED_ROWS: u32 = 2000;
/// Rows and columns a preview shows.
const PREVIEW_ROWS: usize = 5;
const PREVIEW_COLS: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Number,
    Date,
    Text,
}

impl Kind {
    /// The name the catalogue uses.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Number => "number",
            Kind::Date => "date",
            Kind::Text => "text",
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Col {
    pub index: u32,
    /// Its letters, as commands take it.
    pub key: String,
    /// Its header, or «العمود B».
    pub name: String,
    pub kind: Kind,
}

#[derive(Clone, Debug)]
pub(super) struct Data {
    pub range: RangeRef,
    pub header: bool,
    pub cols: Vec<Col>,
}

pub(super) fn no_data() -> L {
    L::new("ما لقيت بيانات. اختر خلية داخل الجدول ثم أعد الطلب.", "I found no data. Click a cell inside your table and ask again.")
}

fn filled(sheet: &Sheet, c: CellRef) -> bool {
    !sheet.value(c).is_empty()
}

/// The selected block when more than one cell is selected, else the region around the active cell,
/// else everything used.
fn block(session: &Session) -> Option<(RangeRef, &Workbook, &Sheet)> {
    let doc = session.active()?;
    let sheet = doc.wb.active()?;
    let used = sheet.used_range()?;
    let picked = doc.selection.ranges.last().copied().filter(|r| !r.is_single()).and_then(|r| r.intersection(&used));
    let range = picked.unwrap_or_else(|| {
        let region = selection::current_region(sheet, doc.selection.active);
        if region.is_single() && !filled(sheet, region.start) { used } else { region }
    });
    range.iter().take(100_000).any(|c| filled(sheet, c)).then_some((range, doc.wb.as_ref(), sheet))
}

fn kind(wb: &Workbook, sheet: &Sheet, range: RangeRef, header: bool, col: u32) -> Kind {
    let first = range.start.row + u32::from(header);
    let (mut numbers, mut dates, mut others) = (0u32, 0u32, 0u32);
    for row in first..=range.end.row.min(first.saturating_add(SAMPLED_ROWS)) {
        let c = CellRef::new(row, col);
        match sheet.value(c) {
            Value::Empty => {}
            Value::Number(_) => {
                numbers += 1;
                let shown = display::cell_text(wb, sheet, c);
                // A date shows separators after its first character ("-5" is a number).
                if shown.chars().skip(1).any(|x| x == '/' || x == '-') {
                    dates += 1;
                }
            }
            _ => others += 1,
        }
    }
    if numbers == 0 || others > numbers {
        Kind::Text
    } else if dates * 2 > numbers {
        Kind::Date
    } else {
        Kind::Number
    }
}

/// A first row of words above other rows is a header.
fn has_header(sheet: &Sheet, range: RangeRef) -> bool {
    let row = |c: u32| sheet.value(CellRef::new(range.start.row, c));
    let columns = range.start.col..=range.end.col;
    range.height() >= 2 && columns.clone().all(|c| matches!(row(c), Value::Text(_) | Value::Empty)) && columns.clone().any(|c| !row(c).is_empty())
}

pub(super) fn read(session: &Session) -> Result<Data, L> {
    let (range, wb, sheet) = block(session).ok_or_else(no_data)?;
    let header = has_header(sheet, range);
    let cols = (range.start.col..=range.end.col)
        .take(200)
        .map(|index| {
            let key = col_to_letters(index);
            let title = if header { display::cell_text(wb, sheet, CellRef::new(range.start.row, index)) } else { String::new() };
            let name = if title.trim().is_empty() { format!("العمود {key}") } else { title.trim().to_string() };
            Col { index, name, kind: kind(wb, sheet, range, header, index), key }
        })
        .collect();
    Ok(Data { range, header, cols })
}

impl Data {
    pub fn columns(&self) -> Vec<Column> {
        self.cols.iter().map(|c| Column { key: c.key.clone(), name: c.name.clone() }).collect()
    }

    pub fn col(&self, key: &str) -> Option<&Col> {
        self.cols.iter().find(|c| c.key == key)
    }

    pub fn first_row(&self) -> u32 {
        self.range.start.row + u32::from(self.header)
    }

    /// The rows under the header.
    pub fn body(&self) -> RangeRef {
        RangeRef::new(CellRef::new(self.first_row(), self.range.start.col), self.range.end)
    }

    /// One column of the body.
    pub fn body_of(&self, col: &Col) -> RangeRef {
        RangeRef::new(CellRef::new(self.first_row(), col.index), CellRef::new(self.range.end.row, col.index))
    }
}

/// The first rows of `range` on the active sheet, as shown, leaving out hidden rows.
pub(super) fn sample(session: &Session, range: RangeRef) -> Option<Table> {
    let doc = session.active()?;
    let sheet = doc.wb.active()?;
    let last_col = range.end.col.min(range.start.col.saturating_add(PREVIEW_COLS - 1));
    let line = |row: u32| (range.start.col..=last_col).map(|c| display::cell_text(&doc.wb, sheet, CellRef::new(row, c))).collect::<Vec<_>>();
    let mut rows = (range.start.row..=range.end.row).filter(|r| !sheet.is_row_hidden(*r)).take(PREVIEW_ROWS + 1).map(line);
    let header = rows.next()?;
    Some(Table { header, rows: rows.collect() })
}
