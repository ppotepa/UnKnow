"""Generates manifest/criteria.json (C0). Reads only kit/cases.json and kit/anchors.tsv (documents) and the part tables
next to it; writes only manifest/criteria.json. No repo script, kit script or engine is run."""
import json, sys
from pathlib import Path
here = Path(__file__).resolve().parent
sys.path.insert(0, str(here))
from gen_criteria_part1 import *
from gen_criteria_part2 import CASES, OWNER
from gen_criteria_part3 import TCASES, MUTATIONS, ADAPTER
root = here.parents[2]
cases = json.loads((root / "kit" / "cases.json").read_text(encoding="utf-8"))
anch = {}
for i, line in enumerate((root / "kit" / "anchors.tsv").read_text(encoding="utf-8").splitlines()):
    if i and line.strip():
        a, b, c = line.split("\t")
        anch[a] = (b, c)
assert [c["id"] for c in cases] and set(c["id"] for c in cases) == set(CASES), "case table mismatch"
assert set(anch) == set(TCASES), "T table mismatch"
DRV = {"C": "chat_lab", "P": "client_probe", "R": "rust_test", "N": "not_drivable", "K": "checker_only"}
out_cases = []
for c in cases:
    d, prim, prior, alts, rej, note = CASES[c["id"]]
    out_cases.append(dict(id=c["id"], kind="kit-case", input=c["input"], setup=c["setup"], owner_lane=OWNER[c["id"]],
        drive_class=DRV[d], expected_meaning=c["expect"]["meaning"], expected_fields=c["expect"],
        engine_reading_expected=prim, allowed_alternatives=alts, mutations_to_reject=rej,
        expected_cause_if_unmet=prior, prior_only=True, note=note))
out_t = []
for tid, (lane, d, prior, inputs, subs, note) in TCASES.items():
    cond, rej = anch[tid]
    out_t.append(dict(id=tid, kind="t-case", owner_lane=lane, drive_class=DRV[d], control_condition=cond,
        mutation_to_reject_source_text=rej, inputs=inputs, subtrials=subs, expected_cause_if_unmet=prior, prior_only=True, note=note,
        source="kit/anchors.tsv (columns 2 and 3, Polish, copied verbatim); inputs and subtrials from audit text §12.3 as the lane contexts record them"))
by = lambda L, k: {x: sum(1 for y in L if y[k] == x) for x in sorted({y[k] for y in L}, key=str)}
fields = sorted({k for c in cases for k in c["expect"]})
doc = dict(
 schema="audit-v2/criteria/1", frozen_by="S4", base_sha="39e1cff", audit_text="UnKnow_AUDIT_MASTER_v2_PL.md §9, §12.3-12.6",
 gates=GATES, verdict_rules=VERDICT_RULES, counting=COUNTING, cause_codes=CAUSES, drive_classes=DRIVE_CLASSES,
 cases=out_cases, t_cases=out_t, mutations=MUTATIONS,
 adapter_contract=dict(note="every key that cases.json uses; MISSING = no producer at HEAD; copy_change = what a lane patch would add (never applied on the repo)",
                       fields=ADAPTER, key_names_checked_against_cases_json=fields),
 procedurality_rules=dict(
   families=dict(n=10, list=["Exchange", "Transfer", "Conflict", "Movement", "Perception", "Handling", "Production", "Care", "Communication-and-knowledge", "Need-and-want"],
                 source="languages/en/families.txt has 8; the last two are proposed by S4 from the legend and must be confirmed by S2 before lock (§12.4 asks for 10); if S2 proposes another pair, the change is recorded here before the lock"),
   operations=["question", "relation", "negation", "hypothesis", "repair"],
   variants=["person", "argument", "tense", "word-order-or-synonym", "context", "real-ambiguity"],
   grid=dict(sentence_grid="10 families x 5 operations x 6 variants = 300 cells", conversation_grid="10 families x 6 scenarios = 60 conversations",
             scenarios=["success after clarification", "justified refusal", "interruption and return", "role correction", "source conflict", "state change during negotiation"]),
   known_vs_heldout=dict(known="a sentence, template or word that occurs in docs/, tests, fixtures, packs, the kit, or the generator's templates at SHA_ref (search by normalised text and by the generator's template id)",
                         heldout="written by a human-style author (S2b) without reading those files, not produced by the generator template, and not present in any known source; checked by S4 by normalised-text search before the lock"),
   hand_written_declaration="each held-out sentence carries author, date, a one-line declaration that it was written without the generator template, and the S4 uniqueness check (no equal normalised text in known sources); at least 60 sentences must be hand-written",
   matching_rule="one control sentence per new case: same family, same operation, same variant type, same word count within 2 words, same number of roles, same tense; where no match exists the case is listed unmatched and not used in the gap figure",
   gap="known minus held-out correct-meaning rate in percentage points over matched groups; gate G3 <= 5 pp",
   lock_procedure=["1 S2 writes held-out sentences and expected meanings (the expected side uses the same fields as criteria cases) and gives them to S4 without running any of them",
                   "2 S4 checks uniqueness and the grid, hashes both files (sha256) into manifest/heldout-lock.json with the time",
                   "3 only then S2 runs them; any change after the lock is a new item with a new id and is reported",
                   "4 expected meanings may not be edited after the first run; a wrong expectation is reported as such and the case keeps its first result"]),
 human_study_boundary=dict(status="UNVERIFIED", reason="no human data exists; the grade HUMAN is never computed from a simulation or from model judges",
   protocol_package=["pre-registered question and primary end points (Wilson interval within 40-60% for identification; goal completion difference lower bound > -10 pp; >= 85% NPC goals reached)", "sample size and power simulation (300 pairs for the identification test) run on stated assumptions and labelled as a simulation", "randomised blinded pair presentation, order, randomisation seed", "anonymised data collection form and consent text placeholders", "analysis script that runs on an empty-data example only", "exclusion rules and stopping rules"],
   not_done="no participants, no real responses, no invented numbers"),
 turing_note=dict(status="NOT ESTABLISHED", rule="no constructive proof is claimed; bounds (bounded passes, MCL <=32 nodes depth <=6, single-pass Contract::evaluate) are listed as facts only (S4 CONTEXT §7)"),
 counts=dict(kit_cases=len(out_cases), t_cases=len(out_t), total=len(out_cases) + len(out_t),
             kit_by_drive=by(out_cases, "drive_class"), t_by_drive=by(out_t, "drive_class"),
             kit_by_prior_cause={str(k): v for k, v in by(out_cases, "expected_cause_if_unmet").items()},
             t_by_prior_cause={str(k): v for k, v in by(out_t, "expected_cause_if_unmet").items()},
             adapter_fields=len(ADAPTER), adapter_status=by([dict(s=v["status"]) for v in ADAPTER.values()], "s"),
             mutation_ids=sum(len(v) for k, v in MUTATIONS.items() if isinstance(v, list))),
)
dst = root.parents[0] / "manifest" / "criteria.json" if False else root / "manifest" / "criteria.json"
dst.parent.mkdir(exist_ok=True)
dst.write_text(json.dumps(doc, ensure_ascii=False, indent=1, sort_keys=False) + "\n", encoding="utf-8", newline="\n")
print(json.dumps(doc["counts"], indent=1))
