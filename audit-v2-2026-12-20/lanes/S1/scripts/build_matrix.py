# S1 phase 1 helper. Reads repository data files (world/, docs/) and Rust sources as text; writes only under lanes/S1/.
# Re-derives the frame-level columns of kit/bindings_review.tsv from the working tree (verified equal to HEAD 39e1cff by git diff before use),
# and records mechanical grep hits in production Rust (crates/*/src, excluding test files) for each row.
import os, re, sys, csv, subprocess, json
REPO = "E:/Git/uknown-lingua"
EV = "E:/uknown-lingua-evidence/audit-v2-2026-12-20"
kit_path = os.path.join(EV, "kit", "bindings_review.tsv")

def read(p):
    with open(p, encoding="utf-8") as f:
        return f.read().split("\n")

# ---- frames
frames = {}      # name -> dict(verb, roles{}, views[(act,role)], requires[], predicts[], line)
cur = None
for i, raw in enumerate(read(os.path.join(REPO, "world/packs/core/frames.txt")), 1):
    if raw.startswith("frame "):
        m = raw.split()
        cur = m[1]
        frames[cur] = dict(verb=raw, roles={}, views=[], requires=[], predicts=[], line=i)
    elif cur and raw.startswith("  role "):
        p = raw.split()
        frames[cur]["roles"][p[1]] = " ".join(p[2:])
    elif cur and raw.startswith("  view "):
        p = raw.split()
        frames[cur]["views"].append((p[1], p[2]))
    elif cur and raw.startswith("  requires "):
        frames[cur]["requires"].append(raw.strip())
    elif cur and raw.startswith("  predicts "):
        frames[cur]["predicts"].append(raw.strip())
    elif raw and not raw.startswith((" ", "#")):
        cur = None

# ---- activities (core + demo files that hold activity blocks)
acts = {}
def parse_acts(relpath, label):
    lines = read(os.path.join(REPO, relpath))
    name = None
    for i, raw in enumerate(lines, 1):
        if raw and not raw.startswith((" ", "#")):
            name = raw.strip()
            acts.setdefault(name, dict(parent=None, frame=None, defaults={}, src=None, in_frame=False, file=label, line=i, views=[]))
            if acts[name]["src"] is None:
                acts[name]["src"] = f"{label}:{i}"
            continue
        if name is None or not raw.startswith(" "):
            continue
        a = acts[name]
        s = raw.strip()
        if raw.startswith("  is: "):
            a["parent"] = s[4:]
        elif raw.startswith("  frame: "):
            a["frame"] = s.split(None, 1)[1]
            a["in_frame"] = True
        elif raw.startswith("    ") and a["in_frame"] and ":" in s:
            k, v = s.split(":", 1)
            a["defaults"][k.strip()] = v.strip()
parse_acts("world/packs/core/concepts/80-activities.txt", "core/80-activities.txt")
parse_acts("world/packs/demo/concepts/glass-and-ferry.txt", "demo/glass-and-ferry.txt")

# ---- legend (docs/mcl-legend.tsv)
legend = {}
for row in csv.reader(read(os.path.join(REPO, "docs/mcl-legend.tsv"))[:0] or []):
    pass
with open(os.path.join(REPO, "docs/mcl-legend.tsv"), encoding="utf-8") as f:
    rd = csv.reader(f, delimiter="\t")
    next(rd)
    for r in rd:
        if r and r[0]:
            legend[r[0]] = dict(cls=r[1] if len(r) > 1 else "", sig=r[2] if len(r) > 2 else "", joins=r[3] if len(r) > 3 else "")

# ---- production grep (Rust, excluding test files)
rs_files = []
for dp, dn, fn in os.walk(os.path.join(REPO, "crates")):
    if os.sep + "target" in dp or "/target" in dp.replace("\\", "/"):
        continue
    for f in fn:
        if f.endswith(".rs") and "test" not in f and "/tests" not in dp.replace("\\", "/") and "/examples" not in dp.replace("\\", "/"):
            rs_files.append(os.path.join(dp, f))
def hits(pattern):
    out = []
    rx = re.compile(pattern)
    for p in rs_files:
        try:
            for n, l in enumerate(read(p), 1):
                if rx.search(l) and not l.lstrip().startswith("//"):
                    out.append(f"{os.path.relpath(p, REPO).replace(os.sep, '/')}:{n}")
        except OSError:
            pass
    return out

# ---- kit rows
with open(kit_path, encoding="utf-8") as f:
    kit = list(csv.DictReader(f, delimiter="\t"))
rows_out = []
names_kit = [r["activity"] for r in kit]
assert names_kit == sorted(names_kit), "kit not alphabetical"
head_names = set(acts)
report = dict(kit_rows=len(kit), head_activities=len(acts), kit_not_in_head=[n for n in names_kit if n not in acts], head_not_in_kit=sorted(n for n in acts if n not in set(names_kit)))
cache = {}
def cached_hits(pat):
    if pat not in cache:
        cache[pat] = hits(pat)
    return cache[pat]

for r in kit:
    name = r["activity"]
    a = acts.get(name)
    kit_def = r["defaults"]
    try:
        kd = json.loads(kit_def) if kit_def.strip().startswith("{") else {}
    except Exception:
        kd = {"_raw": kit_def}
    diffs = []
    if a is None:
        head_frame = head_parent = head_defaults = head_src = "ABSENT"
        diffs.append("absent in HEAD")
    else:
        head_frame = a["frame"] or ""
        head_parent = a["parent"] or ""
        head_defaults = a["defaults"]
        head_src = a["src"]
        if head_frame != r["frame"]:
            diffs.append(f"frame kit={r['frame']} head={head_frame}")
        if head_parent != r["parent"]:
            diffs.append(f"parent kit={r['parent']} head={head_parent}")
        if (head_defaults or {}) != (kd or {}):
            diffs.append("defaults differ")
        ks = r["source"]
        if ks.split(":")[0] != head_src.split(":")[0] or ks.split(":")[-1] != head_src.split(":")[-1]:
            diffs.append(f"source kit={ks} head={head_src}")
    # views in HEAD: frame view lines for this activity
    hv = []
    if a and a["frame"] in frames:
        hv = [f"{act}:{role}" for act, role in frames[a["frame"]]["views"] if act == name]
    leg = r["legend"].split("|")[0].strip() if r["legend"].strip() else ""
    leg_hit = leg in legend if leg else False
    # production hits
    key_leg = leg.replace(" ", "")
    h_leg = cached_hits(rf'Concept::{re.escape(key_leg)}\b|"{re.escape(key_leg)}"') if key_leg else []
    h_act = cached_hits(rf'"{re.escape(name)}"') if "." not in name else []
    rows_out.append(dict(kit=r, head=dict(parent=head_parent, frame=head_frame, defaults=head_defaults, src=head_src,
                         views=hv, legend_in_tsv=leg_hit, legend_sig=legend.get(leg, {}).get("sig", "") if leg else "",
                         frame_roles=frames.get(head_frame, {}).get("roles", {}), frame_requires=frames.get(head_frame, {}).get("requires", []),
                         frame_predicts=frames.get(head_frame, {}).get("predicts", [])),
                         diffs=diffs, h_leg=h_leg[:6], n_leg=len(h_leg), h_act=h_act[:6], n_act=len(h_act)))

report["rows_with_diffs"] = [x["kit"]["activity"] for x in rows_out if x["diffs"]]
report["rs_files_scanned"] = len(rs_files)
with open(os.path.join(EV, "lanes", "S1", "scripts", "matrix_raw.json"), "w", encoding="utf-8") as f:
    json.dump(dict(report=report, rows=rows_out, frames={k: dict(verb=v["verb"], roles=v["roles"], views=v["views"], requires=v["requires"], predicts=v["predicts"], line=v["line"]) for k, v in frames.items()}), f, indent=1, ensure_ascii=False)
print(json.dumps({k: (v if not isinstance(v, list) or len(v) < 40 else f"{len(v)} items") for k, v in report.items()}, ensure_ascii=False, indent=1))
