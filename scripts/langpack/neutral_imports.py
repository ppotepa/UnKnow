#!/usr/bin/env python3
"""Take the neutral lingua types from their own modules instead of lingua::english (packet B14-H4).

Act and Wh live in lingua::acts, Concept in lingua::concepts, Certainty, Register, Time, Daypart, Det and Quality in lingua::marks; lingua::english only passes them on.
This script rewrites, in the .rs files under the game crates' src folders and outside comments and
string literals:

  * use items (plain, aliased, list, pub and pub(crate)) that take Act, Wh or Concept from
    lingua::english: a list is split into one line per target module, then the rest of the list;
  * full paths in code, lingua::english::Act (or Wh, Concept) becomes lingua::acts::Act (concepts::).

Reported and left alone: glob imports of lingua::english, grouped or nested lists that reach it,
complex list entries, comments inside a relevant use item, and module aliases of lingua::english
(`use lingua::english as en;` then `en::Concept`).

Without --write the script only reports. Standard library only; Python 3.11 or later.
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

CRATES = ("town", "phrase", "talk", "app-game", "app-headless")
NEUTRAL = {"Act": "acts", "Wh": "acts", "Concept": "concepts", "Certainty": "marks", "Register": "marks", "Time": "marks", "Daypart": "marks", "Det": "marks", "Quality": "marks", "Say": "say", "Np": "say", "LinkSay": "say", "Arg": "say"}
for _n in ("Content", "Frame", "Link", "Cue", "Utterance", "SpeechPlan", "Referent", "LanguageContext", "Reading", "Role", "Analysis", "Realization", "OpenOffer", "Repair"):
    NEUTRAL[_n] = "speech_plan"
# Names that lingua::english also reaches as lingua::english::say::Name (the plan data types live in lingua::speech_plan).
SAY_NAMES = ("Say", "Np", "LinkSay", "Arg")
NAMES = "|".join(NEUTRAL)
LINE_LIMIT = 600


# ---------------------------------------------------------------- lexing

def _ident(ch: str) -> bool:
    return ch.isalnum() or ch == "_"


def _end_of_string(text: str, i: int) -> int:
    """Index just after the string literal that opens at text[i] == '"'."""
    j, n = i + 1, len(text)
    while j < n:
        if text[j] == "\\":
            j += 2
        elif text[j] == '"':
            return j + 1
        else:
            j += 1
    return n


def _raw_start(text: str, i: int) -> bool:
    """True when the 'r' at text[i] opens a raw string (r"..", r#".."#, br"..")."""
    if i > 0 and _ident(text[i - 1]):
        if not (text[i - 1] == "b" and (i < 2 or not _ident(text[i - 2]))):
            return False
    j = i + 1
    while j < len(text) and text[j] == "#":
        j += 1
    return j < len(text) and text[j] == '"'


def mask_code(text: str) -> str:
    """The same text with comments and literals blanked to spaces; newlines and length kept."""
    out = list(text)
    n = len(text)

    def blank(a: int, b: int) -> None:
        for k in range(a, b):
            if out[k] not in "\r\n":
                out[k] = " "

    i = 0
    while i < n:
        c = text[i]
        nxt = text[i + 1] if i + 1 < n else ""
        if c == "/" and nxt == "/":
            j = text.find("\n", i)
            j = n if j < 0 else j
            blank(i, j)
            i = j
        elif c == "/" and nxt == "*":
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth += 1
                    j += 2
                elif text.startswith("*/", j):
                    depth -= 1
                    j += 2
                else:
                    j += 1
            blank(i, j)
            i = j
        elif c == '"':
            j = _end_of_string(text, i)
            blank(i, j)
            i = j
        elif c == "r" and _raw_start(text, i):
            hashes, j = 0, i + 1
            while text[j] == "#":
                hashes += 1
                j += 1
            close = '"' + "#" * hashes
            k = text.find(close, j + 1)
            end = n if k < 0 else k + len(close)
            blank(i, end)
            i = end
        elif c == "'":
            if nxt == "\\":
                k = text.find("'", i + 3)
                end = n if k < 0 else k + 1
                blank(i, end)
                i = end
            elif i + 2 < n and text[i + 2] == "'":
                blank(i, i + 3)
                i += 3
            else:  # a lifetime or a label
                i += 1
        else:
            i += 1
    return "".join(out)


# ---------------------------------------------------------------- use items

# A use item starts at a 'use' keyword (optionally with a visibility) that is not part of a word.
USE_START = re.compile(r"(?<!\w)((?:pub(?:\s*\([^)]*\))?\s+)?)use\s+")
# lingua::english as the start of a use path, with the tail after it.
MODULE_TAIL = re.compile(r"\s*(::\s*)?lingua\s*::\s*english\b\s*(.*)\Z", re.S)
# A full path in code.
PATH_RE = re.compile(r"(?<![\w:])(::)?lingua::english::(?:say::)?(" + NAMES + r")(?!\w)")
# Module-level uses of lingua::english that the script does not rewrite.
MODULE_ODD_RE = re.compile(r"(?<![\w:])(?:::)?lingua::english::(\{|\*)")


def find_use_items(masked: str):
    """(start, end, vis_start, vis_end, body_start) for each use item, end just after ';'."""
    items = []
    n = len(masked)
    for m in USE_START.finditer(masked):
        k, depth, end = m.end(), 0, -1
        while k < n:
            ch = masked[k]
            if ch == "{":
                depth += 1
            elif ch == "}":
                depth -= 1
            elif ch == ";" and depth == 0:
                end = k + 1
                break
            k += 1
        if end < 0:
            continue
        items.append((m.start(), end, m.start(1), m.end(1), m.end()))
    return items


def split_top(s: str) -> list[str]:
    """Split on commas that sit outside any brackets."""
    parts, depth, cur = [], 0, []
    for ch in s:
        if ch in "({[":
            depth += 1
        elif ch in ")}]":
            depth -= 1
        if ch == "," and depth == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    parts.append("".join(cur))
    return parts


def _group(names: list[str]) -> str:
    return names[0] if len(names) == 1 else "{" + ", ".join(names) + "}"


def _plan_list(inner: str, vis: str) -> dict:
    """Plan a use of the form lingua::english::{ ... } (inner is the text between the braces)."""
    out = {"lines": None, "report": None, "bind": None}
    entries = []
    for e in split_top(inner):
        e = re.sub(r"\s+", " ", e).strip()
        if e:
            entries.append(e)
    neutral: list[tuple[str, str]] = []
    rest: list[str] = []
    for e in entries:
        sm = re.fullmatch(r"(\w+)(?: as (\w+))?", e)
        if sm and sm.group(1) in NEUTRAL:
            neutral.append((NEUTRAL[sm.group(1)], e))
        elif re.match(r"(" + NAMES + r")\b", e):
            out["report"] = f"complex entry {e!r} of a lingua::english list, left alone"
            return out
        else:
            rest.append(e)
            if sm and sm.group(1) == "self":
                out["bind"] = sm.group(2) or "english"
    if not neutral:
        return out
    mods: list[str] = []
    for mod, _ in neutral:
        if mod not in mods:
            mods.append(mod)
    lines = []
    for mod in mods:
        names = [text for m, text in neutral if m == mod]
        lines.append(f"{vis}use lingua::{mod}::{_group(names)};")
    if rest == ["self"]:
        lines.append(f"{vis}use lingua::english;")
    elif rest:
        lines.append(f"{vis}use lingua::english::{_group(rest)};")
    out["lines"] = lines
    return out


def plan_item(body: str, vis: str) -> dict:
    """Plan one use item from its body (the text between 'use' and ';', comments blanked)."""
    out = {"lines": None, "report": None, "bind": None}
    m = MODULE_TAIL.match(body)
    if not m:
        if re.search(r"\blingua\b", body) and re.search(r"\benglish\b", body) and re.search(
            r"\b(" + NAMES + r")\b", body
        ):
            out["report"] = "grouped use reaches lingua::english, left alone"
        return out
    lead = "::" if m.group(1) else ""
    tail = m.group(2).strip()
    if tail == "":
        out["bind"] = "english"
        return out
    am = re.fullmatch(r"as\s+(\w+)", tail)
    if am:
        out["bind"] = am.group(1)
        return out
    if not tail.startswith("::"):
        return out
    rest = re.sub(r"\s+", " ", tail[2:]).strip()
    if rest.startswith("say::"):
        sub = rest[5:].strip()
        if sub.startswith("{") and sub.endswith("}"):
            ents = [re.sub(r"\s+", " ", e).strip() for e in split_top(sub[1:-1])]
            ents = [e for e in ents if e]
            if ents and all(re.fullmatch(r"(" + "|".join(SAY_NAMES) + r")(?: as \w+)?", e) for e in ents):
                out["lines"] = [f"{vis}use {lead}lingua::say::{_group(ents)};"]
            return out
        if sub in SAY_NAMES or re.fullmatch(r"(" + "|".join(SAY_NAMES) + r") as \w+", sub):
            out["lines"] = [f"{vis}use {lead}lingua::say::{sub};"]
        return out
    if rest == "*":
        out["report"] = "glob import of lingua::english, left alone"
        return out
    if rest.startswith("{"):
        if not rest.endswith("}"):
            out["report"] = "unusual lingua::english list, left alone"
            return out
        return _plan_list(rest[1:-1], vis)
    nm = re.match(r"\w+", rest)
    if nm and nm.group(0) in NEUTRAL:
        out["lines"] = [f"{vis}use {lead}lingua::{NEUTRAL[nm.group(0)]}::{rest};"]
    return out


def _attribute_lines(text: str, line_start: int) -> list[str]:
    """The attribute lines directly above the line that starts at line_start, in order."""
    attrs: list[str] = []
    pos = line_start
    while pos > 0:
        prev_end = pos - 1
        prev_start = text.rfind("\n", 0, prev_end) + 1
        line = text[prev_start:prev_end].strip()
        if line.startswith("#[") and line.endswith("]"):
            attrs.insert(0, line)
            pos = prev_start
        else:
            break
    return attrs


def _line_of(text: str, pos: int) -> int:
    return text.count("\n", 0, pos) + 1


def plan_use_items(text: str, masked: str):
    """Edits for the use items, the reports and the module bindings of one file."""
    edits, reports, bindings = [], [], set()
    items_done = []
    n_items = n_lines = 0
    eol = "\r\n" if "\r\n" in text else "\n"
    for start, end, vis_s, vis_e, body_s in find_use_items(masked):
        items_done.append((start, end))
        if "lingua" not in masked[start:end]:
            continue
        vis = text[vis_s:vis_e]
        body_m = masked[body_s:end - 1]
        body_o = text[body_s:end - 1]
        plan = plan_item(body_m, vis)
        if plan["report"]:
            reports.append((start, plan["report"]))
            continue
        if plan["bind"]:
            bindings.add(plan["bind"])
        if not plan["lines"]:
            continue
        if re.sub(r"\s", "", body_m) != re.sub(r"\s", "", body_o):
            reports.append((start, "comment inside a use item, left alone"))
            continue
        line_start = text.rfind("\n", 0, start) + 1
        prefix = text[line_start:start]
        lines = plan["lines"]
        if len(lines) == 1:
            repl = lines[0]
        else:
            if prefix.strip() != "":
                reports.append((start, "list split inside a line, left alone"))
                continue
            attrs = _attribute_lines(text, line_start)
            parts = [lines[0]]
            for ln in lines[1:]:
                for a in attrs:
                    parts.append(eol + prefix + a)
                parts.append(eol + prefix + ln)
            repl = "".join(parts)
        edits.append((start, end, repl))
        n_items += 1
        n_lines += len(lines)
    return edits, reports, bindings, n_items, n_lines, items_done


def apply_edits(text: str, edits) -> str:
    for a, b, repl in sorted(edits, key=lambda e: e[0], reverse=True):
        text = text[:a] + repl + text[b:]
    return text


def process_file(text: str):
    """Rewrite one file's text. Returns (new_text, report_list, counts)."""
    masked0 = mask_code(text)
    edits, reports, bindings, n_items, n_lines, items = plan_use_items(text, masked0)
    text1 = apply_edits(text, edits)

    masked1 = mask_code(text1)
    path_edits = []
    for m in PATH_RE.finditer(masked1):
        lead = m.group(1) or ""
        name = m.group(2)
        path_edits.append((m.start(), m.end(), f"{lead}lingua::{NEUTRAL[name]}::{name}"))
    text2 = apply_edits(text1, path_edits)

    def inside_item(pos: int) -> bool:
        return any(a <= pos < b for a, b in items)

    for m in MODULE_ODD_RE.finditer(masked0):
        if not inside_item(m.start()):
            reports.append((m.start(), "lingua::english path with a list or glob in code, left alone"))
    for name in sorted(bindings):
        pat = re.compile(r"(?<![\w:])" + re.escape(name) + r"\s*::\s*(" + NAMES + r")(?!\w)")
        for m in pat.finditer(masked0):
            if not inside_item(m.start()):
                reports.append((m.start(), f"module {name!r} of lingua::english used as {m.group(1)}, left alone"))
    reports.sort(key=lambda r: r[0])
    return text2, [(_line_of(text, pos), why) for pos, why in reports], {
        "use_items": n_items,
        "use_lines": n_lines,
        "paths": len(path_edits),
    }


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description="Take Act, Wh and Concept from their own lingua modules (packet B14-H4).")
    ap.add_argument("--root", default=".", help="the repository root (default: the current folder)")
    ap.add_argument("--write", action="store_true", help="rewrite the files (without it, only report)")
    args = ap.parse_args(argv)

    root = Path(args.root).resolve()
    files: list[Path] = []
    for crate in CRATES:
        base = root / "crates" / crate / "src"
        if base.is_dir():
            files.extend(sorted(base.rglob("*.rs")))

    changed: list[str] = []
    over: list[tuple[str, int, int]] = []
    total = {"use_items": 0, "use_lines": 0, "paths": 0, "reports": 0}
    report_lines: list[str] = []
    for f in files:
        rel = f.relative_to(root).as_posix()
        with open(f, encoding="utf-8", newline="") as fh:
            text = fh.read()
        new, reports, counts = process_file(text)
        for k in ("use_items", "use_lines", "paths"):
            total[k] += counts[k]
        total["reports"] += len(reports)
        for line, why in reports:
            report_lines.append(f"REPORT {rel}:{line}: {why}")
        if new == text:
            continue
        changed.append(rel)
        before = text.count("\n") + 1
        after = new.count("\n") + 1
        if after > LINE_LIMIT and before <= LINE_LIMIT:
            over.append((rel, before, after))
        if args.write:
            with open(f, "w", encoding="utf-8", newline="") as fh:
                fh.write(new)

    mode = "written" if args.write else "dry run (nothing written)"
    print(f"mode: {mode}")
    print(f"files walked: {len(files)}")
    print(f"files changed: {len(changed)}")
    print(f"use items rewritten: {total['use_items']} (new use lines: {total['use_lines']})")
    print(f"full paths rewritten: {total['paths']}")
    print(f"places reported and left: {total['reports']}")
    for line in report_lines:
        print(line)
    print(f"files pushed past {LINE_LIMIT} lines by the rewrite: {len(over)}")
    for rel, before, after in over:
        print(f"OVER {rel}: {before} -> {after} lines")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
