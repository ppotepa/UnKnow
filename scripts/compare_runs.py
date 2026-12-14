"""Compare deterministic headless exports and report export and validation times."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import platform
import re
from statistics import median
import subprocess
import sys
from time import perf_counter

from batch_files import U64, inspect_log, read_output, read_report, require, sha256

COMPARED = ("chronicle.log", "town.choices", "export.stdout")


def bounded(low, high):
    def parse(text):
        value = int(text)
        if not low <= value <= high:
            raise argparse.ArgumentTypeError(f"expected an integer from {low} to {high}")
        return value
    return parse


def arguments(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    for path in ("reference", "candidate", "out"):
        parser.add_argument(f"--{path}", required=True, type=Path)
    for key, default, low, high in (
        ("first", 1, 0, U64), ("count", 16, 1, U64), ("days", 28, 1, 10_000),
        ("people", 30, 1, 200), ("size", 96, 32, 128), ("jobs", 4, 1, 64),
        ("repeat", 3, 1, U64),
    ):
        parser.add_argument(f"--{key}", default=default, type=bounded(low, high))
    args = parser.parse_args(argv)
    if args.first + args.count - 1 > U64:
        parser.error("seed range exceeds u64")
    return args


def tools(exe):
    exe = exe.absolute()
    trace = exe.with_name("trace" + exe.suffix)
    return {"headless": str(exe), "trace": str(trace), "headless_sha256": sha256(exe), "trace_sha256": sha256(trace)}


def capture(command, folder, label):
    """Keep exact stdout and stderr separately from wall-clock measurements."""
    started = perf_counter()
    result = {"command": command, "returncode": None}
    try:
        with (folder / f"{label}.stdout").open("xb") as out, (folder / f"{label}.stderr").open("xb") as err:
            result["returncode"] = subprocess.run(command, cwd=folder, stdout=out, stderr=err).returncode
    except OSError as error:
        result["error"] = str(error)
    result["seconds"] = perf_counter() - started
    return result


def export_seed(tool, config, variant, seed, folder):
    folder.mkdir()
    command = [tool["headless"], "--seed", str(seed)]
    for option in ("days", "people", "size"):
        command.extend((f"--{option}", str(config[option])))
    command.extend(("--log", "chronicle.log", "--record", "town.choices"))
    if variant == "reference":
        command.append("--retain-log")
    return {"seed": seed, "export": capture(command, folder, "export")}


def record_count(path):
    count = 0
    with path.open("rb") as rows:
        for count, row in enumerate(rows, 1):
            require(row.startswith(b"TOWN-CHOICE-1|") and row.endswith(b"\n"), f"invalid town choice row {count}")
    require(count > 0, "empty town choice sample")
    return count


def validate_seed(tool, config, folder, row):
    failures = row["failures"] = []
    if row["export"]["returncode"] != 0:
        failures.append("headless export failed")
        return
    for label, command in (
        ("trace", [tool["trace"], "complete", "chronicle.log"]),
        ("verify", [tool["headless"], "--verify-record", "town.choices"]),
    ):
        row[label] = capture(command, folder, label)
        if row[label]["returncode"] != 0:
            failures.append(f"{label} failed")

    try:
        world, state, _ = read_output(folder / "export.stdout", row["seed"], {"records": True})
        row.update(world=world, state_hash=state)
        failures.extend(inspect_log(folder / "chronicle.log", row["seed"], config["size"], config["people"], config["days"], world, state))
        count = record_count(folder / "town.choices")
        row["choice_count"] = count
        require(re.fullmatch(r"[1-9]\d* events, 0 faults", read_report(folder / "trace.stdout")), "invalid trace completion report")
        require(read_report(folder / "verify.stdout") == f"verified town choices: {count}", "decision replay count differs from export")
        row["sha256"] = {name: sha256(folder / name) for name in COMPARED}
    except (OSError, ValueError) as error:
        failures.append(str(error))


def first_difference(left, right):
    """Find the first divergent byte without loading a whole chronicle."""
    offset = 0
    with left.open("rb") as a, right.open("rb") as b:
        while True:
            one, two = a.read(65536), b.read(65536)
            if one != two:
                return offset + next((i for i, pair in enumerate(zip(one, two)) if pair[0] != pair[1]), min(len(one), len(two)))
            if not one:
                return None
            offset += len(one)


def compare_seed(reference, candidate, left, right):
    failures = []
    for name in COMPARED:
        try:
            offset = first_difference(reference / name, candidate / name)
            if offset is not None:
                failures.append(f"{name} differs at byte {offset}")
        except OSError as error:
            failures.append(f"{name}: {error}")
    if not left.get("state_hash") or left["state_hash"] != right.get("state_hash"):
        failures.append("state hashes differ or are missing")
    return failures


def save(path, result):
    draft = path.with_suffix(".partial.json")
    with draft.open("x", encoding="utf-8", newline="\n") as out:
        json.dump(result, out, indent=2)
        out.write("\n")
    draft.replace(path)


def compare_runs(args):
    builds = {name: tools(getattr(args, name)) for name in ("reference", "candidate")}
    config = {name: getattr(args, name) for name in ("first", "count", "days", "people", "size", "jobs", "repeat")}
    output = args.out.absolute()
    output.mkdir(parents=True, exist_ok=False)
    manifest = output / "comparison.json"
    result = {"schema": "uknown-comparison-1", "machine": platform.platform(), "config": config,
              "logical_cpus": os.cpu_count(), "python": platform.python_version(),
              "started_utc": datetime.now(timezone.utc).isoformat(),
              "tools": builds, "trials": [], "failures": [], "status": "in_progress"}
    save(manifest, result)
    seeds = range(args.first, args.first + args.count)
    first = None
    with ThreadPoolExecutor(max_workers=min(args.jobs, args.count)) as pool:
        for number in range(1, args.repeat + 1):
            trial = {"repeat": number, "order": list(builds) if number % 2 else list(reversed(builds)), "builds": {}, "differences": []}
            result["trials"].append(trial)
            folder = output / f"repeat-{number}"
            folder.mkdir()

            def seed_folder(variant, seed, directory=folder):
                return directory / variant / f"seed-{seed}"

            for variant in trial["order"]:
                (folder / variant).mkdir()
                started = perf_counter()
                rows = list(pool.map(lambda seed: export_seed(builds[variant], config, variant, seed, seed_folder(variant, seed)), seeds))
                trial["builds"][variant] = {"simulation_export_seconds": perf_counter() - started, "seeds": rows}

            for variant in trial["order"]:
                build = trial["builds"][variant]
                started = perf_counter()
                list(pool.map(lambda row: validate_seed(builds[variant], config, seed_folder(variant, row["seed"]), row), build["seeds"]))
                build["validation_seconds"] = perf_counter() - started
                for row in build["seeds"]:
                    for failure in row["failures"]:
                        result["failures"].append({"repeat": number, "seed": row["seed"], "build": variant, "message": failure})

            started = perf_counter()
            ref, cand = (trial["builds"][variant]["seeds"] for variant in builds)
            for seed, left, right in zip(seeds, ref, cand):
                errors = compare_seed(seed_folder("reference", seed), seed_folder("candidate", seed), left, right)
                if first is not None:
                    earlier = seed_folder("reference", seed, output / "repeat-1")
                    errors.extend("repetition " + error for error in compare_seed(earlier, seed_folder("reference", seed), first[seed], left))
                for error in errors:
                    trial["differences"].append({"repeat": number, "seed": seed, "message": error})
            if first is None:
                first = dict(zip(seeds, ref))
            trial["comparison_seconds"] = perf_counter() - started
            result["failures"].extend(trial["differences"])
            save(manifest, result)
            print(f"repeat {number}/{args.repeat}, {len(result['failures'])} cumulative failures", flush=True)

    for name in builds:
        try:
            require(tools(Path(builds[name]["headless"])) == builds[name], "headless or trace binary changed during comparison")
        except (OSError, ValueError) as error:
            result["failures"].append({"build": name, "message": str(error)})
    result["medians_seconds"] = {
        name: {phase: median(trial["builds"][name][phase] for trial in result["trials"])
               for phase in ("simulation_export_seconds", "validation_seconds")}
        for name in builds
    }
    result["medians_seconds"]["comparison"] = median(trial["comparison_seconds"] for trial in result["trials"])
    result["status"] = "different_or_invalid" if result["failures"] else "equal"
    result["finished_utc"] = datetime.now(timezone.utc).isoformat()
    save(manifest, result)
    return result


def main(argv=None):
    try:
        result = compare_runs(arguments(argv))
    except (OSError, ValueError) as error:
        print(f"comparison failed: {error}", file=sys.stderr)
        return 2
    print(result["status"])
    return int(bool(result["failures"]))


if __name__ == "__main__":
    sys.exit(main())
