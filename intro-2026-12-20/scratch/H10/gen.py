import pathlib

LINES = pathlib.Path("E:/uknown-lingua-evidence/intro-2026-12-20/baseline/lines.txt")
OUT = pathlib.Path("E:/Git/uknown-lingua/docs/dialogs")

groups = {}
for raw in LINES.read_text(encoding="utf-8").splitlines():
    if raw.strip():
        g, text = raw.split("|", 1)
        groups.setdefault(g, []).append(text)
assert sorted(groups) == list("ABCDEFGHIJ") and all(len(v) == 30 for v in groups.values())

# Name lines (B, I): the given name the reply must contain; I lines 15-18 carry no name and get a job control instead.
B_NAMES = ["Anna", "Anna", "Anna", "Anna", "Tomas", "Tomas", "Tom", "Tomas", "Red", "Ilka",
           "Ilka", "Anna", "Brann", "Brann", "Mira", "Oren", "Oren", "Oren", "Oren", "Oren",
           "Vale", "Mira", "Mira", "Mira", "Kael", "Kael", "Kael", "Kael", "Kael", "Kael"]
I_KIND = [("name", "Anna"), ("name", "Pawel"), ("name", "Anna"), ("name", "Tomas"), ("name", "Mira"),
          ("name", "Oren"), ("name", "Kael"), ("name", "Ilka"), ("name", "Brann"), ("name", "Anna"),
          ("name", "Tomas"), ("name", "Mira"), ("name", "Oren"), ("name", "Kael"),
          ("job", "trader|salt"), ("job", "baker"), ("job", "work"), ("job", "room|looking"),
          ("name", "Ilka"), ("name", "Anna"), ("name", "Tomas"), ("name", "Brann"), ("name", "Oren"),
          ("name", "Kael"), ("name", "Mira"), ("name", "Anna"), ("name", "Tomas"), ("name", "Brann"),
          ("name", "Ilka"), ("name", "Oren")]
C_RX = ["baker", "baker", "carpenter", "smith", "miller", "farmer", "trader", "merchant", "hunter", "fish",
        "weaver", "healer", "cook", "woodcutter|wood", "shepherd", "bak|bread", "tool|make|mak", "cloth|sell",
        "salt|trad", "build|house", "wheat|grow|farm", "fish|catch", "wood", "mill", "soldier", "farmer", "work",
        "no job|not have a job|don't have a job|no work|nothing|without", "carpenter", "mason"]
D_RX = ["Varn", "Varn", "north", "south", "village|far away", "coast", "city", "Varn", "Varn", "river",
        "hills", "not from here|elsewhere|away", "around here|here", "east", "Varn", "mountain",
        "far|long way|away", "small town|town", "village|two days|away", "Ostrel", "forest", "home|left|month",
        "road", "next town|town", "bread", "stranger|here", "not from this town|not from|town|elsewhere", "Varn",
        "north", "far away|far"]
assert len(B_NAMES) == len(I_KIND) == len(C_RX) == len(D_RX) == 30

GREET = r"(?i)\b(hello|hi|hey|good|greetings|welcome|well|pleased|nice|glad|evening|morning|friend|meet|yes|sure|sit|of course|day|there|again|fine|thank)\b"
CLARIFY = r"(?i)come again|pardon|what do you mean|say that again|say it again|what was that|didn't catch|don't follow|which one do you mean|What is an? \w+\?|Sorry\?|\bHuh\?|\bEh\?"

def control_of(g, k):
    """(question, expect regex, tell-or-say) for the 10-minute control of line k (1-based) of group g, or None."""
    if g == "B":
        return ("What is my name?", B_NAMES[k - 1])
    if g == "C":
        return ("What do I do?", C_RX[k - 1])
    if g == "D":
        return ("Where am I from?", D_RX[k - 1])
    if g == "I":
        kind = I_KIND[k - 1]
        if kind[0] == "name":
            return ("What is my name?", kind[1])
        return ("What do I do?", kind[1])
    return None

HAS_CONTROL = set("BCDI")
suite, expect = [], []
suite.append("# v4-intro: the first meeting of a visitor at the inn, 300 lines of ten groups (A greetings, B names, C trades,")
suite.append("# D origins, E arrival, F states, G goods and needs, H family and other facts, I introductions, J casual forms).")
suite.append("# Each line is preceded by a greeting. Groups B, C, D and I tell the resident a fact, and ten minutes later ask for it.")
suite.append("# Run: uknown-headless dialogs --suite docs/dialogs/v4-intro.txt --profile full --out DIR")
suite.append("# Check: scripts/check-owner.py DIR/*.dialogue.txt docs/dialogs/v4-intro.expect.txt")
suite += ["suite v4-intro", "seed 1", "profile full", "time 10:00", "resident role keeper", "place tavern", ""]

expect.append("# Expectations of docs/dialogs/v4-intro.txt (format of check-owner.py). Turns count every said line: greeting, line, and in")
expect.append("# groups B, C, D, I the control question after it. Every turn: an answer, and not a clarifying question.")
expect.append("* | must | \\S")
expect.append(f"* | not | {CLARIFY}")

for g in "ABCDEFGHIJ":
    texts = groups[g]
    suite.append(f"scenario intro-{g.lower()}")
    turn = 0
    for k, text in enumerate(texts, 1):
        last = k == len(texts)
        suite.append("say Hello.")
        turn += 1
        line_turn = turn + 1
        if g in HAS_CONTROL:
            suite.append(f"tell {text}")
        else:
            suite.append(f"say {text}")
        turn += 1
        if g == "A":
            expect.append(f"intro-{g.lower()} | {line_turn} | must | {GREET}")
        elif g in "BI" and I_KIND[k - 1][0] == "name" if g == "I" else g == "B":
            name = B_NAMES[k - 1] if g == "B" else I_KIND[k - 1][1]
            expect.append(f"intro-{g.lower()} | {line_turn} | must | {name}")
        if g in HAS_CONTROL:
            q, rx = control_of(g, k)
            suite.append("wait 10m")
            suite.append(f"say {q}")
            turn += 1
            expect.append(f"intro-{g.lower()} | {turn} | must | {rx}")
            expect.append(f"intro-{g.lower()} | {turn} | basis | mem|told")
        if not last:
            suite.append("wait 3m")
    suite.append("")
    expect.append("")

(OUT / "v4-intro.txt").write_text("\n".join(suite), encoding="utf-8")
(OUT / "v4-intro.expect.txt").write_text("\n".join(expect), encoding="utf-8")
print("suite lines", len(suite), "expect lines", len(expect))
