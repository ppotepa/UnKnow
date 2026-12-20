"""The review half of analyze-dialogue-campaign.py: event views, the earliest differences between two runs, the blind review sample and the dumps of the findings. Loaded by analyze-dialogue-campaign.py from this folder."""

from collections import Counter
import csv
import json
import random
import re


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
        transcripts = {
            label: [dict(input=source[(case, i)]["input"], heard=source[(case, i)]["audible"])
                    for i in range(1, step + 1) if (case, i) in source]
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
