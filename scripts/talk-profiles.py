"""Capture comparable talk startup evidence without changing the simulation.

Run with --headless EXE --out NEW_DIR. Add --game EXE for a game built with
the probe feature. Without it, the game row projects the launch options
and leaves runtime state unknown. --game-lived 0 is a short control for the
full game's history. Run --self-test without binaries to check the comparison rules.
"""
import argparse
import csv
import hashlib
import itertools
import json
from pathlib import Path
import re
import shlex
import socket
import subprocess
import threading
from typing import NamedTuple


ROOT = Path(__file__).resolve().parents[1]
PROBE = ["--probe-port", "0", "--no-window", "--no-log"]
FIELDS = ("profile", "seed", "size", "population", "lived", "clock", "will", "learn",
          "affect", "living", "speech", "attention", "world_hash", "schedule", "position")


class Field(NamedTuple):
    value: str
    origin: str
    source: str


def observed(value, source):
    return Field(str(value), "observed", source)


def derived(value, source):
    return Field(str(value), "derived", source)


def unknown(reason):
    return Field("", "unknown", reason)


def compare(left, right):
    """Emit every difference or gap. Only matching observations establish equivalence."""
    for key in FIELDS:
        a, b = (row.get(key, unknown("missing field")) for row in (left, right))
        if "unknown" in (a.origin, b.origin):
            yield key, "unresolved", a, b
        elif a.value != b.value:
            yield key, "mismatch", a, b
        elif "derived" in (a.origin, b.origin):
            yield key, "derived-match", a, b


def raw_profile(text, profile):
    lines = text.splitlines()
    if not lines or lines[0] != "UKNOWN-SAVE-1" or not lines[-1].startswith("end "):
        raise ValueError("unrecognized or incomplete startup save")
    values = dict(line.split("=", 1) for line in lines if "=" in line)
    if int(values["at"]) % 86400 != 6 * 3600 or values["visitor"] != "off":
        raise ValueError("expected a 06:00 save without a visitor")
    # The save's learn option is the requested value. The version records
    # what the engine applied, including the absence of a learner under rules.
    version = values["minds"]
    if version == "town-rules-1":
        will, learn = "rules", "off"
    else:
        match = re.match(r"town-(net|compare)-\d+/[^/]+/(off|bandit|td)/", version)
        if not match:
            raise ValueError("unknown mind version " + version)
        will, learn = match.groups()
    return dict(
        profile=derived(profile, "raw arguments and run_options::Options::parse"),
        seed=observed(values["seed"], "save seed"),
        size=observed(values["size"], "save size"),
        population=observed(values["people"], "save people"),
        lived=derived(0, "runner::simulate and save::Session startup"),
        clock=observed("06:00", "save at=" + values["at"]),
        will=observed(will, "save minds=" + version),
        learn=observed(learn, "save minds=" + version + " requested=" + values["learn"]),
        affect=observed(values["affect"], "save affect"),
        living=observed(values["living"], "save living"),
        speech=observed(values.get("speech", "old"), "save speech, omitted when old"),
        attention=observed(values.get("attention", "off"), "save attention, omitted when off"),
        world_hash=observed(values["world"], "save world includes each person's routine"),
        schedule=unknown("the save exposes a world hash but omits individual slots"),
        position=observed("absent", "save visitor=off"),
    )


def chat_profile(text, full):
    frames = text.split("done\n")
    if len(frames) != 7 or frames[-1] or any(s.startswith("err\t") for s in text.splitlines()):
        raise ValueError("expected a hello and five successful chat responses")
    if frames[1] != frames[5]:
        raise ValueError("chat state changed during read-only diagnostics")

    def pairs(index, tag):
        return {key: value for t, key, value, *_ in
                (row.split("\t") for row in frames[index].splitlines() if row.startswith(tag + "\t"))}

    status, digest, opts = pairs(0, "status"), pairs(1, "why"), pairs(2, "opt")
    count = sum(row.startswith("info\t") for row in frames[4].splitlines())
    if not count or opts["profile"] != "full" or opts["seed"] != status["seed"]:
        raise ValueError("unexpected chat startup profile or empty population")
    row = dict(
        profile=observed(opts["profile"], "/settings profile"),
        seed=observed(status["seed"], "chat status seed"),
        size=derived(96, "default chat town and world::Params::default"),
        population=observed(count, "/people"),
        lived=derived(0, "Scene::default, no lived override"),
        clock=observed(status["clock"].split()[-1], "chat status clock and /digest tick=" + digest["tick"]),
        living=derived("on", "dialogs::build_town always enables living"),
        attention=derived("off", "dialogs::build_town omits game attention"),
        world_hash=observed(digest["world_hash"], "/digest world_hash includes each person's routine"),
        schedule=unknown("chat omits routine slots for " + status["cast"]),
        position=unknown("chat places the visitor with the cast but reports no coordinates"),
    )
    for key in ("will", "learn", "affect", "speech"):
        row[key] = derived(full[key], "headless full profile and dialogs::build_town")
    return row


def probe_game(exe, args, folder):
    """Talk only to the loopback port announced by the new no-window process."""
    with (folder / "probe.txt").open("x", encoding="utf-8") as log, subprocess.Popen(
        [exe, *PROBE, *args], cwd=folder, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0)
    ) as proc:
        deadline = threading.Timer(60, proc.kill)
        deadline.start()
        try:
            for raw in proc.stderr:
                line = raw.decode("utf-8", "replace").strip()
                print(line, file=log)
                match = re.fullmatch(r"probe listening on 127.0.0.1:(\d+)", line)
                if match:
                    break
            else:
                raise RuntimeError("no game probe announced, see probe.txt")
            for command in ("state", "look", "quit"):
                with socket.create_connection(("127.0.0.1", int(match.group(1))), timeout=5) as conn:
                    conn.sendall((command + "\n").encode())
                    with conn.makefile("r", encoding="utf-8") as lines:
                        for line in lines:
                            print(line.rstrip(), file=log)
                            if line.strip() == "end":
                                break
                        else:
                            raise RuntimeError("incomplete probe response to " + command)
            if proc.wait(timeout=5):
                raise RuntimeError("probe exited with an error")
        finally:
            deadline.cancel()
            if proc.poll() is None:
                proc.kill()
    return (folder / "probe.txt").read_text(encoding="utf-8")


def game_profile(full, args, probe):
    # This capture deliberately launches full with an explicit size and population.
    # No claim is made about an unobserved board, individual schedule or actor.
    flags = dict(zip(args[::2], args[1::2]))
    values = dict(full)
    row = {}
    for key in ("profile", "seed", "size", "people", "will", "learn", "affect",
                "attention", "living", "speech", "lived"):
        explicit = "--" + key in flags
        if explicit:
            values[key] = flags["--" + key]
        name = "population" if key == "people" else key
        row[name] = derived(values[key], "game command line" if explicit else "game full profile")
    if row["will"].value == "rules":
        row["learn"] = derived("off", "main_session::research_options under rules")
    row.update(clock=unknown("no game state"), position=unknown("no game state"),
               world_hash=unknown("probe state omits the generated world hash"),
               schedule=unknown("look lists visible activities only" if probe else "no game look"))
    if probe:
        state = {}
        for line in probe.splitlines():
            if line.startswith(("time ", "player ")):
                tag, *parts = shlex.split(line)
                state[tag] = dict(p.split("=", 1) for p in parts)
        if state["time"]["frame"] != "0":
            raise ValueError("game probe is past startup")
        row["clock"] = observed(state["time"]["clock"], "probe state frame=0")
        player = state["player"]
        position = "{place} inside={inside} level={level} at={at}".format(**player)
        row["position"] = observed(position, "probe state player")
    return row


def full_profiles(source):
    """Use only the shared full preset, failing if the required settings move."""
    table = source.split("const FULL:", 1)[1].split("];", 1)[0]
    rows = re.findall(r'(both|game|headless)\("--([^"]+)", "([^"]+)"\)', table)
    return [{key: value for target, key, value in rows if target in ("both", binary)}
            for binary in ("headless", "game")]


def profile_manifest_effective():
    _, game = full_profiles((ROOT / "crates/town/src/profile.rs").read_text(encoding="utf-8"))
    args = ["--profile", "full", "--seed", "1", "--size", "44", "--people", "16"]
    defaults = game_profile(game, args, None)
    explicit = game_profile(game, args + ["--lived", "0", "--will", "rules", "--affect", "off"], None)
    assert defaults["lived"].value == "60"
    assert explicit["lived"].value == "0"
    assert explicit["learn"].value == "off" and explicit["affect"].value == "off"
    differences = dict((k, reason) for k, reason, *_ in compare(defaults, explicit))
    assert differences["lived"] == "mismatch" and differences["position"] == "unresolved"

    fixture = """UKNOWN-SAVE-1
at=5205600
visitor=off
will=rules
learn=bandit
minds=town-rules-1
world=abc
seed=1
size=96
people=30
affect=off
living=on
end fixture"""
    assert raw_profile(fixture, "full")["learn"].value == "off"
    complete = {k: observed(k, "fixture") for k in FIELDS}
    assert not list(compare(complete, complete))
    gap = dict(complete, position=unknown("hidden"))
    assert [r[:2] for r in compare(gap, gap)] == [("position", "unresolved")]
    assert [r[:2] for r in compare(dict(complete, lived=observed(0, "test")),
                                  dict(complete, lived=observed(60, "test")))] == [("lived", "mismatch")]
    print("profile_manifest_effective passed")


def write_table(path, header, rows):
    with path.open("x", encoding="utf-8", newline="") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(header)
        writer.writerows(rows)


def capture(headless, game, folder, seed, lived):
    folder.mkdir(parents=True, exist_ok=False)
    source = ROOT / "crates/town/src/profile.rs"
    source_bytes = source.read_bytes()
    (folder / "profile.rs").write_bytes(source_bytes)
    chat_flags, game_flags = full_profiles(source_bytes.decode("utf-8"))
    runs = {}
    with (folder / "commands.jsonl").open("x", encoding="utf-8") as commands:
        def record(name, exe, args):
            sha = hashlib.sha256(exe.read_bytes()).hexdigest() if exe else None
            print(json.dumps(dict(run=name, binary_sha256=sha, args=args)), file=commands, flush=True)

        def run(name, args, data=None):
            record(name, headless, args)
            with (folder / (name + ".stdout")).open("xb") as out, (folder / (name + ".stderr")).open("xb") as err:
                subprocess.run([headless, *args], input=data, cwd=folder, stdout=out, stderr=err, timeout=60, check=True)

        for name, options in [
            ("raw-dev", []), ("raw-full", ["--profile", "full"]),
            ("raw-rules", ["--profile", "full", "--will", "rules", "--learn", "bandit", "--affect", "off"]),
        ]:
            save = name + ".save"
            run(name, [*options, "--seed", str(seed), "--save-at", "0:06:00", save])
            runs[name] = raw_profile((folder / save).read_text(encoding="utf-8"), "full" if options else "dev")

        (folder / "startup.scene").write_text(f"/seed {seed}\n/profile full\n", encoding="utf-8")
        inputs = b"/digest\n/settings\n/who\n/people\n/digest\n"
        (folder / "startup.chat").write_bytes(inputs)
        run("chat", ["chat", "--serve", "--scene", "startup.scene"], inputs)
        runs["chat"] = chat_profile((folder / "chat.stdout").read_text(encoding="utf-8"), chat_flags)

        args = ["--profile", "full", "--seed", str(seed), "--size", "44", "--people", "16"]
        if lived is not None:
            args.extend(["--lived", str(lived)])
        record("game", game, [*PROBE, *args] if game else args)
        probe = probe_game(game, args, folder) if game else None
        runs["game"] = game_profile(game_flags, args, probe)
    write_table(folder / "manifest.tsv", ["run", "field", "value", "origin", "source"],
                ((name, key, *row[key]) for name, row in runs.items() for key in FIELDS))
    differences = []
    for left, right in itertools.combinations(runs, 2):
        issues = list(compare(runs[left], runs[right]))
        print(left, right, "unmatched" if issues else "equivalent")
        differences.extend((left, right, k, reason, a.value, b.value) for k, reason, a, b in issues)
    write_table(folder / "comparison.tsv", ["left", "right", "field", "reason", "left_value", "right_value"], differences)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--headless", type=Path)
    parser.add_argument("--game", type=Path, help="optional game executable built with --features probe")
    parser.add_argument("--out", type=Path, help="a new evidence directory")
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--game-lived", type=int, help="override the game's full profile history")
    a = parser.parse_args()
    if a.self_test:
        profile_manifest_effective()
    else:
        if not (a.headless and a.out):
            parser.error("--headless and --out are required for capture")
        if not 0 <= a.seed < 2 ** 64 or (a.game_lived is not None and not 0 <= a.game_lived <= 112):
            parser.error("invalid seed or history")
        capture(a.headless.resolve(), a.game.resolve() if a.game else None, a.out.resolve(), a.seed, a.game_lived)
