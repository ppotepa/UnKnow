# Writes COUNTS.md from inputs.tsv, conversations.tsv and handwritten.tsv (read-only inputs; writes only this folder).
import io, os, collections
HERE = os.path.dirname(os.path.abspath(__file__))
R = [l.split("\t") for l in io.open(os.path.join(HERE, "inputs.tsv"), encoding="utf-8").read().splitlines()[1:]]
C = [l.split("\t") for l in io.open(os.path.join(HERE, "conversations.tsv"), encoding="utf-8").read().splitlines()[1:]]
FAMS = ["Exchange", "Transfer", "Conflict", "Movement", "Perception", "Handling", "Production", "Care", "Speech", "Owing"]
OPS = ["question", "relation", "negation", "hypothesis", "repair"]
VARS = ["person", "argument", "tense", "word order or synonym", "context", "real ambiguity"]
g = collections.Counter((r[1], r[2], r[9]) for r in R)
out = ["# Held-out counts (S2, generated from inputs.tsv by counts.py; rerun after any change)", "",
       "inputs.tsv rows: %d (generated %d, handwritten %d). Distinct after normalisation: %d."
       % (len(R), sum(1 for r in R if r[9] == "generated"), sum(1 for r in R if r[9] == "handwritten"),
          len(set(__import__("re").sub(r"[^a-z0-9]", "", r[5].lower()) for r in R))), "",
       "## Family x operation (generated + handwritten)", "", "| family | " + " | ".join(OPS) + " | total | in families.txt |", "|---|" + "---|" * (len(OPS) + 2)]
for f in FAMS:
    cells = ["%d+%d" % (g[(f, o, "generated")], g[(f, o, "handwritten")]) for o in OPS]
    tot = sum(g[(f, o, s)] for o in OPS for s in ("generated", "handwritten"))
    inf = "no (hand-typed, D1)" if f in ("Speech", "Owing") else "yes"
    out.append("| %s | %s | %d | %s |" % (f, " | ".join(cells), tot, inf))
out += ["", "Cells are generated+handwritten. Speech and Owing: %d and %d rows (generated %d+%d, handwritten %d+%d)."
        % (sum(g[(f, o, s)] for f in ("Speech",) for o in OPS for s in ("generated", "handwritten")),
           sum(g[(f, o, s)] for f in ("Owing",) for o in OPS for s in ("generated", "handwritten")),
           sum(g[("Speech", o, "generated")] for o in OPS), sum(g[("Owing", o, "generated")] for o in OPS),
           sum(g[("Speech", o, "handwritten")] for o in OPS), sum(g[("Owing", o, "handwritten")] for o in OPS)),
        "", "## Variant x source", "", "| variant | generated | handwritten | total |", "|---|---|---|---|"]
vc = collections.Counter((r[3], r[9]) for r in R)
for v in VARS:
    a, b = vc[(v, "generated")], vc[(v, "handwritten")]
    out.append("| %s | %d | %d | %d |" % (v, a, b, a + b))
out += ["", "## Conversations", "", "conversations.tsv rows: %d (10 families x 6 scenarios)." % len(C),
        "Scenario names: " + "; ".join(sorted(set(r[2] for r in C))) + "."]
io.open(os.path.join(HERE, "COUNTS.md"), "w", encoding="utf-8", newline="\n").write("\n".join(out) + "\n")
print("\n".join(out))
