# Round trip for S2 A4 (Phase 2 driver, written now; no held-out text is used).
# Realise an MCL message to English with the lingua `say` example (crates/lingua/examples/say.rs: `say.exe "<mcl1 ...>"`
# prints says = the realised text (speech::said_back) and reads = the message read back by Engine.analyze with
# LanguageContext::everything()). The second listener is NOT available in the example: it needs a copy patch
# (a restricted LanguageContext, see limits/ablations notes) and is reported as NA until then.
# Run (python -I): round_trip.py --say BIN --messages FILE --out DIR [--limit N]
import argparse, hashlib, io, json, os, re, subprocess, sys, time
EVID = "E:/uknown-lingua-evidence/audit-v2-2026-12-20"
OPS = ["Not", "And", "Or", "If", "Because", "SoThat", "Before", "After", "While", "Says", "Believes", "Knows", "Wants",
       "AsksWhether", "AsksFor", "Rel", "Although", "Result", "InCase", "AsIf", "Wishes", "Causes", "Tell", "Ask"]
def fields(m):
    if m is None: return None
    head = m.split("|")[0]
    toks = head.split()
    act = toks[1] if len(toks) > 1 else None
    sp = re.search(r"sp:(\S+)", head); ad = re.search(r"ad:(\S+)", head)
    c = re.search(r"c:(\S+)", head); s = re.search(r"s:(\S+)", head)
    body = m
    ev = sorted(set(re.findall(r"Ev (\w+)", body)))
    ops = sorted(set(o for o in OPS if re.search(r"\b%s\b" % o, body)))
    return dict(act=act, speaker=sp.group(1) if sp else None, addressee=ad.group(1) if ad else None,
                certainty=c.group(1) if c else None, source=s.group(1) if s else None, events=ev, operators=ops)
def run(say, mcl):
    t0 = time.perf_counter()
    p = subprocess.run([say, mcl], capture_output=True, timeout=120)
    wall = time.perf_counter() - t0
    out = p.stdout.decode("utf-8", "replace")
    says = re.search(r"says\s+(None|Some\((\".*\")\))", out)
    reads = re.search(r"reads\s+(None|Some\((\".*\")\))", out)
    said = json.loads(says.group(2)) if says and says.group(2) else None
    read = json.loads(reads.group(2)) if reads and reads.group(2) else None
    return dict(said=said, readback=read, exit=p.returncode, wall_s=round(wall, 4), raw=out, stderr=p.stderr.decode("utf-8", "replace"))
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--say", required=True); ap.add_argument("--messages", required=True)
    ap.add_argument("--out", required=True); ap.add_argument("--limit", type=int, default=20)
    a = ap.parse_args()
    msgs = [l.strip() for l in io.open(a.messages, encoding="utf-8") if l.strip().startswith("mcl1 ")][: a.limit]
    os.makedirs(a.out, exist_ok=True)
    rows = []
    for i, m in enumerate(msgs, 1):
        r = run(a.say, m)
        f0, f1 = fields(m), fields(r["readback"])
        keep = {}
        if f1:
            for k in ("act", "speaker", "addressee", "certainty", "source"):
                keep[k] = (f0[k] == f1[k])
            keep["operators"] = (f0["operators"] == f1["operators"])
            keep["events"] = (f0["events"] == f1["events"])
        rows.append(dict(id="RT%03d" % i, message=m, said=r["said"], readback=r["readback"], exit=r["exit"], wall_s=r["wall_s"],
                         kept=keep, listener="everything() both sides (second listener NA)", fields_in=f0, fields_out=f1))
        io.open(os.path.join(a.out, "RT%03d.txt" % i), "w", encoding="utf-8", newline="\n").write(r["raw"] + "\n[stderr]\n" + r["stderr"])
    io.open(os.path.join(a.out, "index.jsonl"), "w", encoding="utf-8", newline="\n").write(
        "\n".join(json.dumps(x, ensure_ascii=False) for x in rows) + "\n")
    tot = len(rows); ok = sum(1 for x in rows if x["readback"] and all(x["kept"].values()))
    print("round trip rows", tot, "readback present", sum(1 for x in rows if x["readback"]), "fields kept in all checked", ok, "out", a.out)
if __name__ == "__main__":
    main()
