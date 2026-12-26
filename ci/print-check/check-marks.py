"""Marks above and below Arabic letters (tanween, kasra) must not be cut off by a clip.

The print check compares what the printer made against the job sent, so a mark the program clips
away in the job itself passes there: both copies lack it. This reads the PDFs the program wrote
(the export and each job as sent), finds every glyph of the manifest's "marks" cells by the
ActualText of the span it is drawn in, and fails when a glyph's box reaches outside any clip it is
drawn under: the part outside is not on the page.

    python check-marks.py MANIFEST

Each manifest entry without a "source" is a PDF the program wrote; an entry with one is the
printer's copy of that source, which has no clips to read and is skipped.
Exit 1 when a mark cell is cut or is not found.
"""

import ctypes
import json
import sys
import unicodedata

import pypdfium2 as pdfium
import pypdfium2.raw as raw

TOLERANCE = 0.05  # points


def key(text):
    return "".join(c for c in unicodedata.normalize("NFKC", text)
                   if not c.isspace() and unicodedata.category(c) not in ("Cf",))


def actual_text(obj):
    for k in range(raw.FPDFPageObj_CountMarks(obj.raw)):
        mark = raw.FPDFPageObj_GetMark(obj.raw, k)
        size = ctypes.c_ulong(0)
        if raw.FPDFPageObjMark_GetParamBlobValue(mark, b"ActualText", None, 0, ctypes.byref(size)) and size.value:
            buf = (ctypes.c_ubyte * size.value)()
            raw.FPDFPageObjMark_GetParamBlobValue(mark, b"ActualText", buf, size.value, ctypes.byref(size))
            data = bytes(buf)
            return data.decode("utf-16-be" if data[:2] == b"\xfe\xff" else "utf-8", errors="replace")
        if raw.FPDFPageObjMark_GetParamStringValue(mark, b"ActualText", None, 0, ctypes.byref(size)) and size.value:
            buf = (ctypes.c_ubyte * size.value)()
            raw.FPDFPageObjMark_GetParamStringValue(mark, b"ActualText", buf, size.value, ctypes.byref(size))
            return bytes(buf).decode("utf-16-le").rstrip("\x00")
    return None


def clip_box(obj):
    """The intersection of the boxes of the clip paths the object is drawn under (the program
    clips with rectangles only), or None when it is not clipped."""
    cp = raw.FPDFPageObj_GetClipPath(obj.raw)
    if not cp:
        return None
    box = None
    for i in range(raw.FPDFClipPath_CountPaths(cp)):
        xs, ys = [], []
        for k in range(raw.FPDFClipPath_CountPathSegments(cp, i)):
            seg = raw.FPDFClipPath_GetPathSegment(cp, i, k)
            x, y = ctypes.c_float(), ctypes.c_float()
            raw.FPDFPathSegment_GetPoint(seg, ctypes.byref(x), ctypes.byref(y))
            xs.append(x.value)
            ys.append(y.value)
        if not xs:
            continue
        r = (min(xs), min(ys), max(xs), max(ys))
        box = r if box is None else (max(box[0], r[0]), max(box[1], r[1]), min(box[2], r[2]), min(box[3], r[3]))
    return box


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    manifest = json.load(open(sys.argv[1], encoding="utf-8"))
    cells = manifest.get("marks", [])
    if not cells:
        print("marks: no cells in the manifest")
        return 0
    failed = 0
    for e in manifest["entries"]:
        if e.get("source"):
            continue
        # The landscape job holds the Landscape sheet's cells; the export and the portrait job, Sheet1's.
        sheet = "Landscape" if "Landscape" in e["file"] else "Sheet1"
        sheet_cells = [c for c in cells if c["sheet"] == sheet]
        if not sheet_cells:
            continue
        try:
            doc = pdfium.PdfDocument(e["file"])
        except Exception as err:  # noqa: BLE001
            print(f"SKIP {e['label']}: {err}")
            continue
        wanted = {}
        for c in sheet_cells:
            wanted.setdefault(key(c["text"]), []).append(c["cell"])
        seen, cut = {}, {}
        for i in range(len(doc)):
            for o in doc[i].get_objects(filter=[raw.FPDF_PAGEOBJ_TEXT]):
                k = key(actual_text(o) or "")
                if k not in wanted:
                    continue
                left, b, right, top = o.get_bounds()
                if top - b < 0.3:
                    continue  # a space: no ink
                seen.setdefault(k, set()).add(i + 1)
                box = clip_box(o)
                if box and (b < box[1] - TOLERANCE or top > box[3] + TOLERANCE):
                    over = max(box[1] - b, top - box[3])
                    cut.setdefault(k, []).append((i + 1, round(left, 1), round(b, 1), round(top, 1), round(box[1], 1), round(box[3], 1), round(over, 2)))
        for k, names in wanted.items():
            label = f"{e['label']}: {sheet}!{'/'.join(names)} «{next(c['text'] for c in sheet_cells if key(c['text']) == k)}»"
            if k not in seen:
                print(f"MISS {label} not found")
                failed += 1
            elif k in cut:
                failed += 1
                print(f"FAIL {label}: {len(cut[k])} glyph(s) cut by the clip")
                for page, x, b, top, c0, c1, over in cut[k][:6]:
                    print(f"       page {page} x {x}: glyph {b}..{top} pt, clip {c0}..{c1} pt, {over} pt outside")
            else:
                print(f"OK   {label}: every glyph inside its clip (pages {sorted(seen[k])})")
    print("marks: none cut" if not failed else f"marks: {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
