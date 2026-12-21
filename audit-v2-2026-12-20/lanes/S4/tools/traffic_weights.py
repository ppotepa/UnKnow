"""Traffic weights per procedurality family (criteria.json counting.family_means.traffic_weighted).
Source of every weight: the player lines of the frozen S3 campaign manifest (lanes/S3/campaign/manifest.json, fixture_sha256 inside),
classified by a verb keyword rule built from languages/en/families.txt (`sense <word> view <View>` rows, and each view's family) plus hand words for the
two families that are not in families.txt (Speech, Owing: say tell ask talk speak / owe pay debt). A line takes the family of the FIRST keyword hit in line order;
lines with no hit go to `unclassified` (reported, not spread over families). weight_f = lines_f / classified lines.
python -I -B traffic_weights.py --manifest M --families families.txt --out report/traffic-weights.json   (reads documents only)"""
import argparse, json, re, hashlib
from collections import Counter
from pathlib import Path
ap = argparse.ArgumentParser(); ap.add_argument("--manifest", type=Path, required=True); ap.add_argument("--families", type=Path, required=True); ap.add_argument("--out", type=Path, required=True)
a = ap.parse_args()
fam_of_view, words = {}, {}
for line in a.families.read_text(encoding="utf-8").splitlines():
    t = line.split()
    if t[:1] == ["view"] and "family" in t: fam_of_view[t[1]] = t[t.index("family") + 1]
for line in a.families.read_text(encoding="utf-8").splitlines():
    t = line.split()
    if t[:1] == ["sense"] and "view" in t:
        v = t[t.index("view") + 1]
        if v in fam_of_view: words[t[1]] = fam_of_view[v]
for w in "say tell ask talk speak told asked said".split(): words.setdefault(w, "Speech")
for w in "owe owed pay paid debt".split(): words.setdefault(w, "Owing")
def stems(w):
    out = {w}
    if w.endswith("e"): out |= {w + "d", w + "s", w[:-1] + "ing"}
    else: out |= {w + "s", w + "ed", w + "ing"}
    return out
index = {}
for w, f in words.items():
    for s in stems(w): index.setdefault(s, f)
m = json.loads(a.manifest.read_text(encoding="utf-8"))
cnt, total = Counter(), 0
for c in m["cases"]:
    for line in c["lines"]:
        total += 1
        if isinstance(line, dict): line = " ".join(str(v) for v in line.values() if isinstance(v, str))
        hit = next((index[x] for x in re.findall(r"[a-z]+", line.lower()) if x in index), None)
        cnt[hit or "unclassified"] += 1
classified = total - cnt["unclassified"]
out = {"source": "lanes/S3/campaign/manifest.json (%d sessions, %d player lines), keyword rule of tools/traffic_weights.py; manifest sha256 %s" % (len(m["cases"]), total, hashlib.sha256(a.manifest.read_bytes()).hexdigest()),
       "total_lines": total, "unclassified_lines": cnt["unclassified"], "unclassified_share": round(cnt["unclassified"] / total, 4), "lines": {k: v for k, v in sorted(cnt.items())},
       "weights": {k: round(v / classified, 6) for k, v in sorted(cnt.items()) if k != "unclassified"},
       "limits": "verb keywords only; nouns (bread, flour) and pronoun-only lines are unclassified; greetings are unclassified; weights are shares of classified lines"}
a.out.parent.mkdir(parents=True, exist_ok=True); a.out.write_text(json.dumps(out, indent=1), encoding="utf-8")
print(json.dumps({k: out[k] for k in ("total_lines", "unclassified_share", "weights")}))
