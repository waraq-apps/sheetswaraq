"""The advisor's matching rules in Python, the reference for the Rust (and any other) engine.
python tools/advisor/score.py            hit rate over the phrasing set
python tools/advisor/score.py "sentence" the best matches for one sentence"""
import io, json, math, os, re, sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
J = lambda p: json.load(open(os.path.join(ROOT, p), encoding="utf-8"))
CAT = J("crates/ui-egui/src/advisor/sheets.json")
LEX = J("crates/waraq-advisor/src/lexicon.json")

MARKS = [(0x610, 0x61A), (0x64B, 0x65F), (0x670, 0x670), (0x6D6, 0x6ED), (0x640, 0x640)]
SHAPES = dict(zip("أإآٱىئیةؤکگچپڤ", "ااااييي" "هوككجبف"))


def fold(text):
    text = re.sub("#{3,}", " hashes ", text)
    out, last = [], None
    for i, raw in enumerate(text):
        o = ord(raw)
        if any(a <= o <= b for a, b in MARKS) or raw == "٬":
            continue
        c = SHAPES.get(raw, raw)
        if "٠" <= raw <= "٩": c = str(o - 0x660)
        elif "۰" <= raw <= "۹": c = str(o - 0x6F0)
        elif raw == "٫": c = "."
        nxt = text[i + 1] if i + 1 < len(text) else ""
        decimal = c == "." and last is True and nxt.isnumeric()
        if c.isalnum() or decimal:
            digit = c.isnumeric() or decimal
            if last is not None and last != digit:
                out.append(" ")
            last = digit
            out.append(c.lower())
        else:
            last = None
            out.append(" ")
    return " ".join("".join(out).split())


PREFIXES = ["وهال", "وبال", "وكال", "هال", "بال", "كال", "وال", "فال", "ولل", "لل", "ال"]


def stem(w):
    for p in PREFIXES:
        if w.startswith(p) and len(w) - len(p) >= 2:
            w = w[len(p):]
            break
    else:
        if len(w) >= 4 and w.startswith("و"):
            w = w[1:]
    if len(w) >= 5 and (w.endswith("ها") or w.endswith("هم")):
        w = w[:-2]
    return w


FILLERS = {fold(w) for w in LEX["fillers"]}
SYN = {}
for group in LEX["synonyms"]:
    head = stem(fold(group[0]))
    for w in group:
        SYN.setdefault(stem(fold(w)), head)
WEAK = {SYN.get(stem(fold(w)), stem(fold(w))) for w in LEX["weak"]}


def words(text, keep=False):
    return [stem(w) for w in fold(text).split() if keep or w not in FILLERS]


def canon(w):
    if w in SYN:
        return SYN[w]
    # An object pronoun or feminine ending on a command ("عدله", "فكها").
    for end in ("ها", "هم", "ه"):
        if w.endswith(end) and w[: -len(end)] in SYN and len(w) - len(end) >= 2:
            return SYN[w[: -len(end)]]
    # The joined "with / by" letter ("برقم").
    if w.startswith("ب") and len(w) >= 4 and w[1:] in SYN:
        return SYN[w[1:]]
    return w


def distance(a, b, limit):
    """Edit distance with swapped neighbours as one edit; above `limit` is reported as limit + 1."""
    if abs(len(a) - len(b)) > limit:
        return limit + 1
    prev2, prev = None, list(range(len(b) + 1))
    for i in range(1, len(a) + 1):
        row = [i] + [0] * len(b)
        for j in range(1, len(b) + 1):
            cost = a[i - 1] != b[j - 1]
            row[j] = min(prev[j] + 1, row[j - 1] + 1, prev[j - 1] + cost)
            if i > 1 and j > 1 and a[i - 1] == b[j - 2] and a[i - 2] == b[j - 1]:
                row[j] = min(row[j], prev2[j - 2] + 1)
        if min(row) > limit:
            return limit + 1
        prev2, prev = prev, row
    return prev[-1]


OPPOSITES = [(canon(stem(fold(a))), canon(stem(fold(b)))) for a, b in LEX["opposites"]]


class Index:
    def __init__(self, actions):
        self.actions = actions
        self.phrases = []          # (action index, canonical words)
        df, vocab = {}, {}
        self.kw = []
        self.named = []
        self.rules = []
        for i, a in enumerate(actions):
            mine = set()
            for p in a["ar"] + a["en"] + [a["title"]["ar"], a["title"]["en"]]:
                raw = words(p)
                for w in raw:
                    vocab.setdefault(w, canon(w))
                c = tuple(dict.fromkeys(canon(w) for w in raw))
                if c:
                    self.phrases.append((i, c, tuple(raw)))
                    mine.update(c)
            self.rules.append([(r.startswith("!"), tuple(canon(w) for w in words(r, keep=True))) for r in a.get("all", [])])
            self.named.append({canon(w) for t in (a["title"]["ar"], a["title"]["en"]) for w in words(t)})
            self.kw.append({canon(w) for k in a.get("kw", []) for w in words(k)})
            for w in mine:
                df[w] = df.get(w, 0) + 1
        self.df, self.vocab, self.n = df, vocab, len(actions)

    def idf(self, w):
        v = math.log(1 + self.n / self.df.get(w, 1))
        if w in WEAK:
            v *= 0.7
        if w.replace(".", "").isdigit():
            v *= 0.2
        return v

    def hits(self, word):
        """Canonical words this typed word may mean, with how sure."""
        out = {}
        c = canon(word)
        if c in self.df:
            out[c] = 1.0
        if word not in self.vocab and len(word) >= 4 and not word.isdigit():
            limit = 2 if len(word) >= 7 else 1
            for v, vc in self.vocab.items():
                if len(v) >= 3:
                    d = distance(word, v, limit)
                    if d <= limit:
                        q = 0.85 if d == 1 else 0.65
                        out[vc] = max(out.get(vc, 0), q)
        return out

    def rank(self, sentence, kinds=(), memory=None, top=3):
        typed = list(dict.fromkeys(words(sentence)))
        if not typed:
            return []
        hit = [self.hits(w) for w in typed]
        weight = [self.idf(max(h, key=h.get)) if h else (0.6 if w.replace(".", "").isdigit() else 2.5) for w, h in zip(typed, hit)]
        total = sum(weight)
        order = [canon(w) for w in typed]
        best = [0.0] * self.n
        for i, phrase, as_written in self.phrases:
            rec = den = 0.0
            used = [0.0] * len(typed)
            for p in phrase:
                q, who = 0.0, -1
                for k, h in enumerate(hit):
                    if h.get(p, 0) > q:
                        q, who = h[p], k
                w = self.idf(p)
                rec += w * q
                den += w
                if who >= 0:
                    used[who] = max(used[who], q)
            if rec == 0:
                continue
            r = rec / den
            pr = sum(w * u for w, u in zip(weight, used)) / total
            s = 2.2 * pr * r / (1.2 * pr + r) if pr + r else 0.0
            matched = sum(1 for u in used if u > 0)
            s += 0.07 * min(matched, 4)
            if list(phrase) == order:
                s += 0.15
            if list(as_written) == typed:
                s += 0.1
            best[i] = max(best[i], s)
        out = []
        have = set().union(*hit) if hit else set()
        # Rules see every word of the sentence, fillers too ("بس", "من", "كل").
        every = set()
        for w in words(sentence, keep=True):
            every.add(canon(w))
            every.update(self.hits(w))
        for i, a in enumerate(self.actions):
            s = best[i]
            met = max((3 if strong else len(set(r)) for strong, r in self.rules[i] if r and set(r) <= every), default=0)
            if met:
                # Two ideas together say far more than one.
                s = max(s, 0.42 + 0.2 * min(met, 3)) + 0.12 * met
            if s <= 0:
                continue
            # The sentence asks to merge; this action splits.
            for x, y in OPPOSITES:
                for said, other in ((x, y), (y, x)):
                    if said in have and other not in have and other in self.named[i] and said not in self.named[i]:
                        s -= 0.35
            s += 0.05 * min(len(self.kw[i] & have), 2)
            if a.get("context") and set(a["context"]) & set(kinds):
                s += 0.04
            if a.get("core"):
                s += 0.1
            if a.get("planned"):
                s -= 0.05
            elif "guide" not in a["run"]:
                s += 0.02
            s += (memory or {}).get(a["id"], 0.0)
            out.append((s, i))
        out.sort(key=lambda x: (-x[0], x[1]))
        return [(self.actions[i]["id"], round(s, 3)) for s, i in out[:top] if s >= 0.45]


INDEX = Index(CAT["actions"])


def cases():
    for line in open(os.path.join(ROOT, "crates/waraq-advisor/tests/sheets_phrasings.tsv"), encoding="utf-8"):
        if line.strip() and not line.startswith("#"):
            s, ids = line.rstrip("\n").split("\t")
            yield s, ids.split("|")


if __name__ == "__main__":
    if len(sys.argv) > 1:
        print(INDEX.rank(sys.argv[1], top=6))
    else:
        ids = {a["id"] for a in CAT["actions"]}
        n = one = three = 0
        misses = []
        for s, want in cases():
            assert all(w in ids for w in want), (s, [w for w in want if w not in ids])
            got = [g for g, _ in INDEX.rank(s)]
            n += 1
            one += bool(got) and got[0] in want
            three += any(g in want for g in got)
            if not got or got[0] not in want:
                misses.append("%s %s -> %s (want %s)" % ("   " if any(g in want for g in got) else "XX ", s, ", ".join(got), "|".join(want)))
        print("\n".join(misses))
        print("sentences %d: top-1 %.1f%%, top-3 %.1f%%" % (n, 100 * one / n, 100 * three / n))
