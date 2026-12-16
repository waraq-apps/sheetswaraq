# waraq-advisor

«المستشار», the Advisor of the Waraq apps: type what you want in Arabic or English, answer what is
missing, pick one of the options and its preview, apply it, undo it with one click.

It works offline. There is no model and no network code here.

## Using it in an app

```toml
waraq-advisor = { path = "../waraq-advisor" }
```

1. Write a catalogue: a `static [ActionDef; N]` with each action's id, names, phrases and keywords.
2. Implement `Host`: `question` (what is missing), `proposals` (ways of doing it, each with a
   preview), `apply` and `undo`. Build proposals from the app's own commands and preview them on a
   copy of the document.
3. Keep one `Advisor` and draw it with `ui::panel` in a side panel.

The `ui` feature (default) needs egui 0.37; without it the engine has no UI dependency.

Matching folds Arabic spelling (hamza, alef, taa marbuta, diacritics, Arabic digits), strips
common prefixes and forgives one typo. A sentence that fits two actions about equally is put to the
user instead of guessed.

## Licence

MIT or Apache-2.0.
