"""Makes inventory_head.py from kit/inventory.py by one documented change, and writes inventory_head.diff.
Reads the kit file as TEXT (it does not import or run it). Writes only next to itself.
The change (audit §2 allows adapting only the technical layer): in validate(), a `predicts clears <relation> <roles...>`
rule has a relation word in the position of its third word; that word names a relation, not a role of the frame
(frames.txt:151 `predicts clears owes payer coin`, outcome kind `Outcome::Clears`, worldgraph/src/source.rs:219).
"""
import difflib, hashlib, sys
from pathlib import Path
here = Path(__file__).resolve().parent
kit = here.parents[2] / "kit" / "inventory.py"
old = kit.read_text(encoding="utf-8")
needle = "                require(set(x[2:])<=set(f['roles']),k+' unknown role '+row)\n"
new = ("                words=x[3:] if x[:2]==['predicts','clears'] else x[2:]  # HEAD change: `clears <relation> <roles>`\n"
       "                require(set(words)<=set(f['roles']),k+' unknown role '+row)\n")
assert old.count(needle) == 1, "the kit line was not found exactly once"
text = old.replace(needle, new)
text = text.replace('"""Offline inspection of the UnKnow export format as of e861d90. Python 3.10+."""',
                    '"""Offline inspection of the UnKnow export format as of e861d90. Python 3.10+.\nAUDIT S4 ADAPTATION (technical layer only): validate() accepts `predicts clears <relation> <roles>`; see inventory_head.diff."""', 1)
(here / "inventory_head.py").write_text(text, encoding="utf-8", newline="\n")
diff = "".join(difflib.unified_diff(old.splitlines(True), text.splitlines(True), "kit/inventory.py", "lanes/S4/tools/inventory_head.py"))
(here / "inventory_head.diff").write_text(diff, encoding="utf-8", newline="\n")
print(hashlib.sha256(old.encode()).hexdigest(), hashlib.sha256(text.encode()).hexdigest())
