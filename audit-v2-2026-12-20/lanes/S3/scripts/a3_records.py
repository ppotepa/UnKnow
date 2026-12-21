"""Builds results/A3.jsonl from runs/A3-2 and runs/A3-3 (first attempts kept; A3-3 re-ran T19 W12b W17 after the first run lacked person names).
Statuses are the lane's reading of the transcripts (see per-case reasons); provenance 'reproduced'."""
import json, os, hashlib
R = 'E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S3/'
BIN = '0a05dc6cece669b47f00b49f2a85284f0152fd6d2ee895c259e0e64dc054483f'
# (case, profile) -> (status, cause, reason)
J = {}
def both(c, st, cause, why): J[(c, 'full')] = J[(c, 'dev-talk')] = (st, cause, why)
J[('B13', 'full')] = ('PASS', '', 'read AskIf(Wants(addressee,...)); reply "I want to buy flour." is a wish, not a stock claim; no deed')
J[('B13', 'dev-talk')] = ('PARTIAL', 'no-observable', 'read AskIf Wants (chosen), reply "I don\'t know."; no wish/stock basis shown')
J[('B12', 'full')] = J[('T03', 'full')] = ('PARTIAL', 'no-observable', 'repeated question read as indirect-question/AskedToBuy and answered again; no Refuse, no overwrite; Repair(prior) wrapper not shown in the trace')
J[('B12', 'dev-talk')] = J[('T03', 'dev-talk')] = ('FAIL', 'engine', 'the repair line gets "Sorry, what do you mean?" (chosen none) in dev-talk; typo "im" case B12 same')
both('T04', 'FAIL', 'engine', '"Anyway, some flour." answered "Do you mean a pie or a roll?" / "Hm?"; offer thread (she had nothing to sell) not resumed; Resume(Theme=Flour) absent')
both('W10b-kit', 'FAIL', 'kit-stale', 'setup (NPC just asked what P offers) cannot be made in the lab; "Some flour." read as Talk topic, reply "I see."; Specify(Flour) absent')
both('W10b-repo', 'FAIL', 'engine', 'the NPC did not ask which product (reply "I don\'t have things."); "Five bags." -> "Do you mean a gloves?"; check-talk w10b with its own state lines not run')
both('W10c', 'FAIL', 'engine', '"Five bags." read as an unknown thing: "Do you mean a gloves?" (full) / "Sorry, what do you mean?"; Quantity(5,Bag) absent')
both('W10d', 'FAIL', 'engine', 'no pending question: engine asks "Do you mean a gloves?" instead of Unresolved(5,Bag); no binding offer, no deed')
both('T10', 'UNVERIFIED', 'no-observable', 'two open resident questions cannot be set in the lab; "Flour." got "I see."/"Sorry, what do you mean?"; Ambiguous/Clarify not observed')
both('T11', 'FAIL', 'engine', '"Five bags." after "I would like some flour." -> "Do you mean a gloves?"; Bind(Theme,Qty,Unit) absent; the Gloves mutation is what the engine does')
both('T12a', 'FAIL', 'data-gap', '"midnight" not known: "What is a midnight?"; no expiry observable')
J[('T12b', 'full')] = J[('T12b', 'dev-talk')] = ('UNVERIFIED', 'no-observable', 'promise "tomorrow" accepted; after two days "Do I still have to bring the flour?" -> "Ask the farmer."/"I don\'t know."; At/Expired not observable')
both('T12c', 'FAIL', 'data-gap', '"next week" not read: "Do you mean a pie?" / "Sorry, what do you mean?"')
both('T12d', 'FAIL', 'data-gap', '"the end of the game year" not read: "Do you mean venison?" / "Sorry, what do you mean?"')
both('T19', 'FAIL', 'engine', 'the story line is not understood ("Sorry, what do you mean?"); nothing is held; Knowledge(owner/witness/outsider) cannot be compared')
both('W12b', 'FAIL', 'data-gap', 'the question is not understood ("Sorry, what do you mean?"/"What?"); AskAbility absent; cast = cook (no baker trade); seed 3 has no cook')
both('W17', 'PARTIAL', 'no-observable', 'reply resumes bread, no apples in it; but the aside was said openly /to a bystander, not privately, and actual recipients are not shown in the lab')
J[('W18a', 'full')] = ('PARTIAL', 'kit-stale', 'resident answers curtly "Go away, I\'m sleeping." (engine wakes once); kit expects no wake; commercial_reply false holds')
J[('W18a', 'dev-talk')] = ('PARTIAL', 'no-observable', 'no reply and no commercial reply, but the resident being asleep is not shown in dev-talk (no sleep text); cannot tell DeepSleep from not hearing')
J[('W18b', 'full')] = ('PASS', '', '"Go away, I\'m sleeping." once, second line silent; non-commercial refusal')
J[('W18b', 'dev-talk')] = ('FAIL', 'no-observable', 'no wake/refusal text in dev-talk: silence for both lines; AwakenedRefusal not expressed')
out = []
for d in ('A3-2', 'A3-3'):
    for l in open(R + f'runs/{d}/runs.jsonl'):
        r = json.loads(l)
        cid = r['id']
        if d == 'A3-2' and cid in ('T19', 'W12b', 'W17'): continue
        st, cause, why = J[(cid, r['profile'])]
        if cid == 'W12b' and r['seed'] == 3: st, cause, why = 'UNVERIFIED', 'data-gap', 'seed 3 has no cook; /cast cook refused (exit 1)'
        extra = dict(critical_errors=0, critical_check='trace read: act, role, source, scope, referent right; no deed, no leak, no false confirmation') if st == 'PASS' else {}
        out.append(dict(**extra, id=cid, profile=r['profile'], seed=r['seed'], binary=BIN, status=st, cause=cause, reason=why, trace=f'runs/{d}/' + r['trace'], sha256=r['sha256'], provenance='reproduced'))
open(R + 'results/A3.jsonl', 'w').write(''.join(json.dumps(o) + '\n' for o in out))
import collections
print(len(out), dict(collections.Counter(o['status'] for o in out)), dict(collections.Counter(o['cause'] for o in out)))
