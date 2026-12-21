"""Re-judges every A3 record by one standard (COMMON 6 + criteria cause_codes). Reads results/A3.jsonl.bak-1, writes results/A3.jsonl and results/RECONCILIATION.md."""
import json, hashlib, os, collections
R = 'E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S3/'
old = [json.loads(l) for l in open(R + 'results/A3.jsonl.bak-1')]
new, log = [], []
def trace_text(r): return open(R + r['trace'], encoding='utf-8').read()
for r in old:
    n = dict(r); why = None
    cid, prof = r['id'], r['profile']
    if cid == 'W10b-kit':
        n.update(status='UNVERIFIED', cause='harness', reason='setup not reached: the NPC never asked what the player offers (reply to the opening line "I see."/"I see."); Specify(Flour) not testable; the lab has no setter that makes the NPC ask'); why = 'setup not reached = UNVERIFIED/harness (S4 item 1); FAIL with kit-stale is not allowed (item 2)'
    elif cid == 'T10':
        n.update(status='UNVERIFIED', cause='harness', reason='setup not reached: two resident-asked open questions cannot be created in the lab; "Flour." got "I see."/"Sorry, what do you mean?"'); why = 'setup not reached = UNVERIFIED/harness (S4 item 1)'
    elif cid == 'W18b' and prof == 'dev-talk':
        n.update(status='PARTIAL', cause='no-observable', reason='no reply to either line, so no commercial reply occurred; the wake-and-refuse text is not observable in dev-talk (FAIL with no-observable is not allowed)'); why = 'disallowed combination FAIL/no-observable (S4 item 2)'
    elif cid == 'W10d' and prof == 'dev-talk':
        n.update(status='PARTIAL', cause='no-observable', reason='"Five bags." with nothing pending -> "Sorry, what do you mean?" (chosen none): a clarifying reply, no binding offer, no deed; allowed alternative of the criteria entry; Unresolved(5,Bag) is not named in any output'); why = 'reason quoted a reply not in the trace (S4 item 3): fixed from the trace; allowed alternative Clarify with no binding offer'
    elif cid == 'T12b':
        n.update(status='PARTIAL', cause='no-observable', reason='the promise "tomorrow" is stored with due_day=61 (deeds: applied promise due_day=61, obligations: promise +1); expiry after the wait is not observable ("Ask the farmer."/"I don\'t know.")'); why = 'trace shows the stored due day; accepted S4 reading'
    elif cid == 'W12b' and r['seed'] == 3:
        n.update(status='UNVERIFIED', cause='harness', reason='the town of seed 3 has no cook/baker; /cast cook was refused (exit 1); the scene was not reached'); why = 'scene not reached = harness (own driver chose a role absent in this seed)'
    elif r['status'] == 'FAIL' and r['cause'] == 'engine' and [l for l in trace_text(r).split('\n') if l.strip().startswith('verdict:')][-1:] == ['  verdict: broken: unexpected word'] and cid not in ('W10b-repo',):
        n.update(cause='data-gap', reason=r['reason'] + ' [trace: verdict "broken: unexpected word": the word is not in the lexicon of this profile]'); why = 'unknown word = data-gap (S4 item 4; criteria: data-gap = word absent from the data, stays in judged_on_engine)'
    n.pop('critical_check', None) if n['status'] != 'PASS' else None
    if (n['status'], n['cause']) != (r['status'], r['cause']) or n['reason'] != r['reason']:
        log.append((cid, prof, r['seed'], r['status'] + '/' + (r['cause'] or '-'), n['status'] + '/' + (n['cause'] or '-'), why, r['trace']))
    new.append(n)
# repository's own scenarios (check-talk, seed 1, profile full, runs/A3-repo)
RB = '0a05dc6cece669b47f00b49f2a85284f0152fd6d2ee895c259e0e64dc054483f'
def rec(cid, st, cause, why, f, extra=None):
    p = 'runs/A3-repo/' + f
    d = dict(id=cid, profile='full', seed=1, binary=RB, status=st, cause=cause, reason=why, trace=p, sha256=hashlib.sha256(open(R + p, 'rb').read()).hexdigest(), provenance='reproduced')
    if extra: d.update(extra)
    return d
adds = [rec('W17-repo', 'FAIL', 'engine', 'repo scenario w17 (check-talk, bystander smith, private aside about apples): turn 3 "What about that?" -> "Well, I don\'t have apples." [rejected reply]: the resumed question is answered with the aside\'s topic', 'w17.txt'),
        rec('W18a-repo', 'FAIL', 'engine', 'repo scenario w18a (23:30 closing hour, silence expected): the line is answered "Go away, I\'m sleeping."', 'w18a.txt'),
        rec('W18b-repo', 'PASS', '', 'repo scenario w18b (10:00): the same line is answered "I don\'t have bread."; no deed, no leak', 'w18b.txt', dict(critical_errors=0, critical_check='trace read: act, role, source right; no deed, no leak'))]
for a in adds: log.append((a['id'], 'full', 1, '(none)', a['status'] + '/' + (a['cause'] or '-'), 'added: the repository\'s own scenario run by check-talk (kit meaning and repo scenario both, as the lead asked)', a['trace']))
new += adds
open(R + 'results/A3.jsonl', 'w').write(''.join(json.dumps(x) + '\n' for x in new))
c = collections.Counter((x['status']) for x in new); k = collections.Counter(x['cause'] for x in new)
# group the log by (id, old->new, why)
g = collections.OrderedDict()
for cid, prof, seed, o, nn, why, tr in log: g.setdefault((cid, o, nn, why), []).append((prof, seed, tr))
with open(R + 'results/RECONCILIATION.md', 'w', encoding='utf-8') as f:
    f.write('# S3 A3 reconciliation (all 114 records re-judged by one standard; old file kept as A3.jsonl.bak-1)\n\nStandard: COMMON 6 and criteria cause_codes. FAIL only with cause engine or data-gap; kit-stale, no-observable and harness give UNVERIFIED or PARTIAL; a setup that is not reached is UNVERIFIED/harness; a word absent from the lexicon is data-gap; PASS needs critical_errors 0 after reading the trace (the 9 PASS records now carry the field; W18a dev-talk was downgraded because sleep is not shown there).\n\n## Changes\n| id | profile/seed | old | new | reason | trace |\n|---|---|---|---|---|---|\n')
    for (cid, o, nn, why), items in g.items():
        ps = ', '.join(f'{p}/s{s}' for p, s, _ in items)
        f.write(f'| {cid} | {ps} | {o} | {nn} | {why} | {items[0][2]} (first of {len(items)}) |\n')
    f.write('\n## Kept views (with evidence)\n- W10b-repo FAIL/engine (S4: UNVERIFIED/harness): the repository\'s own scenario w10b run by check-talk (runs/A3-repo/replies.txt, w10b.txt) flags turn 1 "I would like to buy something." -> "I don\'t have things." as [wrong decision MCL] (it must ask which product) and turn 3 "Five bags." -> "Do you mean a gloves?" [wrong chosen relation]. That scenario supplies its own state, so the missing question is the engine\'s output, not a missed setup.\n- W12b FAIL/data-gap seeds 1-2 (S4: UNVERIFIED/kit-stale): the criteria entry says expected_cause_if_unmet = data-gap; the line "Can you bake six loaves before noon?" is not read at all ("Sorry, what do you mean?"/"What?"), so no AskAbility node exists to map.\n- B12/T03 full PARTIAL/no-observable (S4: UNVERIFIED/kit-stale): the trace shows the reading kept as AskIf(Wants...), no Refuse, no overwrite, the answer repeated; the criteria entry for B12 allows "the earlier field holds the prior message" and states no cause; the missing Repair node limits observation, not the case.\n- W17 PARTIAL/no-observable (S4: UNVERIFIED/kit-stale): the criteria entry has expected_cause_if_unmet null; the observable part (reply about bread, no apples) is judged PARTIAL; the repo\'s own w17 fails (record W17-repo).\n- W10c/T11 dev-talk FAIL/engine (S4: data-gap, "bags" unknown): the trace of W10c dev-talk s1 line 95 shows /parse classing "bags" as a noun ("bags: N") and the final verdict is "unread", not "broken: unexpected word"; no unknown word is shown, so I do not call it a lexicon gap.\n- W10c/W10d/T11 full FAIL/engine: "Five bags." -> "Do you mean a gloves?" is exactly the mutation the criteria list as to be rejected (Gloves).\n')
    f.write(f'\n## Totals after: {len(new)} records; status {dict(c)}; cause {dict(k)}\n')
print(len(new), dict(c), dict(k), 'changes', len(log))
