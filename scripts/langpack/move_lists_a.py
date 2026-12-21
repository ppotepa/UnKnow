"""Moves the English word lists of the lingua crate's lists A files into languages/en/function/lists.ron.

Usage: python move_lists_a.py [--apply]
Without --apply it prints every candidate constant and what it would do. With --apply it rewrites the
Rust files and inserts the lists at the top of `words:` in lists.ron.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
ENGLISH = ROOT / "crates" / "lingua" / "src" / "english"
RON = ROOT / "languages" / "en" / "function" / "lists.ron"
FILES = [
    "segment.rs", "segment/assemble.rs", "attach.rs", "token.rs", "noungroup.rs", "manner.rs", "clarify.rs",
    "vocative.rs", "verbgroup.rs", "lead.rs", "compose.rs", "classes.rs", "chunk.rs", "choose.rs", "checklist.rs",
    "b2c1.rs", "engine_impl.rs", "dialogue.rs", "intents.rs", "turns.rs", "turns/links.rs",
]
# Constants that stay in Rust, with the reason. Keyed by file and constant name.
LEFT = {}
DECL = re.compile(r"^(?P<indent>[ \t]*)(?P<vis>pub(?:\([^)]*\))?\s+)?(?P<kw>const|static)\s+(?P<name>\w+)\s*:\s*(?P<type>&\[&str\]|\[&str;\s*\d+\])\s*=\s*", re.M)
LITERAL = re.compile(r'"((?:[^"\\]|\\.)*)"')


def module_of(rel):
    stem = rel[:-3].replace("/", "_")
    return stem.upper()


def candidates(text):
    """Yields (match, rhs_start, rhs_end, items) for each constant whose value is a list of string literals."""
    for m in DECL.finditer(text):
        start = m.end()
        bracket = start + 1 if text[start:start + 1] == "&" else start
        if text[bracket:bracket + 1] != "[":
            continue
        depth = 0
        end = None
        for i in range(bracket, len(text)):
            if text[i] == "[":
                depth += 1
            elif text[i] == "]":
                depth -= 1
                if depth == 0:
                    end = i + 1
                    break
        if end is None:
            continue
        body = text[bracket + 1:end - 1]
        if "//" in body or "/*" in body:
            yield m, None, None, "comment inside the list"
            continue
        rest = LITERAL.sub("", body)
        if rest.strip(" \t\r\n,") != "":
            yield m, None, None, "not only string literals"
            continue
        items = [s.group(1) for s in LITERAL.finditer(body)]
        if not items:
            yield m, None, None, "no items"
            continue
        yield m, m.end(), end, items


def lemma_ok(word):
    return bool(word) and all(c in "abcdefghijklmnopqrstuvwxyz -'" for c in word)


def ron_entry(name, items):
    lines = [f'        (name: "{name}", words: [']
    for i in range(0, len(items), 8):
        chunk = ", ".join(f'"{w}"' for w in items[i:i + 8])
        lines.append(f"            {chunk},")
    lines.append("        ]),")
    return "\n".join(lines) + "\n"


def main(apply):
    ron_entries = []
    report = []
    for rel in FILES:
        path = ENGLISH / rel
        text = path.read_text(encoding="utf-8")
        module = module_of(rel)
        pieces = []
        last = 0
        for m, start, end, items in candidates(text):
            name = m.group("name")
            full = f"{module}_{name}"
            if start is None:
                report.append(f"LEFT {rel} {name}: {items}")
                continue
            if name in LEFT.get(rel, {}):
                report.append(f"LEFT {rel} {name}: {LEFT[rel][name]}")
                continue
            bad = [w for w in items if not lemma_ok(w)]
            if bad:
                report.append(f"LEFT {rel} {name}: items not lower-case words, e.g. {bad[:3]}")
                continue
            if not re.fullmatch(r"[A-Z_]+", full):
                report.append(f"LEFT {rel} {name}: list name {full} is not upper case with _ (digits)")
                continue
            ron_entries.append((full, items))
            array = m.group("type").startswith("[")
            call = f"word_list!({full})" if array else f"&word_list!({full})"
            pieces.append((start, end, call))
            report.append(f"MOVE {rel} {name} -> {full} ({len(items)} items)")
        if apply and pieces:
            out = []
            for start, end, call in pieces:
                out.append(text[last:start])
                out.append(call)
                last = end
            out.append(text[last:])
            path.write_text("".join(out), encoding="utf-8")
    for line in report:
        print(line)
    print(f"moved {len(ron_entries)}")
    if apply:
        ron = RON.read_text(encoding="utf-8")
        anchor = "    words: [\n"
        assert ron.count(anchor) == 1, "anchor"
        block = "".join(ron_entry(n, items) for n, items in ron_entries)
        ron = ron.replace(anchor, anchor + block, 1)
        RON.write_text(ron, encoding="utf-8")


if __name__ == "__main__":
    main("--apply" in sys.argv)
