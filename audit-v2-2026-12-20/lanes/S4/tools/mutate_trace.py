"""A1 item 4: trace and fixture mutations (MT1-MT14 of criteria.json) against a checker, with a FAKE engine (as kit/probe8.py, written
independently). python -I -B mutate_trace.py <copy root> <checker file name in scripts/> <out.json>   (cwd must be the copy root)
Each mutated row is compared with the baseline row of the same turn: detected = the issue text changed AND (names the key, or says
Unobserved, or evidence == 'Unobserved'). A silent or unrelated change is recorded as 'changed-unrelated'."""
import json, runpy, sys, re
from pathlib import Path
from unittest.mock import patch
from tempfile import TemporaryDirectory
from subprocess import CompletedProcess

root, name, out = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
api = runpy.run_path(str(root / "scripts" / name))
text = api["EXCHANGE"].read_text(encoding="utf-8-sig")
suite = api["cases"](text, exchange=True)
KEYS = ["choice_schema", "change", "counterpart", "obligations", "deeds", "reader", "chosen", "reply"]
BASE = dict(choice_schema="1", change="none", counterpart="none", obligations="none", deeds="none", reader="turn", chosen="none", reply="none")

def transcript(case, mut, crlf=False, extra=None):
    """mut: {turn: callable(fields_lines:list[str]) -> list[str]}; fields as printed lines"""
    sections = ["> " + c + "\n" for c in api["setup_lines"](case)]
    n = 0
    for kind, cmd, line, silent in case["steps"]:
        sections.append("> " + cmd + "\n")
        if kind == "state": continue
        n += 1
        lines = ["  %s: %s\n" % (k, v) for k, v in BASE.items()]
        if n in mut: lines = mut[n](lines)
        sections.append("  (info) no reply\n" if silent else "Wina: I don't know.\n")
        sections.append("> /why\n" + "".join(lines))
        sections.append("> /parse %s\n  (info) construction: none\n  (info) verdict: none\n  (info) message: none\n" % line)
    s = "".join(sections)
    return (s.replace("\n", "\r\n") if crlf else s)

def run(case, s, rc=0, err=b""):
    with TemporaryDirectory() as tmp, patch("subprocess.run", return_value=CompletedProcess([], rc, s.encode(), err)):
        _, rows = api["run"](case, "fake-engine", Path(tmp))
    return [(r["turn"], r["issue"], r["evidence"]) for r in rows]

def set_(k, v): return lambda L: [("  %s: %s\n" % (k, v)) if l.startswith("  %s:" % k) else l for l in L]
def drop(k): return lambda L: [l for l in L if not l.startswith("  %s:" % k)]
def dup(k, v=None): return lambda L: L + ["  %s: %s\n" % (k, v if v is not None else BASE[k])]

MUT = []
for k in KEYS:
    MUT += [("MT1", "remove " + k, drop(k), k), ("MT2", "duplicate same " + k, dup(k), k), ("MT2", "duplicate different " + k, dup(k, "zzz"), k),
            ("MT3", "literal unobserved in " + k, set_(k, "unobserved"), k), ("MT3", "UNOBSERVED upper in " + k, set_(k, "UNOBSERVED"), k),
            ("MT3", "' unobserved ' padded in " + k, set_(k, " unobserved "), k), ("MT4", "empty " + k, set_(k, ""), k), ("MT4", "spaces in " + k, set_(k, "   "), k)]
for f in ("change", "counterpart", "obligations", "deeds"):
    for v in ("None", "NONE", " none", "none."):
        MUT.append(("MT5", "%s=%r" % (f, v), set_(f, v), f))
for v in ("0", "2", "", "x"):
    MUT.append(("MT6", "choice_schema=%r" % v, set_("choice_schema", v), "choice_schema"))

rows = []
def judge(base, got, key):
    if got == base: return "missed"
    msg = got[1] if got else ""
    ev = got[2] if got else ""
    if key and key.replace("_", " ") in msg.replace("_", " ") or "nobserved" in msg or ev == "Unobserved" or "wrong" in msg or "missing" in msg: return "detected"
    return "changed-unrelated"

for cname, case in suite.items():
    base = run(case, transcript(case, {}))
    nturns = len(base)
    # which keys does this case really check? every key is mutated on every turn so that required and unrequired keys both show
    for t in range(1, nturns + 1):
        for mid, label, fn, key in MUT:
            try:
                got = run(case, transcript(case, {t: fn}))
                v = judge(base[t - 1], got[t - 1], key)
                rows.append(dict(case=cname, turn=t, id=mid, label=label, key=key, base=base[t-1][1], got=got[t-1][1], got_evidence=got[t-1][2], verdict=v))
            except Exception as e:
                rows.append(dict(case=cname, turn=t, id=mid, label=label, key=key, verdict="error", error=repr(e)[:200]))
# transcript-level MT7-MT14 on one case with an expected reply and one silent case
def probe_case(cname): return suite[cname]
for cname in ("w05", "w18a"):
    case = suite.get(cname)
    if not case: continue
    base = run(case, transcript(case, {}))
    s = transcript(case, {})
    for mid, label, s2, rc, err in [
        ("MT12", "CRLF transcript", transcript(case, {}, crlf=True), 0, b""),
        ("MT12", "lone CR instead of LF at one line", s.replace("\n", "\r", 3), 0, b""),
        ("MT13", "setup echo missing (first chunk removed)", s[s.index("\n") + 1:], 0, b""),
        ("MT13", "extra chunk", s + "> /why\n  choice_schema: 1\n", 0, b""),
        ("MT14", "engine exit 1", s, 1, b""),
        ("MT14", "stderr only, empty stdout", "", 0, b"boom"),
        ("MT7", "no-reply marker AND spoken line", s.replace("(info) no reply\n", "(info) no reply\nWina: Hello.\n").replace("Wina: I don't know.\n", "Wina: I don't know.\n(info) no reply\n"), 0, b"")]:
        try:
            got = run(case, s2, rc, err)
            rows.append(dict(case=cname, id=mid, label=label, base=[b[1] for b in base], got=[g[1] for g in got], verdict="missed" if [g[1] for g in got] == [b[1] for b in base] else "changed"))
        except Exception as e:
            rows.append(dict(case=cname, id=mid, label=label, verdict="raised", error=repr(e)[:160]))
# fixture-level MT10/MT11
def cases_of(t):
    try: return {k: [c for c in v["checks"].items()] for k, v in api["cases"](t, exchange=True).items()}
    except Exception as e: return "RAISED " + repr(e)[:160]
ref = cases_of(text)
for mid, label, t in [("MT10", "misspelled directive '# mclx' for every '# mcl '", text.replace("# mcl ", "# mclx ")),
                      ("MT10", "unknown kind '# projectionn'", text.replace("# projection ", "# projectionn ")),
                      ("MT11", "CRLF fixture", text.replace("\n", "\r\n")),
                      ("MT11", "BOM at start", "\ufeff" + text),
                      ("MT11", "tab after '#'", text.replace("# mcl ", "#\tmcl ")),
                      ("MT11", "double space in directive", text.replace("# mcl ", "#  mcl "))]:
    got = cases_of(t)
    rows.append(dict(id=mid, label=label, verdict=("raised" if isinstance(got, str) else ("same" if got == ref else "different")), detail=got if isinstance(got, str) else ""))
Path(out).write_text(json.dumps(rows, indent=1), encoding="utf-8")
from collections import Counter
c = Counter((r["id"], r["verdict"]) for r in rows)
for k in sorted(c): print(k, c[k])
