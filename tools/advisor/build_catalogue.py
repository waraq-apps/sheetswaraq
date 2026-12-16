"""Writes the advisor catalogue the app loads: crates/ui-egui/src/advisor/sheets.json.

Run from the repository root:  python tools/advisor/build_catalogue.py <folder of the study files>
It checks every command, dialog and built-in name against the sources, so a typo fails here."""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8")

import catalogue_base as base
import cat_data, cat_formulas, cat_format, cat_sheet  # noqa: E401,F401  (each adds its actions)
from cat_personas import add_personas
from cat_concepts import add_concepts

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, "crates", "ui-egui", "src", "advisor", "sheets.json")

BUILTINS = {"find", "chartsheet", "pivotfield", "sort", "filter", "dedupe", "table", "chart", "pivot", "colors", "freeze", "split", "merge", "numfmt", "datefmt", "pdf", "shrink",
            "totals", "autofit", "clear", "summary", "subtotals", "lookup", "deleteBlankRows", "fillBlanks", "fillBlanksValue", "trim", "clean",
            "arabicNormalize", "westernDigits", "fixDates", "upper", "lower", "proper", "digitsOnly", "transpose", "serial", "wrapErrors",
            "toValues", "tafqit", "vatColumns", "chartstyle", "chartcolor"}
DIALOGS = {"sort", "advancedFilter", "goToSpecial", "find", "spelling", "subtotal", "analysisToolPak", "manageRules", "formatCells",
           "insertFunction", "comments", "insertLink", "pasteSpecial", "goTo", "nameManager", "goalSeek", "solver", "dataValidation",
           "protectSheet", "pageSetup", "insertPicture", "recordMacro", "macros"}


def sources(*folders):
    for folder in folders:
        for top, _, files in os.walk(os.path.join(ROOT, folder)):
            for f in files:
                if f.endswith(".rs"):
                    yield open(os.path.join(top, f), encoding="utf-8").read()


def known_commands():
    text = "\n".join(sources("crates/engine/src", "crates/ui-egui/src"))
    return set(re.findall(r'"((?:analysis|cell|chart|data|edit|file|formulas|home|insert|pageLayout|pivot|range|review|sheet|table|view|slicer|ui)\.[A-Za-z0-9]+)"', text))


# Rules of law written from memory and not yet checked against the current regulations: explained,
# never calculated, until someone has verified them.
UNVERIFIED = ("gratuity", "gosi_employee", "leave_balance_value", "hr_leave_balance", "sh_invoice_vat", "ac_gosi_payroll",
              "ac_withholding_tax", "ac_zakat_base", "ac_zakat_nisab_personal")
NOTE = {"ar": "ما أحسبها لك: قواعدها نظامية ولم نتحقق منها على الأنظمة الحالية بعد. خذ النسب والشروط من الجهة الرسمية، ثم اكتبها في خلايا وابن المعادلة عليها.",
        "en": "I don't calculate this yet: its rules are set by regulation and have not been checked against the current ones. Take the rates and conditions from the official source, put them in cells and build the formula on them."}


def hold_back(actions):
    missing = set(UNVERIFIED) - {a["id"] for a in actions}
    if missing:
        sys.exit("unknown unverified ids: %s" % missing)
    for a in actions:
        if a["id"] in UNVERIFIED:
            a["planned"] = True
            a["run"] = {"guide": {"ar": [NOTE["ar"]], "en": [NOTE["en"]]}}


def main():
    for a in base.ACTIONS:
        a["core"] = True
    add_personas(sys.argv[1])
    add_concepts(base.ACTIONS)
    hold_back(base.ACTIONS)
    commands, problems, seen = known_commands(), [], set()
    for a in base.ACTIONS:
        if a["id"] in seen:
            problems.append("twice: " + a["id"])
        seen.add(a["id"])
        run = a["run"]
        all_steps = list(run.get("steps", []))
        for o in run.get("options", []):
            all_steps += o["steps"]
        problems += ["%s: no command %s" % (a["id"], c) for c, _ in all_steps if c not in commands]
        if "builtin" in run and run["builtin"] not in BUILTINS:
            problems.append("%s: no builtin %s" % (a["id"], run["builtin"]))
        if "dialog" in run and run["dialog"] not in DIALOGS:
            problems.append("%s: no dialog %s" % (a["id"], run["dialog"]))
    if problems:
        sys.exit("\n".join(problems))
    head = {"app": "sheets", "schema": 1}
    lines = [json.dumps(a, ensure_ascii=False, separators=(",", ":")) for a in base.ACTIONS]
    body = json.dumps(head, ensure_ascii=False)[:-1] + ',"actions":[\n' + ",\n".join(lines) + "\n]}\n"
    json.loads(body)
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(body)
    planned = sum(1 for a in base.ACTIONS if a.get("planned"))
    guides = sum(1 for a in base.ACTIONS if "guide" in a["run"] and not a.get("planned"))
    phrases = sum(len(a["ar"]) + len(a["en"]) for a in base.ACTIONS)
    print("actions %d: run %d, guide %d, planned %d; phrases %d; %d KB" % (len(base.ACTIONS), len(base.ACTIONS) - planned - guides, guides, planned, phrases, len(body.encode()) // 1024))


main()
