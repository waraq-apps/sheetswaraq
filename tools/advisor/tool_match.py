"""The tool finder's matching rules in Python, the reference for advisor/tools.rs.
python tools/advisor/tool_match.py            pass rate over tools_requests.tsv
python tools/advisor/tool_match.py "sentence" what a sentence finds"""
import io, os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from score import fold, stem, distance, ROOT  # noqa: E402

SRC = os.path.join(ROOT, "crates/ui-egui/src/advisor")

def bare(word):
    """[`stem`] until it changes nothing, so «الالتفاف» and «التفاف» come out the same."""
    while (shorter := stem(word)) != word:
        word = shorter
    return word

def norm(word):
    return bare(fold(word))

# Words that ask where a tool is or to open it.
MARKERS = {norm(w) for w in "وين فين أين اين وينه وينها مكان موقع أداة اداه اده زر أزرار منيو افتح فتح ورني وريني دلني ألقى القى ألاقي القي الاقي كيف شلون اشلون طريقة where wain weyn wen open show button menu tool how".split()}
# Words that carry nothing.
FILLERS = {norm(w) for w in "ابي ابغى ابغا اريد أريد عايز عاوز بغيت ودي ممكن لو سمحت لي ليي هو هي في من على عن حق حقه حقت مال مالت مالته ماله تبع شنو ايش وش اللي هذا هذي خيار شي please pls plz the a an is me i to can of for my find where's get want need abi abgha 7ag 7g al".split()}
# Words that order something done: such a sentence is for the advisor's actions first.
ORDERS = {norm(w) for w in "احذف امسح شيل وسع غير رتب اعمل سو سوي ضيف أضف اضف حط خل اجمع احسب اخف أظهر اظهر make add delete".split()}
# Verbs that are only noise once the sentence has already asked where or how.
HOW_VERBS = {norm(w) for w in "اسوي سوي أعمل اعمل أضيف اضيف أحط احط ادخل أدخل استخدم أستخدم do make add use insert".split()}

SKEL = {"ب": "b", "ت": "t", "ث": "th", "ج": "j", "ح": "h", "خ": "kh", "د": "d", "ذ": "d", "ر": "r", "ز": "z", "س": "s", "ش": "sh",
        "ص": "s", "ض": "d", "ط": "t", "ظ": "z", "غ": "gh", "ف": "f", "ق": "q", "ك": "k", "ل": "l", "م": "m", "ن": "n", "ه": "h"}
DIGITS = {"2": "", "3": "", "5": "kh", "6": "t", "7": "h", "8": "gh", "9": "s"}

def skeleton(word):
    if any("a" <= c <= "z" for c in word):
        w = "".join(DIGITS.get(c, c) for c in word).replace("ch", "sh")
        return re.sub("[aeiouwy]", "", re.sub(r"([^aeiouwy])\1+", r"\1", w))
    return "".join(SKEL.get(c, "") for c in word)

def latin(word):
    return any("a" <= c <= "z" for c in word)

def words(text):
    out = []
    for token in re.split(r"[\s،,.؟?!:؛;«»\"'()\[\]/\\_-]+", text.lower()):
        if latin(token) and any(c in "23456789" for c in token) and token.isalnum():
            out.append(token)  # Arabizi: «7dod»
        else:
            out.extend(bare(w) for w in fold(token).split())
    return out

def strip(w, marked):
    return [x for x in w if x not in MARKERS and x not in FILLERS and not (marked and x in HOW_VERBS)]

def query(text):
    w = words(text)
    marked = any(x in MARKERS for x in w)
    return strip(w, marked), marked, w

def similar(q, s):
    if q == s:
        return 1.0
    short = min(len(q), len(s))
    if short >= (4 if latin(q) else 5) and distance(q, s, 1) <= 1:
        return 0.8
    if short >= 7 and distance(q, s, 2) <= 2:
        return 0.75
    if latin(q):
        a, b = skeleton(q), skeleton(s)
        # Arabic written in Latin letters («tajmeed»), or a misspelt English word.
        digits = any(c in "23456789" for c in q)
        if a == b and len(a) >= (2 if digits or (not latin(s) and short >= 4) else 3) and (not latin(s) or digits or short >= 4):
            return 0.7
    return 0.0

def score(q, s):
    """(score, every word on both sides matched)"""
    if not q or not s:
        return 0.0, False
    if q == s:
        return 1.0 + 0.02 * len(s), True
    jq, js = "".join(q), "".join(s)
    if jq == js:
        return 1.0, True
    used, got = set(), []
    for word in s:
        best, at = 0.0, None
        for i, other in enumerate(q):
            if i not in used:
                x = similar(other, word)
                if x > best:
                    best, at = x, i
        if at is not None:
            used.add(at)
            got.append(best)
    cov_s, cov_q = sum(got) / len(s), sum(got) / len(q)
    value = 0.55 * cov_s + 0.45 * cov_q if cov_s >= 0.5 else 0.0
    full = len(got) == len(s) == len(q)
    if len(js) >= 6 and distance(jq, js, 1) <= 1 and value < 0.9:
        return 0.9, True
    return value, full

def load():
    tools = []
    for line in io.open(os.path.join(SRC, "tools.tsv"), encoding="utf-8").read().splitlines():
        tab, gar, gen, anchor, opening, ar, en, syn = line.split("\t")
        phrases = [words(p) for p in [ar, en] + syn.split(",")]
        tools.append({"id": en, "ar": ar, "tab": tab, "group": gar, "anchor": anchor, "open": opening, "phrases": phrases})
    return tools

TOOLS = load()

def rank(text):
    q, marked, raw = query(text)
    found = []
    for order, t in enumerate(TOOLS):
        # A name may hold a filler or a marker («فتح ملف», «text to columns»): both readings count.
        best, full = max((x for p in t["phrases"] for x in (score(q, [w for w in p if w not in FILLERS]), score(raw, p))), key=lambda x: (x[0], x[1]))
        if best > 0:
            found.append((best, -order, full, t))
    found.sort(key=lambda x: (-x[0], -x[1]))
    return found, marked, q

def find(text):
    """The tool to open for `text`, or None; `strict` says it may go before the actions."""
    found, marked, q = rank(text)
    if not found:
        return None, False
    best, _, full, tool = found[0]
    strict = (marked and best >= 0.6) or (full and best >= 0.7)
    if not marked and any(w in ORDERS for w in q):
        strict = False
    return (tool if best >= 0.6 else None), strict

def requests():
    path = os.path.join(SRC, "tools_requests.tsv")
    return [l.split("\t") for l in io.open(path, encoding="utf-8").read().splitlines() if l and not l.startswith("#")]

if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    if len(sys.argv) > 1:
        found, marked, q = rank(" ".join(sys.argv[1:]))
        print(q, marked, [(round(x[0], 2), x[3]["id"]) for x in found[:4]])
    else:
        known = {t["id"] for t in TOOLS}
        bad = []
        cases = requests()
        for sentence, want in cases:
            assert want in known, want
            tool, strict = find(sentence)
            if not tool or tool["id"] != want or not strict:
                bad.append((sentence, want, tool and tool["id"], strict))
        for b in bad:
            print("FAIL", b)
        print(f"{len(cases) - len(bad)}/{len(cases)} = {100 * (len(cases) - len(bad)) / len(cases):.1f}%")
