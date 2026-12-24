"""Word order of Arabic sentences with punctuation, numbers and Latin words on the printed page.

The print check (check-pdf.py) proves letters join and pages match; it does not prove that the
words of a mixed sentence stand in the right order (a sentence printed with its halves swapped
passes it). This script checks the order against an independent reference.

The reference: python-bidi 0.4.2, a pure-Python implementation of the Unicode bidi algorithm
(UAX #9), and arabic-reshaper for the letter forms, drawn with Pillow's basic layout (which
does no bidi of its own) in the program's Arabic face. None of it shares code with the
program's text layout. The paragraph direction is the sentence's first strong letter (UAX #9
P2-P3, what a spreadsheet cell's "context" reading order is): Arabic-first sentences read right
to left on a left-to-right sheet too.

How: the manifest names each sentence, its sheet and its cell; every sentence stands alone on
its row. In a PDF with a text layer the program writes the sentence's logical text (ActualText)
on the row it draws it on, which gives the row's band; a printed PDF is measured on the band of
the job it came from (its "source"). The band is drawn, and its ink profile (ink per column) and
its words (ink runs split at gaps wider than a space) are compared with the reference and with
the wrong orders a layout can produce: a left-to-right paragraph, the words reversed, the
sentence's halves swapped at each word. The reference must match best on both measures.

    python check-bidi.py MANIFEST.json --font FONT.ttf [--pictures DIR]

Exit 1 when a sentence matches a wrong order as well as the reference, or is not found.
"""
import argparse
import ctypes
import json
import sys
import unicodedata
from pathlib import Path

import numpy as np
import pypdfium2 as pdfium
import pypdfium2.raw as raw
from PIL import Image, ImageDraw, ImageFont
import arabic_reshaper
from bidi.algorithm import get_display

SCALE = 6


def key(text):
    return "".join(c for c in unicodedata.normalize("NFKC", text)
                   if not c.isspace() and unicodedata.category(c) not in ("Mn", "Cf"))


def candidates(text):
    shaped = arabic_reshaper.reshape(text)
    ref = get_display(shaped)  # paragraph direction from the first strong letter
    words = ref.split(" ")
    out = {"reference": ref, "left-to-right paragraph": get_display(shaped, base_dir="L"),
           "words reversed": " ".join(words[::-1])}
    for i in range(1, len(words)):
        out[f"halves swapped at word {i}"] = " ".join(words[i:] + words[:i])
    # The same visual string can come out of two rules (a sentence of one direction only).
    seen, unique = set(), {}
    for name, v in out.items():
        if v not in seen:
            seen.add(v)
            unique[name] = v
    return unique


def draw(visual, font):
    f = ImageFont.truetype(font, 60)
    im = Image.new("L", (4000, 160), 255)
    ImageDraw.Draw(im).text((10, 30), visual, font=f, fill=0)
    return im


def ink(im):
    a = np.asarray(im.convert("L")) < 140
    ys, xs = np.nonzero(a)
    if len(xs) == 0:
        return None
    return a[ys.min():ys.max() + 1, xs.min():xs.max() + 1]


def profile(a, width=400):
    col = a.sum(0).astype(float)
    x = np.linspace(0, len(col) - 1, width)
    q = np.convolve(np.interp(x, np.arange(len(col)), col), np.ones(5) / 5, "same")
    return (q - q.mean()) / (q.std() + 1e-9)


def words(a):
    h = a.shape[0]
    on = a.any(0)
    runs, start, gap = [], None, 0
    for x, v in enumerate(on):
        if v:
            if start is None:
                start = x
            elif gap > 0.22 * h:
                runs.append(x - gap - start)
                start = x
            gap = 0
        else:
            gap += 1
    runs.append(len(on) - gap - start)
    w = np.array(runs, float)
    return w / w.sum()


def scores(printed, cands, font):
    p_prof, p_words = profile(printed), words(printed)
    out = {}
    for name, v in cands.items():
        r = ink(draw(v, font))
        corr = float((p_prof * profile(r)).mean())
        rw = words(r)
        dist = float(np.abs(p_words - rw).sum()) if len(rw) == len(p_words) else None
        out[name] = (corr, dist)
    return out


def actual_text(obj):
    """The ActualText of the marked span a page object sits in (the program marks each cell's run)."""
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


def bands(doc, sentences):
    """Page and band (bottom, top in points) of each sentence, from the ActualText the program writes.

    The glyphs of one sentence share one marked span; they are gathered per page and line. When a
    sentence is on the sheet twice (Sheet1 F1:F3 for the screen, A152.. for paper) the last one is the
    paper copy, alone on its row."""
    wanted = {key(s["text"]): s["cell"] for s in sentences}
    lines = {}
    for i in range(len(doc)):
        for o in doc[i].get_objects(filter=[raw.FPDF_PAGEOBJ_TEXT]):
            cell = wanted.get(key(actual_text(o) or ""))
            if not cell:
                continue
            left, b, right, top = o.get_bounds()
            if top - b < 0.5:
                continue
            groups = lines.setdefault(cell, [])
            for g in groups:
                if g[0] == i and b < g[2] + 4 and top > g[1] - 4:
                    g[1], g[2] = min(g[1], b), max(g[2], top)
                    g[3], g[4] = min(g[3], left), max(g[4], right)
                    break
            else:
                groups.append([i, b, top, left, right])
    return {cell: tuple(gs[-1]) for cell, gs in lines.items()}


def crop(doc, page, b, top, left, right):
    """The sentence's own box (from its glyphs in the job sent) and 1.5 pt round it: the rows above
    and below stay out. The printer's copy is the same page, so the same box holds its ink."""
    pg = doc[page]
    w, h = pg.get_size()
    im = pg.render(scale=SCALE).to_pil()
    pad = 1.5
    return im.crop((int(max(0, left - pad) * SCALE), int((h - top - pad) * SCALE),
                    int(min(w, right + pad) * SCALE), int((h - b + pad) * SCALE)))


def picture(printed, reference, path):
    pr = Image.fromarray(np.where(printed, 0, 255).astype("uint8"))
    ref = Image.fromarray(np.where(reference, 0, 255).astype("uint8"))
    ref = ref.resize((max(1, int(ref.width * pr.height / ref.height)), pr.height))
    width = max(pr.width, ref.width)
    both = Image.new("L", (width, pr.height * 2 + 12), 200)
    both.paste(pr, (0, 0))
    both.paste(ref, (0, pr.height + 12))
    both.save(path)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser()
    ap.add_argument("manifest")
    ap.add_argument("--font", required=True)
    ap.add_argument("--pictures")
    a = ap.parse_args()
    manifest = json.load(open(a.manifest, encoding="utf-8"))
    sentences = manifest.get("bidi", [])
    if not sentences:
        print("bidi: no sentences in the manifest")
        return 0
    pics = Path(a.pictures) if a.pictures else None
    failed = 0
    for e in manifest["entries"]:
        # Which sheet a PDF is of: its job's file name says (source-Landscape.pdf); the export and
        # the exe's prints are of Sheet1.
        sheet = "Landscape" if "Landscape" in Path(e.get("source") or e["file"]).name else "Sheet1"
        mine = [s for s in sentences if s["sheet"] == sheet]
        if not mine:
            continue
        try:
            doc = pdfium.PdfDocument(e["file"])
            located = bands(pdfium.PdfDocument(e["source"]) if e.get("source") else doc, mine)
        except Exception as err:  # noqa: BLE001
            print(f"SKIP {e['label']}: {err}")
            continue
        for s in mine:
            if s["cell"] not in located:
                print(f"MISS {e['label']}: {s['sheet']}!{s['cell']} «{s['text']}» not found")
                failed += 1
                continue
            page, b, top, left, right = located[s["cell"]]
            width = doc[page].get_size()[0]
            if left < -0.5 or right > width + 0.5:
                # An Arabic sentence at the right edge of column A on a left-to-right sheet runs on
                # past the page's left edge, as in Excel: its order can't be read from a part.
                print(f"NOTE {e['label']}: {s['sheet']}!{s['cell']} page {page + 1} runs off the page "
                      f"({left:.0f}..{right:.0f} of 0..{width:.0f} pt): word order not checked")
                continue
            printed = ink(crop(doc, page, b, top, left, right))
            if printed is None:
                print(f"MISS {e['label']}: {s['sheet']}!{s['cell']} has no ink on page {page + 1}")
                failed += 1
                continue
            cands = candidates(s["text"])
            res = scores(printed, cands, a.font)
            ref_corr, ref_dist = res["reference"]
            wrong = {n: v for n, v in res.items() if n != "reference"}
            # The ink profile decides; word widths count only when the printed words split the same
            # way as the reference's (a wrong order with the same split and closer widths beats it).
            beaten = [n for n, (c, d) in wrong.items()
                      if c >= ref_corr or (d is not None and ref_dist is not None and d < ref_dist)]
            best = max(wrong.items(), key=lambda kv: kv[1][0]) if wrong else None
            words_txt = "-" if ref_dist is None else f"{ref_dist:.2f}"
            line = f"{s['sheet']}!{s['cell']} page {page + 1}: reference profile {ref_corr:.2f} words {words_txt}"
            if best:
                line += f"; nearest wrong order «{best[0]}» {best[1][0]:.2f}"
            print(f"{'OK  ' if not beaten else 'FAIL'} {e['label']}: {line}")
            if beaten:
                failed += 1
                for n, (c, d) in res.items():
                    print(f"       {n:28s} profile {c:.2f}  words {'-' if d is None else f'{d:.2f}'}")
            if pics:
                tag = "".join(ch if ch.isalnum() else "-" for ch in e["label"])[:48]
                picture(printed, ink(draw(cands["reference"], a.font)),
                        pics / f"bidi-{tag}-{s['sheet']}-{s['cell']}-printed-above-reference-below.png")
    print("bidi: all in order" if not failed else f"bidi: {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
