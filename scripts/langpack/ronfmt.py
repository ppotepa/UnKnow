"""Small helpers that write RON text for the language package (languages/<code>/), shared by the converters.

Used by `convert_lines.py` (H1) and the grammar converter (H2). Standard library only.
"""

ENABLE = "#![enable(implicit_some, unwrap_variant_newtypes)]"


def q(text: str) -> str:
    """A RON string literal in double quotes: a backslash and a double quote are escaped, so are line breaks and tabs."""
    out = []
    for ch in text:
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


def comment(text: str) -> str:
    """One `//` line for the text that followed a `#` in the input (the `#` itself is replaced by `//`).

    The text keeps its spaces, so a column table stays aligned: `# a` becomes `// a`, `#   1 x` becomes `//   1 x`.
    """
    text = text.rstrip()
    if not text:
        return "//"
    if text.startswith(" "):
        return "//" + text
    return "// " + text


def head(comment_lines: list[str]) -> str:
    """The top of a RON file: each comment as a `//` line, then the enable line, then an empty line.

    `comment_lines` holds the text after the `#` of each comment line of the input, in order.
    """
    lines = [comment(c) for c in comment_lines]
    lines += [ENABLE, ""]
    return "\n".join(lines) + "\n"
