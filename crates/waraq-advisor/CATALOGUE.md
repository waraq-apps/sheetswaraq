# The advisor: catalogue format, matching rules, panel

Everything an app needs to have «المستشار», whatever it is written in. The Rust engine is this crate;
`tools/advisor/score.py` is the same matching in Python. An app in another language (PDFWaraq is C#)
reads the same file format and follows the same rules.

## The catalogue file

UTF-8 JSON. `lexicon.json` (this crate, `src/`) goes with it and is shared by all apps.

```json
{"app": "sheets", "schema": 1, "actions": [ … ]}
```

| Field | Meaning |
|---|---|
| `id` | Unique, stable. Memory and tests refer to it. |
| `title` `{ar,en}` | Shown on cards and questions. Also counts as a way of asking. |
| `ar` `[]`, `en` `[]` | Ways of asking, as people type them. |
| `kw` `[]` | Words that support the action without asking for it alone. |
| `context` `[]` | `number`, `date`, `text`: the data in hand that makes it likelier. |
| `all` `[]` | Meaning rules. Each entry is words that must all be in the sentence. A leading `!` settles it alone. |
| `planned` | The app has no command yet: explained, never run. |
| `core` | An everyday action: ranks a little higher. |
| `run` | What it does (below). |

### `run`

Exactly one of:

| Key | Value |
|---|---|
| `builtin` | A name the app implements in code. |
| `steps` | `[[command, params], …]`, run as one undo. |
| `options` | `[{"title": {ar,en}, "steps": […]}, …]`: one card each; a card that fails on this data is left out. |
| `formula` | `{"f": "=SUM({body:a})", "header": {ar,en}, "place": "fill" \| "cell" \| "total", "format"?: code}` |
| `dialog` | A window name, with optional `dialogParams`. |
| `guide` | `{"ar": [steps], "en": [steps]}`: how to do it by hand. |

`params`, beside them: `[{"n": name, "type": "column"|"number"|"text"|"color"|"choice", "kind"?: "any"|"number"|"date"|"text", "ask": {ar,en}, "choices"?: [{"value", "label": {ar,en}}]}]`.
A parameter the sentence already gives is not asked. A column parameter only one column fits is not asked.

### Placeholders

Filled in any string of `params` and `f`. Braces that name nothing stay.

| Placeholder | Value (header row 1, data A1:C6) |
|---|---|
| `{range}` | `A1:C6` |
| `{range_plus}` | with the next column: `A1:D6` |
| `{body_all}` `{body_range}` `{range_data}` | `A2:C6` |
| `{header_range}` | `A1:C1` |
| `{header}` | `true` / `false` |
| `{a}` `{b}` `{c}` | column letter of that parameter |
| `{body:a}` `{body$:a}` | `B2:B6`, `$B$2:$B$6` |
| `{r}` `{row1}` / `{r-1}` | first body row `2` / the one above |
| `{hrow}` `{last}` | header row, last row |
| `{new}` | first free column right of the data |
| `{sel}` `{sel_rows}` `{sel_cols}` `{cell}` | the selection, `3:5`, `B:C`, the active cell |
| `{today}` | `yyyy-mm-dd` |
| `{n}` `{m}` `{amount}` | a number parameter (stays a number when it is the whole string) |
| `{text}` `{with}` `{color}` | the parameter of that name (`#RRGGBB` for colour) |

## Understanding a sentence

1. **Fold** both the sentence and every way of asking: lower case; drop Arabic diacritics and tatweel;
   `أإآٱ→ا`, `ى ئ ی→ي`, `ة→ه`, `ؤ→و`, `ک→ك`; Arabic and Persian digits → `0-9`, `٫→.`; punctuation is
   a space; a space between digits and letters; `###…` reads as the word `hashes`.
2. **Stem**: take off one of `وهال وبال وكال هال بال كال وال فال ولل لل ال` (leaving 2+ letters), else a
   leading `و` from a word of 4+; then `ها`/`هم` from a word of 5+.
3. **Fillers** (`lexicon.json`) are dropped. **Synonym groups** map each word to its group's first word
   (dialect, MSA and English together), also after removing a pronoun ending or a joined `ب`.
4. **Typing slips**: a word of 4+ letters the catalogue does not know matches known words within
   edit distance 1 (2 for 7+ letters), swapped neighbours counting once; sureness 0.85 / 0.65.

### Score

Weight of a meaning: `ln(1 + actions / actions_that_use_it)`, ×0.7 if in `weak`, ×0.2 if a number.
An unknown typed word weighs 2.5 (0.6 if a number).

For each way of asking: recall = matched weight of the phrase / its weight; precision = typed weight
it used / all typed weight; `s = 2.2·p·r / (1.2·p + r)`, plus `0.07` per typed word used (max 4),
`+0.15` same meanings in the same order, `+0.1` same words. The action takes its best phrase.

Then, per action:
- a rule of `all` met (`met` = its number of meanings, 3 for `!`): `s = max(s, 0.42 + 0.2·min(met,3)) + 0.12·met`;
- an opposite (merge/split, …) said when the action's title names the other: `−0.35`;
- `+0.05` per `kw` word present (max 2); `+0.04` context; `+0.1` core;
- planned `−0.05`; runnable (no `guide`) `+0.02`; `+0.02` per earlier choice, max `0.08`.

Keep `s ≥ 0.45`, best first, catalogue order between equals.

**Ask which** when others are within `0.1` of the best (at most 3 shown), unless the best is `≥ 1.3`
and strictly ahead.

## The flow

sentence → which action (ask if close) → missing parameters, one question each → 2-3 option cards,
each with one line computed from the real data → «نفّذ» runs the picked one as one undo → «تم — تراجع».

Rules every app keeps:
- Previews are worked out on a copy; nothing changes before «نفّذ».
- Before sums, sorts and formulas, numbers typed as text are pointed out and a fix offered.
- A command that writes files or can't be undone says so and offers no undo button.
- Nothing is sent anywhere. The choice counts stay in the app's own settings file.

## The panel (approved design)

Docked right in Arabic, left in English, about 320 px. Header: the identity's sparkle leaf, «المستشار», a `Alt+Q` chip,
close. The user's words in a bubble; the advisor's question or lead line; 2-3 radio cards, each a
title and one line; a blue «نفّذ» and a plain «معاينة». At the foot: suggestion chips (summary by
group first), the box «اكتب ما تريد…» with send, and a green dot «يعمل بدون إنترنت». After applying,
«✓ تم — ↶ تراجع» over the foot of the document.

## Testing matching

Tab-separated files: `sentence<TAB>id|id`. `tests/sheets_phrasings.tsv` (must stay ≥90 % first guess,
≥98 % in the first three) was used to tune the rules; `tests/sheets_blind.tsv` was not, and is the
honest measure.

```
python tools/advisor/hitrate.py
```
