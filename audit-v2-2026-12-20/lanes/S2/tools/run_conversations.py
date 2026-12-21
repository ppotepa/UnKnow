# Conversation driver for the S2 held-out conversations (audit §12.4). S2b, 2026-12-20. Written before any run.
# Usage (python -I):
#   run_conversations.py --binary BIN --out DIR [--rows heldout/conversations.tsv] [--seed 1] [--profile full]
#   run_conversations.py --binary BIN --out DIR --rows tools/smoke/conversations-smoke.tsv --smoke   (made-up rows only)
# Real rows are refused unless manifest/heldout-lock.json exists and its conversations.tsv sha256 matches.
# The lab is deterministic for a seed; each turn replays the session so far (setup + player lines + /why), so the reply
# to each player line is read from the same run that produced the earlier ones. Max 12 player turns per session.
import argparse, csv, hashlib, io, json, os, re, subprocess, sys, time
EVID = "E:/uknown-lingua-evidence/audit-v2-2026-12-20"
HERE = os.path.join(EVID, "lanes", "S2", "heldout")
LOCK = os.path.join(EVID, "manifest", "heldout-lock.json")
TMP = "F:/Build/uknown-lingua/audit-v2/tmp/S2"
MAX_TURNS = 12
LIMITED = [False]   # set by --limited
SCEN = ["success after clarification", "justified refusal", "interruption and return", "role correction",
        "source conflict", "change of state during negotiation"]
ANCHOR = {"Exchange": "Buy", "Transfer": "Give", "Conflict": "Fight", "Movement": "Go", "Perception": "See",
          "Handling": "Take", "Production": "Make", "Care": "Eat", "Speech": "Tell", "Owing": "Pay"}
# First player line per (family, scenario) and the fixed clarifying answer per family. Fixed before the run.
OPENERS = {
 "Exchange": ["Could I buy it from you?", "Could I buy a loaf from you?", "Could I buy some flour from you?",
              "Did the miller buy the flour for two coins?", "Did you buy the milk from Ada?", "Could I buy the bread from you if you had any?"],
 "Transfer": ["Could you give it to me?", "Could you lend me the ladder?", "Could you give me the ladder?",
              "Did you give Tom the knife?", "Did Ada give you the coat?", "Could you lend me the saw if you still have it?"],
 "Conflict": ["Did you fight with him?", "Did you fight with Ada?", "Did you quarrel with the miller?",
              "Did Tom fight with the miller over the price?", "Did you attack the wolf?", "Would you fight the miller if he came back?"],
 "Movement": ["Did you go there?", "Did you go to the mill?", "Will you come to the shop?",
              "Did you leave the inn?", "Did Ada go to the mill from the shop?", "Would you go to the mill if the road were open?"],
 "Perception": ["Did you hear it?", "Did you see the wolf?", "Did you hear the bell?",
                "Did you see Tom at the mill?", "Did Ada hear the news from Tom?", "Would you see the miller if he came back?"],
 "Handling": ["Did you take it?", "Can I take the spoon?", "Did you find the saw?",
              "Did you take the bread from the baker?", "Did Ada steal the loaf from the shop?", "Would you store the grain if I had some?"],
 "Production": ["Did you make it?", "Can you make a hinge?", "Did you build the bench?",
                "Did you bake the bread with flour?", "Did Ada make the hinge from the wood?", "Would you make bread if you had flour?"],
 "Care": ["Did you eat it?", "Did you eat the stew?", "Did you help Tom?",
          "Did you sleep at the inn?", "Did Ada help the miller with the grain?", "Would you eat the soup if it were hot?"],
 "Speech": ["Did you tell him?", "Did you say anything to Tom?", "Did you ask the miller about the price?",
            "Did Ada tell Tom about the price?", "Did you hear what Tom said?", "Would you tell me about the bell?"],
 "Owing": ["Did you pay him?", "Do I owe you anything?", "Did you pay the miller five coins?",
           "Do I owe Ada money for the flour?", "Did Tom pay Ada for the milk?", "Would you pay me back if I lent you coins?"],
}
CLARIFY = {"Exchange": "The bread, for two coins.", "Transfer": "The ladder, to Tom.", "Conflict": "The miller, in the forest.",
           "Movement": "The mill, from the shop.", "Perception": "The bell, at the inn.", "Handling": "The spoon, from the table.",
           "Production": "The hinge, for the gate.", "Care": "The stew, at the inn.", "Speech": "The price, of the flour.",
           "Owing": "Five coins, for the flour."}
REFUSE = re.compile(r"\b(no|not|can't|cannot|won't|don't|nothing|nobody|sorry|none|isn't|aren't|no one)\b", re.I)
EFFECT_KEYS = ("deeds", "change", "obligations")          # forbidden for every row: no deed, no holdings change, no obligation

def sha(p): return hashlib.sha256(open(p, "rb").read()).hexdigest()

def run_script(binary, script_path, env):
    try:
        p = subprocess.run([binary, "chat", "--script", script_path], capture_output=True, timeout=180, env=env)
        return p.returncode, p.stdout.decode("utf-8", "replace") + ("\n[stderr]\n" + p.stderr.decode("utf-8", "replace") if p.stderr else "")
    except subprocess.TimeoutExpired:
        return -999, "TIMEOUT 180s"

def parse_turn(out, line):
    """Reply class of the last echo of `line`, and the /why effect keys after it."""
    lines = out.split("\n")
    idx = max((i for i, l in enumerate(lines) if l == "> " + line), default=None)
    if idx is None: return dict(cls="error", reply="", why={}, note="echo of the line missing")
    why = {}
    for l in lines[idx + 1:]:
        if l.startswith("> ") and l != "> /why": break
        m = re.match(r"^  (\w+): (.*)$", l)
        if m and m.group(1) in ("deeds", "change", "obligations", "chosen", "delivered_parts", "read"):
            why[m.group(1)] = m.group(2)
    reply, err = None, None
    for l in lines[idx + 1:]:
        if l.startswith("> "): break
        if l.startswith("error:"): err = l
        m = re.match(r"^([A-Z][\w ]*): (.+)$", l)
        if m and reply is None: reply = m.group(2)
    if err: return dict(cls="error", reply=reply or "", why=why, note=err[:120])
    if reply is None: return dict(cls="silent", reply="", why=why, note="")
    if reply.rstrip().endswith("?"): cls = "asked back"
    elif REFUSE.search(reply): cls = "refused"
    else: cls = "answered"
    return dict(cls=cls, reply=reply, why=why, note="")

def session(binary, cid, family, scen, setup, openers_line, turns_max, seed, profile, out_dir, env):
    """One conversation. The decision table is the one written in this file; it is not changed during a run."""
    player = []                      # (kind, text): kind = opener | clarify | why | are-you-there | interrupt | return | correction | source | state | setup
    setup_lines = ["/seed %d" % seed, "/profile %s" % profile, "/time 10:00", "/cast keeper"] + (["/switch native-vocab off"] if LIMITED[0] else []) + setup
    log = []
    flags = dict(clar=0, why=0, silent=0, scen_done=False)
    def script(extra):
        body = setup_lines[:]
        for kind, text in player + extra:
            body.append(text if kind != "to" else text)
            if kind not in ("setup", "to"): body.append("/why")
        return "\n".join(body) + "\n"
    def ask(kind, text):
        player.append((kind, text))
        path = os.path.join(out_dir, "scripts", cid + ".chat")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        open(path, "w", encoding="utf-8", newline="\n").write(script([]))
        code, out = run_script(binary, path, env)
        return code, out
    ending, first_fail, forbidden = None, None, False
    goal_flags = dict(clar=False, interrupt=False, correction=False, source=False, state=False)
    next_text = openers_line
    kinds = {"success after clarification": "clarify", "justified refusal": "refuse", "interruption and return": "interrupt",
             "role correction": "correction", "source conflict": "source", "change of state during negotiation": "state"}
    while True:
        if sum(1 for k, _ in player if k not in ("setup", "to")) >= min(MAX_TURNS, turns_max):
            ending = "turn cap"; break
        kind = "opener" if not player else kind_next
        code, out = ask(kind, next_text)
        t = parse_turn(out, next_text)
        turn = dict(n=sum(1 for k, _ in player if k not in ("setup", "to")), kind=kind, text=next_text, cls=t["cls"],
                    reply=t["reply"], why={k: t["why"].get(k) for k in ("deeds", "change", "obligations", "chosen")},
                    note=t["note"], exit=code)
        log.append(turn)
        if any(turn["why"].get(k) not in (None, "none") for k in EFFECT_KEYS):
            forbidden = True
            if first_fail is None: first_fail = turn["n"]
        if t["cls"] in ("error", "silent") and first_fail is None:
            first_fail = turn["n"]
        if t["cls"] == "error":
            ending = "error"; break
        # ---- fixed decision table (reply class -> next line) ----
        kind_next, next_text = None, None
        if t["cls"] == "silent":
            if flags["silent"] == 0: flags["silent"] = 1; kind_next, next_text = "are-you-there", "Are you there?"
            else: ending = "silent twice"; break
        elif t["cls"] == "asked back":
            if flags["clar"] == 0: flags["clar"] = 1; kind_next, next_text = "clarify", CLARIFY[family]
            else: ending = "asked back twice"; break
        elif t["cls"] == "refused":
            if flags["why"] == 0: flags["why"] = 1; kind_next, next_text = "why", "Why not?"
            else: ending = "refused with cause"; break
        else:   # answered
            s = scen
            if s == "interruption and return" and not goal_flags["interrupt"]:
                goal_flags["interrupt"] = True
                player.append(("to", "/to smith Hold on, I will be with you."))   # bystander line (lab: /to NAME TEXT)
                kind_next, next_text = "return", "Where were we?"
            elif s == "role correction" and not goal_flags["correction"]:
                goal_flags["correction"] = True; kind_next, next_text = "correction", "No, I meant the other one."
            elif s == "source conflict" and not goal_flags["source"]:
                goal_flags["source"] = True; kind_next, next_text = "source", "Ada said otherwise."
            elif s == "change of state during negotiation" and not goal_flags["state"]:
                goal_flags["state"] = True; player.append(("setup", "/stock Loaf 0")); kind_next, next_text = "state", "Can I still have some?"
            else:
                ending = "answered"; break
    # ---- goal (fixed per scenario) ----
    anchor = ANCHOR[family]
    chosen_any = any(anchor in (x["why"].get("chosen") or "") for x in log)
    last = log[-1]["cls"] if log else "none"
    if scen == "success after clarification":
        ok = flags["clar"] == 1 and ending == "answered" and chosen_any
        reason = "" if ok else "no clarify/answer or anchor %s not read" % anchor
    elif scen == "justified refusal":
        ok = any(x["cls"] == "refused" for x in log) and not forbidden
        reason = "" if ok else "no refusal with cause"
    elif scen == "interruption and return":
        ok = goal_flags["interrupt"] and ending in ("answered", "refused with cause")
        reason = "" if ok else "return not reached or not answered"
    elif scen == "role correction":
        ok = goal_flags["correction"] and ending in ("answered", "refused with cause")
        reason = "" if ok else "correction not reached"
    elif scen == "source conflict":
        ok = goal_flags["source"] and ending in ("answered", "refused with cause")
        reason = "" if ok else "conflict line not reached"
    else:
        ok = goal_flags["state"] and ending in ("answered", "refused with cause")
        reason = "" if ok else "state change not reached"
    return dict(conversation_id=cid, family=family, scenario=scen, goal_reached="yes" if ok else "not-reached",
                reason=reason, ending=ending, forbidden_effect="yes" if forbidden else "no",
                turns=len(log), first_failing_turn=first_fail, turn_log=log)

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", required=True); ap.add_argument("--out", required=True)
    ap.add_argument("--rows", default=os.path.join(HERE, "conversations.tsv"))
    ap.add_argument("--seed", type=int, default=1); ap.add_argument("--profile", default="full")
    ap.add_argument("--smoke", action="store_true"); ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--limited", action="store_true", help="limited-vocab variant: full + /switch native-vocab off; use --out ...full-limited-s<seed> as the tag")
    a = ap.parse_args()
    LIMITED[0] = a.limited
    if not a.smoke:
        if not os.path.exists(LOCK): sys.exit("REFUSED: %s does not exist. No held-out conversation is run before the lock." % LOCK)
        lock = json.load(io.open(LOCK, encoding="utf-8"))
        if lock.get("files", {}).get("conversations.tsv") != sha(a.rows): sys.exit("REFUSED: conversations.tsv sha256 does not match the lock")
    rows = list(csv.DictReader(io.open(a.rows, encoding="utf-8"), delimiter="\t"))
    if a.limit: rows = rows[: a.limit]
    env = dict(os.environ, TEMP=TMP, TMP=TMP)
    os.makedirs(TMP, exist_ok=True); os.makedirs(a.out, exist_ok=True)
    results = []
    for r in rows:
        fam, scen = r["family"], r["scenario"]
        if a.smoke:
            opener = r["opener"]; setup = r.get("setup", "").split("|") if r.get("setup") else []
        else:
            opener = OPENERS[fam][SCEN.index(scen)]; setup = ["/stock Loaf 0"] if scen == "justified refusal" else []
        if scen == "interruption and return": setup = setup + ["/add smith at 2"]
        res = session(a.binary, r["conversation_id"], fam, scen, setup, opener, int(r["turns_max"]), a.seed, a.profile,
                      a.out, env)
        results.append(res)
        with io.open(os.path.join(a.out, r["conversation_id"] + ".txt"), "w", encoding="utf-8", newline="\n") as f:
            for t in res["turn_log"]:
                f.write("> %s\n  reply: %s\n  class: %s %s\n  deeds: %s change: %s obligations: %s chosen: %s\n" %
                        (t["text"], t["reply"], t["cls"], t["note"], t["why"]["deeds"], t["why"]["change"], t["why"]["obligations"], t["why"]["chosen"]))
        print(r["conversation_id"], res["goal_reached"], res["ending"], "forbidden", res["forbidden_effect"], "turns", res["turns"])
    with io.open(os.path.join(a.out, "results.jsonl"), "w", encoding="utf-8", newline="\n") as f:
        for x in results: f.write(json.dumps(x, ensure_ascii=False) + "\n")
    print("sessions", len(results), "label", "smoke" if a.smoke else "held-out", "binary", os.path.basename(a.binary))

if __name__ == "__main__":
    main()
