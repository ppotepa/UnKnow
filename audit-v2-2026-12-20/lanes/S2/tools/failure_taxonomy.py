# Failure taxonomy (S2b, scorer audit 2026-12-20). Reads a results.jsonl from score_heldout.py and classes the FIRST
# mismatch of each FAIL row. Read-only on inputs. Usage: python -I failure_taxonomy.py RESULTS.jsonl
import collections, io, json, re, sys
def classify(r):
    if r["status"] != "FAIL": return None, None
    cs = r.get("checks")
    if not cs:
        c = r.get("first_cause") or "other"
        if c == "no-trace": return "no reading / silence", ("none", "no MCL printed")
        if c == "clarification": return "clarification (ambiguous row)", ("ambiguous", "no question asked")
        return "other", (c, r.get("reason", "")[:60])
    for c in cs:
        if c["ok"] is False:
            name, det = c["name"], c["detail"]
            if name == "parse": return "no reading / silence", ("none", det[:40])
            if name == "act":
                obs, exp = det.split(" vs ")
                return "act", (exp, obs)
            if name == "event": return "event (name differs)", ("event " + det.replace("no Ev ", ""), "absent")
            if name == "polarity": return "polarity", (det.replace("neg=", "obs neg="), "")
            if name == "tense":
                m = re.match(r"expected (\w+)", det)
                exp = m.group(1) if m else "?"
                obs = "no t:" if "'t'" not in det else re.search(r"'t': '(\w+)'", det).group(1)
                return "tense", (exp, obs)
            if name == "scope": return "scope", ("scope", det)
            if name.startswith("role:") and "missing" in det: return "role name", (name[5:], "role absent in reading")
            if name.startswith("role:"): return "role filler", (name[5:], det[:50])
            if name in ("number", "unit"): return "role filler", ("amount " + name, det[:50])
            return "other", (name, det[:60])
    return "other", ("none", "no failing check but FAIL")
def main(path):
    R = [json.loads(l) for l in io.open(path, encoding="utf-8")]
    cls = collections.Counter(); pairs = collections.Counter(); n_fail = 0
    for r in R:
        c, pair = classify(r)
        if c is None: continue
        n_fail += 1; cls[c] += 1; pairs[(c,) + pair] += 1
    print("rows", len(R), "FAIL", n_fail)
    for c, n in cls.most_common(): print("  %-28s %d" % (c, n))
    print("10 most frequent (class, expected, actual):")
    for k, n in pairs.most_common(10): print("  %4d  %s" % (n, k))
    return R
if __name__ == "__main__":
    main(sys.argv[1])
