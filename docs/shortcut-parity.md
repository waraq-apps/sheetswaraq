# Shortcut parity (SheetsWaraq 0.20.21)

Windows keys; Excel for Mac equivalents are bound where noted in `keymap.rs`.
State: **done** = already there before 0.20.21, **added** = new in 0.20.21 (each has a test in
`tests/it/shortcut_parity.rs` or `tests/it/flash_fill_live.rs`), **missing** = not yet.

## Prediction (the owner's request)

| Key / gesture | Action | State |
|---|---|---|
| Type in the next column (1–2 examples) | Flash Fill live preview of the whole column in grey | added |
| Enter on the preview | Accept: fill the column | added |
| Esc on the preview | Put the preview away, keep the edit | added |
| Ctrl+E / Data ▸ Flash Fill | Flash Fill from the examples | done (now with options button) |
| Flash Fill Options button | Undo Flash Fill / Accept suggestions / Select all changed cells | added |
| Patterns | first letter, first word, last word, first+last, initials, join columns, split at a separator, header row skipped | added |
| Typing in a column | AutoComplete from the column's entries (Enter/Tab accepts) | done |
| Alt+↓ on a plain cell | Pick From Drop-down List: the column's entries | added |
| Alt+↓ on a list/filter cell | The validation list / filter menu | done |

## Editing and entry

| Key | Action | State |
|---|---|---|
| F2 | Edit the active cell | done |
| Enter / Shift+Enter, Tab / Shift+Tab | Enter and move | done |
| Alt+Enter | New line in the cell | done |
| Ctrl+Enter | Fill the selection with the entry | done |
| Ctrl+Shift+Enter | Array formula | done |
| Esc | Cancel the entry | done |
| F4 (in a formula) | Cycle $ references | done |
| F4 (on the sheet) | Repeat the last action | added |
| Ctrl+D / Ctrl+R | Fill down / right | done |
| Ctrl+; / Ctrl+Shift+: | Today's date / the time | done |
| Ctrl+' / Ctrl+Shift+" | Formula / value of the cell above | done |
| Ctrl+Z / Ctrl+Y | Undo / Redo | done |
| Ctrl+C / Ctrl+X / Ctrl+V | Copy / Cut / Paste | done |
| Ctrl+Alt+V | Paste Special | done |
| Delete / Backspace | Clear / clear and edit | done |
| Ctrl+- / Ctrl+Shift+= | Delete / Insert cells, rows, columns | done |
| Ctrl+K | Insert link | done |
| Shift+F2 / Ctrl+Shift+F2 | Note / threaded comment | done |
| Alt+= | AutoSum | done |
| Shift+F3 | Insert Function | done |
| F3 / Ctrl+F3 / Ctrl+Shift+F3 | Paste Name / Name Manager / Create from Selection | done |
| F7 | Spelling | done |
| Ctrl+Alt+Shift+P | Python mode | done |

## Formatting

| Key | Action | State |
|---|---|---|
| Ctrl+1 | Format Cells | done |
| Ctrl+B / I / U, Ctrl+2/3/4/5 | Bold / Italic / Underline / Strikethrough | done |
| Ctrl+Shift+F, Ctrl+Shift+P | Format Cells ▸ Font | done / added |
| Ctrl+Shift+~ ! @ # $ % ^ | General, Number, Time, Date, Currency, Percent, Scientific | done |
| Ctrl+Shift+& / Ctrl+Shift+_ | Outline border / no border | done |
| Ctrl+9 / Ctrl+Shift+9, Ctrl+0 / Ctrl+Shift+0 | Hide / unhide rows, columns | done |

## Selection and navigation

| Key | Action | State |
|---|---|---|
| Arrows, Ctrl+Arrows, Shift / Ctrl+Shift+Arrows | Move / jump / extend | done |
| Home, Ctrl+Home, Ctrl+End, Ctrl+Shift+Home/End, Shift+Home | Start, A1, last cell, extend | done |
| PgUp/PgDn, Alt+PgUp/PgDn | Screen up/down, left/right | done |
| Ctrl+PgUp / Ctrl+PgDn | Previous / next sheet | done |
| Ctrl+Space / Shift+Space / Ctrl+A | Column / row / all | done |
| Ctrl+Shift+8, Ctrl+. | Current region, next corner | done |
| Ctrl+[ / Ctrl+] (with Shift: all levels) | Precedents / dependents | done |
| Shift+Backspace | Keep only the active cell selected | added |
| Ctrl+Backspace | Scroll to the active cell | added |
| Ctrl+\ / Ctrl+Shift+\| | Row / column differences | added |
| Ctrl+Shift+O | Cells with notes | added |
| Alt+; | Visible cells only | added |
| F5 / Ctrl+G, Shift+F5 / Ctrl+F, Ctrl+H | Go To, Find, Replace | done |
| Shift+F4 | Find next (last search) | added |
| F8 / Shift+F8 | Extend / Add to selection | done |
| Ctrl+Tab / Ctrl+F6 (Shift: back) | Next / previous workbook window | added |

## Data, formulas, view, file

| Key | Action | State |
|---|---|---|
| Ctrl+T / Ctrl+L | Create table | done |
| Ctrl+Shift+L | Filter on/off | done |
| Ctrl+Alt+L | Reapply filter and sort | added |
| Alt+Shift+→ / ← | Group / ungroup | done |
| Ctrl+8 | Show / hide outline symbols | added |
| Ctrl+6 | Show / hide objects | done |
| Ctrl+` | Show formulas | done |
| F9 / Shift+F9 / Ctrl+Alt+F9 | Calculate | done |
| Ctrl+Q | Quick Analysis | done |
| Alt+F1 / F11 | Chart of the selection | done / added |
| Shift+F11 / Alt+Shift+F1 | New sheet | done |
| Alt+F8 / Alt+F11 | Macros / macro editor | done / added |
| Shift+F10 | Context menu | done |
| Alt+Shift+F10 | Error checking | done |
| Ctrl+Shift+U | Expand formula bar | done |
| Ctrl+F1 | Collapse ribbon | done |
| Alt / F10 | Key tips | done |
| Ctrl+Alt+= / Ctrl+Alt+- | Zoom in / out | done |
| Ctrl+N / Ctrl+O / Ctrl+S / Ctrl+W / Ctrl+F4 | New / Open / Save / Close | done |
| F12 / Shift+F12 / Ctrl+F12 | Save As / Save / Open | done / added / added |
| Alt+F2 / Alt+Shift+F2 | Save As / Save | added |
| Ctrl+P / Ctrl+F2 | Print / Print preview | done / added |

## Still missing

| Key | Action | Why not yet |
|---|---|---|
| Ctrl+Shift+PgUp / PgDn | Group sheets (select several sheets) | the engine has one active sheet; multi-sheet selection is its own feature |
| Ctrl+/ | Select the current array | needs a dynamic-array spill lookup on the selection |
| F6 / Shift+F6 | Move between panes, ribbon, status bar | needs a focus ring across the window's areas |
| Ctrl+Shift+A | Insert the function's argument names | needs the editor to write the signature into the formula |
