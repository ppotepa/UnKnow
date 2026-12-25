#!/usr/bin/env python3
"""Replay fixed conversations through the real chat lab. See docs/lingua.md 20.13.

Use a new --out directory per run. A clean mechanical check still needs a reading
of replies.txt in context. /parse and /why are read-only diagnostic commands.
--suite exchange replays docs/dialogs/exchange-controls.txt (the exchange questions of
brief section 10); --suite graph-controls and graph-controls-complex replay the graph-reading controls in the same
format (lingua.md 22.22). A controls suite may set its own seed and clock time. Its state lines
(hunger, mood, knows, wait, coins, believe, place) are chat-lab commands said before the
line that follows them, and `silence` says that the next line must get no answer.
--suite all runs the one file with every talk, docs/dialogs/all.txt. It is a controls suite with four things more:
names such as `basic-greet-twice`, talks of up to 100 lines, `each` (every line of the scenario starts in a new town;
the lines are the cases NAME-01, NAME-02, ...) and the directives `# effects any` (a talk that may change goods or debts)
and `# reject * PATTERN` (for every turn). A turn with no expectation is only checked for silence and for asking back;
the summary counts those turns. --cases takes names and patterns: --cases "basic-*" conv-d01.
A `#` line with a misspelled directive word and a turn index is an error, not a comment.
`--lint-attrs` lists the mcl directives that name no polarity or no tense; it changes no verdict.
"""

import argparse
import concurrent.futures
import csv
import difflib
import fnmatch
import hashlib
from pathlib import Path
import re
import subprocess
import sys
import time

import importlib.util


def _sibling(name):
    """Loads a helper module that sits beside this script (`python -I` puts no script folder on the path)."""
    if name not in sys.modules:
        spec = importlib.util.spec_from_file_location(name, Path(__file__).resolve().with_name(name + ".py"))
        module = importlib.util.module_from_spec(spec)
        sys.modules[name] = module
        spec.loader.exec_module(module)
    return sys.modules[name]


_sibling("check_talk_graph")
from check_talk_graph import (  # noqa: E402
    BUY_PROJECTIONS, Mcl, _ENTITY_WORDS, _MCL_FIELDS, _NODE_ID, _OPERATORS, _TOKEN, _Term, _children,
    _directive_parts, _event_terms, _match, _match_args, _mcl_trace, _parse_term, buying_desire, graph_matches,
    graph_messages, lint_attrs, parse_mcl,
)

FIXTURE = Path(__file__).resolve().parents[1] / "docs/dialogs/conversations-50.txt"
COMPLEX = FIXTURE.with_name("complex-50.txt")
EXCHANGE = FIXTURE.with_name("exchange-controls.txt")
EXCHANGE_HEADER = "suite exchange-controls"
GRAPH_CONTROLS = FIXTURE.with_name("graph-controls.txt")
GRAPH_CONTROLS_COMPLEX = FIXTURE.with_name("graph-controls-complex.txt")
# The controls suites, by their --suite name: (file, header). Each uses the controls format of the exchange suite.
CONTROLS = {"exchange": (EXCHANGE, EXCHANGE_HEADER),
            "graph-controls": (GRAPH_CONTROLS, "suite graph-controls"),
            "graph-controls-complex": (GRAPH_CONTROLS_COMPLEX, "suite graph-controls-complex"),
            "all": (FIXTURE.with_name("all.txt"), "suite all")}
COLUMNS = ("case", "turn", "player", "speaker", "response", "issue", "evidence", "construction", "chart", "graphs", "slots",
           "chosen", "choice", "reading", "unknown", "focus", "listening", "thread", "decision", "change", "counterpart",
           "obligations", "chart_message", "later")
# The longest talk of the one file; the other suites stop at ten lines.
LONGEST = 100
EFFECTS = ("change", "counterpart", "obligations")
TRACE_CHECKS = ("reader", "delivered_parts", "open_question", "deeds")
CHECK_KINDS = ("projection", "mcl", "expect", "reject", "speaker", "chosen", "decision", "graph", "composition", "earlier", "basis", *TRACE_CHECKS, *EFFECTS)
STATE_LINES = ("hunger", "mood", "knows", "wait", "coins", "believe", "place", "trait", "town")


def _compiled(pattern, case_id, kind, line_number):
    try:
        return re.compile(pattern, re.I)
    except re.error as error:
        raise ValueError(f"line {line_number}: invalid {kind} pattern in {case_id}: {error}") from error


def _state_command(key, value, line_number):
    """The chat-lab command of a state line of the exchange suite, said before the line that follows it."""
    fail = ValueError(f"line {line_number}: invalid {key} line {value!r}")
    if key == "hunger" and re.fullmatch(r"\d{1,3}", value) and int(value) <= 100:
        return f"/hunger {value}"
    if key == "mood":
        pairs = value.split()
        if pairs and all(re.fullmatch(r"(?:anxiety|irritability|suspicion)=\d{1,3}", p) and int(p.partition("=")[2]) <= 100 for p in pairs):
            return "/mood " + " ".join(pairs)
        raise fail
    if key == "knows":
        found = re.fullmatch(r'"([^"]+)"(?: from ([\w-]+))?', value)
        if found:
            return f'/knows "{found[1]}"' + (f" from {found[2]}" if found[2] else "")
        raise fail
    if key == "wait" and re.fullmatch(r"(?:\d+[smhd]|next day)", value):
        return f"/wait {value}"
    if key == "coins" and re.fullmatch(r"\d{1,6}", value) and int(value) <= 100000:
        return f"/coins {value}"
    if key == "believe":
        found = re.fullmatch(r"([A-Za-z]+) (\d{1,5})", value)
        if found and int(found[2]) <= 65535:
            return f"/believe {found[1]} {found[2]}"
        raise fail
    if key == "place" and re.fullmatch(r"[\w-]+", value):
        return f"/place {value}"
    if key == "trait":
        pairs = value.split()
        if pairs and all(re.fullmatch(r"[a-z]+=\d{1,3}", p) and int(p.partition("=")[2]) <= 100 for p in pairs):
            return "/trait " + " ".join(pairs)
        raise fail
    if key == "town" and value in ("small", "default"):
        return f"/town {value}"
    raise fail


def _apart(found):
    """The cases of the one file with each `each` scenario taken apart: one case per line, NAME-01, NAME-02, ..."""
    out = {}
    for case in found.values():
        if not case["each"]:
            parts = [case]
        else:
            if any(kind != "turn" for kind, *_ in case["steps"][case["scene"]:]) or case["distinct"]:
                raise ValueError(f"bad case {case['id']}: with `each`, state lines stand before the first line")
            if not set(case["checks"]) <= set(range(1, len(case["lines"]) + 1)):
                raise ValueError(f"bad case {case['id']}")
            scene = case["steps"][:case["scene"]]
            parts = [dict(case, id=f"{case['id']}-{i:02}", lines=[step[2]], commands=[step[1]], steps=[*scene, step],
                          checks={1: list(case["checks"].get(i, ()))}, distinct=set())
                     for i, step in enumerate(case["steps"][case["scene"]:], 1)]
        for part in parts:
            if part["id"] in out:
                raise ValueError(f"two cases are called {part['id']}")
            for i in range(1, len(part["lines"]) + 1):
                if part["every"]:
                    part["checks"].setdefault(i, []).extend(part["every"])
            out[part["id"]] = part
    return out


def cases(text, *, complex_inputs=False, exchange=False, header=EXCHANGE_HEADER):
    """Accept only the scenario subset that maps one to one to chat commands.

    The exchange suite has its own header, may give a seed or a clock time to a scenario,
    takes one to ten turns, and asks for wording only where a turn has an expect line.
    `header` is the controls suite's own header line (the exchange suite's by default).
    """
    if exchange and complex_inputs:
        raise ValueError("the exchange suite is not a complex-input suite")
    whole = header == CONTROLS["all"][1]
    called = r"[a-z][a-z0-9-]*" if whole else r"[a-z]\d\d[a-z]?"
    found = {}
    case = None
    headed = not exchange
    silent_next = False
    for line_number, raw in enumerate(text.splitlines(), 1):
        line = raw.strip()
        if exchange and line.startswith("suite"):
            if line != header or headed or case is not None:
                raise ValueError(f"line {line_number}: the exchange suite needs the header {header!r} once, before its scenarios")
            headed = True
            continue
        if not line or (not exchange and line in ("suite complex-50" if complex_inputs else "suite conversations-50",
                                                   "seed 1", "time 10:00", "profile full")):
            continue
        key, _, value = re.sub(r"^#\s+", "# ", line).partition(" ")
        if key == "scenario" and exchange and not headed:
            raise ValueError(f"line {line_number}: the exchange suite needs the header {header!r} first")
        if key == "scenario" and re.fullmatch(called, value) and value not in found:
            if silent_next:
                raise ValueError(f"line {line_number}: silence needs a line before the next scenario")
            case = found[value] = dict(id=value, lines=[], commands=[], checks={}, distinct=set(), bystanders=[],
                                       seed=None, time=None, steps=[], each=False, scene=0, every=[], effects=True, whole=whole)
        elif whole and key == "each" and case is not None and not value:
            case["each"] = True
        elif whole and key == "#" and value == "effects any" and case is not None:
            case["effects"] = False
        elif whole and key == "#" and value.startswith("reject * ") and case is not None:
            case["every"].append(("reject", _compiled(value[9:].strip(), case["id"], "reject", line_number)))
        elif key == "#" and value.startswith("distinct "):
            if case is None:
                raise ValueError(f"line {line_number}: distinct directive before a scenario")
            try:
                case["distinct"].update(int(i) for i in value.split()[1:])
            except ValueError as error:
                raise ValueError(f"line {line_number}: invalid distinct turn in {case['id']}") from error
        elif key == "#" and value.startswith("goal "):
            if case is None:
                raise ValueError(f"line {line_number}: goal directive before a scenario")
            case["goal"] = value[5:]
        elif key == "#":
            directive, index, pattern = _directive_parts(value)
            if directive not in CHECK_KINDS:
                # A first word near a check kind followed by a turn index is a misspelled directive: an error.
                near = difflib.get_close_matches(directive, CHECK_KINDS, n=1, cutoff=0.75) if re.fullmatch(r"\d+", index) else []
                if near and near[0] != directive and directive.islower():
                    raise ValueError(f"line {line_number}: unknown directive `{directive}`; did you mean `{near[0]}`?")
                continue
            if case is None:
                raise ValueError(f"line {line_number}: {directive} directive before a scenario")
            if not pattern.strip():
                raise ValueError(f"line {line_number}: {directive} needs a turn index and pattern")
            try:
                i = int(index)
            except ValueError as error:
                raise ValueError(f"line {line_number}: invalid {directive} turn index {index!r}") from error
            if directive in EFFECTS:
                if any(kind == directive for kind, _ in case["checks"].get(i, ())):
                    raise ValueError(f"duplicate {directive} at line {line_number}")
                pattern = re.escape(pattern)
            if directive == "projection" and pattern not in BUY_PROJECTIONS:
                raise ValueError(f"line {line_number}: unknown expected projection {pattern!r}")
            if directive == "mcl":
                try:
                    compiled = Mcl(pattern.strip())
                except ValueError as error:
                    raise ValueError(f"line {line_number}: invalid mcl spec in {case['id']}: {error}") from error
            else:
                compiled = _compiled(pattern, case["id"], directive, line_number)
            case["checks"].setdefault(i, []).append((directive, compiled))
        elif exchange and key in ("seed", "time") and case is not None:
            if case[key] is not None:
                raise ValueError(f"line {line_number}: a second {key} in {case['id']}")
            if key == "seed" and re.fullmatch(r"\d{1,9}", value):
                case[key] = int(value)
            elif key == "time" and re.fullmatch(r"(?:[01]\d|2[0-3]):[0-5]\d", value):
                case[key] = value
            else:
                raise ValueError(f"line {line_number}: invalid {key} {value!r}")
        elif key == "resident" and value.startswith("role "):
            case["role"] = value[5:]
        elif key == "bystander" and not complex_inputs and re.fullmatch(r"[\w-]+ at (?:[1-9]|10)", value):
            case["bystanders"].append(value)
        elif key == "silence" and exchange and case is not None and not value:
            if silent_next:
                raise ValueError(f"line {line_number}: silence twice before one line in {case['id']}")
            silent_next = True
        elif key in STATE_LINES and exchange and case is not None:
            case["scene"] += not case["lines"]
            case["steps"].append(("state", _state_command(key, value, line_number), None, False))
        elif key in {"say", "whisper", "say-to"} and case is not None and (key == "say" or not complex_inputs):
            name, _, line = value.partition(" ") if key == "say-to" else ("", "", value)
            if not line or line.startswith("/") or (key == "say-to" and not re.fullmatch(r"[\w'-]+", name)):
                raise ValueError(f"line {line_number}: invalid spoken turn")
            if key == "say-to":
                command = f"/to {name} {line}"
            elif key == "whisper":
                command = f"/whisper {line}"
            else:
                command = line
            case["lines"].append(line)
            case["commands"].append(command)
            case["steps"].append(("turn", command, line, silent_next))
            silent_next = False
        else:
            raise ValueError(f"unrecognised or duplicate fixture line {line!r}")
    if silent_next:
        raise ValueError("silence needs a line after it")
    if not headed:
        raise ValueError(f"the exchange suite needs the header {header!r}")
    if whole:
        found = _apart(found)
    unique = {tuple(c["lines"]) for c in found.values()}
    if exchange:
        # Exchange controls deliberately repeat the same question after changing
        # inventory, hunger, audience or time. Compare the full input scenario.
        scenarios = {(c["seed"], c["time"], c.get("role"), tuple(c["bystanders"]), tuple(c["steps"]))
                     for c in found.values()}
        if not found or len(scenarios) != len(found):
            raise ValueError("the exchange suite needs one or more distinct scenarios")
    elif len(found) != 50 or len(unique) != 50:
        raise ValueError("the suite needs fifty distinct scenarios")
    for c in found.values():
        n = len(c["lines"])
        valid_turns = set(range(1, n + 1))
        check_turns = set(c["checks"])
        expect_turns = {i for i, directives in c["checks"].items()
                        if any(kind == "expect" for kind, _ in directives)}
        if exchange:
            length_ok = 1 <= n <= (LONGEST if whole else 10)
        else:
            length_ok = n == 1 if complex_inputs else 5 <= n <= 10
        # The other suites expect wording on every turn; here wording is asked for only where it is demanded.
        expects_ok = exchange or expect_turns == valid_turns
        if (not (length_ok and expects_ok and c.get("goal") and c.get("role"))
                or not check_turns <= valid_turns or not c["distinct"] <= valid_turns):
            raise ValueError(f"bad case {c['id']}")
        if c["steps"][-1][0] != "turn" and not (whole and c["steps"][-1][1].startswith("/wait ")):
            raise ValueError(f"bad case {c['id']}: a state line needs a line after it")
        for i in range(1, n + 1):
            directives = c["checks"].setdefault(i, [])
            for effect in EFFECTS if c["effects"] else ():
                if not any(k == effect for k, _ in directives):
                    directives.append((effect, re.compile("none")))
    return found


def setup_lines(case):
    """The scene commands said before the first line: a seed and a clock time when the case gives them."""
    head = []
    if case.get("seed") is not None:
        head.append(f"/seed {case['seed']}")
    if case.get("time"):
        head.append(f"/time {case['time']}")
    return [*head, f"/cast {case['role']}", *(f"/add {who}" for who in case["bystanders"])]


def lint_files():
    """--lint-attrs: one line per suite fixture. It reads the fixtures and changes no verdict."""
    for path in (FIXTURE, COMPLEX, EXCHANGE):
        counts = lint_attrs(path.read_text(encoding="utf-8-sig"))
        print(f"{path.name}: {counts['directives']} mcl directives with an event node, "
              f"{counts['no_polarity']} without polarity, {counts['no_tense']} without tense "
              f"({counts['without_event']} mcl directives with no event node)")
    return 0


def unobserved(case, index, fields, duplicate_fields=()):
    """Identify missing evidence independently of the semantic verdict."""
    required = set()
    for kind, pattern in case["checks"].get(index, ()):
        if kind in TRACE_CHECKS or kind in ("projection", "mcl"):
            required.add("choice_schema")
        if kind in ("composition", "earlier", "graph"):
            if fields.get("choice_schema") == "1":
                required.add("turn_graph" if kind == "graph" else kind)
            else:
                required.add("choice")
        elif kind == "mcl":
            required.add(pattern.key)
        elif kind not in ("expect", "reject", "speaker"):
            required.add({"basis": "stage.source", "decision": "reply", "projection": "chosen"}.get(kind, kind))
    return sorted(key for key in required
                  if key in duplicate_fields or fields.get(key, "").strip().casefold() in ("", "unobserved"))


def check_directives(case, index, words, fields, duplicate_fields=()):
    """Return mechanical failures for this turn's reply and /why trace."""
    failures = []
    for kind, pattern in case["checks"].get(index, ()):
        if kind == "expect":
            if not pattern.search(words):
                failures.append("meaning")
        elif kind == "reject":
            if pattern.search(words):
                failures.append("rejected reply")
        elif kind == "projection":
            if ("chosen" in duplicate_fields or "choice_schema" in duplicate_fields or fields.get("choice_schema") != "1"
                    or not buying_desire(fields.get("chosen", ""), pattern.pattern)):
                failures.append("wrong chosen projection")
        elif kind == "mcl":
            # Relations and variable identity of a graph; node numbers never matter. See Mcl.
            messages = graph_messages(fields.get(pattern.key, ""), pattern.key)
            if (fields.get("choice_schema") != "1" or pattern.key in duplicate_fields or "choice_schema" in duplicate_fields
                    or not messages or not all(_mcl_trace(m) for m in messages)):
                failures.append(f"missing {pattern.field} MCL")
            elif not any(graph_matches(m, pattern) for m in messages):
                failures.append(f"wrong {pattern.field} relation")
        elif kind == "basis":
            # What the reply rests on: the name in stage.source ("basis=held by=arm").
            found = re.match(r"basis=(\w+)", fields.get("stage.source", ""))
            if not found or "stage.source" in duplicate_fields or not pattern.fullmatch(found[1]):
                failures.append("wrong basis")
        elif kind == "speaker":
            if not pattern.fullmatch(fields.get("speaker", "")):
                failures.append("wrong speaker")
        elif kind in EFFECTS:
            if kind in duplicate_fields or not pattern.fullmatch(fields.get(kind, "")):
                failures.append("wrong visitor change" if kind == "change" else f"wrong {kind}")
        elif kind in TRACE_CHECKS:
            value = fields.get(kind, "")
            if fields.get("choice_schema") != "1" or kind in duplicate_fields or "choice_schema" in duplicate_fields or not pattern.search(value):
                failures.append(f"wrong {kind.replace('_', ' ')}")
        elif kind == "graph":
            field = "turn_graph" if fields.get("choice_schema") == "1" else "choice"
            legacy = re.search(r", graph ([\w-]+), anchor ", fields.get("choice", "")) if field == "choice" else None
            name = legacy[1] if legacy else fields.get("turn_graph", "")
            if field in duplicate_fields or "choice_schema" in duplicate_fields or not pattern.fullmatch(name):
                failures.append("wrong turn graph")
        elif kind == "composition":
            field = "composition" if fields.get("choice_schema") == "1" else "choice"
            name = fields.get(field, "")
            if field == "choice":
                name = name.partition(",")[0]
            if field in duplicate_fields or "choice_schema" in duplicate_fields or not pattern.fullmatch(name):
                failures.append("wrong composition")
        elif kind == "earlier":
            field = "earlier" if fields.get("choice_schema") == "1" else "choice"
            legacy = re.search(r", earlier (mcl\d+ .+?), final ", fields.get("choice", "")) if field == "choice" else None
            first = legacy[1] if legacy else fields.get("earlier", "")
            if field in duplicate_fields or "choice_schema" in duplicate_fields or not _mcl_trace(first) or not pattern.search(first):
                failures.append("wrong earlier question")
        else:
            field = "chosen" if kind == "chosen" else "reply"
            label = "chosen MCL" if kind == "chosen" else "decision MCL"
            value = fields.get(field, "").strip()
            if field in duplicate_fields or not _mcl_trace(value):
                failures.append(f"missing {label}")
            elif not pattern.search(value):
                failures.append(f"wrong {label}")
    return failures


def _trace_fields(why):
    pairs = re.findall(r"^  ([\w.]+): (.*)$", why, flags=re.M)
    fields = {}
    duplicates = set()
    for key, value in pairs:
        if key in fields:
            duplicates.add(key)
        fields[key] = value
    return fields, duplicates


def write_script(case, out):
    """NAME.chat: the commands of one talk, with /why and /parse after each spoken line."""
    source = "\n".join(setup_lines(case)) + "\n" + "".join(
        f"{cmd}\n" if kind == "state" else f"{cmd}\n/why\n/parse {line}\n" for kind, cmd, line, _ in case["steps"])
    path = (out / case["id"]).with_suffix(".chat")
    path.write_text(source, encoding="utf-8")
    return path


def play_alone(path, engine):
    """One talk in a process of its own."""
    return subprocess.run([engine, "chat", "--script", path], stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=300)


def play_batch(chosen, engine, out, jobs):
    """Every talk in one process (`chat --batch`): each case id to what a process of its own would have returned."""
    for case in chosen:
        write_script(case, out)
    ran = subprocess.run([engine, "chat", "--batch", out, "--jobs", str(jobs)], stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE, timeout=max(3600, 30 * len(chosen)))
    if ran.stderr:
        (out / "batch.stderr").write_bytes(ran.stderr)
    if ran.returncode:
        raise RuntimeError(f"chat --batch exited {ran.returncode}: {ran.stderr.decode('utf-8', 'replace')[-2000:]}")
    codes = {}
    for row in (out / "batch.tsv").read_text(encoding="utf-8").splitlines():
        name, code, _ = row.split("\t")
        codes[name] = int(code)
    played = {}
    for case in chosen:
        path = out / case["id"]
        said, errors = path.with_suffix(".out"), path.with_suffix(".err")
        stdout = said.read_bytes() if said.is_file() else b""
        said.unlink(missing_ok=True)
        stderr = errors.read_bytes() if errors.is_file() else b""
        if case["id"] not in codes:
            raise RuntimeError(f"batch.tsv has no row for {case['id']}")
        played[case["id"]] = subprocess.CompletedProcess([], codes[case["id"]], stdout, stderr)
    return played


def sample_names(names, count):
    """The talks played a second time: a fixed rule from their names, the same whatever the order or the machine."""
    return sorted(names, key=lambda name: (hashlib.sha256(name.encode()).hexdigest(), name))[:count]


def verify(names, played, engine, out, jobs):
    """Plays the named talks in processes of their own and returns the names whose output or exit code differ."""
    folder = out / "alone"
    folder.mkdir()

    def differs(name):
        path = folder / f"{name}.chat"
        path.write_bytes((out / f"{name}.chat").read_bytes())
        try:
            alone = play_alone(path, engine)
        except subprocess.TimeoutExpired:
            return name
        path.with_suffix(".txt").write_bytes(alone.stdout)
        same = alone.returncode == played[name].returncode and alone.stdout == played[name].stdout
        return None if same else name

    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
        return [name for name in pool.map(differs, names) if name]


def run(case, engine, out, played=None):
    """One talk: its rows. `played` is what the batch gave for it; without it the talk runs in its own process."""
    path = out / case["id"]
    setup = setup_lines(case)
    result = played[case["id"]] if played is not None else play_alone(write_script(case, out), engine)
    path.with_suffix(".txt").write_bytes(result.stdout)
    if result.stderr:
        path.with_suffix(".err").write_bytes(result.stderr)
    if result.returncode:
        raise RuntimeError(f"{path.name} exited {result.returncode}")
    transcript = result.stdout.decode("utf-8").replace("\r\n", "\n")
    chunks = re.split(r"^> ", transcript, flags=re.M)[1:]
    if [chunk.partition("\n")[0] for chunk in chunks[:len(setup)]] != setup:
        raise ValueError(f"misaligned setup for {path.name}")
    chunks = chunks[len(setup):]
    if len(chunks) != sum(1 if kind == "state" else 3 for kind, *_ in case["steps"]):
        raise ValueError(f"unexpected chat format for {path.name}")
    rows = []
    reports = set()
    position = turn_number = 0
    for kind, command, line, silent in case["steps"]:
        if kind == "state":
            # A state line that the lab refuses makes the script exit 1, which stops the run (see main).
            if chunks[position].partition("\n")[0] != command:
                raise ValueError(f"misaligned state line for {path.name}")
            if rows:
                # What a resident says of their own accord while the time passes.
                own = [part for part in chunks[position].splitlines()[1:] if part and not part[0].isspace() and ": " in part]
                rows[-1]["later"] = " / ".join(filter(None, (rows[-1]["later"], *own)))
            position += 1
            continue
        turn_number += 1
        i = turn_number
        turn, why, parse = chunks[position:position + 3]
        position += 3
        echo, *reply = turn.splitlines()
        if echo != command or not why.startswith("/why\n") or not parse.startswith("/parse " + line + "\n"):
            raise ValueError(f"misaligned transcript for {path.name}.{i}")
        fields, duplicate_fields = _trace_fields(why)
        # A token called "open" or "turn" has its own class line before
        # the verdict. Read diagnostic fields only in the report below it.
        report = parse[parse.rfind("  (info) construction: "):]
        chart = dict(re.findall(r"^  \(info\) (construction|verdict|message|open slots): (.*)$", report, flags=re.M))
        if not {"construction", "verdict", "message"} <= chart.keys():
            raise ValueError(f"incomplete parse for {path.name}.{i}")
        graphs = " / ".join(re.findall(r"^  \(info\) turn: (.*)$", report, flags=re.M))
        spoken = [r.split(": ", 1) for r in reply if r and not r[0].isspace() and ": " in r]
        words = " / ".join(text for _, text in spoken)
        fields["speaker"] = " / ".join(dict.fromkeys(who for who, _ in spoken))
        issue = ""
        failures = check_directives(case, i, words, fields, duplicate_fields)
        if silent:
            # The line was given so that no answer comes: silence is right, and an answer is the issue.
            issue = "" if not words or "(info) no reply" in turn else "answered where silence was due"
        elif not words or "(info) no reply" in turn:
            issue = "silence"
        elif not failures:
            if re.search(r"quarrelled (?!with\b)[A-Z]|^Do you want the .+\?$|^Which one\?$"
                           r"|Say it another way|Which word\?|How do you mean\?|I don't follow\.|I lost you there|What do you mean, ", words):
                issue = "review wording"
            elif re.search(r"lend you (\d+) coins? because I have (\d+) coins?", words, re.I):
                requested, held = map(int, re.findall(r"\d+", words)[:2])
                if held >= requested:
                    issue = "invalid grounds"
        if case["whole"] and bare_turn(case, i) and not issue and re.search(r"(?:^|/ )(?:Sorry, )?what do you mean\?|(?:^|/ )What\?$", words, re.I):
            issue = "not understood"
        if i in case["distinct"]:
            report = re.sub(r"^(?:(?:well|er|as I said|like I said), )+", "", words, flags=re.I).casefold()
            if report in reports:
                issue = "; ".join(filter(None, (issue, "repeated report")))
            reports.add(report)
        if failures:
            issue = "; ".join(filter(None, (issue, *dict.fromkeys(failures))))
        absent = unobserved(case, i, fields, duplicate_fields)
        if absent:
            issue = "; ".join(filter(None, (issue, "Unobserved " + ", ".join(absent))))
        rows.append(dict(case=case["id"], turn=i, player=line, speaker=fields["speaker"], response=words, issue=issue,
                         evidence="Unobserved" if absent else "Observed",
                         construction=chart.get("construction", "-"), chart=chart.get("verdict", "-"),
                         graphs=graphs, slots=chart.get("open slots", ""), chosen=fields.get("chosen", "-"), choice=fields.get("choice", "-"),
                         reading=fields.get("read", "-"), unknown=fields.get("unknown", "-"),
                         focus=fields.get("focus", "-"), listening=fields.get("listening", "-"), thread=fields.get("thread", "-"),
                         decision=fields.get("reply", "-"), change=fields.get("change", "-"),
                         counterpart=fields.get("counterpart", "-"), obligations=fields.get("obligations", "-"),
                         chart_message=chart.get("message", "-"), later=""))
    return case, rows


def bare_turn(case, index):
    """Whether nothing is said of what the answer of this turn must hold."""
    return not any(kind not in EFFECTS for kind, _ in case["checks"].get(index, ()))


def attempt(case, engine, out, played=None):
    """`run` for the one file: a talk that cannot be played is a fault of that talk and does not stop the others."""
    try:
        return run(case, engine, out, played)
    except (RuntimeError, ValueError, subprocess.TimeoutExpired) as error:
        text = (out / case["id"]).with_suffix(".txt")
        said = re.findall(r"^error: (.*)$", text.read_text(encoding="utf-8", errors="replace"), flags=re.M) if text.is_file() else []
        blank = dict.fromkeys(COLUMNS, "")
        return case, [blank | dict(case=case["id"], turn=1, player=case["lines"][0], evidence="Unobserved",
                                   issue=f"not played: {said[0] if said else error}")]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--cases", nargs="+", help="scenario IDs, or patterns such as basic-*; default all")
    parser.add_argument("--complex", action="store_true", help="run the fifty complex inputs in separate sessions")
    parser.add_argument("--suite", choices=list(CONTROLS),
                        help="run a controls suite instead of the fifty: exchange, graph-controls, graph-controls-complex, "
                             "or all (the one file with every talk)")
    parser.add_argument("--jobs", type=int, default=3,
                        help="threads of the one process, or processes at once with --fresh")
    parser.add_argument("--fresh", action="store_true", help="a process of its own for every talk, not one for all")
    parser.add_argument("--verify-sample", type=int, default=0, metavar="N",
                        help="play N talks, chosen by a fixed rule from their names, in processes of their own as well; "
                             "exit 3 when one differs")
    parser.add_argument("--lint-attrs", action="store_true",
                        help="list per suite fixture the mcl directives that name no polarity or no tense; runs alone, exit 0")
    args = parser.parse_args()
    if args.lint_attrs:
        if args.engine or args.out or args.cases or args.complex or args.suite:
            parser.error("--lint-attrs runs alone")
        return lint_files()
    if args.engine is None or args.out is None:
        parser.error("--engine and --out are required")
    if args.suite and args.complex:
        parser.error("--suite and --complex are different suites")
    start = time.monotonic()
    exchange = args.suite is not None
    fixture, header = CONTROLS[args.suite] if exchange else (COMPLEX if args.complex else FIXTURE, EXCHANGE_HEADER)
    if not fixture.is_file():
        parser.error(f"the suite file {fixture.name} is missing")
    data = fixture.read_bytes()
    suite = cases(data.decode("utf-8-sig"), complex_inputs=args.complex, exchange=exchange, header=header)
    chosen = list(suite.values())
    if args.cases:
        if empty := [p for p in args.cases if not fnmatch.filter(suite, p)]:
            parser.error(f"no scenario is called {', '.join(empty)}")
        chosen = [suite[k] for p in args.cases for k in fnmatch.filter(suite, p)]
    if args.fresh and args.verify_sample:
        parser.error("--verify-sample compares the one process with talks of their own: not with --fresh")
    if not args.engine.is_file() or args.jobs < 1 or len({c["id"] for c in chosen}) != len(chosen):
        parser.error("check the engine, job count and scenario IDs")
    args.out.mkdir(parents=True, exist_ok=False)
    (args.out / fixture.name).write_bytes(data)
    words = "\n".join("|".join((c["id"], c["role"], *c["bystanders"], *c["commands"])) for c in suite.values())
    detail = [f"prompts {hashlib.sha256(words.encode()).hexdigest()}",
              f"engine {hashlib.sha256(args.engine.read_bytes()).hexdigest()}",
              f"fixture {hashlib.sha256(data).hexdigest()}"]
    engine = args.engine.resolve()
    folder = args.out.resolve()
    played = None if args.fresh else play_batch(chosen, engine, folder, args.jobs)
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        play = attempt if args.suite == "all" else run
        results = list(pool.map(lambda c: play(c, engine, args.out, played), chosen))
    different = []
    if args.verify_sample:
        names = sample_names([c["id"] for c in chosen], args.verify_sample)
        different = verify(names, played, engine, folder, args.jobs)
        detail.append(f"verified {len(names)} talks in processes of their own: {len(different)} differ "
                      f"{' '.join(different)}".rstrip())
        print(detail[-1])
    issues = turns = failed = uncovered = checked = missing = partial = bare = 0
    with (args.out / "replies.txt").open("w", encoding="utf-8") as view, \
         (args.out / "turns.tsv").open("w", encoding="utf-8", newline="") as table:
        writer = csv.DictWriter(table, delimiter="\t", fieldnames=COLUMNS)
        writer.writeheader()
        for case, rows in results:
            print(f"\n{case['id']} {case['role']} — {case['goal']}", file=view)
            failed += int(any(r["issue"] for r in rows))
            checked += sum(len(directives) for directives in case["checks"].values())
            for r in rows:
                writer.writerow(r)
                turns += 1
                bare += bare_turn(case, r["turn"])
                issues += int(bool(r["issue"]))
                uncovered += int(r["construction"] in ("-", "none"))
                missing += int(r["construction"] in ("-", "none") and not r["graphs"])
                partial += int(bool(r["slots"]))
                flag = f" [{r['issue']}]" if r["issue"] else ""
                print(f"{r['turn']} {r['player']} -> {r['response'] or '(silence)'}{flag}", file=view)
                if r["later"]:
                    print(f"  (later) {r['later']}", file=view)
    summary = (f"{len(results)} scenarios, {turns} turns, {checked} expectations, {failed} scenarios flagged "
               f"({issues} turns), {uncovered} without a sentence graph, {missing} without either graph "
               f"({partial} with open slots), "
               f"{bare} turns with no expectation, "
               f"{time.monotonic() - start:.1f} s")
    (args.out / "summary.txt").write_text("\n".join(detail + [summary, "Contextual review required."]) + "\n", encoding="utf-8")
    print(summary)
    if different:
        return 3
    return int(bool(issues))


if __name__ == "__main__":
    sys.exit(main())
