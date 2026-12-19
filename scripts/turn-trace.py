#!/usr/bin/env python3
"""Run one dialogue through the headless chat engine and print what each turn did.

    turn-trace.py --engine EXE [--setup COMMAND]... (--say TEXT... | --file PATH)
                  [--digest] [--no-why] [--table] [--timeout SECONDS]

The engine runs as `EXE chat --serve`, the protocol of `Chat` in dialogue-campaign.py: each
command gets one frame of tab-separated rows that ends with a `done` row. The setup commands
run first (for example /seed 1, /profile full, /time 10:00, /cast keeper). Each --say line, or
each non-blank line of --file, is one input. After speech (including /to and /whisper) a /why
frame is read, unless --no-why is given or the engine refused the input.

Output, one line per record:
  {"turn", "input", "audible", "errors", "why"}   one per input; audible is [{speaker, text}] in order
  {"digest", "tick", "world_hash", "town_hash"}   with --digest, before the first and after the last input
  {"error"}                                       the engine ended, answered badly or passed --timeout
A field the engine did not print is null; `why` is null when /why was not read. --table prints
a short table instead of JSON. Exit status: 0 ok, 1 the engine failed, 2 bad use.
Standard library only.
"""

import argparse
import json
import math
from pathlib import Path
import re
import subprocess
import sys
import threading


SPEECH = re.compile(r"(?:/(?:to \S+|whisper) )?[^/].*")
WHY_FIELDS = (
    "read", "chosen", "choice", "graph", "gap", "anchor", "unknown", "verdict", "reply",
    "delivered_parts", "deeds", "change", "counterpart", "obligations", "open_question",
    "thread", "listening", "focus",
    # Compatibility fields the engine prints beside the decision (trace-compare.py compares them as FIELD).
    "choice_schema", "input_fingerprint", "composition", "child_spans", "turns", "earlier", "kept",
)
TABLE = (("turn", 4), ("input", 26), ("audible", 40), ("verdict", 9), ("graph", 10), ("chosen", 36))


class EngineError(Exception):
    pass


def read_frame(process, command):
    """Send one command (None for the hello) and return the rows up to its `done` row."""
    label = repr(command) if command is not None else "the hello frame"
    try:
        if command is not None:
            process.stdin.write((command + "\n").encode("utf-8"))
            process.stdin.flush()
        rows = []
        for raw in process.stdout:
            text = raw.decode("utf-8").rstrip("\r\n")
            if text == "done":
                return rows
            rows.append(text.split("\t", 2))
    except (OSError, ValueError) as problem:
        raise EngineError(f"the engine stopped answering {label}: {problem}") from problem
    raise EngineError(f"the engine ended inside {label}")


def errors(rows):
    return [row[1] for row in rows if len(row) >= 2 and row[0] == "err"]


def clause(text, name):
    """The value of `name` in a comma-separated choice string such as 'graph greet, anchor None'."""
    match = re.search(rf"(?:^|, ){name} ([^,]*)(?:,|$)", text)
    return (match[1] or None) if match else None


def why_fields(rows):
    values = {}
    for row in rows:
        if len(row) == 3 and row[0] == "why":
            values[row[1]] = row[2]

    def value(name):
        return values.get(name) or None

    choice = values.get("choice", "")
    fields = {name: value(name) for name in WHY_FIELDS}
    # The engine prints the graph, gap and anchor as rows in the current schema and inside `choice` before it.
    fields["graph"] = value("turn_graph") or value("graph") or clause(choice, "graph")
    fields["gap"] = value("gap") or clause(choice, "gap")
    fields["anchor"] = value("anchor") or clause(choice, "anchor")
    return fields


def digest_record(phase, rows):
    values = {row[1]: row[2] or None for row in rows if len(row) == 3 and row[0] == "why"}
    return dict(digest=phase, tick=values.get("tick"), world_hash=values.get("world_hash"),
                town_hash=values.get("town_hash"))


def trace(argv, setup, lines, *, digest=False, why=True, timeout=120.0):
    """Yield one record per output line. The engine is started with argv; it is killed after timeout seconds."""
    process = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    expired = threading.Event()

    def kill_expired():
        if process.poll() is None:
            expired.set()
            process.kill()

    timer = threading.Timer(timeout, kill_expired)
    timer.start()
    failure = None
    try:
        if read_frame(process, None)[:1] != [["hello", "1"]]:
            raise EngineError("the engine did not answer with a hello frame")
        for command in setup:
            rows = read_frame(process, command)
            if errors(rows):
                raise EngineError(f"setup refused: {command}: {'; '.join(errors(rows))}")
        if digest:
            yield digest_record("initial", read_frame(process, "/digest"))
        for number, line in enumerate(lines, 1):
            rows = read_frame(process, line)
            refused = errors(rows)
            why_rows = read_frame(process, "/why") if why and SPEECH.fullmatch(line) and not refused else None
            yield dict(
                turn=number, input=line,
                audible=[dict(speaker=row[1], text=row[2]) for row in rows if len(row) == 3 and row[0] == "say"],
                errors=refused, why=why_fields(why_rows) if why_rows is not None else None,
            )
        if digest:
            yield digest_record("final", read_frame(process, "/digest"))
    except EngineError as problem:
        failure = str(problem)
    finally:
        try:
            process.stdin.close()
        except OSError:
            pass
        code = process.wait()
        process.stdout.close()
        timer.cancel()
    if expired.is_set():
        failure = f"engine exceeded {timeout:g} seconds" + (f" ({failure})" if failure else "")
    elif failure is None and code:
        failure = f"engine exited with code {code}"
    if failure:
        yield dict(error=failure)


def fit(text, width):
    text = "-" if text is None else str(text)
    return text if len(text) <= width else text[:width - 3] + "..."


def table_line(record):
    if "error" in record:
        return f"error: {record['error']}"
    if "digest" in record:
        return (f"digest {record['digest']}: tick {record['tick']} world_hash {record['world_hash']} "
                f"town_hash {record['town_hash']}")
    why = record["why"] or {}
    cells = [
        record["turn"], record["input"],
        " / ".join(f"{a['speaker']}: {a['text']}" for a in record["audible"]) or "(silence)",
        why.get("verdict"), why.get("graph"), why.get("chosen"),
    ]
    return " | ".join(fit(cell, width).ljust(width) for cell, (_, width) in zip(cells, TABLE)).rstrip()


def table_header():
    return " | ".join(name.ljust(width) for name, width in TABLE)


def read_lines(path):
    return path.read_text(encoding="utf-8-sig").splitlines()


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--engine", type=Path, required=True)
    parser.add_argument("--setup", action="append", default=[], metavar="COMMAND")
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--say", action="append", metavar="TEXT")
    source.add_argument("--file", type=Path)
    parser.add_argument("--digest", action="store_true", help="print the domain digest before and after")
    parser.add_argument("--no-why", action="store_true", help="do not read /why after speech")
    parser.add_argument("--table", action="store_true", help="a short table instead of JSON")
    parser.add_argument("--timeout", type=float, default=120, help="kill the engine after this many seconds")
    args = parser.parse_args(argv)
    if not math.isfinite(args.timeout) or args.timeout <= 0:
        parser.error("--timeout must be finite and positive")
    if not args.engine.is_file():
        parser.error(f"engine does not exist: {args.engine}")
    raw_lines = args.say if args.say is not None else read_lines(args.file)
    inputs = [line.strip() for line in raw_lines if line.strip()]
    if args.say is not None and len(inputs) != len(args.say):
        parser.error("each --say needs text")
    if not inputs:
        parser.error("no input lines")
    for line in [*args.setup, *inputs]:
        if any(c in line for c in "\r\n"):
            parser.error(f"an input must be one line: {line!r}")
    setup = [line.strip() for line in args.setup]
    if any(not line for line in setup):
        parser.error("--setup needs a command")
    sys.stdout.reconfigure(encoding="utf-8")
    if args.table:
        print(table_header(), flush=True)
    failed = False
    records = trace([str(args.engine), "chat", "--serve"], setup, inputs, digest=args.digest,
                    why=not args.no_why, timeout=args.timeout)
    for record in records:
        failed = failed or "error" in record
        print(table_line(record) if args.table else json.dumps(record, ensure_ascii=False), flush=True)
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
