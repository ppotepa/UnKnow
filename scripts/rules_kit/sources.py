"""Text-level readers for scripts/rules.py: comments stripped, a few fixed patterns found, no Rust parser.

Everything here reads SOURCE TEXT. It can say what the files declare, never what the compiled binary does: the
authorities for that are the compiler and the Rust tests named in the reports of rules.py.
"""
import re

REGISTRY_REL = "crates/town/src/motive/tests/registry.rs"
REGISTRY_MODULE = "motive::tests::registry"
ID_AUTHORITY = "rust test motive::tests::registry::generated_rule_ids_match_their_modules"

_CHAR = re.compile(r"'(?:\\.|[^\\'])'")
_ID_DECL = re.compile(r"(?m)^\s*pub(?:\([^)]*\))?\s+const\s+ID\s*:\s*&(?:\s*'static)?\s*str\s*=\s*\"([^\"]*)\"\s*;")
_TEST_FN = re.compile(r"#\[test\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?fn\s+([A-Za-z_]\w*)")
_RULE_ENTRY = re.compile(
    r"Rule\s*\{\s*id\s*:\s*(?:([A-Za-z_]\w*)::ID|\"([^\"]*)\")\s*,\s*enabled\s*:\s*(true|false)\s*,\s*source\s*:\s*([A-Za-z_]\w*)::source\s*,?\s*\}")
_RULES_LEN = re.compile(r"const\s+RULES\s*:\s*\[\s*Rule\s*;\s*(\d+)\s*\]")
_WIRE_MOD = re.compile(r"#\[path\s*=\s*\"rules/index\.rs\"\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+rules\s*;")
_WIRE_USE = re.compile(r"\brules::RULES\b")


def strip_comments(text):
    """The text with `//` and (nested) `/* */` comments blanked; string and char literals are kept whole."""
    out, i, n, depth = [], 0, len(text), 0
    while i < n:
        c, two = text[i], text[i:i + 2]
        if depth:
            if two == "/*":
                depth, i = depth + 1, i + 2
            elif two == "*/":
                depth, i = depth - 1, i + 2
            else:
                out.append("\n" if c == "\n" else " ")
                i += 1
        elif two == "//":
            while i < n and text[i] != "\n":
                i += 1
        elif two == "/*":
            depth, i = 1, i + 2
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            out.append(text[i:j + 1])
            i = j + 1
        elif c == "'" and _CHAR.match(text, i):
            m = _CHAR.match(text, i)
            out.append(m.group(0))
            i = m.end()
        else:
            out.append(c)
            i += 1
    return "".join(out)


def declared_ids(mod_text):
    """The values of every `const ID: &str = "..."` declaration outside comments."""
    return _ID_DECL.findall(strip_comments(mod_text))


def wiring_gaps(candidates_text):
    """What of the two wiring lines is missing outside comments (the textual check; the compiler is the proof)."""
    code = strip_comments(candidates_text)
    gaps = []
    if not _WIRE_MOD.search(code):
        gaps.append('`#[path = "rules/index.rs"] mod rules;`')
    if not _WIRE_USE.search(code):
        gaps.append("a use of `rules::RULES`")
    return gaps


def test_names(text):
    """The names of the `#[test]` functions of a Rust file, in order."""
    return _TEST_FN.findall(strip_comments(text))


def filter_matches(cargo_filter, full_names):
    """The names a cargo test filter selects: a substring of the full test path."""
    return [name for name in full_names if cargo_filter in name]


def parse_index(index_text):
    """[(id, enabled)] in run order from the generated index, or None when the text is not recognisable."""
    code = strip_comments(index_text)
    found = [(m.group(1) or m.group(2), m.group(3) == "true") for m in _RULE_ENTRY.finditer(code)]
    declared = _RULES_LEN.search(code)
    if not declared or int(declared.group(1)) != len(found):
        return None
    return found


def builtin_symbols(candidates_text):
    """{builtin id: function name} from the SOURCES table (`("needs", Life::src_needs)`)."""
    code = strip_comments(candidates_text)
    block = re.search(r"const\s+SOURCES\b[^=]*=\s*\[(.*?)\]\s*;", code, re.S)
    if not block:
        return {}
    return {m.group(1): m.group(2) for m in re.finditer(r'\(\s*"([a-z0-9_]+)"\s*,\s*(?:[A-Za-z_]\w*::)*([A-Za-z_]\w*)\s*\)', block.group(1))}


def line_of(text, symbol):
    """1-based line of `fn symbol` in the text, or None."""
    m = re.search(rf"\bfn\s+{re.escape(symbol)}\b", strip_comments(text))
    return strip_comments(text).count("\n", 0, m.start()) + 1 if m else None


_CONTRACT_DECL = re.compile(r"\bconst\s+CONTRACT\s*:\s*u32\s*=\s*(\d+)\s*;")


def index_contract(index_text):
    """The number of `const CONTRACT: u32 = N;` in the generated index outside comments, or None."""
    m = _CONTRACT_DECL.search(strip_comments(index_text))
    return int(m.group(1)) if m else None
