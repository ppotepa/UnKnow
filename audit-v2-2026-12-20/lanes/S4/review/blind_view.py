import json,re,sys
from pathlib import Path
EV=Path('E:/uknown-lingua-evidence/audit-v2-2026-12-20')
crit=json.load(open(EV/'manifest/criteria.json'))
C={x['id']:x for x in crit['cases']+crit['t_cases']}
sample=json.load(open(EV/'lanes/S4/review/blind-sample.json'))
a,b=int(sys.argv[1]),int(sys.argv[2])
for n,i,prof,seed,tr in sample[a:b]:
    base=re.sub(r'-(kit|repo)$','',i); base=re.sub(r'^(T12)[abcd]$',r'\1',base)
    c=C.get(base,{})
    print('=== #%d %s %s s%d  criteria[%s]: input=%s | expect=%s | alt=%s | eng=%s | control=%s | mut=%s | note=%s'%(n,i,prof,seed,base,c.get('input') or c.get('inputs'),c.get('expected_meaning'),c.get('allowed_alternatives'),c.get('engine_reading_expected'),c.get('control_condition'),c.get('mutation_to_reject_source_text') or c.get('mutations_to_reject'),(c.get('note') or '')[:120]))
    for ln in (EV/'lanes/S3'/tr).read_text(encoding='utf-8').splitlines():
        if ln.startswith('>') and not ln.startswith('> /why'): print(ln[:160])
        elif re.match(r'^[A-Z][a-z]+: ',ln): print(ln[:200])
        elif re.match(r'^\s+(heard_text|chosen|reply|deeds|change|counterpart|obligations|verdict|reader|families|decision_meaning):',ln): print(ln[:300])
