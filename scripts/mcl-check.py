"""MCL v1 text-form checker (lingua.md 7.4, 1L9), for the worked examples of 1L10.

Usage: python -I scripts/mcl-check.py docs/mcl-legend.tsv docs/mcl-examples.txt [--write]
A stand-in until the text form is built in Rust (packet 2L3), which must accept every example here.
Reads blocks; each `mcl:` (or the message after `msg:` in an `answer:` op) is parsed,
`Nx "word"` placeholders are replaced by the word's byte span in `en:`/`heard:`,
checked, and rewritten in canonical form. With --write the file is rewritten canonically.
"""
import re, sys

ROLES = "agent patient theme recipient source goal place time instrument cause purpose amount quality topic".split()
ACTS = ("Greet Farewell Thank Apologise Introduce Praise Comfort Tease Insult Exclaim "
        "Assert Report Confirm Deny Correct Warn Announce Doubt AskWh AskIf Clarify "
        "Request Order Permit Forbid Advise Invite Dismiss Threaten Insist "
        "Offer Promise Propose Accept Refuse Cancel NotUnderstood").split()
CERT = "Sure Think Heard Guess DontKnow".split()
OPS = {"Not": (1, 1), "And": (2, 4), "Or": (2, 4), "If.open": (2, 2), "If.unlikely": (2, 2), "If.counter": (2, 2),
       "Because": (2, 2), "SoThat": (2, 2), "Before": (2, 2), "After": (2, 2), "While": (2, 2),
       "Says": (2, 2), "Believes": (2, 2), "Knows": (2, 2), "Wants": (2, 2), "AsksWhether": (2, 2)}
for r in ROLES:
    OPS["AsksFor." + r] = (2, 2)
# Operator arguments that are entities (the holder), by position; the rest are propositions.
HOLDER_FIRST = {"Says", "Believes", "Knows", "Wants", "AsksWhether"} | {"AsksFor." + r for r in ROLES}
DESC_CLASSES = {"person", "trade", "thing", "place", "animal", "material",
                # amendments of 1L10: qualities, feelings, needs, times and skills may be described
                "quality", "feeling", "need", "time", "skill", "relation"}


def load_legend(path):
    leg = {}
    for i, line in enumerate(open(path, encoding="utf-8")):
        if i == 0 or not line.strip():
            continue
        c = line.rstrip("\n").split("\t")
        leg[c[0]] = (c[1], c[2] if len(c) > 2 else "")
    return leg


def signature(sig):
    need, may = [], []
    m = re.match(r"^([^\[]*)(?:\[(.*)\])?$", sig.strip())
    for tok in m.group(1).split():
        # `topic:p`: the need's absence is a proposition (lingua `mcl::legend`); the role is the same
        need.append(tok.removesuffix(":p").split("|"))
    if m.group(2):
        may = m.group(2).split()
    return need, may


def ent_ok(s):
    return re.fullmatch(r"#\d+|[PLT]\d+|speaker|addressee|unknown|asked|name:\d+", s) is not None


def parse(msg, leg, errs):
    parts = msg.split(" | ")
    names = []
    if parts[-1].startswith("names "):
        names = parts.pop()[6:].split(",")
        if not all(re.fullmatch(r"[A-Z][a-z']{0,23}", x) for x in names): errs.append("bad names segment")
    for k in re.findall(r"name:(\d+)", msg):
        if int(k) >= len(names): errs.append(f"name:{k} has no entry in the names segment")
    head = parts[0]
    m = re.fullmatch(r"mcl1 (\w+) sp:(\S+) ad:(\S+) c:(\w+) s:(\S+)", head)
    if not m:
        errs.append("bad header: " + head); return None
    act, sp, ad, c, s = m.groups()
    if act not in ACTS: errs.append("unknown act " + act)
    if c not in CERT: errs.append("unknown certainty " + c)
    if not (ent_ok(sp) and ent_ok(ad)): errs.append("bad speaker or addressee")
    if not re.fullmatch(r"Saw|Did|Inferred|Rumour|Legend|None|Told\((?:#\d+|[PLT]\d+|speaker|addressee|unknown)\)", s):
        errs.append("bad source " + s)
    nodes = {}
    for p in parts[1:]:
        mm = re.fullmatch(r"n(\d+) (Ev|Op|En|Nu|Nx) ?(.*)", p)
        if not mm:
            errs.append("bad node: " + p); continue
        k = int(mm.group(1))
        if k in nodes: errs.append(f"n{k} twice")
        nodes[k] = (mm.group(2), mm.group(3))
    if 0 not in nodes:
        errs.append("no root n0"); return None
    tree = {}
    for k, (kind, body) in nodes.items():
        toks = body.split()
        if kind == "Ev":
            con = toks[0]
            roles, attrs = [], []
            for t in toks[1:]:
                rm = re.fullmatch(r"(\w+):n(\d+)", t)
                if rm and rm.group(1) in ROLES:
                    roles.append((rm.group(1), int(rm.group(2))))
                elif re.fullmatch(r"t:(past|now|fut)(@-?\d+)?|a:(state|ong|done|hab)|neg|m:(may|can|must|should|intend)", t):
                    attrs.append(t)
                else:
                    errs.append(f"n{k}: bad role or attribute {t}")
            if con not in leg or leg[con][0] != "event":
                errs.append(f"n{k}: {con} is not an event of the legend")
            tree[k] = ("Ev", con, roles, attrs)
        elif kind == "Op":
            name = toks[0]
            args = [int(t[1:]) for t in toks[1:] if re.fullmatch(r"n\d+", t)]
            if len(args) != len(toks) - 1: errs.append(f"n{k}: bad operator arguments")
            if name not in OPS:
                errs.append(f"n{k}: unknown operator {name}")
            else:
                lo, hi = OPS[name]
                if not lo <= len(args) <= hi: errs.append(f"n{k}: {name} takes {lo} to {hi}")
            tree[k] = ("Op", name, args)
        elif kind == "En":
            if toks and toks[0] == "D":
                con = toks[1] if len(toks) > 1 else ""
                if con not in leg: errs.append(f"n{k}: {con} not in the legend")
                elif leg[con][0] not in DESC_CLASSES: errs.append(f"n{k}: {con} ({leg[con][0]}) cannot be described")
                of = None
                for t in toks[2:]:
                    if re.fullmatch(r"x\d+", t) or t == "given": continue
                    if t.startswith("q:"):
                        q = t[2:]
                        if q not in leg or leg[q][0] not in ("quality", "feeling", "material"):
                            errs.append(f"n{k}: q:{q} is not a quality")
                        continue
                    om = re.fullmatch(r"of:n(\d+)", t)
                    if om: of = int(om.group(1)); continue
                    errs.append(f"n{k}: bad description part {t}")
                tree[k] = ("En", body, of)
            elif toks and toks[0] == "K":
                # a kind spoken of as a kind (docs/lingua.md 22.16): K <concept> of a thing, beast, person, trade, place or material
                con = toks[1] if len(toks) > 1 else ""
                if len(toks) != 2 or con not in leg: errs.append(f"n{k}: bad kind {body}")
                elif leg[con][0] not in ("thing", "animal", "person", "trade", "place", "material"): errs.append(f"n{k}: {con} ({leg[con][0]}) is no kind")
                tree[k] = ("En", body, None)
            elif toks and toks[0] == "C":
                # an entry of the world's canon that the simulation does not hold
                if len(toks) != 2 or not re.fullmatch(r"\d+", toks[1]): errs.append(f"n{k}: bad canon entry {body}")
                tree[k] = ("En", body, None)
            else:
                if len(toks) != 1 or not ent_ok(toks[0]): errs.append(f"n{k}: bad entity {body}")
                tree[k] = ("En", body, None)
        elif kind == "Nu":
            if not re.fullmatch(r"\d+c?", body): errs.append(f"n{k}: bad number {body}")
            tree[k] = ("Nu", body)
        else:
            if not re.fullmatch(r"\d+\+\d+", body): errs.append(f"n{k}: bad span {body}")
            tree[k] = ("Nx", body)
    return (act, sp, ad, c, s, tuple(names)), tree


def children(n):
    if n[0] == "Ev": return [x for _, x in n[2]]
    if n[0] == "Op": return list(n[2])
    if n[0] == "En" and n[2] is not None: return [n[2]]
    return []


def check(head, tree, leg, errs):
    act = head[0]
    # cycles and reachability
    seen, onpath, depth = set(), set(), [0]
    def walk(k, d):
        if k not in tree: errs.append(f"n{k} does not exist"); return
        if k in onpath: errs.append(f"cycle at n{k}"); return
        depth[0] = max(depth[0], d)
        if k in seen: return
        seen.add(k); onpath.add(k)
        for ch in children(tree[k]): walk(ch, d + 1)
        onpath.discard(k)
    walk(0, 1)
    for k in tree:
        if k not in seen: errs.append(f"n{k} is not reached from the root")
    if len(tree) > 32: errs.append("more than 32 nodes")
    if depth[0] > 6: errs.append(f"depth {depth[0]} over 6")
    asked = [k for k, n in tree.items() if n[0] == "En" and n[1] == "asked"]
    about = any(n[0] == "Ev" and n[1] in ("Say", "Hear") and any(r == "topic" and x in tree and tree[x][:2] == ("En", "speaker") for r, x in n[2]) for n in tree.values())
    if act == "AskWh" and len(asked) != 1 and not (not asked and about): errs.append(f"AskWh needs exactly one asked, has {len(asked)}")
    if act != "AskWh" and asked: errs.append("asked outside AskWh")
    def is_prop(k): return k in tree and tree[k][0] in ("Ev", "Op", "Nx")
    for k, n in tree.items():
        if n[0] == "Ev":
            need, may = signature(leg.get(n[1], ("", ""))[1])
            have = [r for r, _ in n[2]]
            # "Why did you refuse?": the cause is the thing asked, and for Refuse, Tell and Say nothing else is needed
            why = any(r == "cause" and x in tree and tree[x][:2] == ("En", "asked") for r, x in n[2])
            for alt in need:
                if why and n[1] in ("Refuse", "Tell", "Say"): break
                if not any(a in have for a in alt): errs.append(f"n{k} {n[1]}: needs {'|'.join(alt)}")
            allowed = {a for alt in need for a in alt} | set(may) | {"time", "place"}  # amendment: adjuncts on every event
            if why: allowed.add("cause")
            for r, x in n[2]:
                if r not in allowed: errs.append(f"n{k} {n[1]}: role {r} not in its signature")
                if r == "topic" and not is_prop(x): errs.append(f"n{k}: topic must hold a proposition")
                if r != "topic" and is_prop(x) and tree[x][0] != "Nx": errs.append(f"n{k}: {r} holds a proposition")
            if have.count("agent") > 1 or len(set(have)) != len(have): errs.append(f"n{k}: a role twice")
        if n[0] == "Op":
            for i, x in enumerate(n[2]):
                want_ent = n[1] in HOLDER_FIRST and i == 0
                if want_ent and is_prop(x): errs.append(f"n{k} {n[1]}: holder must be an entity")
                if not want_ent and not is_prop(x): errs.append(f"n{k} {n[1]}: argument {i} must be a proposition")


def spell(tree, k, num):
    n = tree[k]
    if n[0] == "Ev":
        roles = sorted(n[2], key=lambda rx: ROLES.index(rx[0]))
        rank = lambda a: ("t:", "a:", "m:", "neg").index(a[:2] if a != "neg" else "neg")  # lingua.md 15, item 7
        return "Ev " + n[1] + "".join(f" {r}:n{num[x]}" for r, x in roles) + "".join(" " + a for a in sorted(n[3], key=rank))
    if n[0] == "Op": return "Op " + n[1] + "".join(f" n{num[x]}" for x in n[2])
    if n[0] == "En":
        if n[2] is None: return "En " + n[1]
        return "En " + re.sub(r"of:n\d+", f"of:n{num[n[2]]}", n[1])
    return n[0] + " " + n[1]


def canon(head, tree):
    # order of children: roles by the role list; And/Or arguments sorted by their subtree text
    def subtext(k, stack=()):
        n = tree[k]
        if k in stack: return "^"
        kids = order(k)
        return spell_shape(n) + "(" + ",".join(subtext(x, stack + (k,)) for x in kids) + ")"
    def spell_shape(n):
        if n[0] == "Ev": return "Ev " + n[1] + " " + " ".join(sorted(n[3]))
        if n[0] == "Op": return "Op " + n[1]
        if n[0] == "En": return "En " + re.sub(r" of:n\d+", "", n[1])
        return n[0] + " " + n[1]
    def order(k):
        n = tree[k]
        if n[0] == "Ev": return [x for _, x in sorted(n[2], key=lambda rx: ROLES.index(rx[0]))]
        if n[0] == "Op":
            if n[1] in ("And", "Or"): return sorted(n[2], key=lambda x: subtext(x))
            return list(n[2])
        return children(n)
    num, seq = {}, []
    def walk(k):
        if k in num: return
        num[k] = len(seq); seq.append(k)
        for x in order(k): walk(x)
    walk(0)
    # And/Or argument order in the spelling follows the sorted order
    out = []
    for k in seq:
        n = tree[k]
        if n[0] == "Op" and n[1] in ("And", "Or"):
            out.append(f"n{num[k]} Op {n[1]}" + "".join(f" n{num[x]}" for x in order(k)))
        else:
            out.append(f"n{num[k]} " + spell(tree, k, num))
    act, sp, ad, c, s, names = head
    tail = " | names " + ",".join(names) if names else ""
    return f"mcl1 {act} sp:{sp} ad:{ad} c:{c} s:{s} | " + " | ".join(out) + tail


def spans(msg, text, errs):
    def rep(m):
        w = m.group(1)
        b = text.encode("utf-8"); i = b.find(w.encode("utf-8"))
        if i < 0: errs.append(f"span {w!r} not in the line"); return "Nx 0+0"
        return f"Nx {i}+{len(w.encode('utf-8'))}"
    return re.sub(r'Nx "([^"]+)"', rep, msg)


def main():
    leg = load_legend(sys.argv[1]); path = sys.argv[2]; write = "--write" in sys.argv
    text = open(path, encoding="utf-8").read()
    blocks = text.split("\n\n")
    bad = n_msgs = 0
    out_blocks = []
    for b in blocks:
        lines = b.split("\n")
        line_text = ""
        for l in lines:
            m = re.match(r"^(en|heard): (.*)$", l)
            if m: line_text = m.group(2)
        new = []
        for l in lines:
            m = re.match(r"^(mcl: |  say .*? msg: )(mcl1 .*)$", l)
            if m:
                errs = []
                msg = spans(m.group(2), line_text, errs)
                r = parse(msg, leg, errs)
                if r:
                    check(*r, leg, errs)
                    if not errs: msg = canon(*r)
                n_msgs += 1
                title = lines[0]
                if errs:
                    bad += 1; print(title, "::", "; ".join(errs))
                l = m.group(1) + msg
            new.append(l)
        out_blocks.append("\n".join(new))
    print(f"messages {n_msgs} invalid {bad}")
    if write and bad == 0:
        open(path, "w", encoding="utf-8", newline="\n").write("\n\n".join(out_blocks))


main()
