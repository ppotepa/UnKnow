"""Independent reader of the `mcl1 ...` text form. WRITTEN, NOT RUN (no BUILD OK yet).

Written from crates/lingua/src/mcl/text.rs (spell: 9-27, ent_text 42-79, attr_tokens 83-126, op_name 128-155,
node_text 186-210, parse 244-330, parse_node 332-380, parse_event 380-452, parse_entity 454-516) and from the
names in crates/lingua/src/mcl/mod.rs (Act::NAMES 37, Certainty::NAMES 5, Role::NAMES 17) and docs/mcl-legend.tsv
(concept names). It was NOT derived from scripts/check-talk.py (parse_mcl / Mcl). Standard library only.

Usage (after BUILD OK is not even needed: it reads documents only):
    python -I mclread.py --legend E:/Git/uknown-lingua/docs/mcl-legend.tsv --check "<mcl text>"...
    python -I mclread.py --legend ... --extract FILE...      # every mcl1 string found in text files
    python -I mclread.py --canon "<mcl text>"                # canonical form, numbering-free

What it checks (strict, as the engine's parser does):
  * exactly six header words: mcl1 <Act> sp:<ent> ad:<ent> c:<Certainty> s:<Source>
  * segments split on " | "; a last segment "names a,b" is the names list (the engine strips it)
  * nodes are n0, n1, ... each once, contiguous (the engine sorts and then requires 0..N-1)
  * Ev: concept in the legend, then role:n<k> (17 role names), neg (once), t:past|now|fut[@day], a:state|ong|done|hab|doneong,
    m:may|can|must|should|intend; each of t, a, m at most once
  * Op: an operator name and n<k> arguments;  En: speaker|addressee|unknown|asked|#n|name:n|P<n>|L<n>|T<n>|entry:<id>|
    K <concept>|C <n>|D <concept> [x<n>] [q:<concept>]* [of:n<k>] [given];  Nu: <n>[c];  Nx: <start>+<len>
  * limits of the engine: at most 32 nodes, depth at most 6 (mod.rs:67-69; valid.rs)   [flagged as warnings]
  * all node references exist; no cycle; every node reachable from n0 (checked here; engine: valid.rs, not re-read)

The canonical form relabels nodes by first visit from n0 with roles sorted by name; shared nodes become $1, $2...
Positional arguments of an Op keep their order except for And and Or, which are sorted. Two messages that differ only
in node numbering or in the order of roles of an event have the same canonical form.
"""
import argparse
import re
import sys
from pathlib import Path

ACTS = ("Greet Farewell Thank Apologise Introduce Praise Comfort Tease Insult Exclaim Assert Report Confirm Deny "
        "Correct Warn Announce Doubt AskWh AskIf Clarify Request Order Permit Forbid Advise Invite Dismiss Threaten "
        "Insist Offer Promise Propose Accept Refuse Cancel NotUnderstood").split()
CERTAINTY = "Sure Think Heard Guess DontKnow".split()
ROLES = ("agent patient theme recipient source goal place time instrument cause purpose amount quality topic until "
         "beneficiary side").split()
OPS = ("Not And Or If.open If.unlikely If.counter Because SoThat Before After While Says Believes Knows Wants "
       "AsksWhether Rel Although Result InCase AsIf Wishes Causes").split()
SOURCES_SIMPLE = ("Saw", "Did", "Inferred", "Rumour", "None", "Legend")
MAX_NODES, MAX_DEPTH = 32, 6
COMMUTATIVE = ("And", "Or")


class McError(ValueError):
    pass


def load_legend(path):
    names = set()
    for i, line in enumerate(Path(path).read_text(encoding="utf-8-sig").splitlines()):
        if i and line.strip():
            names.add(line.split("\t")[0])
    return names


def num(s):
    return int(s) if s and s.isdigit() else None


def ent_simple(s):
    if s in ("speaker", "addressee", "unknown", "asked"):
        return ("simple", s)
    if s.startswith("entry:"):
        return ("simple", s)
    if s.startswith("#") and num(s[1:]) is not None:
        return ("simple", s)
    if s.startswith("name:") and num(s[5:]) is not None:
        return ("simple", s)
    if s[:1] in "PLT" and num(s[1:]) is not None:
        return ("simple", s)
    return None


def parse(text, legend):
    segs = text.split(" | ")
    names = []
    if len(segs) > 1 and segs[-1].startswith("names "):
        names = segs.pop()[6:].split(",")
    head = segs[0].split(" ")
    if len(head) != 6:
        raise McError("header must have six words")
    if head[0] != "mcl1":
        raise McError("version tag mcl1")
    if head[1] not in ACTS:
        raise McError("unknown act " + head[1])
    sp = ent_simple(head[2][3:]) if head[2].startswith("sp:") else None
    ad = ent_simple(head[3][3:]) if head[3].startswith("ad:") else None
    if sp is None or ad is None:
        raise McError("sp:/ad: entity")
    if not head[4].startswith("c:") or head[4][2:] not in CERTAINTY:
        raise McError("certainty")
    src = head[5][2:] if head[5].startswith("s:") else None
    if src is None or not (src in SOURCES_SIMPLE or (src.startswith("Told(") and src.endswith(")")
                                                       and ent_simple(src[5:-1]))):
        raise McError("source")
    nodes = {}
    for seg in segs[1:]:
        ident, _, rest = seg.partition(" ")
        if not (ident.startswith("n") and num(ident[1:]) is not None):
            raise McError("node id in " + repr(seg))
        k = int(ident[1:])
        if k in nodes:
            raise McError("node twice: n%d" % k)
        nodes[k] = parse_node(rest, legend)
    if not nodes:
        raise McError("at least one node")
    if sorted(nodes) != list(range(len(nodes))):
        raise McError("node numbers must be n0..n(N-1) each once")
    msg = dict(act=head[1], speaker=sp, addressee=ad, certainty=head[4][2:], source=src, nodes=nodes, names=names)
    return msg


def node_ref(s):
    if s.startswith("n") and num(s[1:]) is not None:
        return int(s[1:])
    raise McError("node reference " + repr(s))


def parse_node(rest, legend):
    kind, _, body = rest.partition(" ")
    toks = body.split(" ") if body else []
    if kind == "Ev":
        if not toks:
            raise McError("event concept missing")
        name, *items = toks
        if legend is not None and name not in legend:
            raise McError("unknown concept " + name)
        roles, attrs, seen = [], {"neg": False}, set()
        for t in items:
            if t == "neg":
                if attrs["neg"]:
                    raise McError("neg twice")
                attrs["neg"] = True
                continue
            key, sep, val = t.partition(":")
            if not sep:
                raise McError("role or attribute " + repr(t))
            if key in ("t", "a", "m"):
                if key in seen:
                    raise McError(key + ": twice")
                seen.add(key)
                if key == "t":
                    w, _, day = val.partition("@")
                    if w not in ("past", "now", "fut"):
                        raise McError("tense " + val)
                    if day and not re.fullmatch(r"-?\d+", day):
                        raise McError("tense day " + day)
                elif key == "a" and val not in ("state", "ong", "done", "hab", "doneong"):
                    raise McError("aspect " + val)
                elif key == "m" and val not in ("may", "can", "must", "should", "intend"):
                    raise McError("modality " + val)
                attrs[key] = val
            else:
                if key not in ROLES:
                    raise McError("role name " + key)
                roles.append((key, node_ref(val)))
        return dict(kind="Ev", name=name, roles=roles, attrs=attrs)
    if kind == "Op":
        if not toks:
            raise McError("operator name")
        name, *args = toks
        if not (name in OPS or (name.startswith("AsksFor.") and name[8:] in ROLES)):
            raise McError("operator " + name)
        return dict(kind="Op", name=name, args=[node_ref(a) for a in args])
    if kind == "En":
        return dict(kind="En", ent=parse_entity(toks, legend))
    if kind == "Nu":
        if len(toks) != 1:
            raise McError("number")
        d, coins = (toks[0][:-1], True) if toks[0].endswith("c") else (toks[0], False)
        if num(d) is None:
            raise McError("number " + toks[0])
        return dict(kind="Nu", n=int(d), coins=coins)
    if kind == "Nx":
        a, sep, b = toks[0].partition("+") if len(toks) == 1 else ("", "", "")
        if not (sep and num(a) is not None and num(b) is not None):
            raise McError("span start+len")
        return dict(kind="Nx", start=int(a), len=int(b))
    raise McError("node kind " + repr(kind))


def parse_entity(toks, legend):
    if not toks:
        raise McError("entity")
    first, rest = toks[0], toks[1:]
    if first == "K":
        if len(rest) != 1 or (legend is not None and rest[0] not in legend):
            raise McError("K <concept>")
        return ("K", rest[0])
    if first == "C":
        if len(rest) != 1 or num(rest[0]) is None:
            raise McError("C <id>")
        return ("C", int(rest[0]))
    if first != "D":
        if rest or ent_simple(first) is None:
            raise McError("entity " + " ".join(toks))
        return ("simple", first)
    if not rest or (legend is not None and rest[0] not in legend):
        raise McError("D <concept>")
    concept, count, quals, of, given = rest[0], None, [], None, False
    for p in rest[1:]:
        if p == "given":
            if given:
                raise McError("given twice")
            given = True
        elif p.startswith("q:"):
            if legend is not None and p[2:] not in legend:
                raise McError("quality " + p)
            quals.append(p[2:])
        elif p.startswith("x") and num(p[1:]) is not None:
            if count is not None:
                raise McError("count twice")
            count = int(p[1:])
        elif p.startswith("of:"):
            if of is not None:
                raise McError("of twice")
            of = node_ref(p[3:])
        else:
            raise McError("description part " + p)
    return ("D", concept, count, tuple(quals), of, given)


def children(node):
    if node["kind"] == "Ev":
        return [r for _, r in node["roles"]]
    if node["kind"] == "Op":
        return list(node["args"])
    if node["kind"] == "En" and node["ent"][0] == "D" and node["ent"][4] is not None:
        return [node["ent"][4]]
    return []


def validate(msg):
    """Structural problems of a parsed message (errors) and engine-limit warnings."""
    errs, warns = [], []
    nodes = msg["nodes"]
    for k, n in nodes.items():
        for c in children(n):
            if c not in nodes:
                errs.append("n%d refers to missing n%d" % (k, c))
    state, depth = {}, [0]

    def walk(k, d):
        if state.get(k) == 1:
            errs.append("cycle at n%d" % k)
            return
        depth[0] = max(depth[0], d)
        if state.get(k) == 2:
            return
        state[k] = 1
        for c in children(nodes[k]):
            if c in nodes:
                walk(c, d + 1)
        state[k] = 2
    walk(0, 1)
    for k in nodes:
        if k not in state:
            errs.append("n%d not reached from n0" % k)
    if len(nodes) > MAX_NODES:
        warns.append("%d nodes over %d" % (len(nodes), MAX_NODES))
    if depth[0] > MAX_DEPTH:
        warns.append("depth %d over %d" % (depth[0], MAX_DEPTH))
    return errs, warns


def canon(msg):
    """Numbering-free canonical text; see the module docstring."""
    nodes = msg["nodes"]
    refs = {}
    for k in nodes:
        refs[k] = 0

    def count(k, seen):
        refs[k] += 1
        if k in seen:
            return
        seen.add(k)
        for c in children(nodes[k]):
            count(c, seen)
    count(0, set())
    names = {}

    def show(k):
        n = nodes[k]
        if refs[k] > 1 and k in names:
            return names[k]
        label = ""
        if refs[k] > 1:
            names[k] = "$%d" % (len(names) + 1)
            label = names[k] + "="
        if n["kind"] == "Ev":
            a = n["attrs"]
            attrs = "".join(" %s:%s" % (x, a[x]) for x in ("t", "a", "m") if x in a) + (" neg" if a["neg"] else "")
            roles = sorted(n["roles"], key=lambda r: r[0])
            body = "Ev %s%s(%s)" % (n["name"], attrs, ", ".join("%s=%s" % (r, show(c)) for r, c in roles))
        elif n["kind"] == "Op":
            parts = [show(c) for c in n["args"]]
            if n["name"] in COMMUTATIVE:
                parts.sort()
            body = "Op %s(%s)" % (n["name"], ", ".join(parts))
        elif n["kind"] == "En":
            e = n["ent"]
            if e[0] == "D":
                of = "" if e[4] is None else " of=" + show(e[4])
                body = "En D %s%s%s%s%s" % (e[1], "" if e[2] is None else " x%d" % e[2],
                                            "".join(" q:" + q for q in e[3]), of, " given" if e[5] else "")
            else:
                body = "En " + " ".join(str(x) for x in e)
        elif n["kind"] == "Nu":
            body = "Nu %d%s" % (n["n"], "c" if n["coins"] else "")
        else:
            body = "Nx %d+%d" % (n["start"], n["len"])
        return label + body
    root = show(0)
    return "%s sp=%s ad=%s c=%s s=%s | %s" % (msg["act"], msg["speaker"][1], msg["addressee"][1], msg["certainty"],
                                             msg["source"], root)


MCL_RE = re.compile(r"mcl1 [A-Za-z]+ sp:\S+ ad:\S+ c:\S+ s:\S+(?: \| [^\r\n\"`]*?)(?=$|[\"`\r\n]|\s{2,})")


def extract(text):
    """Every plausible mcl1 string of a text file (docs, fixtures, JSON, Python): up to the end of the line or a quote."""
    found = []
    for line in text.splitlines():
        for m in re.finditer(r"mcl1 [A-Za-z]+ sp:", line):
            tail = line[m.start():]
            tail = re.split(r"[\"'`]", tail, maxsplit=1)[0] if re.search(r"[\"'`]", tail) else tail
            tail = tail.split("\t")[0].split(" lost:")[0]   # corpus files append a tab note or " lost: ..." after the string
            found.append(tail.rstrip(" ,;)"))
    return found


def read_one(text, legend):
    msg = parse(text, legend)
    errs, warns = validate(msg)
    return msg, errs, warns


def main(argv=None):
    p = argparse.ArgumentParser()
    p.add_argument("--legend", type=Path, required=True)
    p.add_argument("--check", nargs="*", default=[])
    p.add_argument("--extract", nargs="*", default=[], type=Path)
    p.add_argument("--canon", nargs="*", default=[])
    a = p.parse_args(argv)
    legend = load_legend(a.legend)
    items = [("arg", s) for s in a.check + a.canon]
    for f in a.extract:
        items += [(f.name, s) for s in extract(f.read_text(encoding="utf-8-sig"))]
    bad = 0
    for origin, s in items:
        try:
            msg, errs, warns = read_one(s, legend)
            print("OK  " if not errs else "BAD ", origin, "|", canon(msg) if not errs else errs, warns or "")
            bad += bool(errs)
        except McError as e:
            print("ERR ", origin, "|", e, "|", s[:120])
            bad += 1
    print("read", len(items), "strings,", bad, "rejected")
    return int(bool(bad))


if __name__ == "__main__":
    sys.exit(main())
