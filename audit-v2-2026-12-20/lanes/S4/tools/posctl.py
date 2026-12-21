"""A1 item 6: positive controls that kit/probe8.py lacks (w05, w08, w09, plus x12-x15, w10): the CORRECT chosen graph must not raise a
relation or projection issue. And two legal-alternative graphs that a rigid projection could reject. Fake engine; HEAD checker.
python -I -B posctl.py <copy root>   (cwd = copy root)"""
import runpy, sys
from pathlib import Path
from unittest.mock import patch
from tempfile import TemporaryDirectory
from subprocess import CompletedProcess
api = runpy.run_path(str(Path(sys.argv[1]) / "scripts/check-talk.py"))
suite = api["cases"](api["EXCHANGE"].read_text(encoding="utf-8-sig"), exchange=True)
H = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | "
def run(case_id, per_turn):
    case = suite[case_id]
    sec = ["> " + c + "\n" for c in api["setup_lines"](case)]
    n = 0
    for kind, cmd, line, silent in case["steps"]:
        sec.append("> " + cmd + "\n")
        if kind == "state": continue
        n += 1
        f = dict(choice_schema="1", change="none", counterpart="none", obligations="none", deeds="none", reader="turn", chosen="none", reply="none")
        f.update(per_turn.get(n, {}))
        sec.append("  (info) no reply\n" if silent else "Wina: I don't know.\n")
        sec.append("> /why\n" + "".join("  %s: %s\n" % kv for kv in f.items()))
        sec.append("> /parse %s\n  (info) construction: none\n  (info) verdict: none\n  (info) message: none\n" % line)
    with TemporaryDirectory() as t, patch("subprocess.run", return_value=CompletedProcess([], 0, "".join(sec).encode(), b"")):
        _, rows = api["run"](case, "fake", Path(t))
    return [(r["turn"], r["issue"]) for r in rows]
WANT = H + "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n3 theme:n4 | n3 En addressee | n4 En D %s"   # engine-like: holder and buyer on separate nodes (docs/mcl-examples.txt S041)
WANT_SHARED = H + "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En D Thing"   # legal: one node for both
REPLY = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 | n1 En addressee | n2 En D Thing"
def show(name, case, per_turn, note):
    print("%-34s %s %s" % (name, run(case, per_turn), note))
print("== correct readings (expected: no 'relation'/'projection'/'meaning' message at the asserted turn)")
show("w05 correct (Thing)", "w05", {1: dict(reply="mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 neg | n1 En addressee | n2 En D Bread"), 2: dict(chosen=WANT % "Thing", reply=REPLY)}, "")
show("w08 correct (Flour)", "w08", {2: dict(chosen=WANT % "Flour", reply=REPLY)}, "")
show("w08 correct (Thing)", "w08", {2: dict(chosen=WANT % "Thing", reply=REPLY)}, "")
show("w09 correct (Thing) both turns", "w09", {1: dict(chosen=WANT % "Thing", reply=REPLY), 2: dict(chosen=WANT % "Thing", reply=REPLY)}, "")
show("x12 correct", "x12", {1: dict(chosen="mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Near theme:n1 place:n2 | n1 En D Shop | n2 En D Inn", reply="mcl1 Assert sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 quality:n2 | n1 En unknown | n2 En unknown")}, "")
show("x13 correct", "x13", {1: dict(chosen="mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Say agent:n1 topic:n2 neg | n1 En speaker | n2 Ev Steal agent:n3 theme:n4 source:n5 | n3 En unknown | n4 En unknown | n5 En unknown")}, "")
show("x14 correct", "x14", {1: dict(chosen="mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Say agent:n1 topic:n2 | n1 En speaker | n2 Ev Steal agent:n3 theme:n4 source:n5 neg | n3 En unknown | n4 En unknown | n5 En unknown")}, "")
show("x15 correct", "x15", {1: dict(chosen=H + "n0 Op If.open n1 n2 | n1 Ev Buy agent:n3 theme:n4 | n2 Ev Give agent:n5 theme:n4 | n3 En speaker | n4 En D Bread | n5 En addressee", reply=REPLY)}, "")
show("w10 turn1 correct", "w10", {1: dict(chosen=H + "n0 Ev Sell agent:n1 theme:n2 | n1 En addressee | n2 En D Thing", reply=REPLY), 2: dict(reply=REPLY), 3: dict(reply=REPLY)}, "")
print("== legal-alternative graphs a rigid projection might reject (expected for a fair oracle: accepted)")
show("w09 shared holder/buyer node (legal)", "w09", {1: dict(chosen=WANT_SHARED, reply=REPLY), 2: dict(chosen=WANT_SHARED, reply=REPLY)}, "projection at turn 1")
show("w09 extra time role on Buy (legal)", "w09", {1: dict(chosen=H + "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n3 theme:n4 time:n5 | n3 En addressee | n4 En D Thing | n5 En unknown", reply=REPLY), 2: dict(chosen=WANT % "Thing", reply=REPLY)}, "projection at turn 1")
show("w09 Ev Want instead of Op Wants (regex allows)", "w09", {1: dict(chosen=H + "n0 Ev Want agent:n1 theme:n2 | n1 En addressee | n2 Ev Buy agent:n3 theme:n4 | n3 En addressee | n4 En D Thing", reply=REPLY), 2: dict(chosen=WANT % "Thing", reply=REPLY)}, "regex allows Ev Want; projection does not")
