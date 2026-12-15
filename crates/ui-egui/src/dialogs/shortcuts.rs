use super::Dialog;
use crate::theme::{self, Tokens};

/// The keyboard shortcuts the grid understands, by group. Keys are shown as typed on Windows
/// (Cmd stands in for Ctrl on a Mac); descriptions go through the language catalogs.
const GROUPS: &[(&str, &[(&str, &str)])] = &[
    (
        "Workbook",
        &[
            ("Ctrl+N", "New"),
            ("Ctrl+O", "Open"),
            ("Ctrl+S", "Save"),
            ("Ctrl+Shift+S", "Save As"),
            ("Ctrl+P", "Print"),
            ("Ctrl+W", "Close"),
            ("Ctrl+Z", "Undo"),
            ("Ctrl+Y", "Redo"),
        ],
    ),
    (
        "Editing",
        &[
            ("F2", "Edit the active cell"),
            ("Ctrl+B", "Bold"),
            ("Ctrl+I", "Italic"),
            ("Ctrl+U", "Underline"),
            ("Ctrl+D", "Fill Down"),
            ("Ctrl+R", "Fill Right"),
            ("Ctrl+E", "Flash Fill"),
            ("Ctrl+;", "Insert today's date"),
            ("Ctrl+K", "Insert Link"),
            ("Ctrl+1", "Format Cells"),
        ],
    ),
    (
        "Find and move",
        &[
            ("Ctrl+F", "Find"),
            ("Ctrl+H", "Replace"),
            ("Ctrl+G", "Go To"),
            ("Ctrl+A", "Select All"),
            ("Ctrl+Shift+F", "Filter"),
            ("Ctrl+`", "Show Formulas"),
        ],
    ),
    (
        "Rows, columns and tables",
        &[
            ("Ctrl+9", "Hide Rows"),
            ("Ctrl+0", "Hide Columns"),
            ("Ctrl+Plus", "Insert cells, rows or columns"),
            ("Ctrl+Minus", "Delete cells, rows or columns"),
            ("Ctrl+T", "Table"),
            ("Ctrl+Shift+T", "AutoSum"),
            ("Ctrl+Q", "Quick Analysis"),
            ("Shift+F10", "Open the cell menu"),
        ],
    ),
];

/// Help ▸ Keyboard Shortcuts: a searchable list of the shortcuts above.
pub(super) fn shortcuts(ui: &mut egui::Ui, d: &mut Dialog) {
    let lang = crate::i18n::current(ui.ctx());
    let t = Tokens::get(ui.ctx());
    ui.add(egui::TextEdit::singleline(&mut d.search).hint_text(lang.tr("Search shortcuts")).desired_width(f32::INFINITY));
    ui.add_space(6.0);
    let needle = d.search.trim().to_lowercase();
    egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
        for (group, rows) in GROUPS {
            let shown: Vec<&(&str, &str)> =
                rows.iter().filter(|(keys, what)| needle.is_empty() || keys.to_lowercase().contains(&needle) || lang.tr(what).to_lowercase().contains(&needle)).collect();
            if shown.is_empty() {
                continue;
            }
            ui.add_space(6.0);
            ui.label(egui::RichText::new(lang.tr(group)).font(theme::ui_bold(13.5)).color(t.text));
            ui.add_space(2.0);
            egui::Grid::new(("shortcut_group", *group)).num_columns(2).spacing(egui::vec2(24.0, 4.0)).show(ui, |ui| {
                for (keys, what) in shown {
                    ui.label(egui::RichText::new(*keys).monospace().color(t.accent));
                    ui.label(lang.tr(what));
                    ui.end_row();
                }
            });
        }
    });
    ui.add_space(8.0);
    ui.label(egui::RichText::new(lang.tr("On a Mac, Cmd takes the place of Ctrl.")).small().color(t.text_dim));
}
