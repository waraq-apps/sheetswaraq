#!/usr/bin/env python3
"""Waraq release print check, part 2 of 2 (shared by every Waraq program).

Reads the manifest a program's own print test wrote (one entry per PDF: the printer's output
for each job, and the program's own export) and checks each PDF:

  * page count equals the program's laid-out count;
  * every page has the expected paper size and orientation (MediaBox with /Rotate, within 3 pt);
  * no page is blank (each has text or drawn content);
  * Arabic text is present where the entry says so (U+0600..U+06FF in the extracted text).

Manifest (JSON): {"entries": [{"label": "...", "file": "...", "pages": 3,
    "page_size": [595.3, 841.9], "arabic": true}, ...]}
`page_size` is width x height in points as the page should read (landscape: width > height).

Usage: python check-pdf.py manifest.json   (needs `pip install pypdf`)
Exit status 1 if any check fails; every result is printed either way.
"""
import json
import sys

from pypdf import PdfReader

TOLERANCE = 3.0  # points


def page_size(page):
    box = page.mediabox
    w, h = float(box.width), float(box.height)
    if int(page.get("/Rotate", 0) or 0) % 180 == 90:
        w, h = h, w
    return w, h


def has_content(page, text):
    if text.strip():
        return True
    contents = page.get_contents()
    data = contents.get_data() if contents is not None else b""
    # A blank page's stream is empty or only state changes; drawing needs path or image operators.
    ops = data.replace(b"\n", b" ").split()
    drawing = {b"f", b"F", b"f*", b"S", b"s", b"B", b"B*", b"b", b"b*", b"Do", b"Tj", b"TJ", b"sh"}
    return any(op in drawing for op in ops)


def check(entry):
    label, path = entry["label"], entry["file"]
    problems = []
    reader = PdfReader(path)
    pages = reader.pages
    if len(pages) != entry["pages"]:
        problems.append(f"{len(pages)} pages, expected {entry['pages']}")
    want = entry.get("page_size")
    all_text = []
    for i, page in enumerate(pages, 1):
        w, h = page_size(page)
        if want and (abs(w - want[0]) > TOLERANCE or abs(h - want[1]) > TOLERANCE):
            problems.append(f"page {i} is {w:.1f} x {h:.1f} pt, expected {want[0]:.1f} x {want[1]:.1f}")
        try:
            text = page.extract_text() or ""
        except Exception as e:  # a page the reader cannot decode still counts for size and blanks
            text = ""
            print(f"  note: page {i} text not readable: {e}")
        all_text.append(text)
        if not has_content(page, text):
            problems.append(f"page {i} is blank")
    arabic = sum(1 for c in "".join(all_text) if "\u0600" <= c <= "\u06ff")
    if entry.get("arabic") and arabic == 0:
        problems.append("no Arabic text found")
    size = f"{page_size(pages[0])[0]:.0f}x{page_size(pages[0])[1]:.0f}" if len(pages) else "-"
    status = "OK  " if not problems else "FAIL"
    print(f"{status} {label}: {len(pages)} pages, {size} pt, {arabic} Arabic letters ({path})")
    for p in problems:
        print(f"     - {p}")
    return not problems


def main():
    manifest = json.load(open(sys.argv[1], encoding="utf-8"))
    entries = manifest["entries"]
    if not entries:
        print("FAIL the manifest has no entries")
        return 1
    ok = all([check(e) for e in entries])
    print("print-check: all passed" if ok else "print-check: FAILED")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
