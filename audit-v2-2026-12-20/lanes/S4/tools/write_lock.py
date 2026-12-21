"""Writes manifest/heldout-lock.json: sha256 of every file the lock covers. Run only after lock_check.py has zero errors and zero event conflicts.
python -I -B write_lock.py --evid <EVID> --decision <text>"""
import argparse, hashlib, json, datetime
from pathlib import Path
a = argparse.ArgumentParser(); a.add_argument("--evid", type=Path, required=True); a.add_argument("--note", default="")
o = a.parse_args(); h = o.evid / "lanes/S2/heldout"
files = ["inputs.tsv", "handwritten.tsv", "handwritten_roles.tsv", "conversations.tsv", "AUTHOR-DECLARATION.md", "families.tsv", "subcat.tsv", "COUNTS.md", "CHANGES.md"]
lock = {"locked_by": "S4", "locked_at": datetime.datetime.now().astimezone().isoformat(timespec="seconds"), "note": o.note,
        "files": {f: hashlib.sha256((h / f).read_bytes()).hexdigest() for f in files if (h / f).exists()},
        "scorer_reader": {"lanes/S4/tools/mclread.py": hashlib.sha256((o.evid / "lanes/S4/tools/mclread.py").read_bytes()).hexdigest()}}
chk = json.loads((o.evid / "lanes/S4/logs/lock-final-out/lock-check.json").read_text(encoding="utf-8"))
lock["roles_named_only"] = sorted(x.split()[0] for x in chk["info"]["roles_missing_required"])
lock["roles_named_only_rule"] = "score only the roles the sentence names; report separately with denominator; never a full-role PASS (lead decision)"
lock["lock_check_errors"] = len(chk["errors"])
lock["lock_hash"] = hashlib.sha256(json.dumps([lock["files"], lock["roles_named_only"]], sort_keys=True).encode()).hexdigest()
(o.evid / "manifest/heldout-lock.json").write_text(json.dumps(lock, indent=1), encoding="utf-8"); print(lock["lock_hash"])
