#!/usr/bin/env python3
"""S2 driver: runs the lane's chat-lab cases on one engine and saves the raw trace of every turn (COMMON.md 5).

For each case, profile and seed it writes a chat script (`/seed`, `/profile`, `/time`, `/cast`, the case's state
lines, then per player line: the line, `/why`, `/parse LINE`), runs `EXE chat --script FILE`, keeps the transcript,
and parses it into `<id>.json` (raw trace: every `/why` key and every `/parse` info line, with the reply lines).
It also writes `turns.tsv` (columns case, turn, reader, ...) in the layout `count_legacy.py` reads.

Mapping of raw fields to the kit's names is in lanes/S2/raw/MAPPING.md (not here). This driver judges nothing:
status is never set. Every result is UNVERIFIED until the expected meaning is checked by the coordinator.

Usage (run with `python -I`):
  python -I s2_run.py --engine EXE --label dev-smoke --run smoke-1 --out-root DIR
         [--cases FILE] [--only ID,ID] [--profiles full,dev-talk] [--seeds 1,2,3] [--dry-run]
  --label dev-smoke: engine is a debug smoke binary, output is not an audit result.
  --dry-run: write the scripts and the plan, run nothing.
Output: DIR/<label>/<run>/<profile>-s<seed>/  and a log at lanes/S2/logs/A3-<run>.log
"""
import argparse
import csv
import hashlib
import json
import re
import subprocess
import sys
import time
from pathlib import Path

LANE_ROOT = Path("E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2")
TIMEOUT_S = 300
INFO = re.compile(r"^  \(info\) (.*)$")
KEYVAL = re.compile(r"^  ([\w.]+): (.*)$", re.M)
SPOKEN = re.compile(r"^([A-Z][A-Za-z' .-]*): (.*)$")


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def load_units(cases_path, only, profiles, seeds, limited=False):
    data = json.loads(Path(cases_path).read_text(encoding="utf-8"))
    limited_pre = data.get("limited_vocab", {}).get("pre", []) if limited else []
    defaults = data["defaults"]
    units = []
    for c in data["cases"]:
        units.append(dict(id=c["id"], kit=c.get("kit", ""), steps=c["steps"], pre=c.get("pre", []),
                          role=c.get("role", defaults["role"]), time=c.get("time", defaults["time"]),
                          profile=c.get("profile", defaults["profile"]), variant=list(limited_pre)))
    for w in data.get("wina", []):
        units.append(dict(id=w["id"], kit="Wina dialogue", steps=data["wina_steps"], pre=w.get("pre", []),
                          role=w["role"], time=w["time"], profile=w["profile"], variant=list(limited_pre)))
    if only:
        units = [u for u in units if u["id"] in only]
    return [dict(u, profile=p, seed=s) for u in units for p in profiles for s in seeds]


def script_of(unit):
    lines = [f"/seed {unit['seed']}", f"/profile {unit['profile']}", f"/time {unit['time']}", f"/cast {unit['role']}"]
    lines += list(unit["variant"]) + list(unit["pre"])
    setup_and_state = len(lines)
    for text in unit["steps"]:
        lines += [text, "/why", f"/parse {text}"]
    return lines, setup_and_state


def parse_transcript(text, lines, setup_and_state, steps):
    chunks = re.split(r"^> ", text.replace("\r\n", "\n"), flags=re.M)[1:]
    errors = []
    expected = setup_and_state + 3 * len(steps)
    if len(chunks) != expected:
        errors.append(f"chunks {len(chunks)} != expected {expected}")
    for i, cmd in enumerate(lines[:setup_and_state]):
        if i < len(chunks) and chunks[i].partition("\n")[0] != cmd:
            errors.append(f"state echo {i} {chunks[i].partition(chr(10))[0]!r} != {cmd!r}")
    turns = []
    for k, text_in in enumerate(steps):
        base = setup_and_state + 3 * k
        if base + 2 >= len(chunks):
            errors.append(f"turn {k + 1} missing")
            break
        say, why, parse = chunks[base], chunks[base + 1], chunks[base + 2]
        if say.partition("\n")[0] != text_in or why.partition("\n")[0] != "/why" or not parse.startswith("/parse "):
            errors.append(f"turn {k + 1} echo mismatch")
        say_lines = say.split("\n")[1:]
        replies = []
        info_say = []
        for ln in say_lines:
            m = SPOKEN.match(ln)
            if m:
                replies.append({"who": m.group(1), "text": m.group(2)})
            elif INFO.match(ln):
                info_say.append(INFO.match(ln).group(1))
        why_map = {}
        dup = []
        for key, value in KEYVAL.findall(why):
            if key in why_map:
                dup.append(key)
            why_map[key] = value
        parse_lines = parse.split("\n")[1:]
        words, chart_info, chart, turn_lines = [], [], {}, []
        for ln in parse_lines:
            if INFO.match(ln):
                body = INFO.match(ln).group(1)
                chart_info.append(body)
                key, sep, value = body.partition(": ")
                if sep and key == "turn":
                    turn_lines.append(value)
                elif sep and key in ("construction", "verdict", "message", "open slots"):
                    chart[key] = value
                elif sep and "construction" not in chart:
                    words.append(body)
            elif ln and not ln.startswith(" ") and ": " in ln:
                words.append(ln)
        turns.append({
            "turn": k + 1, "input": text_in, "replies": replies, "say_info": info_say,
            "why": why_map, "why_duplicate_keys": sorted(set(dup)),
            "reader": why_map.get("reader"), "chosen": why_map.get("chosen"),
            "turn_graph": why_map.get("turn_graph"), "turns": why_map.get("turns"),
            "families": why_map.get("families"), "deeds": why_map.get("deeds"),
            "change": why_map.get("change"), "counterpart": why_map.get("counterpart"),
            "obligations": why_map.get("obligations"), "unknown": why_map.get("unknown"),
            "parse": {"words": words, "chart": chart, "turn_lines": turn_lines, "info": chart_info},
        })
    return turns, errors


def run_unit(engine, engine_sha, unit, out_dir, log):
    name = unit["id"]
    lines, setup_and_state = script_of(unit)
    script = out_dir / f"{name}.chat"
    script.write_text("\n".join(lines) + "\n", encoding="utf-8")
    cmd = [str(engine), "chat", "--script", str(script.resolve())]
    started = time.monotonic()
    try:
        proc = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=TIMEOUT_S)
        status, out_b, err_b = proc.returncode, proc.stdout, proc.stderr
    except subprocess.TimeoutExpired as error:
        status, out_b, err_b = "timeout", error.stdout or b"", error.stderr or b""
    wall = time.monotonic() - started
    transcript = out_dir / f"{name}.txt"
    transcript.write_bytes(out_b)
    (out_dir / f"{name}.err").write_bytes(err_b)
    text = out_b.decode("utf-8", errors="replace")
    turns, errors = parse_transcript(text, lines, setup_and_state, unit["steps"]) if status == 0 else ([], ["engine status " + str(status)])
    raw = {
        "id": name, "kit": unit["kit"], "profile": unit["profile"], "seed": unit["seed"], "time": unit["time"],
        "role": unit["role"], "variant": unit["variant"], "pre": unit["pre"], "label_engine_sha256": engine_sha,
        "command": cmd, "exit_status": status, "wall_seconds": round(wall, 2), "script": script.name,
        "transcript": transcript.name, "transcript_sha256": hashlib.sha256(out_b).hexdigest(),
        "alignment_errors": errors, "status": "UNVERIFIED", "cause": None,
        "reason": "raw trace only; expected meaning not yet checked", "turns": turns,
    }
    (out_dir / f"{name}.json").write_text(json.dumps(raw, ensure_ascii=False, indent=1), encoding="utf-8")
    log.write(f"{name} profile={unit['profile']} seed={unit['seed']} exit={status} wall={wall:.2f}s "
              f"turns={len(turns)} alignment_errors={len(errors)}\n  cmd: {' '.join(cmd)}\n")
    return turns, status, raw


def main(argv=None):
    ap = argparse.ArgumentParser(description="Run the S2 chat-lab cases and save raw traces (see module doc).")
    ap.add_argument("--engine", type=Path, required=True)
    ap.add_argument("--label", required=True, help="dev-smoke or ref (the lead's measurement binary)")
    ap.add_argument("--run", required=True, help="run name, e.g. smoke-1")
    ap.add_argument("--out-root", type=Path, required=True)
    ap.add_argument("--cases", type=Path, default=LANE_ROOT / "fixtures" / "cases.json")
    ap.add_argument("--only", default="", help="comma list of case ids")
    ap.add_argument("--profiles", default="full")
    ap.add_argument("--seeds", default="1")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--limited", action="store_true", help="limited-vocab variant: /switch native-vocab off (cases.json limited_vocab)")
    a = ap.parse_args(argv)
    if not a.engine.is_file() and not a.dry_run:
        print(f"error: engine not found: {a.engine}", file=sys.stderr)
        return 2
    only = {x for x in a.only.split(",") if x}
    profiles = [p for p in a.profiles.split(",") if p]
    seeds = [int(s) for s in a.seeds.split(",") if s]
    units = load_units(a.cases, only, profiles, seeds, a.limited)
    engine_sha = "dry-run" if a.dry_run else sha256(a.engine)
    log_dir = LANE_ROOT / "logs"
    log_dir.mkdir(parents=True, exist_ok=True)
    total_rows = 0
    with (log_dir / f"A3-{a.run}.log").open("a", encoding="utf-8") as log:
        log.write(f"# run {a.run} label {a.label} engine {a.engine} sha256 {engine_sha} units {len(units)}\n")
        groups = {}
        for u in units:
            groups.setdefault((u["profile"], u["seed"]), []).append(u)
        for (profile, seed), group in groups.items():
            tag = profile + ("-limited" if a.limited else "")
            out_dir = a.out_root / a.label / a.run / f"{tag}-s{seed}"
            out_dir.mkdir(parents=True, exist_ok=True)
            rows = []
            for u in group:
                if a.dry_run:
                    lines, _ = script_of(u)
                    (out_dir / f"{u['id']}.chat").write_text("\n".join(lines) + "\n", encoding="utf-8")
                    continue
                turns, status, raw = run_unit(a.engine, engine_sha, u, out_dir, log)
                for t in turns:
                    rows.append({"case": u["id"], "turn": t["turn"], "profile": profile, "seed": seed,
                                 "player": t["input"], "reader": t["reader"] or "", "chosen": t["chosen"] or "",
                                 "turn_graph": t["turn_graph"] or "", "construction": t["parse"]["chart"].get("construction", ""),
                                 "verdict": t["parse"]["chart"].get("verdict", ""),
                                 "message": t["parse"]["chart"].get("message", ""),
                                 "replies": " / ".join(r["text"] for r in t["replies"]),
                                 "deeds": t["deeds"] or "", "exit": str(status)})
            if rows:
                with (out_dir / "turns.tsv").open("w", encoding="utf-8", newline="") as table:
                    writer = csv.DictWriter(table, delimiter="\t", fieldnames=list(rows[0]))
                    writer.writeheader()
                    writer.writerows(rows)
                total_rows += len(rows)
        log.write(f"# done: {total_rows} turn rows written\n")
    print(f"units {len(units)}, turn rows {total_rows}, log {log_dir / ('A3-' + a.run + '.log')}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
