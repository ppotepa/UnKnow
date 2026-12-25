#!/usr/bin/env python3
"""Freeze and replay the discourse campaign."""

import argparse
from collections import Counter
import hashlib
import importlib.util
import json
import math
from pathlib import Path
import re
import subprocess
import threading
import time


ROOT = Path(__file__).resolve().parents[1]
DIRECTED = re.compile(r"/to @([12]) (.+)")
SPEECH = re.compile(r"(?:/whisper |/to @[12] )?([^/].*)")
WAIT = re.compile(r"/wait (?:next day|[1-9][0-9]*[smhd])")
# A departure the decision trace shows among the deeds of a line (`/why`).
LEFT = re.compile(r"\b(?:queued|applied) leave\b")
# Where and when a role is found, what it is told before the talk, and two questions about what it was told.
SCENES = {
    "keeper": ("09:30", "store", "The toolshop is by the well.",
               ("Where is the toolshop?", "What is by the well?")),
    "smith": ("07:45", "workshop", "The keeper usually sells bread.",
              ("What does the keeper sell?", "Who sells bread?")),
    "host": ("17:10", "tavern", "The smith makes axes.",
             ("What does the smith make?", "Who makes axes?")),
    "farmer": ("06:40", "farm", "The bakery is next to the inn.",
               ("Where is the bakery?", "What is next to the inn?")),
    "clerk": ("10:00", "square", "The well is in the square.",
              ("Where is the well?", "What is in the square?")),
}


def json_text(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True)


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def core_cases():
    spec = importlib.util.spec_from_file_location("check_talk", ROOT / "scripts/check-talk.py")
    checker = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(checker)
    return checker.cases(checker.FIXTURE.read_text(encoding="utf-8"))


def noise(line):
    word = re.search(r"[a-z]{3,}", line, re.I)
    typo = line[:word.start() + 1] + "z" + line[word.start() + 1:] if word else line + "?"
    short = re.sub(r"\b(?:you|your)\b", lambda m: {"you": "u", "your": "ur"}[m[0].lower()], line, flags=re.I)
    if short == line:
        short = line.rstrip(".?!") + " pls"
    return [typo, line.casefold().rstrip(".?!"), short]


def staged(case):
    """The case with its time, its place, a fact to know and two questions about it, and the boar when it speaks of one."""
    time_of_day, place, fact, questions = SCENES[case["role"]]
    time_of_day = case.get("time", time_of_day)
    # Looking for the resident at a place moves the clock on; a case set in the night keeps its hour.
    if not "06:00" <= time_of_day < "22:00":
        place = "any"
    boar = case.get("boar", any("boar" in str(line).lower() for line in case["lines"]))
    return dict(case, time=time_of_day, place=case.get("place", place), boar=boar,
                knows=case.get("knows", [fact]), lines=[*case["lines"], *questions])


def freeze(fixture):
    data = json.loads(fixture.read_text(encoding="utf-8"))
    core = core_cases()
    if set(core) != set(data["extensions"]) or set(core) != set(data["paraphrases"]):
        raise ValueError("extensions and paraphrases must cover all core cases")
    cases = []
    originals = []
    for key, base in core.items():
        commands = [re.sub(r"^/to \S+ ", "/to @1 ", c) for c in base["commands"]]
        commands += data["extensions"][key]
        fields = dict(role=base["role"], goal=base["goal"], lines=commands, bystanders=base["bystanders"])
        cases.extend(dict(id=f"core-{key}-s{seed:02}", group="core", seed=seed, **fields)
                     for seed in range(1, 11))
        originals.append(cases[-10])
        variants = data["paraphrases"][key]
        if len(variants) != 3:
            raise ValueError(f"{key}: expected three paraphrases")
        for index, variant in enumerate(variants, 1):
            modified = commands.copy()
            turn = variant["turn"] - 1
            if not 0 <= turn < len(modified) or modified[turn].startswith("/") or modified[turn] == variant["text"]:
                raise ValueError(f"{key}: invalid paraphrase at turn {turn + 1}")
            modified[turn] = variant["text"]
            cases.append(dict(fields, id=f"language-{key}-{index}", group="language", seed=1, lines=modified))
    for case in originals[:25]:
        turn = max(i for i, line in enumerate(case["lines"]) if not line.startswith("/") and len(line.split()) >= 2)
        for index, text in enumerate(noise(case["lines"][turn]), 1):
            modified = case["lines"].copy()
            modified[turn] = text
            cases.append(dict(case, id=f"noise-{case['id']}-{index}", group="noise", lines=modified))
    for group, count, seeds in (("long", 20, range(11, 16)), ("group", 20, range(1, 6)),
                                ("adaptive", 10, range(16, 21))):
        if len(data[group]) != count:
            raise ValueError(f"{group}: expected {count} scenario definitions")
        for template in data[group]:
            cases.extend(dict(template, id=f"{group}-{template['id']}-s{seed:02}", group=group, seed=seed)
                         for seed in seeds)
    cases.extend(dict(c, id=f"repeat-{c['id']}", group="repeat", repeat_of=c["id"]) for c in originals[:25])
    if len({c["id"] for c in cases}) != len(cases) or len(cases) != 1000:
        raise ValueError("campaign needs 1,000 unique case IDs")
    return [staged(case) for case in cases]


def validate_case(case):
    case_id = case["id"]
    role = r"keeper|smith|host|farmer|clerk"
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]*", case_id) or not case["goal"] or case["seed"] < 1:
        raise ValueError(f"{case_id}: invalid identity, goal or seed")
    if not re.fullmatch(role, case["role"]):
        raise ValueError(f"{case_id}: invalid role")
    if not re.fullmatch(r"(?:[01]\d|2[0-3]):[0-5]\d", case.get("time", "10:00")):
        raise ValueError(f"{case_id}: invalid time")
    if not re.fullmatch(r"[\w-]+", case.get("place", "any")):
        raise ValueError(f"{case_id}: invalid place")
    if any(not re.fullmatch(r'[^"\t\r\n]+', fact) for fact in case.get("knows", [])):
        raise ValueError(f"{case_id}: invalid fact")
    bystanders = case.get("bystanders", [])
    if len(bystanders) > 2 or any(not re.fullmatch(rf"(?:{role}) at (?:[1-9]|10)", by) for by in bystanders):
        raise ValueError(f"{case_id}: invalid bystanders")
    player_turns = 0
    for i, line in enumerate(case["lines"]):
        if isinstance(line, dict):
            if case["group"] != "adaptive" or i == 0 or set(line) != {"match", "then", "else"}:
                raise ValueError(f"{case_id}: invalid adaptive branch")
            re.compile(line["match"], re.I)
            options = [line["then"], line["else"]]
            if not all(SPEECH.fullmatch(option) for option in options):
                raise ValueError(f"{case_id}: adaptive branches must both speak")
        else:
            options = [line]
        player_turns += all(SPEECH.fullmatch(option) for option in options)
        for option in options:
            if option != option.strip() or any(c in option for c in "\t\r\n") or not (SPEECH.fullmatch(option) or WAIT.fullmatch(option)):
                raise ValueError(f"{case_id}: invalid input {option!r}")
            target = DIRECTED.fullmatch(option)
            if target and int(target[1]) > len(bystanders):
                raise ValueError(f"{case_id}: unknown bystander {target[1]}")
    lower, upper = (20, 40) if case["group"] == "long" else (8, 15)
    if not lower <= player_turns <= upper:
        raise ValueError(f"{case_id}: {player_turns} player turns, expected {lower}–{upper}")


class Chat:
    def __init__(self, process, raw, trace):
        self.process = process
        self.raw = raw
        self.trace = trace
        self.visible = []
        self.frames = []

    def frame(self, command, kind, **metadata):
        rows = []
        if command is not None:
            self.process.stdin.write((command + "\n").encode())
            self.process.stdin.flush()
        complete = False
        for raw in self.process.stdout:
            self.raw.write(raw)
            row = raw.decode("utf-8").rstrip("\r\n")
            if row == "done":
                complete = True
                break
            rows.append(row.split("\t"))
        self.trace.write(json_text(dict(command=command, kind=kind, rows=rows, complete=complete, **metadata)) + "\n")
        self.frames.append((command, rows))
        if kind in {"setup", "prepare", "player", "wait", "digest"}:
            self.visible.append((command, rows))
        if not complete:
            raise RuntimeError(f"incomplete {kind} frame for {command!r}")
        return rows


def fields(rows, tag):
    return {row[1]: row[2] for row in rows if len(row) == 3 and row[0] == tag}


def errors(rows):
    return [row[1] for row in rows if len(row) >= 2 and row[0] == "err"]


def digest(chat, phase):
    rows = chat.frame("/digest", "digest", phase=phase)
    if not {"tick", "world_hash", "town_hash"} <= fields(rows, "why").keys():
        raise ValueError(f"{phase}: engine did not provide a complete domain digest")


def turns(chat, case, profile, diagnostic, stats, inputs, replay, state_digests):
    hello = chat.frame(None, "setup")
    if errors(hello) or not hello or hello[0] != ["hello", "1"]:
        raise ValueError(f"setup refused: {errors(hello) or hello}")
    status = fields(hello, "status")
    if status.get("seed") != str(case["seed"]) or status.get("profile") != profile:
        raise ValueError(f"scene configuration mismatch: {status}")
    cast_words = status.get("cast", "").split()
    if not cast_words:
        raise ValueError(f"scene configuration mismatch: no cast in {status}")
    who = chat.frame("/who", "setup")
    standing = [row[1].removeprefix("standing by: ").split() for row in who if
                len(row) == 2 and row[0] == "info" and row[1].startswith("standing by: ")]
    if any(not words for words in standing):
        raise ValueError("missing or ambiguous first-name selector")
    bystanders = [words[0] for words in standing]
    cast = cast_words[0]
    cast_names = [name.casefold() for name in [cast, *bystanders]]
    if len(bystanders) != len(case.get("bystanders", [])) or len(set(cast_names)) != len(cast_names):
        raise ValueError("missing or ambiguous first-name selector")
    prepare = [f'/knows "{fact}"' for fact in case.get("knows", [])]
    if case.get("boar"):
        # The trouble alone tells the one spoken with nothing; the request does.
        prepare += ["/trouble boar", f"/request kill-boar {cast}"]
    for command in prepare:
        rows = chat.frame(command, "prepare")
        if errors(rows):
            raise ValueError(f"preparation refused: {errors(rows)}")
    if state_digests:
        digest(chat, "initial")
    previous = ""
    for step, line in enumerate(replay if replay is not None else case["lines"], 1):
        branch = None
        if isinstance(line, dict):
            branch = "then" if re.search(line["match"], previous, re.I) else "else"
            line = line[branch]
            stats[f"branch_{branch}"] += 1
        inputs.append(line)
        text = SPEECH.fullmatch(line)
        aimed = DIRECTED.fullmatch(line)
        command = f"/to {bystanders[int(aimed[1]) - 1]} {aimed[2]}" if aimed else line
        rows = chat.frame(command, "player" if text else "wait", input=line, step=step, branch=branch)
        if not text:
            if errors(rows):
                raise ValueError(f"wait refused: {errors(rows)}")
            continue
        stats["turns"] += 1
        if errors(rows):
            stats["refused_input"] += 1
            previous = ""
            continue
        heard = [row[2] for row in rows if len(row) == 3 and row[0] == "say"]
        target = bystanders[int(aimed[1]) - 1] if aimed else cast
        silent = ["info", "no reply"] in rows
        previous = "" if silent else "\n".join(
            row[2] for row in rows if len(row) == 3 and row[0] == "say" and row[1].casefold() == target.casefold()
        )
        stats["no_target_reply"] += silent
        stats["any_audible"] += bool(heard)
        why = chat.frame("/why", "decision", step=step)
        if diagnostic:
            parse = chat.frame("/parse " + text[1], "grammar", step=step)
            stats["missing_decision_trace"] += "reply" not in fields(why, "why")
            stats["missing_grammar_trace"] += not any(
                row[0] == "info" and row[1].startswith("construction: ") for row in parse
            )
        if target == cast and LEFT.search(fields(why, "why").get("deeds", "")):
            stats["left"] += 1
            break
    if state_digests:
        digest(chat, "final")


def play(case, engine, out, profile, timeout, diagnostic, replay, state_digests):
    directory = out / case["id"]
    directory.mkdir()
    scene_path = directory / "scene.chat"
    scene = [f"/seed {case['seed']}", f"/profile {profile}",
             f"/time {case.get('time', '10:00')}", f"/place {case.get('place', 'any')}",
             f"/cast {case['role']}"]
    scene.extend(f"/add {by}" for by in case.get("bystanders", []))
    scene_path.write_text("\n".join(scene) + "\n", encoding="utf-8")
    stats = Counter()
    inputs = []
    error = None
    with ((directory / "stdout.tsv").open("wb") as raw,
          (directory / "stderr.txt").open("wb") as stderr,
          (directory / "frames.jsonl").open("w", encoding="utf-8") as trace,
          subprocess.Popen([engine, "chat", "--serve", "--scene", str(scene_path)],
                           stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=stderr) as process):
        chat = Chat(process, raw, trace)
        timed_out = threading.Event()

        def terminate_expired_child():
            if process.poll() is None:
                timed_out.set()
                process.kill()

        deadline = threading.Timer(timeout, terminate_expired_child)
        deadline.start()
        try:
            turns(chat, case, profile, diagnostic, stats, inputs, replay, state_digests)
        except (OSError, ValueError, RuntimeError) as failure:
            error = str(failure)
        finally:
            try:
                process.stdin.close()
            except OSError as failure:
                error = error or str(failure)
            try:
                returncode = process.wait()
            finally:
                deadline.cancel()
                deadline.join()
        if timed_out.is_set():
            error = f"engine exceeded {timeout} seconds" + (f" ({error})" if error else "")
        if returncode and error is None:
            error = f"engine exited with code {returncode}"
        # Preserve any unsolicited bytes remaining after the last requested frame.
        raw.write(process.stdout.read())
    digest = hashlib.sha256(json_text(chat.visible).encode()).hexdigest() if not error else None
    trace_digest = hashlib.sha256(json_text(chat.frames).encode()).hexdigest() if not error else None
    return dict(id=case["id"], group=case["group"], seed=case["seed"], counts=dict(stats),
                error=error, observed_digest=digest, trace_digest=trace_digest, inputs=inputs)


def run(args):
    manifest = json.loads(args.manifest.read_text(encoding="utf-8"))
    cases = manifest["cases"]
    for case in cases:
        validate_case(case)
    ids = {c["id"] for c in cases}
    if len(ids) != len(cases) or any(c.get("repeat_of") and c["repeat_of"] not in ids for c in cases):
        raise ValueError("invalid case IDs or unbound repeat")
    if args.only:
        unknown = set(args.only) - ids
        if unknown:
            raise ValueError(f"unknown case IDs: {sorted(unknown)}")
        cases = [c for c in cases if c["id"] in args.only]
    if args.focus_first:
        # Run story and witness cases before repeating the simpler cross-seed matrix.
        cases = sorted(cases, key=lambda case: (
            0 if case["group"] in {"long", "group", "adaptive"} else
            1 if case["seed"] == 1 and case["group"] in {"core", "repeat"} else 2
        ))
    if not args.engine.is_file():
        raise ValueError(f"engine does not exist: {args.engine}")
    manifest_hash = sha256(args.manifest)
    adaptive = {}
    if args.replay_from:
        original_run = json.loads((args.replay_from / "run.json").read_text(encoding="utf-8"))
        if original_run["manifest_sha256"] != manifest_hash:
            raise ValueError("adaptive replay requires the original manifest")
        for line in (args.replay_from / "results.jsonl").read_text(encoding="utf-8").splitlines():
            result = json.loads(line)
            if result["group"] == "adaptive" and not result["error"]:
                adaptive[result["id"]] = result["inputs"]
        missing = {c["id"] for c in cases if c["group"] == "adaptive"} - adaptive.keys()
        if missing:
            raise ValueError(f"original adaptive paths unavailable: {sorted(missing)}")
        for case in cases:
            if case["id"] in adaptive:
                replay = adaptive[case["id"]]
                # A session stopped when the resident left has fewer inputs than the case has lines.
                if len(replay) > len(case["lines"]) or any(
                    actual not in ([expected["then"], expected["else"]] if isinstance(expected, dict) else [expected])
                    for actual, expected in zip(replay, case["lines"])
                ):
                    raise ValueError(f"{case['id']}: original path disagrees with manifest")
    args.out.mkdir(parents=True)
    metadata = dict(manifest_sha256=manifest_hash, engine=str(args.engine),
                    engine_sha256=sha256(args.engine), engine_bytes=args.engine.stat().st_size,
                    runner_sha256=sha256(Path(__file__)), profile=manifest["profile"], timeout=args.timeout,
                    state_digests=args.state_digests, focus_first=args.focus_first,
                    budget_seconds=args.budget_seconds,
                    replay_from=str(args.replay_from) if args.replay_from else None,
                    diagnostics=not args.no_diagnostics, requested=[c["id"] for c in cases])
    (args.out / "run.json").write_text(json_text(metadata) + "\n", encoding="utf-8")
    results = {}
    campaign_start = time.monotonic()
    with (args.out / "results.jsonl").open("w", encoding="utf-8") as log:
        for index, case in enumerate(cases, 1):
            if args.budget_seconds is not None and time.monotonic() - campaign_start >= args.budget_seconds:
                break
            start = time.monotonic()
            try:
                result = play(case, args.engine, args.out, manifest["profile"], args.timeout,
                              not args.no_diagnostics, adaptive.get(case["id"]), args.state_digests)
            except OSError as failure:
                result = dict(id=case["id"], group=case["group"], seed=case["seed"], counts={},
                              error=str(failure), observed_digest=None, inputs=[])
            result["seconds"] = round(time.monotonic() - start, 3)
            if case.get("repeat_of"):
                original = results.get(case["repeat_of"], {})
                a, b = result["observed_digest"], original.get("observed_digest")
                result["matches_repeat"] = (a == b and result["trace_digest"] == original["trace_digest"]
                                            if a and b else None)
            results[case["id"]] = result
            log.write(json_text(result) + "\n")
            log.flush()
            if index % 25 == 0 or index == len(cases):
                print(f"{index}/{len(cases)} sessions attempted", flush=True)
    counts = Counter()
    errors = 0
    repeats = Counter()
    for result in results.values():
        counts.update(result["counts"])
        errors += bool(result["error"])
        if "matches_repeat" in result:
            repeats[str(result["matches_repeat"])] += 1
    pending = len(cases) - len(results)
    summary = dict(requested=len(cases), pending=pending, attempted=len(results),
                   completed=len(results) - errors, errors=errors,
                   repeat_comparison=dict(repeats), counts=dict(counts))
    (args.out / "summary.json").write_text(json_text(summary) + "\n", encoding="utf-8")
    print(json_text(summary))
    if errors or repeats["False"] or (not args.only and repeats["None"]) or counts["refused_input"] or (
        counts["missing_decision_trace"] or counts["missing_grammar_trace"]
    ):
        return 1
    return 2 if pending else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    plan = commands.add_parser("freeze")
    plan.add_argument("--fixture", type=Path, default=ROOT / "docs/dialogs/campaign.json")
    plan.add_argument("--manifest", type=Path, required=True)
    plan.add_argument("--profile", default="full")
    replay = commands.add_parser("run")
    for key in ("manifest", "engine", "out"):
        replay.add_argument("--" + key, type=lambda s: Path(s).resolve(), required=True)
    replay.add_argument("--only", action="append")
    replay.add_argument("--timeout", type=float, default=120)
    replay.add_argument("--no-diagnostics", action="store_true")
    replay.add_argument("--state-digests", action="store_true")
    replay.add_argument("--focus-first", action="store_true")
    replay.add_argument("--budget-seconds", type=float)
    replay.add_argument("--replay-from", type=lambda s: Path(s).resolve())
    args = parser.parse_args()
    if args.action == "freeze":
        cases = freeze(args.fixture)
        for case in cases:
            validate_case(case)
        with args.manifest.open("x", encoding="utf-8") as stream:
            stream.write(json_text(dict(profile=args.profile, fixture_sha256=sha256(args.fixture), cases=cases)) + "\n")
        print(f"Froze {len(cases)} sessions at {args.manifest}")
        return 0
    if not math.isfinite(args.timeout) or args.timeout <= 0:
        parser.error("--timeout must be finite and positive")
    if args.budget_seconds is not None and (not math.isfinite(args.budget_seconds) or args.budget_seconds <= 0):
        parser.error("--budget-seconds must be finite and positive")
    return run(args)


if __name__ == "__main__":
    raise SystemExit(main())
