"""Run from the root of UnKnow. The engine is simulated. Uses the repository checker unchanged."""
import runpy
from pathlib import Path
from unittest.mock import patch
from tempfile import TemporaryDirectory
from subprocess import CompletedProcess

api = runpy.run_path("scripts/check-talk-prefix.py")
suite = api["cases"](api["EXCHANGE"].read_text(encoding="utf-8-sig"), exchange=True)
def probe(case_id, checks):
    case = suite[case_id]
    sections = ["> " + cmd + "\n" for cmd in api["setup_lines"](case)]
    count = 0
    for kind, cmd, line, silent in case["steps"]:
        sections.append("> " + cmd + "\n")
        if kind == "state":
            continue
        count += 1
        fields = dict(choice_schema="1", change="none", counterpart="none", obligations="none", deeds="none",
                      reader="turn", chosen="none", reply="none")
        fields.update(checks.get(count, {}))
        sections.append("  (info) no reply\n" if silent else "Wina: I don't know.\n")
        sections.append("> /why\n" + "".join(f"  {k}: {v}\n" for k,v in fields.items()))
        sections.append(f"> /parse {line}\n  (info) construction: none\n  (info) verdict: none\n  (info) message: none\n")
    output = CompletedProcess([], 0, "".join(sections).encode(), b"")
    with TemporaryDirectory() as tmp, patch("subprocess.run", return_value=output):
        _, rows = api["run"](case, "fake-engine", Path(tmp))
    return [(r['turn'],r['issue'],r['evidence']) for r in rows]

def msg(act, nodes):
    return f"mcl1 {act} sp:speaker ad:addressee c:Sure s:None | {nodes}"

for field, value in [("deeds","applied sell thing=3 qty=1 coins=3"),("change","coins -3"),
                     ("counterpart","resident coins +3"),("obligations","promise +1")]:
    for case in ["w18a", "w18b"]:
        print(case, field, probe(case, {1:{field:value}}))
wrong = msg("AskIf","n0 Ev Buy agent:n1 theme:n2 source:n3 | n1 En speaker | n2 En D Bread | n3 En addressee")
reply = msg("Assert","n0 Ev Buy agent:n1 theme:n2 | n1 En speaker | n2 En D Bread")
print("x12 no chosen", probe("x12", {}))
print("x13 negated inner event", probe("x13",{1:dict(chosen=msg("Assert","n0 Ev Say agent:n1 topic:n2 | n1 En speaker | n2 Ev Steal agent:n3 theme:n4 source:n5 neg | n3 En unknown | n4 En unknown | n5 En unknown"))}))
print("x14 no Say", probe("x14",{1:dict(chosen=msg("Assert","n0 Ev Steal agent:n1 theme:n2 source:n3 neg | n1 En unknown | n2 En unknown | n3 En unknown"))}))
print("x15 only Buy",probe("x15",{1:dict(chosen=wrong)}))
for case in ("w08","w09","w05"):
    print(case,"speaker buys",probe(case,{1:dict(chosen=wrong,reply=reply),2:dict(chosen=wrong,reply=reply)}))

# Compare each mutated row to its own baseline, ignoring unrelated wording issues.
def coverage():
    missed = []
    total = 0
    for name, case in suite.items():
        clean = probe(name, {})
        for turn, issue, _ in clean:
            for field in ("deeds", "change", "counterpart", "obligations"):
                total += 1
                observed = probe(name, {turn:{field:"applied"}})[turn-1][1]
                if observed == issue:
                    missed.append((name, turn, field))
    print("mutations",total,"detected",total-len(missed),"missed",missed)
coverage()
