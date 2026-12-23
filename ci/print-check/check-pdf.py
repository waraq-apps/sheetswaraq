#!/usr/bin/env python3
"""Waraq release print check, part 2 of 2 (shared by every Waraq program).

Reads the manifest a program's own print test wrote (one entry per PDF: each job as sent, what
the file printer made of it, and the program's own export) and checks each PDF:

  * page count equals the program's laid-out count;
  * every page has the expected paper size and orientation (MediaBox with /Rotate, within 3 pt);
  * no page is blank (it has ink when drawn);
  * Arabic text is present where the entry says so: U+0600..U+06FF in the extracted text, or,
    for a printer's output that keeps no text layer, every page drawn like the job as sent
    (`source`), whose Arabic is checked as text;
  * with `source`, every printed page looks like the page sent (same drawing, scaled to fit).

Manifest (JSON): {"entries": [{"label": "...", "file": "...", "pages": 3,
    "page_size": [595.3, 841.9], "arabic": true, "source": "optional: the PDF as sent"}, ...]}
`page_size` is width x height in points as the page should read (landscape: width > height).

Usage: python check-pdf.py manifest.json [--pictures DIR]   (needs `pip install pypdf pypdfium2`)
--pictures writes every page as a PNG for the design gate.
Exit status 1 if any check fails; every result is printed either way.
"""
import json
import os
import sys

import pypdfium2 as pdfium
from pypdf import PdfReader

TOLERANCE = 3.0  # points
SAME_DRAWING = 0.90  # correlation of a printed page with the page sent
SIDE = 300  # pixels on the long side for comparing pages


def page_size(page):
    box = page.mediabox
    w, h = float(box.width), float(box.height)
    if int(page.get("/Rotate", 0) or 0) % 180 == 90:
        w, h = h, w
    return w, h


def grey_pages(path):
    """Every page as a list of 0..255 grey values at SIDE px on its long side, plus (w, h)."""
    doc = pdfium.PdfDocument(path)
    out = []
    for i in range(len(doc)):
        page = doc[i]
        w, h = page.get_size()
        scale = SIDE / max(w, h)
        img = page.render(scale=scale, grayscale=True).to_pil().convert("L")
        out.append(img)
    return out


def ink(img):
    """Share of pixels that are not white."""
    data = img.getdata()
    return sum(1 for v in data if v < 200) / max(1, len(data))


def correlation(a, b):
    b = b.resize(a.size)
    xa, xb = list(a.getdata()), list(b.getdata())
    n = len(xa)
    ma, mb = sum(xa) / n, sum(xb) / n
    cov = sum((x - ma) * (y - mb) for x, y in zip(xa, xb))
    va = sum((x - ma) ** 2 for x in xa)
    vb = sum((y - mb) ** 2 for y in xb)
    return cov / ((va * vb) ** 0.5) if va and vb else 0.0


def fonts_note(reader):
    fonts, mapped = set(), set()
    for page in reader.pages:
        res = page.get("/Resources") or {}
        for _, ref in (res.get("/Font") or {}).items():
            f = ref.get_object()
            name = str(f.get("/BaseFont", "?"))
            fonts.add(name)
            if "/ToUnicode" in f:
                mapped.add(name)
    return f"{len(fonts)} fonts, {len(mapped)} with a text map"


def check(entry, pictures):
    label, path = entry["label"], entry["file"]
    problems, notes = [], []
    reader = PdfReader(path)
    pages = reader.pages
    if len(pages) != entry["pages"]:
        problems.append(f"{len(pages)} pages, expected {entry['pages']}")
    want = entry.get("page_size")
    text = ""
    for i, page in enumerate(pages, 1):
        w, h = page_size(page)
        if want and (abs(w - want[0]) > TOLERANCE or abs(h - want[1]) > TOLERANCE):
            problems.append(f"page {i} is {w:.1f} x {h:.1f} pt, expected {want[0]:.1f} x {want[1]:.1f}")
        try:
            text += page.extract_text() or ""
        except Exception as e:
            notes.append(f"page {i} text not readable: {e}")
    drawn = grey_pages(path)
    for i, img in enumerate(drawn, 1):
        if ink(img) < 0.002:
            problems.append(f"page {i} is blank")
        if pictures:
            stem = os.path.splitext(os.path.basename(path))[0]
            img.save(os.path.join(pictures, f"{stem}-page{i}.png"))
    arabic = sum(1 for c in text if "\u0600" <= c <= "\u06ff")
    matched = None
    if entry.get("source"):
        sent = grey_pages(entry["source"])
        scores = [correlation(s, p) for s, p in zip(sent, drawn)]
        matched = bool(scores) and len(sent) == len(drawn) and min(scores) >= SAME_DRAWING
        notes.append("looks like the page sent: " + ", ".join(f"{x:.3f}" for x in scores))
        if not matched:
            problems.append(f"a printed page does not look like the page sent (need {SAME_DRAWING})")
    if entry.get("arabic") and arabic == 0:
        if matched:
            notes.append("no text layer from the printer (" + fonts_note(reader) + "); its Arabic is drawn as in the job sent")
        else:
            problems.append("no Arabic text found (" + fonts_note(reader) + ")")
    size = f"{page_size(pages[0])[0]:.0f}x{page_size(pages[0])[1]:.0f}" if len(pages) else "-"
    status = "OK  " if not problems else "FAIL"
    print(f"{status} {label}: {len(pages)} pages, {size} pt, {arabic} Arabic letters as text ({path})")
    for n in notes:
        print(f"     . {n}")
    for p in problems:
        print(f"     - {p}")
    return not problems


def main():
    args = sys.argv[1:]
    pictures = None
    if "--pictures" in args:
        i = args.index("--pictures")
        pictures = args[i + 1]
        os.makedirs(pictures, exist_ok=True)
        del args[i : i + 2]
    manifest = json.load(open(args[0], encoding="utf-8"))
    entries = manifest["entries"]
    if not entries:
        print("FAIL the manifest has no entries")
        return 1
    ok = all([check(e, pictures) for e in entries])
    print("print-check: all passed" if ok else "print-check: FAILED")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
