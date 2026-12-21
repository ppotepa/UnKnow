# S2a: per player turn of an S3 campaign run (read-only on S3's tree): reply class and reader label, aggregated per
# scenario group and overall, traffic-weighted. stdlib only; run as: python -I traffic_from_campaign.py [RUN_DIR] [MANIFEST] [OUT_JSON]
import json, os, re, sys, collections
DEF_RUN = r"E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S3/campaign/run-ref-39e1cff"
DEF_MAN = r"E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S3/campaign/manifest.json"
DEF_OUT = r"E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2/traffic-campaign-ref.json"
LABELS = ("turn", "composition", "family", "legacy", "unobserved")
REFUSAL = re.compile(r"^(I won't|I will not|No[,.!]|I don't want|Go away|Not )", re.I)
ASKBACK = re.compile(r"(\?$|^(What do you mean|Who\?|Which one|Do you mean|Sorry, what))", re.I)
def reply_class(says):
    if not says: return "silence"
    texts = [t for t in says]
    if all(t == "I see." for t in texts): return "I see."
    if any(ASKBACK.search(t.strip()) for t in texts): return "asked back"
    if any(REFUSAL.search(t.strip()) for t in texts): return "refusal"
    return "answered"
def read_session(path):
    """Return the list of player turns: (input, reply_class, reader_label, complete)."""
    turns = []; pending = None
    if not os.path.isfile(path): return None
    for line in open(path, encoding="utf-8", errors="replace"):
        try: d = json.loads(line)
        except ValueError: return None
        if d.get("kind") == "player":
            if pending: turns.append(pending)
            says = [r[2] for r in d.get("rows", []) if r and r[0] == "say"]
            pending = {"input": d.get("input"), "class": reply_class(says), "reader": None, "complete": bool(d.get("complete"))}
        elif d.get("kind") == "decision" and pending is not None and pending.get("reader") is None:
            for r in d.get("rows", []):
                if r and r[0] == "why" and r[1] == "reader":
                    pending["reader"] = r[2] if r[2] in LABELS else "other:" + r[2]
    if pending: turns.append(pending)
    return turns
def main():
    run = sys.argv[1] if len(sys.argv) > 1 else DEF_RUN
    man = json.load(open(sys.argv[2] if len(sys.argv) > 2 else DEF_MAN, encoding="utf-8"))
    out_json = sys.argv[3] if len(sys.argv) > 3 else DEF_OUT
    cases = {c["id"]: c for c in man["cases"]}
    by_group = collections.defaultdict(collections.Counter)
    by_class = collections.Counter(); by_label = collections.Counter()
    sessions = {"in_manifest": len(cases), "with_frames": 0, "missing_frames": 0, "bad_json": 0}
    for cid, c in cases.items():
        turns = read_session(os.path.join(run, cid, "frames.jsonl"))
        if turns is None:
            sessions["missing_frames" if not os.path.isfile(os.path.join(run, cid, "frames.jsonl")) else "bad_json"] += 1
            continue
        sessions["with_frames"] += 1
        g = c["group"]
        for t in turns:
            if not t["complete"]: continue
            lab = t["reader"] or "unobserved"
            for store in (by_group[g], ):
                store["turns"] += 1; store["class:" + t["class"]] += 1; store["reader:" + lab] += 1
            by_class[t["class"]] += 1; by_label[lab] += 1
    total = sum(by_class.values())
    lines_manifest = sum(len(c["lines"]) for c in cases.values())
    wpath = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(DEF_OUT)))), "report", "traffic-weights.json")
    weights = json.load(open(wpath, encoding="utf-8")) if os.path.isfile(wpath) else {}
    conflict_re = re.compile(r"\b(steal|stole|stolen|fight|attack|quarrel|threat|hit|kill|argue|rob|hurt)", re.I)
    def _text(l): return " ".join(v for v in l.values() if isinstance(v, str)) if isinstance(l, dict) else str(l)
    conflict_lines = sum(1 for c in cases.values() for l in c["lines"] if conflict_re.search(_text(l)))
    result = {"run": run, "manifest_lines": lines_manifest, "recorded_player_turns": total, "sessions": sessions,
              "reply_class": {k: [v, round(v / total, 4)] for k, v in sorted(by_class.items())},
              "reader_label": {k: [v, round(v / total, 4)] for k, v in sorted(by_label.items())},
              "legacy_share_all_turns": [by_label["legacy"], total, round(by_label["legacy"] / total, 4)],
              "unobserved_or_unavailable": [by_label["unobserved"], total, round(by_label["unobserved"] / total, 4)],
              "groups": {g: {"turns": v["turns"], "legacy": v["reader:legacy"], "legacy_share": round(v["reader:legacy"] / v["turns"], 4) if v["turns"] else None,
                             "unobserved": v["reader:unobserved"], "classes": {k[6:]: n for k, n in v.items() if k.startswith("class:")}} for g, v in sorted(by_group.items())},
              "conflict_keyword_lines_in_manifest": [conflict_lines, lines_manifest],
              "weights_file": weights.get("weights") if weights else None,
              "weights_unclassified_share": weights.get("unclassified_share") if weights else None,
              "weights_source": wpath}
    os.makedirs(os.path.dirname(out_json), exist_ok=True)
    json.dump(result, open(out_json, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(json.dumps(result, ensure_ascii=False, indent=1)[:4000])
if __name__ == "__main__":
    main()
