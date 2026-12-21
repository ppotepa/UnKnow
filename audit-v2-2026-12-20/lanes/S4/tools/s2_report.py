"""Builds results/S2-adapter-REPORT.md from results/S2-adapter.jsonl (S4). python -I -B s2_report.py"""
import json,collections,re,glob
rs=[json.loads(l) for l in open('results/S2-adapter.jsonl',encoding='utf-8')]
by=collections.defaultdict(dict)
for r in rs: by[r['id']][(r['profile'],r['seed'])]=r
checks=[]
for d in sorted(glob.glob('results/obs/*')):
    t=open(d+'/check-actual.txt',encoding='utf-8').read(); m=re.search(r'cases (\d+) observations (\d+) errors (\d+)',t); checks.append((d.replace('\\','/').split('/')[-1],m.groups()))
L=["# S2-adapter report (S4, 2026-12-20): S2a's 12 raw run directories judged by the adapter on the raw traces","",
"Records: lanes/S4/results/S2-adapter.jsonl (720 = 60 case or sub-trial ids x 4 profile-builds x 3 seeds; provenance reproduced = adapter on raw traces; trace = S2a's raw json, sha256 of that file). Table with letters: results/S2-adapter-table.md. Tool: tools/s2_judge.py (specs by relation, never string equality; the kit's `expect` is read only to know which extra fields to compare), this report: tools/s2_report.py.",
"Profiles: full = release ref 0a05dc6c headless; dev-talk = same binary, profile dev-talk; limited = same binary, full-limited run; e9795c0-full = historical headless a2241e58 (label e9795c0). Seeds 1-3 each. S04, S05, X13, X14 and the M cases are not in S2a's raw set; WINA and MP drivers are not scored here.","",
"## Totals (planned = every id x seed with a raw file; lower bound = PASS/planned; second figure = PASS/(PASS+FAIL), FAIL includes data-gap)","","| profile | planned | PASS | FAIL (engine) | FAIL (data-gap) | PARTIAL (no-observable) | UNVERIFIED data-gap | UNVERIFIED kit-stale | UNVERIFIED no-observable | lower bound | PASS/(PASS+FAIL) |","|---|---|---|---|---|---|---|---|---|---|---|"]
for prof in ("full","dev-talk","limited","e9795c0-full"):
    x=[r for r in rs if r['profile']==prof]; c=collections.Counter((r['status'],r.get('cause') or '') for r in x); p=c[('PASS','')]; f=c[('FAIL','engine')]+c[('FAIL','data-gap')]
    L.append("| %s | %d | %d | %d | %d | %d | %d | %d | %d | %.1f%% | %.1f%% |"%(prof,len(x),p,c[('FAIL','engine')],c[('FAIL','data-gap')],c[('PARTIAL','no-observable')],c[('UNVERIFIED','data-gap')],c[('UNVERIFIED','kit-stale')],c[('UNVERIFIED','no-observable')],100*p/len(x),100*p/(p+f)))
L+=["","Exclusion guard (criteria): kit-stale + no-observable share of planned in profile full = %.1f%% (limit 10%%); the S2 cases alone could not carry a gate to PASS."%(100*sum(1 for r in rs if r['profile']=='full' and r.get('cause') in('kit-stale','no-observable'))/180),"",
"`kit/check.py --actual` (string equality of the adapter's notation; NOT the verdict, kept as the A1 exam): "+"; ".join("%s cases %s obs %s errors %s"%((a,)+tuple(b)) for a,b in checks),"",
"## Cases where the engine reads something other than the kit says (full profile, seed 1; engine MCL = `chosen` of the raw trace)",""]
for cid in sorted(by):
    r=by[cid].get(('full',1)) or next(iter(by[cid].values()))
    st=''.join({'PASS':'P','FAIL':'F','PARTIAL':'p','UNVERIFIED':'U'}[by[cid][(pf,s)]['status']] for pf in ('full','dev-talk','limited','e9795c0-full') for s in (1,2,3) if (pf,s) in by[cid])
    if set(st)<={'P'}: continue
    L.append("- **%s** (%s%s) 12 runs `%s`: %s | engine MCL: `%s`"%(cid,r['status'],'/'+r['cause'] if r.get('cause') else '',st,r['reason'][:260],(r.get('engine_mcl') or '')[:260]))
L+=["","## Findings","",
"- C03/T14a ('I fought with John.'): ONE reading, Fight(patient=John), reply 'I see.'; the kit wants both (opponent, ally) with a clarification: FAIL engine in every profile and seed.",
"- C05/T14c/C12 (sword): reading has no instrument; with the reply 'What is a sword?' the word is unknown: FAIL data-gap; in dev-talk the reply differs (engine).",
"- S08 'She thinks he stole it' (CHANGED after the lead's question): the engine reads a third person's think/suppose as Op Says with c:Guess BY DESIGN (crates/lingua/src/english/constructions/read/reported.rs:36-46, comment: 'An opinion of a third person: said as she says, with the certainty of a guess'). Believes IS reachable: 'she believes that ...' gives Op::Believes (reported.rs:50; b2.rs:196; say.rs:481 writes it), and the speaker's own 'I believe' is read as c:Think over the content (C08 PASS by the allowed alternative). So the kit's Believes for 'thinks' names a reading the engine chose not to have: cause kit-stale, status UNVERIFIED, not engine. No raw trace exists for 'she believes he stole it'; that line is the control to run. e9795c0 reads Take instead of Steal for S02/S06/S08 (build difference, FAIL engine in S02/S06).",
"- T16b conditional 'If I gave you bread, would you pay?': two moves, Assert Give and Request Pay, no If: FAIL engine; reply 'Sorry, what do you mean?'.",
"- B03 (offered), B08/T07 (smith; dev-talk and limited seeds 2-3): words unknown in the lighter profiles: FAIL data-gap; B03 limited s1 reads Talk(topic=Altar).",
"- B10/B11/B13/T01/T02: Op Wants over Buy exactly as the kit says: PASS by relation (reply wording not judged).",
"- Kit nodes with no MCL counterpart (never PASS): Loan, Exchange, Contrast, Try, Repair, Hypothetical, Deliver, AskAbility, Group, Quoted, AskOccupation, Name/Age, Walk, Rob, Accidental, Conflict, AskLocation, Believes-for-think. The unknown-word fallback reads a topic: S07 -> Talk(topic=entry:goblin), S09 -> Talk(topic=magpie), S12 -> Talk(topic=theft), W01 -> Have(agent=P,theme=Ada), W12 -> Talk(topic=bakery), T15 -> Talk(topic=Wheat).",
"- PARTIAL no-observable: S01, S02, S06, S11, B09, B13, T05 read correctly; fields accusation, verified_theft, present_bid, derived_from_sale_stock have no raw producer (adapter/GAPS.md).","",
"## Limits","One raw trace per (case, profile, seed); reply wording is not judged; A, X, B are checked by type only; `before` states are unobserved so no step-level evidence PASS; specs are my reading of the kit notation (SPEC table in tools/s2_judge.py) and can be challenged case by case; T09c is not a reading and stays UNVERIFIED."]
open('results/S2-adapter-REPORT.md','w',encoding='utf-8').write("\n".join(L)+"\n")
