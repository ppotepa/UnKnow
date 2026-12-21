"""Validate the evidence envelope. Semantic judgments require independent review."""
import json, sys, hashlib
from pathlib import Path
from collections import Counter
here=Path(__file__).resolve().parent
def read(p):
    return json.loads(p.read_text(encoding="utf-8-sig"))
def unique(items):
    if len(set(items))!=len(items): raise ValueError("duplicate ID")
    return set(items)
def validate(root):
    manifest=read(root/"plan.json")
    rows=read(root/"results.json")
    ids=unique(manifest["ids"])
    required={r["id"] for r in read(here/"cases.json")}|{f"T{i:02}" for i in range(1,25)}
    if required-ids: raise ValueError(sorted(required-ids))
    got=unique([r["id"] for r in rows])
    if ids!=got: raise ValueError(sorted(ids^got))
    if not manifest["build"] or not manifest["profile"]: raise ValueError("missing build/profile")
    for row in rows:
        k=row["id"]
        status=row["status"]
        if status not in ("PASS","FAIL","PARTIAL","UNVERIFIED"):raise ValueError(k)
        if not row["reason"].strip():raise ValueError(k+" no reason")
        if status=="UNVERIFIED": continue
        f=(root/row["trace"]).resolve()
        if root.resolve() not in f.parents or not f.is_file() or not f.stat().st_size:raise ValueError(k+" missing trace")
        if hashlib.sha256(f.read_bytes()).hexdigest()!=row["sha256"]:raise ValueError(k+" trace changed")
        t=read(f)
        for key in ("build","profile"):
            if t[key]!=manifest[key]:raise ValueError(k+" "+key)
        if t["id"]!=k or not isinstance(t["steps"],list) or not t["steps"]:raise ValueError(k+" incomplete")
        if status=="PASS":
            for step in t["steps"]:
                for key in ("input","before","after","decision","evidence","verdict"):
                    v=step.get(key)
                    if not v or str(v).strip().lower() in ("unobserved","unknown","-","none"):raise ValueError(k+" "+key)
                if step["verdict"]!="PASS":raise ValueError(k+" conflicting step")
            if row.get("critical_errors")!=0 or type(row["critical_errors"]) is not int:raise ValueError(k+" critical errors")
    result=Counter(r["status"] for r in rows)
    print("Evidence envelope only",dict(result))
    return int(result["PASS"]!=len(ids))
if __name__=="__main__":
    if len(sys.argv)!=2:raise SystemExit("python evidence.py RUN_DIRECTORY")
    sys.exit(validate(Path(sys.argv[1])))
