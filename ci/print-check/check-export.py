"""The exe's own export (File > Export > Create PDF, press-print.ps1): a PDF with pages whose
text, read back as the reader's copy-paste sees it, holds every cell of the job the program sent
for the same sheet. Usage: check-export.py EXPORTED.pdf SENT.pdf"""
import os
import sys
import unicodedata

import pypdfium2 as pdfium

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from importlib import import_module

actual_text = import_module("check-marks").actual_text


def norm(s):
    s = unicodedata.normalize("NFKC", s)
    return "".join(ch for ch in s if not ch.isspace() and unicodedata.category(ch) != "Cf")


def spans(path):
    """Each glyph run's ActualText (the program wraps every cell's run in one), page by page."""
    doc = pdfium.PdfDocument(path)
    out = []
    for page in doc:
        seen = []
        for obj in page.get_objects(max_depth=4):
            text = (actual_text(obj) or "").lstrip("\ufeff")
            if text and (not seen or seen[-1] != text):
                seen.append(text)
        out.append(seen)
    return out


def main():
    exported, printed = sys.argv[1], sys.argv[2]
    got, want = spans(exported), spans(printed)
    print(f"export: {len(got)} page(s); the print of the same sheet: {len(want)}")
    if not got:
        print("FAIL export has no pages")
        return 1
    if not any(want):
        print("FAIL the job to compare with has no cell text runs (a printer's copy, not the job sent?)")
        return 1
    have = {norm(t) for page in got for t in page}
    missing = [t for page in want for t in page if norm(t) and norm(t) not in have]
    for t in missing[:10]:
        print(f"FAIL export lacks «{t}»")
    if missing:
        print(f"export: {len(missing)} cell(s) of the print missing")
        return 1
    print(f"export: all {sum(len(p) for p in want)} cell runs of the print are in it")
    return 0


if __name__ == "__main__":
    sys.exit(main())
