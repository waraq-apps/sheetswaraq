"""Hit rates of score.py over the three phrasing sets."""
import sys; sys.path.insert(0,"tools/advisor")
import score as S
ids={a["id"] for a in S.CAT["actions"]}
for name in ("sheets_phrasings.tsv","sheets_heldout.tsv","sheets_blind.tsv"):
    cases=[l.rstrip("\n").split("\t") for l in open("crates/waraq-advisor/tests/"+name,encoding="utf-8") if l.strip() and l[0]!="#"]
    bad=sorted({x for s,w in cases for x in w.split("|") if x not in ids})
    n=len(cases); one=three=0
    for s,w in cases:
        r=[g for g,_ in S.INDEX.rank(s)]; w=w.split("|")
        one+=bool(r) and r[0] in w; three+=any(g in w for g in r)
    print(name,n,"top1 %.1f top3 %.1f"%(100*one/n,100*three/n),"unknown",bad)
