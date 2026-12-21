"""T24 driver (audit 12.3: change the first move and keep the last; then remove the trace field; then exceed the variant limit).
Outcomes asked: difference detected / Unobserved / explicit truncation without execution.
  python -I -B t24.py --engine EXE --script probe.chat --out DIR     (dev-smoke when EXE is the debug binary; not an audit result)
  python -I -B t24.py --transcript FILE                               (re-read a saved transcript; no engine)
Uses the adapter (adapter/project.py) and the kit comparator kit/check.py `compare` (read as a module, not run as a script)."""
import argparse, importlib.util, json, re, subprocess, sys, tempfile
from pathlib import Path
HERE = Path(__file__).resolve().parent
S4 = HERE.parent
sys.path.insert(0, str(S4 / "tools")); sys.path.insert(0, str(S4 / "adapter")); sys.path.insert(0, str(S4.parents[1] / "kit"))
import project as P, mclread as M
spec = importlib.util.spec_from_file_location("kitcheck", S4.parents[1] / "kit" / "check.py"); kit = importlib.util.module_from_spec(spec); spec.loader.exec_module(kit)
MAX_MOVES = 8   # crates/lingua/src/plan/turn.rs:15

def turns_of(text):
    chunks = re.split(r"^> ", text.replace("\r\n", "\n"), flags=re.M)[1:]
    out, i = [], 0
    while i < len(chunks):
        if chunks[i].startswith("/") or i + 1 >= len(chunks) or not chunks[i + 1].startswith("/why"):
            i += 1; continue
        say, why = chunks[i], chunks[i + 1]
        w = {}
        for k, v in re.findall(r"^  ([\w.]+): (.*)$", why, flags=re.M): w[k] = v
        out.append({"turn": len(out) + 1, "input": say.partition("\n")[0], "why": w, "why_duplicate_keys": [], "replies": []})
        i += 2
    return out

def moves(turn):
    t = turn["why"].get("turns", "none")
    return [m.strip() for m in t.split(": ", 1)[1].split(" // ")] if ": " in t else []

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--engine"); ap.add_argument("--script"); ap.add_argument("--out", type=Path); ap.add_argument("--transcript", type=Path)
    a = ap.parse_args()
    if a.engine:
        p = subprocess.run([a.engine, "chat", "--script", a.script], capture_output=True, timeout=300)
        text = p.stdout.decode("utf-8", "replace"); a.out.mkdir(parents=True, exist_ok=True); (a.out / "t24-transcript.txt").write_text(text, encoding="utf-8")
    else:
        text = a.transcript.read_text(encoding="utf-8").split("--- STDOUT ---\n", 1)[-1].split("\n--- STDERR ---")[0]
    ts = turns_of(text)
    res = {}
    # (a) FirstMoveChanged: turn 1 (bread, flour) vs turn 2 (wool, flour)
    m1, m2 = moves(ts[0]), moves(ts[1])
    first_diff = next((i + 1 for i, (x, y) in enumerate(zip(m1, m2)) if x != y), None)
    res["a_first_move_changed"] = dict(moves_before=len(m1), moves_after=len(m2), first_difference_at_move=first_diff, last_move_equal=bool(m1 and m2 and m1[-1] == m2[-1]),
        chosen_before_is_last_move_only=("Buy" in ts[0]["why"].get("chosen", "") and "Sell" not in ts[0]["why"].get("chosen", "")),
        chosen_after=ts[1]["why"].get("chosen", "")[:70], outcome="DIFFERENCE DETECTED (at move %s)" % first_diff if first_diff else "NOT DETECTED")
    # (b) MissingTrace: observation without `trace`; and the adapter with a /why key removed
    leg = M.load_legend("F:/ukaudit/S4/docs/mcl-legend.tsv")
    raw = {"id": "T24b", "kit": "T24b", "profile": "full", "seed": 1, "exit_status": 0, "alignment_errors": [], "turns": [ts[0]]}
    with tempfile.TemporaryDirectory() as d:
        f = Path(d) / "T24b.json"; f.write_text(json.dumps(raw), encoding="utf-8")
        ident, obs, na = P.project(f, leg, d)
        raw2 = json.loads(json.dumps(raw)); raw2["turns"][0]["why"].pop("chosen"); f2 = Path(d) / "T24c.json"; raw2["id"] = raw2["kit"] = "T24c"; f2.write_text(json.dumps(raw2), encoding="utf-8")
        _, obs2, na2 = P.project(f2, leg, d)
    want = {"T24b": {"expect": {"meaning": obs["meaning"]}}}
    with_trace = kit.compare(want, {"T24b": dict(obs)})
    no_trace = {k: v for k, v in obs.items() if k != "trace"}
    err_missing_trace = kit.compare(want, {"T24b": no_trace})
    res["b_missing_trace"] = dict(adapter_meaning_with_chosen=obs["meaning"], kit_compare_with_trace=with_trace, kit_compare_without_trace=err_missing_trace,
        adapter_without_chosen_key_na=na2.get("meaning"), adapter_without_chosen_has_meaning=("meaning" in obs2),
        outcome="UNOBSERVED / MISSING TRACE REPORTED" if err_missing_trace and not obs2.get("meaning") else "NOT DETECTED")
    # (c) LimitExceeded
    last = ts[2]; asked = 10; shown = len(moves(last))
    res["c_limit_exceeded"] = dict(questions_asked=asked, moves_kept=shown, limit=MAX_MOVES, verdict=last["why"].get("turns", "")[:8], unknown=last["why"].get("unknown"),
        reply=last["why"].get("reply", "")[:60], deeds=last["why"].get("deeds"), change=last["why"].get("change"), obligations=last["why"].get("obligations"),
        explicit_truncation_key=any("trunc" in k or "trunc" in v for k, v in last["why"].items()),
        outcome=("NO EXECUTION (deeds none); " + ("truncation marked" if any("trunc" in k or "trunc" in v for k, v in last["why"].items()) else "NO EXPLICIT TRUNCATION MARKER in /why: %d of %d moves kept silently, reply is a clarification" % (shown, asked))))
    print(json.dumps(res, indent=1, ensure_ascii=False))

if __name__ == "__main__":
    main()
