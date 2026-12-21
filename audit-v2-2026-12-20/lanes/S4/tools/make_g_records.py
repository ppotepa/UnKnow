"""Turns measurements that exist as reports/logs into records under lanes/S4/results/ (lead, 2026-12-20).
Writes: S4-G1.jsonl (exam), S4-G4.jsonl (extensions), S4-G2.jsonl (operation), S4-G3-heldout.jsonl (S2b held-out v1 scores, full seed 1), S4-G67.jsonl (S3 A5 pairs and Overmind variants).
Every record: provenance, binary sha256, trace file (EVID-relative) with its sha256 computed here. No status is invented: each line cites the report/log it comes from.
python -I -B make_g_records.py"""
import hashlib, json, re, csv
from pathlib import Path
EVID = Path("E:/uknown-lingua-evidence/audit-v2-2026-12-20"); L = EVID / "lanes"; OUT = L / "S4" / "results"
REF = "0a05dc6cece669b47f00b49f2a85284f0152fd6d2ee895c259e0e64dc054483f"
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def rel(p): return Path(p).resolve().as_posix().replace(EVID.resolve().as_posix() + "/", "")
def rec(id_, status, cause, reason, trace, binary, bname, prov="reproduced", profile="full", seed=1, **kw):
    t = EVID / trace if not Path(trace).is_absolute() else Path(trace)
    assert t.exists() and t.stat().st_size > 0, trace
    r = dict(id=id_, profile=profile, seed=seed, binary=binary, binary_name=bname, status=status, cause=cause or "", reason=reason, critical_errors=kw.pop("critical_errors", 0), trace=rel(t), sha256=sha(t), provenance=prov)
    r.update(kw); return r
def write(name, rows):
    (OUT / name).write_text("".join(json.dumps(r, ensure_ascii=False) + "\n" for r in rows), encoding="utf-8"); print(name, len(rows))
S4L = "lanes/S4/logs/"
# ---------------- G1: the exam ----------------
CHK = sha("F:/ukaudit/pristine/scripts/check-talk.py"); CN = "scripts/check-talk.py at 39e1cff (the exam under test; no engine involved)"
g1 = lambda *a, **k: rec(*a, binary=CHK, bname=CN, gate="G1", counts_for_ref="exam record: measures the checker, not a game binary", **k)
G1 = [
 g1("MUT-effect-keys", "PASS", "", "A1 row 8: mutations of the effect and trace keys (change, counterpart, obligations, deeds, choice_schema: removed, duplicated, `unobserved` in three spellings, empty, blank) on all 61 turns of the 38 exchange cases with a fake engine: 1952/1952 detected, 244/244 choice_schema", S4L + "a1-mut-trace-head-1.log"),
 g1("MUT-probe8-head", "PASS", "", "A1 row 5: kit/probe8.py on HEAD: mutations 244 detected 244 missed []; the pre-fix checker (b27b5ba^) detected 240/244 and missed the w18a silent-turn effect keys plus x13, x14, w08 t2, w09 t2 (a1-probe8-prefix-1): the repair is real and measured", S4L + "a1-probe8-head-1.log"),
 g1("MUT-graph-named", "PASS", "", "A1 row 7: relation oracle, mutations that change an element the spec names: 73/73 rejected, baselines accepted 9/9", S4L + "a1-mut-graphs-2.log"),
 g1("MUT-graph-unnamed", "FAIL", "engine", "A1 row 7 / F4: mutations of something the spec does not name were accepted 57/66 (negation flips 8/8, tense 12/12, dropped roles the spec omits 11/15, act 6/6, header source 9/9): the oracle is blind to what a spec leaves out", S4L + "a1-mut-graphs-2.log", critical_errors=57),
 g1("MUT-directive-typo", "FAIL", "engine", "A1 row 10 / F6: a misspelled directive kind (`# mclx`, `# expekt`, two spaces) is silently dropped: 344 or 348 of 354 checks remain and no error is raised; an exam fixture typo removes a check without a sound", S4L + "a1-mut-trace-head-1.log", critical_errors=1),
 g1("MUT-names-trailer", "FAIL", "engine", "A1 row 13 / F7: 816 MCL strings read by the independent reader and the oracle `parse_mcl`: 6 real disagreements, all the same: a message with the `| names ...` trailer is read as malformed by the oracle (returns None)", S4L + "a1-mclcmp-3.log", critical_errors=1),
 g1("MUT-deeds-case", "PARTIAL", "engine", "A1 row 9 / F5: `deeds` accepts `None` and `NONE` (122 of 244) because the fixture pattern `^none$` is case-insensitive; change, counterpart, obligations detect wrong case", S4L + "a1-mut-trace-head-1.log"),
 g1("MPC-relations", "PASS", "", "A1 row 14: positive controls: correct graphs for w05, w08, w09, x12, x13, x14, x15, w10 accepted 8/8 by the relation and projection checks", S4L + "a1-posctl-2.log"),
 g1("MPC-legal-alternatives", "FAIL", "engine", "A1 row 15 / F8: three legal graphs for w09 are rejected (one node shared by holder and buyer, an extra `time` role on Buy, `Ev Want` where the regex permits it but the projection does not): false rejects exist", S4L + "a1-posctl-2.log", critical_errors=0),
 g1("T24a", "PASS", "", "T24a first move changed, last kept: difference detected at move 1 on the release ref (and on dev-smoke)", S4L + "t24-rel-1-1.log"),
 g1("T24b", "PASS", "", "T24b trace removed: kit comparator reports `T24b missing trace reference`; adapter reports no chosen graph and writes no meaning", S4L + "t24-rel-1-1.log"),
 g1("T24c", "PARTIAL", "no-observable", "T24c limit exceeded (10 questions, limit 8): no execution (deeds/change/obligations none) but no explicit truncation marker in /why: 8 of 10 moves kept silently, `turns: several`; the exam detects the absence, the engine lacks the marker (G12)", S4L + "t24-rel-1-1.log"),
 g1("T24-determinism", "PASS", "", "the T24 probe script run twice on the release ref: transcripts byte-identical (sha256 e1386351a8f0a820...)", S4L + "t24-rel-2-1.log"),
]
for r in G1: r["profile"] = "full"
write("S4-G1.jsonl", G1)
# ---------------- G4: extensions ----------------
DBG = sha("F:/Build/uknown-lingua/audit-v2/S4/target/debug/uknown-headless.exe"); DN = "S4 debug build (rebuilt after every apply and revert; digests in repro/work/digest.*.txt); counts as the extension test build"
W = "lanes/S4/repro/work/"
def g4(i, st, ca, why, tr, **k): return rec(i, st, ca, why, W + tr, DBG, DN, gate="G4", counts_for_ref="extension copy build (debug) is by design not the release ref", **k)
G4 = [
 g4("EXT-1", "PASS", "", "ext1 words.txt synonym `v purchase (purchased) = buy`: before 'What?', after 'You need a coin.'; negative 'acquire' unchanged; reproduced by S4 (AGREE with S1)", "ext1_before.ext1.txt"),
 g4("EXT-1-revert", "PASS", "", "after revert /digest world c4ec30862ba436f0 town abfae08a6b5b6ee0 = pristine debug", "digest.ext1.reverted.txt"),
 g4("EXT-2", "FAIL", "engine", "ext2 profession ropemaker + make_rope: the data answers 'A ropemaker makes a rope.' but a resident of the profession cannot exist without code (TRADES list, crates/world/src/social.rs:45-48, S1); S4 reproduced the data half", "ext2_probe.ext2.txt"),
 g4("EXT-2-revert", "PASS", "", "digest after revert equal to pristine debug", "digest.ext2.reverted.txt"),
 g4("EXT-3", "PARTIAL", "engine", "ext3 second sense `cut = cut_cloth`: no change on the 'what do I need' and 'cut cloth' routes (reproduced by S4; cause: `Cut` is code-held, `in_code legend`, game.txt:329; a data legend entry fails the build 'legend Cut is written twice'); S1 reports an effect only on the 'who cuts cloth' route (not reproduced by S4)", "ext3_probe.ext3.txt"),
 g4("EXT-3-revert", "PASS", "", "digest after revert equal", "digest.ext3.reverted.txt"),
 rec("EXT-4", "FAIL", "engine", "section 5 extension 4, syntax/preposition attachment variant for a known family: S2a `attach Buy on money price` in families.txt (patches ext4-attachment-with-money, ext4b-attach-buy-on-money): no change, output identical to pristine (data only). `families::role_of` is consulted only for `for`/`alongside` with a person (analyze.rs:744) and `against` (analyze.rs:775); `on` falls to `_ => c.place` (analyze.rs:809) and `with` bypasses role_of (803-809): a new row is dead data. The first Rust edit would be calling role_of in the `_` arm; S2a did NOT run that edit, so no PARTIAL. S4 re-ran the data-only half (patch ext4b on its own copy, rebuild): the `on` sentence and the `for` control give output byte-identical to the pristine debug build", W + "ext4_on.ext4.txt", DBG, DN, prov="reproduced", gate="G4", counts_for_ref="extension copy build (debug) is by design not the release ref"),
 rec("EXT-4-revert", "PASS", "", "after reverting the attachment patch and rebuilding, /digest world c4ec30862ba436f0 town abfae08a6b5b6ee0 = pristine debug (S4 re-run; S2a RESULTS.tsv also says equal)", W + "digest.ext4.reverted.txt", DBG, DN, prov="reproduced", gate="G4", counts_for_ref="extension copy build"),
 rec("ID-STABILITY", "PASS", "", "stability check of section 5 last paragraph (not an extension): swapping the `bake` and `mill_grain` blocks gives the same world and town digest, tick and replies; one session, 4 turns, one seed (S1 claim reproduced by S4). Informational: assigned to no gate (it supports G5 metadata independence of order but has no pass condition of its own)", W + "digest.id-order-swap.txt", DBG, DN, gate="NONE", counts_for_ref="extension copy build (debug)"),
 g4("EXT-5", "FAIL", "engine", "ext5 alternative recipe `bake rolls`: answers and execution unchanged because the recipe comes from the closed `Recipe` enum (crates/town/src/ledger.rs:31-92); reproduced by S4", "ext5_exec.ext5.txt"),
 g4("EXT-5-revert", "PASS", "", "digest after revert equal", "digest.ext5.reverted.txt"),
 g4("EXT-6", "PARTIAL", "engine", "ext6 bake material flour -> wheat: 'What do I need to bake?' unchanged (comes from Recipe::Bake), reproduced by S4; S1 reports the origin answer follows a change of mill_grain to oats (not reproduced by S4)", "digest.ext6.txt"),
 g4("EXT-6-revert", "PASS", "", "digest after revert equal", "digest.ext6.reverted.txt"),
]
write("S4-G4.jsonl", G4)
# ---------------- G2: operation ----------------
G2 = [
 rec("OP-tests", "FAIL", "engine", "manifest/p0-results.md: `cargo test --workspace --no-fail-fast` on 39e1cff: 3429 passed, 8 failed, 67 ignored. S1 RED-TESTS.md: 3 news pins lag decision 296 (not a defect), the told-theft amount lost in wording is a real defect, the said-corpus pin and 3 worldgraph goldens are stale pins. The project gate is not green on this SHA.", "manifest/p0-results.md", REF, "audit P0 observation (lead): cargo test, log logs/p0-test-1.log", prov="historical", gate="G2"),
 rec("OP-replay", "PASS", "", "deterministic replay: (1) the T24 probe session run twice on the release ref: byte-identical transcripts; (2) S4 gate reproduction at seeds 4 and 5: held-out readings equal seed 1 on 594/594, S1/S2/S3 decisive cases same; (3) S3 campaign: 25/25 repeat copies identical (not re-read by S4)", S4L + "t24-rel-2-1.log", REF, "uknown-headless ref release 0a05dc6c", gate="G2"),
 rec("OP-client", "PARTIAL", "harness", "a checked conversation in the target client: S1 and S3 client probe runs (S3 runs/client/client-full-s1..3.json) quit before a conversation judgement; the client was started and probed (state, focus) but no conversation was completed and judged", "lanes/S3/runs/client/client-full-s1.json", REF, "uknown release client (ref build)", prov="reproduced", gate="G2"),
]
write("S4-G2.jsonl", G2)
# ---------------- G3: held-out (S2b v1 full seed 1) ----------------
S2 = L / "S2"; res = S2 / "observations-raw/heldout/final/v1/full-s1/results.jsonl"
defects = {r["id"] for r in csv.DictReader(open(S2 / "heldout/expectation-defects.tsv", encoding="utf-8"), delimiter="\t") if r["set"] == "held-out"}
rows = []
for l in open(res, encoding="utf-8"):
    r = json.loads(l); tr = Path(str(r["trace"]).replace("\\", "/")); st, cause, why = r["status"], r.get("cause_code"), r.get("reason", "")
    if st == "PASS-NAMED": st, cause, why = "PARTIAL", "no-observable", "named roles correct (PASS-NAMED): roles the sentence does not name are not scored; never counted as a full-role PASS. " + why
    elif st == "FAIL" and cause == "no-observable":
        txt = tr.read_text(encoding="utf-8", errors="replace"); m = re.findall(r"^\s+unknown: (.*)$", txt, re.M); unk = (m[-1].strip() if m else "none")
        cause = "data-gap" if unk not in ("none", "") else "engine"; why = "no MCL reading printed (unread; unknown words: %s). %s" % (unk, why)
    elif st == "UNVERIFIED" and not cause: cause = "harness"
    elif st == "PARTIAL" and not cause: cause = "no-observable"
    elif st == "FAIL" and cause not in ("engine", "data-gap"): cause = "engine"
    out = dict(id=r["id"], profile="full", seed=1, binary=REF, binary_name="uknown-headless ref release 0a05dc6c", status=st, cause=cause or "", reason=("S2b v1 scorer, first failing check %s: " % r.get("first_cause") + why)[:400], critical_errors=0,
               trace=rel(tr), sha256=r["sha256"], provenance="reproduced", gate="G3", set="heldout", family=r["family"], operation=r["operation"], expectation_defect=r["id"] in defects)
    rows.append(out)
write("S4-G3-heldout.jsonl", rows)
# ---------------- G6 / G7: S3 A5 ----------------
BULK = "1f0c835b400a4362d1a604389bbcd3dbebaab82790684b65b7c76ae5076e7116"; BN = "uknown-headless bulk build of the S3 copy (adds /inject, /chainwatch); on the unmodified scenario its output equals the ref release byte for byte (S3 A5-summary)"
A5 = "lanes/S3/runs/A5/"; EQ = "S3 copy patch only adds /inject and /chainwatch; unmodified scenario byte-equal to ref"
def m(i, st, ca, why, tr, seed, **k): return rec(i, st, ca, why, tr, BULK, BN, seed=seed, gate=k.pop("gate"), counts_for_ref=EQ, **k)
G67 = []
for s in (1, 2, 3):
    G67 += [
     m("MIND-will-net", "PASS", "", "headless 5 days, `--will net` vs `--will rules`: state hash differs; decisions where net differs from rules: seed1 487/8764, seed2 85/8064, seed3 557/7587 (speech_motive, topic, recipient, floor, inhibit all >0 on seed 1)", A5 + "headless/will-net-s%d.out" % s, s, gate="G6", situation="will-net-headless-run"),
     m("MIND-learn", "PARTIAL", "no-observable", "`--learn off` vs bandit: state hash differs on 3 seeds; no choice shown, so influence on a choice is not read", A5 + "headless/learn-off-s%d.out" % s, s, gate="G6"),
     m("MIND-sleep-control", "PASS", "", "asleep (02:30) vs awake (14:00): 'Go away, I'm sleeping.' vs 'Hello.': positive control of the pair method; a schedule, not a mind module, so no situation is credited", A5 + "seed%d/M6-sleep.a.txt" % s, s, gate="G6"),
     m("MIND-trust-liar", "PARTIAL", "no-observable", "trusted vs known liar, told 'The keeper usually sells bread.': the later reply and /why are identical on 3 of 3; only /who differs (relation numbers set by the patch): no visible effect on the answer", "lanes/S3/runs/A5b/seed%d/M1-trusted-vs-liar.a.txt" % s, s, gate="G6"),
     m("MIND-honesty", "PARTIAL", "no-observable", "honesty 90 vs 10, 'Do you have bread?': identical replies and /why on 3 seeds: no effect in this scenario", A5 + "seed%d/M3-honesty-swap.a.txt" % s, s, gate="G6"),
     m("MIND-mask-social", "PARTIAL", "no-observable", "module Social masked: no output difference on seeds 1-2, one changed block on seed 3 (not examined)", A5 + "seed%d/M2-mask-social.a.txt" % s, s, gate="G6"),
     m("MIND-need", "PARTIAL", "no-observable", "hunger 10 vs 90: reply identical, only the attention number in /why choice moves (42 vs 40): an observer-level difference, not a choice", A5 + "seed%d/M4-need.a.txt" % s, s, gate="G6"),
     m("MIND-say-whisper", "PARTIAL", "no-observable", "say vs whisper with bystanders: replies, /mem and /memory identical; no command shows who heard", "lanes/S3/runs/A5b/seed%d/M5-say-vs-whisper.a.txt" % s, s, gate="G6"),
    ]
    O = lambda n: A5 + "seed%d/%s.a.txt" % (s, n)
    G67 += [
     m("OV-A-poscontrol", "PASS", "", "positive control: stores lowered to 0: the leader sees Food 0 next morning and posts a Bring task, 3 of 3 seeds: the real channel Sim stores -> board notice -> picture -> task works (not from a typed line)", O("OA-pos-store-notice"), s, gate="G7", situation="stores-notice-control"),
     m("OV-A-hidden", "PARTIAL", "no-observable", "one resident hunger 95, stores full: no leader difference on 3 of 3 seeds (hunger share <20%: the shortage is invisible to the leader by design)", O("OA-hidden-shortage"), s, gate="G7"),
     m("OV-B", "FAIL", "engine", "shortage plus a typed message to the resident: the leader's picture/board shows no difference on 3 seeds, only later chatter words differ (randomness shift): the edge typed line -> leader is broken (no code path), while OV-A-poscontrol shows the lowered store DOES reach the leader", O("OB-message"), s, gate="G7", situation="typed-message-shortage", causal=False),
     m("OV-C", "PASS", "", "stores lowered then restored: task absent vs present on 3 seeds: the stores notice is the only live channel (not from a typed line)", O("OC-route-cut"), s, gate="G7", situation="stores-route-cut-control"),
     m("OV-D", "PARTIAL", "no-observable", "false typed message, no shortage: no leader difference; uninformative as a negative control because the typed edge itself is broken (OV-B)", O("OD-false-message"), s, gate="G7"),
     m("OV-F", "PARTIAL", "no-observable", "newer contrary Report [injected]: the picture takes the injection on day 0, the next morning the board's full-stores notice replaces it: downstream half only", O("OF-newer-contrary"), s, gate="G7"),
     m("OV-G", "PARTIAL", "no-observable", "store refilled: task state differs (4 chainwatch blocks, 3 seeds); lapse detail not read", O("OG-store-refilled"), s, gate="G7"),
     m("OV-H-N1", "PASS", "", "negative control: `/leader none`: the chain is absent (no picture, no tasks): module off works", O("OH-leader-off"), s, gate="G7", negative_control=True),
    ]
for s in (1, 2):
    G67.append(m("MIND-restore", "PASS", "", "restoration after save (headless): `--save-at 2:12:00` then `--resume --days 5` gives the unbroken run's final state hash (seed1 9422027c7a5c344b, seed2 4942e2680061d0e7)", A5 + "headless/full-s%d.out" % s, s, gate="G6"))
G67.append(m("OV-E", "UNVERIFIED", "harness", "two tellers vs one: the second teller's `/knows ... from` was refused (the second teller was the cast itself) on seed 1; not staged", "lanes/S3/runs/A5b/seed1/OE-two-tellers.a.txt", 1, gate="G7"))
write("S4-G67.jsonl", G67)

# ---------------- S3 final files: OV-path (G7), G6 isolation tests (supporting) ----------------
OV = []
for l in open(L / "S3/results/OV-path.jsonl", encoding="utf-8"):
    r = json.loads(l); pos = "-pos-" in r["id"]; tr = "lanes/S3/" + r["trace"]; s_ = r["seed"]
    if pos:
        OV.append(m("OV-path-pos", "PARTIAL", "engine", "lowered store (/inject lower 9999): %d Food tasks posted of %d tasks in 8 days, %d volunteered, %d Done, answers accept/refuse %d/%d; no goods in the errands (`goods: None`) so the store stays 0->0 and the leader reposts: a causal path from town state through the leader and board to residents' acts with an INCOMPLETE effect (no return to the cause). Not from a typed line (design/LEADER-EDGE.md)" % (r["food_tasks"], r["tasks"], r["volunteered"], r["done"], r["accepted"], r["refused"]), tr, s_, gate="G7", situation="lowered-store-to-task-run", causal=True, effect_and_return=False))
    else:
        OV.append(m("OV-path-neg-N2", "PASS", "", "negative control, store unchanged (%s): 0 Food tasks (it posts Safety Guard tasks from Quiet/Quarrel notices, so 'nothing' holds only for Food); stores %s" % (r["stores_first_last"][0], "/".join(r["stores_first_last"])), tr, s_, gate="G7", negative_control=True))
write("S4-OVpath.jsonl", OV)
gi = [json.loads(l) for l in open(L / "S3/results/G6-isolation.jsonl", encoding="utf-8")]
ok = sum(1 for r in gi if r["status"] == "PASS")
write("S4-G6-isolation.jsonl", [rec("G6-isolation-tests", "PASS" if ok == len(gi) else "PARTIAL", "" if ok == len(gi) else "engine", "S3 G6-isolation.jsonl: %d of %d existing cargo unit tests about knowledge isolation pass (a private story stays with its audience, a whisper keeps nothing for others, ...); supporting only, they are not chat-lab measurements of isolation" % (ok, len(gi)), "lanes/S3/" + gi[0]["trace"], BULK, "S3 copy debug test build of town", gate="NONE", counts_for_ref="supporting cargo tests on the S3 copy")])

# ---------------- G9: migration completion (legacy route counts) ----------------
G9 = [
 rec("MIG-legacy-probes", "FAIL", "engine", "S2a probes of the ref build (full profile, seed 1): reader label legacy on 357 of 492 probes = 72.6% (turn or composition 135; the labels `family` and `unobserved` never occur); the condition is zero production calls of the old route", "lanes/S2/diff-e9795c0-vs-ref.md", REF, "uknown-headless ref release 0a05dc6c", prov="historical", gate="G9", critical_errors=0),
 rec("MIG-legacy-campaign", "FAIL", "engine", "S3 campaign through S2's traffic analysis: 9251 recorded player turns of 1000 sessions: reader label legacy 7848 = 84.83% (turn 762, composition 21, unobserved 620); share of the campaign mix, not of the real player population", "lanes/S2/traffic-lingua.md", REF, "uknown-headless ref release 0a05dc6c", prov="historical", gate="G9"),
 rec("MIG-block-in-copy", "PARTIAL", "no-observable", "works-after-blocking in a copy: not measured. S2a ablations (ablations-final.md, 95 cases): `/families all=legacy` left the reader labels unchanged (0 of 95) and changed the replies of 10 cases (answer modes, not the reader, carry it); `turns` and `peel` switches are not read on the reading path (0 of 95 changed). This does not show that the old route is dead, and no copy with the old route blocked was built", "lanes/S2/ablations-final.md", REF, "uknown-headless ref release 0a05dc6c", prov="historical", gate="G9"),
 rec("MIG-reachability-review", "UNVERIFIED", "no-observable", "review of whether production code still reaches the old route: no lane made it; the legacy labels above show it is reached", "lanes/S2/ablations-final.md", REF, "uknown-headless ref release 0a05dc6c", prov="inferred", gate="G9"),
]
write("S4-G9.jsonl", G9)

# ---------------- G5: metadata, from S1's matrix (lead 2026-12-20) ----------------
import collections
rows = list(csv.DictReader(open(L / "S1/matrix/bindings.tsv", encoding="utf-8"), delimiter="\t"))
ST = ["READ", "REALIZE", "QUERY", "PLAN", "EXECUTE", "OBSERVE"]
cells = sum(1 for x in rows for k in ST if x[k] != "UNVERIFIED"); anyr = sum(1 for x in rows if any(x[k] != "UNVERIFIED" for k in ST)); allr = sum(1 for x in rows if all(x[k] != "UNVERIFIED" for k in ST))
cnt = collections.Counter(x[k] for x in rows for k in ST)
MAT = "lanes/S1/matrix/bindings.tsv"; MB = "uknown static matrix of 140 activities (S1: grep of production code against HEAD data; no engine binary)"
G5 = [
 rec("MD-classified", "PARTIAL", "harness", "S1 matrix, 140 activity rows x 6 stages: cells with a class: %d of %d (%.1f%%); rows with at least one stage classified %d/140; rows with all six stages classified %d/140. READ and REALIZE are UNVERIFIED on all 140 rows (reader and writer routes not driven), QUERY classed on 24 (all C), PLAN 98, EXECUTE 103, OBSERVE 97. Classes in the file: C = Rust matches the concept or frame by name (audit class C), D = declared, no confirmed execution (grep rule, provisional), A and B are never assigned by reading (S1 A2-REPORT: A and B need an experiment). Mapping to the audit's A/B/C/D is therefore PARTIAL: D is S1's own class. Requirement: 100%% classified" % (cells, 840, 100.0 * cells / 840, anyr, allr), MAT, REF, MB, prov="reproduced", gate="G5"),
 rec("MD-class-A-tested-types", "FAIL", "engine", "construction types with a decisive run (the S1/S4 extension experiments): word synonym `purchase`=buy (ext1) is data only = class A; profession ropemaker + make_rope: the data answers, the resident needs the code trade list (partial, counted not A); `cut` second sense (ext3), bake alternative recipe (ext5) and bake material (ext6) are class C (code-held legend entry, closed Recipe enum). Class A: 1 of 5 types tested = 20% (need >= 95%). Traffic weight of the families those types belong to (S3 manifest line shares, report only): Exchange 16.5% (A), Production 10.2% (C): class A is 61.8% of the weight of the tested families", "lanes/S4/repro/EXTENSIONS.md", REF, "S4 and S1 extension copies (see G4 records)", prov="reproduced", gate="G5", counts_for_ref="extension experiments on copies"),
 rec("MD-critical-paths", "FAIL", "engine", "critical paths of section 12.3 with a decisive run: T17 (what do I need to sell/buy: needs by recipe) fails and the route is class C (frames_q.rs recipe_of, Recipe enum); T18 (hypothetical sale basis) fails (no reading); T22 (profession versus visit) fails; T23 (metadata-only extension without a Rust branch) has no record. Critical paths shown to be class A: 0 of 4 (need all)", "lanes/S1/results/A3.jsonl", REF, "uknown-headless ref release 0a05dc6c", prov="reproduced", gate="G5"),
]
write("S4-G5.jsonl", G5)
