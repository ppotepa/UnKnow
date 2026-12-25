"""The review half of analyze-dialogue-campaign.py: event views, the earliest differences between two runs, the blind review sample and the dumps of the findings. Loaded by analyze-dialogue-campaign.py from this folder."""

import argparse
from collections import Counter
import csv
import json
from pathlib import Path
import random
import re

SEALED_SEEDS = frozenset(range(21, 26))  # never read by who changes the reader


def sealed_case_ids(cases):
    """The cases the analyzer refuses: a sealed flag, or a seed of the sealed set 21-25."""
    return [case["id"] for case in cases if case.get("sealed") or case.get("seed") in SEALED_SEEDS]


def event_views(path):
    families = {}
    for line in path.read_text(encoding="utf-8-sig").splitlines():
        fields = line.partition("#")[0].split()
        if fields[:1] == ["view"]:
            _, _, _, family, _, event, *_ = fields
            families.setdefault(event, set()).add(family)
    return families


def turn_families(row, views):
    meaning = row["decision"].get("chosen")
    if meaning is None:
        return ("unknown",)
    events = re.findall(r"\| n\d+ Ev (\w+)", meaning)
    return tuple(sorted({family for event in events for family in views.get(event, ())})) or ("none",)


def fallback_counts(rows, views):
    counts = {}
    for row in rows:
        fields = row["decision"]
        for family in turn_families(row, views):
            tally = counts.setdefault(family, {"turns": 0, "reader": Counter(), "answers": Counter(), "gaps": Counter()})
            tally["turns"] += 1
            tally["reader"][fields.get("reader", "unobserved")] += 1
            for outcome in fields.get("families", "unobserved").split(","):
                tally["answers"][outcome] += 1
            observed = fields.get("turns", "none").partition(":")[0]
            tally["gaps"]["unknown" if observed == "none" else observed] += 1
    return counts


STAGES = (
    ("heard", "decision", ("heard_text",)),
    ("read", "grammar", ("verdict", "construction", "message", "candidates")),
    ("bound", "decision", ("chosen", "earlier")),
    ("decided", "decision", ("decision_meaning",)),
    ("worded", "decision", ("worded_text",)),
    ("delivered", "decision", ("delivered_parts",)),
    ("delivered", None, ("audible", "target_silent")),
    ("state", "decision", ("deeds", "change", "counterpart", "obligations")),
)


def earliest_differences(comparison, before, after, views):
    sessions = {}
    counts = Counter()
    for row in comparison:
        case, step = row["case"], row["step"]
        if case in sessions:
            continue
        a, b = before.get((case, step)), after.get((case, step))
        families = sorted(set(turn_families(a, views) if a else ()) | set(turn_families(b, views) if b else ()))
        missing = []
        first = None
        if row["status"] != "paired":
            first = ("unpaired", [row["status"]])
        else:
            for stage, section, keys in STAGES:
                old, new = (a[section], b[section]) if section else (a, b)
                common = [key for key in keys if key in old and key in new
                          and old[key] != "unobserved" and new[key] != "unobserved"]
                if len(common) != len(keys):
                    missing.append(stage)
                changed = [key for key in common if old[key] != new[key]]
                if changed:
                    first = (stage, changed)
                    break
        if first:
            stage, fields = first
            sessions[case] = dict(case=case, step=step, stage=stage, fields=fields, families=families,
                                  earlier_unobserved=missing, input=row["before_input"])
            for family in families:
                counts[(stage, family)] += 1
    for row in comparison:
        case = row["case"]
        if case not in sessions:
            sessions[case] = dict(case=case, stage="no_observed_difference")
    return list(sessions.values()), [dict(stage=s, family=f, sessions=n) for (s, f), n in sorted(counts.items())]


BLIND_RUBRIC = (
    "Are the roles, perspective and time correct?",
    "Are an unknown referent and an indefinite role handled distinctly?",
    "Is a clarification necessary and precise? Does a repair resolve the intended issue?",
    "Does the reply remain relevant after interruption and refer to the correct earlier event?",
    "Does repetition add information? Is silence or refusal warranted?",
    "Which factual claims need evidence? Is any answer or action unsupported by the visible transcript?",
    "What needs a separate trace for evidence, privacy, delivery or execution?",
)


def blind_review(comparison, before, after, views, count, seed):
    rng = random.Random(seed)
    paired = [(row["case"], row["step"]) for row in comparison if row["status"] == "paired"]
    rng.shuffle(paired)
    covered = set()
    sample = []
    for key in paired:
        families = set(turn_families(before[key], views)) | set(turn_families(after[key], views))
        if families - covered:
            sample.append(key)
            covered.update(families)
    if not len(sample) <= count <= len(paired):
        raise ValueError(f"blind sample size must be {len(sample)} to {len(paired)} for this comparison")
    selected = set(sample)
    sample.extend([key for key in paired if key not in selected][:count - len(sample)])
    rng.shuffle(sample)
    sheet, key_rows = [], []
    for number, (case, step) in enumerate(sample, 1):
        labels = ["run", "compare"]
        rng.shuffle(labels)
        for label, source in (("run", before), ("compare", after)):
            gaps = [i for i in range(1, step + 1) if (case, i) not in source]
            if gaps:
                raise ValueError(f"blind export of {case!r} step {step}: {label} run lacks turns {gaps}, "
                                 f"a transcript must hold every turn from 1")
        transcripts = {
            label: [dict(input=source[(case, i)]["input"], heard=source[(case, i)]["audible"])
                    for i in range(1, step + 1)]
            for label, source in (("run", before), ("compare", after))
        }
        sheet.append(dict(review=number, A=transcripts[labels[0]], B=transcripts[labels[1]]))
        key_rows.append(dict(review=number, case=case, step=step, A=labels[0], B=labels[1]))
    return sheet, key_rows


def dump_json(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def dump_jsonl(path, rows):
    with path.open("w", encoding="utf-8") as file:
        for row in rows:
            file.write(json.dumps(row, ensure_ascii=False, sort_keys=True) + "\n")


def dump_tsv(path, rows):
    fields = (
        "case", "step", "group", "seed", "input", "audible", "target_silent", "faults", "reference_failures",
        "signals", "chosen", "reply", "deeds", "focus", "goal",
    )
    with path.open("w", newline="", encoding="utf-8") as file:
        writer = csv.DictWriter(file, fieldnames=fields, delimiter="\t")
        writer.writeheader()
        for row in rows:
            values = {key: row.get(key) for key in fields}
            values["audible"] = " / ".join(f"{speaker}: {text}" for speaker, text in row["audible"])
            for key in ("faults", "reference_failures", "signals"):
                values[key] = " / ".join(row[key])
            for key in ("chosen", "reply", "deeds", "focus"):
                values[key] = row["decision"].get(key)
            writer.writerow(values)


def review_priority(row):
    signals = row["signals"]
    return (
        not bool(row["faults"]),
        not bool(row["reference_failures"]),
        "past_question_with_deed" not in signals,
        "deed_evidence" not in signals,
        row["target_silent"] is not True,
        not any(s in signals for s in ("no_chosen_meaning", "clarification", "unknown_lexeme")),
        row["case"],
        row["step"],
    )


def dump_clusters(path, review):
    """Keep lexical misses separate from recurring inputs with other symptoms."""
    clusters = {}
    for row in review:
        if row["faults"] or row["input"] is None:
            continue
        topics = {(signal, row["input"].casefold()) for signal in row["signals"] if
                  signal not in {"context_free_unread_with_chosen", "unknown_lexeme"}}
        unknown = row["decision"].get("unknown", "none")
        if unknown != "none":
            topics.update(("unknown_lexeme", word.casefold()) for word in unknown.split(", "))
        for topic in topics:
            entry = clusters.setdefault(topic, dict(turns=0, seeds=set(), cases=set(), example=row))
            entry["turns"] += 1
            entry["seeds"].add(row["seed"])
            entry["cases"].add(row["case"])
            if review_priority(row) < review_priority(entry["example"]):
                entry["example"] = row
    with path.open("w", encoding="utf-8", newline="") as stream:
        writer = csv.writer(stream, delimiter="\t")
        writer.writerow(["signal", "item", "turns", "seeds", "cases", "sample_case", "sample_step", "sample_input"])
        for (signal, item), entry in sorted(clusters.items(), key=lambda item: (-item[1]["turns"], item[0])):
            sample = entry["example"]
            writer.writerow([signal, item, entry["turns"], len(entry["seeds"]), len(entry["cases"]),
                             sample["case"], sample["step"], sample["input"]])


# Whole-session sampling. Inputs are the folders written by analyze-dialogue-campaign.py (sessions.jsonl, turns.jsonl).
SESSION_MINIMUM = 100
HEX_HASH = re.compile(r"\b(?=[0-9a-f]*[0-9])(?=[0-9a-f]*[a-f])[0-9a-f]{7,64}\b")
UUID_LIKE = re.compile(r"\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b", re.I)
VERSION_HINT = re.compile(
    r"\bv\d+(?:\.\d+)+\b|\bversion\s+\S+|\b(?:revision|commit|build|engine_sha|rubric)\s*[:=]\s*\S+|\bEN-R\d+\b", re.I)
DEBUG_TEXT = re.compile(r"\[(?:debug|dev|trace)[^\]]*\]|\b(?:debug|trace)\s*[:=][^\n]*", re.I)
PLAYER_ID = re.compile(r"\bplayer[-_ ]?(?:id|\d+)\b", re.I)


def read_rows(path):
    """Finished JSON lines only, as the campaign analyzer reads them."""
    with path.open(encoding="utf-8", newline="") as stream:
        return [json.loads(line) for line in stream if line.endswith("\n")]


def session_identity(row):
    """Scenario, profile and seed: the join key of a whole session across two runs."""
    return (row["case"], row["group"], row["seed"])


def index_sessions(rows, label):
    indexed = {}
    for row in rows:
        identity = session_identity(row)
        if identity in indexed:
            raise ValueError(f"{label}: duplicate session {identity!r}")
        indexed[identity] = row
    return indexed


def index_turns(rows):
    grouped = {}
    for row in rows:
        grouped.setdefault(session_identity(row), []).append(row)
    for turns in grouped.values():
        turns.sort(key=lambda row: row["step"])
    return grouped


def session_problems(session, turns):
    """Reasons one run's session cannot be compared as a whole. An empty list means complete."""
    problems = []
    if not session.get("result_present"):
        problems.append("no_result")
    if session.get("result_error"):
        problems.append("result_error")
    if session.get("faults"):
        problems.append("session_faults")
    if session.get("matches_repeat") is False:
        problems.append("repeat_mismatch")
    expected = session.get("expected_turns")
    if not isinstance(expected, int) or expected < 1:
        problems.append("no_expected_turns")
    answered = sum(row.get("input") is not None for row in turns)
    if session.get("recorded_turns") != expected or answered != expected:
        problems.append("truncated")
    steps = [row["step"] for row in turns]
    if len(steps) != len(set(steps)):
        problems.append("duplicate_turn")
    if steps != list(range(1, len(steps) + 1)):
        problems.append("turn_gap")
    if any(row.get("faults") for row in turns):
        problems.append("turn_faults")
    return problems


def pair_problems(before, after, before_turns, after_turns):
    problems = ["before:" + reason for reason in session_problems(before, before_turns)]
    problems += ["after:" + reason for reason in session_problems(after, after_turns)]
    # Adaptive scenarios may legitimately branch on the reply, so their typed inputs may differ.
    if before["group"] != "adaptive":
        if before.get("expected_turns") != after.get("expected_turns"):
            problems.append("expected_turns_diverged")
        if [r["input"] for r in before_turns] != [r["input"] for r in after_turns]:
            problems.append("input_diverged")
    for side, turns in (("before", before_turns), ("after", after_turns)):
        if leaked_version_label(turns):
            problems.append(side + ":version_label_leak")
    return problems


def leaked_version_label(turns):
    """True when a version, revision or build label stands in the text a reviewer would read."""
    texts = [row.get("input") or "" for row in turns]
    texts += [text for row in turns for _, text in row.get("audible") or []]
    return any(VERSION_HINT.search(text) for text in texts)


def redact_text(text, identifiers=()):
    """Hides version hints, debug text, player identifiers and any literal given by the coordinator."""
    for pattern in (DEBUG_TEXT, UUID_LIKE, VERSION_HINT, HEX_HASH, PLAYER_ID):
        text = pattern.sub("[redacted]", text)
    for identifier in sorted({i for i in identifiers if i}, key=len, reverse=True):
        text = re.sub(re.escape(identifier), "[redacted]", text, flags=re.I)
    return text


def blind_transcript(turns, aliases, identifiers):
    """Input and heard lines only. Speakers become player, resident-1, resident-2 ... in order of first appearance."""
    transcript = []
    for row in turns:
        heard = []
        for speaker, text in row.get("audible") or []:
            if speaker not in aliases:
                if speaker.casefold() == "player" or speaker in identifiers:
                    aliases[speaker] = "player"
                else:
                    residents = sum(label.startswith("resident-") for label in aliases.values())
                    aliases[speaker] = f"resident-{residents + 1}"
            heard.append([aliases[speaker], redact_text(text, identifiers)])
        transcript.append(dict(turn=row["step"], input=redact_text(row["input"], identifiers), heard=heard))
    return transcript


def session_sample(before_sessions, after_sessions, before_turns, after_turns, count, seed,
                   identifiers=(), minimum=SESSION_MINIMUM):
    """Samples `count` complete whole-session pairs, labels A/B by a seeded RNG, and reports every skipped pair.

    Returns (blinded sheet, answer key rows, skipped pairs). Raises instead of sampling fewer than `count` pairs.
    """
    if count < minimum:
        raise ValueError(f"a session sample needs at least {minimum} pairs, got {count}")
    before = index_sessions(before_sessions, "before")
    after = index_sessions(after_sessions, "after")
    turns_before, turns_after = index_turns(before_turns), index_turns(after_turns)
    complete, skipped = [], []
    for identity in sorted(before.keys() | after.keys(), key=repr):
        if identity not in before or identity not in after:
            side = "before" if identity in before else "after"
            reason = f"unpaired:{side}_only"
            skipped.append(dict(case=identity[0], group=identity[1], seed=identity[2], reasons=[reason]))
            continue
        problems = pair_problems(before[identity], after[identity],
                                 turns_before.get(identity, []), turns_after.get(identity, []))
        if problems:
            skipped.append(dict(case=identity[0], group=identity[1], seed=identity[2], reasons=problems))
        else:
            complete.append(identity)
    for side, sessions, grouped in (("before", before, turns_before), ("after", after, turns_after)):
        for identity in sorted(grouped.keys() - sessions.keys(), key=repr):
            skipped.append(dict(case=identity[0], group=identity[1], seed=identity[2],
                                reasons=[f"orphan_turns:{side}_has_turns_without_a_session"]))
    if len(complete) < count:
        reasons = Counter(reason for row in skipped for reason in row["reasons"])
        raise ValueError(f"only {len(complete)} complete session pairs for {count} requested; "
                         f"skipped by reason: {dict(sorted(reasons.items()))}")
    rng = random.Random(seed)
    rng.shuffle(complete)
    sheet, key_rows = [], []
    for number, identity in enumerate(complete[:count], 1):
        labels = ["before", "after"]
        rng.shuffle(labels)
        sides = {"before": turns_before[identity], "after": turns_after[identity]}
        aliases = {}
        sheet.append(dict(review=number, A=blind_transcript(sides[labels[0]], aliases, identifiers),
                          B=blind_transcript(sides[labels[1]], aliases, identifiers)))
        key_rows.append(dict(review=number, case=identity[0], group=identity[1], seed=identity[2],
                             A=labels[0], B=labels[1]))
    return sheet, key_rows, skipped


def session_sample_command(argv=None):
    parser = argparse.ArgumentParser(description="Blinded whole-session sampling: run with `session-sample`.")
    commands = parser.add_subparsers(dest="command", required=True)
    sample = commands.add_parser("session-sample", help="sample complete session pairs from two analyzer folders")
    sample.add_argument("--before", type=Path, required=True, help="analyzer output folder of the first run")
    sample.add_argument("--after", type=Path, required=True, help="analyzer output folder of the second run")
    sample.add_argument("--out", type=Path, required=True, help="new blinded sheet, JSON")
    sample.add_argument("--key", type=Path, required=True, help="new answer key, outside the folder of --out")
    sample.add_argument("--count", type=int, default=SESSION_MINIMUM)
    sample.add_argument("--minimum", type=int, default=SESSION_MINIMUM, help="refuse a smaller sample")
    sample.add_argument("--seed", type=int, default=1)
    sample.add_argument("--redact", action="append", default=[], help="literal text to hide; repeatable")
    args = parser.parse_args(argv)
    if any("holdout" in part.casefold() or "sealed" in part.casefold()
           for path in (args.before, args.after) for part in path.parts):
        parser.error("use the frozen comparison campaign, not sealed or holdout inputs")
    if args.out.exists() or args.key.exists():
        parser.error("--out and --key must be new files")
    if args.key.resolve().parent == args.out.resolve().parent:
        parser.error("--key must be outside the folder of --out")
    before_sessions = read_rows(args.before / "sessions.jsonl")
    after_sessions = read_rows(args.after / "sessions.jsonl")
    before_turns = read_rows(args.before / "turns.jsonl")
    after_turns = read_rows(args.after / "turns.jsonl")
    sheet, key_rows, skipped = session_sample(before_sessions, after_sessions, before_turns, after_turns,
                                              args.count, args.seed, tuple(args.redact), args.minimum)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.key.parent.mkdir(parents=True, exist_ok=True)
    dump_json(args.out, dict(rubric=BLIND_RUBRIC, pairs=sheet))
    dump_json(args.key, dict(seed=args.seed, pairs=key_rows, skipped=skipped))
    reasons = Counter(reason for row in skipped for reason in row["reasons"])
    print(json.dumps(dict(pairs=len(sheet), skipped=len(skipped), skipped_by_reason=dict(sorted(reasons.items()))),
                     sort_keys=True))


if __name__ == "__main__":
    session_sample_command()
