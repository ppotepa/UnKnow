# Reads repository data and tests (read-only) and writes only under lanes/S2/known-set/.
import glob, io, json, os, re, sys, collections
REPO = "E:/Git/uknown-lingua"
OUT = "E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2/known-set"
rows = []          # (sentence, file, line, source)
counts = collections.Counter()
skipped = collections.Counter()

def rel(p):
    return os.path.relpath(p, REPO).replace("\\", "/")

def sentence_ok(s):
    s = s.strip()
    if len(s) < 3 or len(s) > 200:
        return False
    if len(s.split()) < 2:
        return False
    if not re.fullmatch(r"[A-Za-z][A-Za-z ,'\-\?\.!\"]*[A-Za-z\.\?!\"]", s):
        return False
    if re.search(r"\b(mcl1?|Ev|En|Op|Desc|Assert|agent|theme|speaker|addressee)\b", s):
        return False
    return True

def add(s, path, ln, source):
    s = s.strip()
    if sentence_ok(s):
        rows.append((s, rel(path), ln, source))
        counts[source] += 1
    else:
        skipped[source] += 1

# A. docs/dialogs/*.txt input lines
INPUT_PREFIX = {"say", "tell", "t", "f", "follow", "whisper", "ask1"}
for p in sorted(glob.glob(REPO + "/docs/dialogs/*.txt")):
    if p.endswith(".expect.txt"):
        continue
    with io.open(p, encoding="utf-8") as fh:
        for i, line in enumerate(fh, 1):
            m = re.match(r"^\s*(\S+)\s+(.*)$", line.rstrip("\n"))
            if not m:
                continue
            if m.group(1) in INPUT_PREFIX:
                add(m.group(2), p, i, "dialog:" + m.group(1))
# campaign.json: string values that look like player lines
def walk(o, acc):
    if isinstance(o, str):
        acc.append(o)
    elif isinstance(o, list):
        for x in o: walk(x, acc)
    elif isinstance(o, dict):
        for v in o.values(): walk(v, acc)
cj = REPO + "/docs/dialogs/campaign.json"
if os.path.exists(cj):
    acc = []
    walk(json.load(io.open(cj, encoding="utf-8")), acc)
    for s in acc:
        if re.search(r"[\?\.!]$", s.strip()):
            add(s, cj, 0, "dialog-json")

# B. Rust tests: string literals in crates/*/tests and in test-named sources
LIT = re.compile(r'"((?:[^"\\]|\\.)*)"')
rs_files = set(glob.glob(REPO + "/crates/*/tests/**/*.rs", recursive=True))
rs_files |= set(p for p in glob.glob(REPO + "/crates/**/*.rs", recursive=True) if "test" in os.path.basename(p))
for p in sorted(rs_files):
    with io.open(p, encoding="utf-8", errors="replace") as fh:
        for i, line in enumerate(fh, 1):
            for m in LIT.finditer(line):
                add(m.group(1).replace('\\"', '"'), p, i, "rust-test")

# composer_lines.txt (lingua english composer lines)
cl = REPO + "/crates/lingua/src/english/composer_lines.txt"
with io.open(cl, encoding="utf-8") as fh:
    for i, line in enumerate(fh, 1):
        if line.strip() and not line.startswith("#"):
            add(line, cl, i, "lingua-composer-lines")

# C. crates/lingua/data intents e: rows (+ town data, reported separately)
for p, src in [(REPO + "/crates/lingua/data/intents.txt", "lingua-intents-e"),
               (REPO + "/crates/town/data/intentions.txt", "town-intentions"),
               (REPO + "/crates/town/data/infer.txt", "town-infer")]:
    if not os.path.exists(p):
        continue
    with io.open(p, encoding="utf-8") as fh:
        for i, line in enumerate(fh, 1):
            if src == "lingua-intents-e":
                m = re.match(r"^\s*e:\s*(.*)$", line.rstrip("\n"))
                if m: add(m.group(1), p, i, src)
            else:
                # town files: candidate examples are quoted or plain sentences; keep quoted literals only
                for m in LIT.finditer(line):
                    add(m.group(1), p, i, src)

# D. languages/en
ex = REPO + "/languages/en/examples.tsv"
with io.open(ex, encoding="utf-8") as fh:
    for i, line in enumerate(fh, 1):
        parts = line.rstrip("\n").split("\t")
        if i == 1 or len(parts) < 4: continue
        add(parts[3], ex, i, "examples.tsv:" + parts[0])
ch = REPO + "/languages/en/chart.tsv"
with io.open(ch, encoding="utf-8") as fh:
    for i, line in enumerate(fh, 1):
        parts = line.rstrip("\n").split("\t")
        if i == 1 or len(parts) < 2: continue
        add(parts[1], ch, i, "chart.tsv")
bt = REPO + "/languages/en/battery.txt"
with io.open(bt, encoding="utf-8") as fh:
    for i, line in enumerate(fh, 1):
        if line.strip(): add(line, bt, i, "battery.txt")
for name in ["turns", "questions", "complex", "grammar"]:
    p = REPO + "/languages/en/%s.txt" % name
    with io.open(p, encoding="utf-8") as fh:
        for i, line in enumerate(fh, 1):
            m = re.match(r"^\s*example\s+(.*)$", line.rstrip("\n"))
            if m: add(m.group(1), p, i, name + ".txt example")

# E. docs/lingua-constructions.tsv (example column), docs/mcl-examples.txt (no English input lines expected)
lc = REPO + "/docs/lingua-constructions.tsv"
with io.open(lc, encoding="utf-8") as fh:
    for i, line in enumerate(fh, 1):
        parts = line.rstrip("\n").split("\t")
        if i == 1 or len(parts) < 4 or line.startswith("#"): continue
        add(parts[3], lc, i, "lingua-constructions.tsv")
mx = REPO + "/docs/mcl-examples.txt"
with io.open(mx, encoding="utf-8") as fh:
    for i, line in enumerate(fh, 1):
        if re.match(r"^[A-Z][a-z]+( [a-z]+)* ?[\.\?!]$", line.strip()):
            add(line, mx, i, "mcl-examples.txt")

# write
seen = set()
out_rows = []
for s, f, ln, src in rows:
    out_rows.append((s, f, ln, src))
os.makedirs(OUT, exist_ok=True)
import hashlib
tsv = os.path.join(OUT, "known.tsv")
with io.open(tsv, "w", encoding="utf-8", newline="\n") as fh:
    fh.write("sentence\tfile\tline\n")
    for s, f, ln, src in out_rows:
        fh.write("%s\t%s\t%s\n" % (s.replace("\t", " "), f, ln))
with io.open(os.path.join(OUT, "_sources.tsv"), "w", encoding="utf-8", newline="\n") as fh:
    fh.write("source\tsentences\n")
    for k in sorted(counts): fh.write("%s\t%d\n" % (k, counts[k]))
print("rows", len(out_rows), "distinct", len(set(s.lower() for s,_,_,_ in out_rows)))
for k in sorted(counts): print(k, counts[k])
print("skipped (not sentence-like):", sum(skipped.values()))
