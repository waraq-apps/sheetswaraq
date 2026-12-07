import glob
import os
import sys

import fitz

for pdf in glob.glob(os.path.join(sys.argv[1], "*.pdf")):
    doc = fitz.open(pdf)
    base = pdf[:-4]
    for i, page in enumerate(doc):
        page.get_pixmap(dpi=130).save(f"{base}-pdf-p{i + 1}.png")
    with open(base + "-pdf-text.txt", "w", encoding="utf-8") as f:
        f.write("\n".join(page.get_text() for page in doc))
