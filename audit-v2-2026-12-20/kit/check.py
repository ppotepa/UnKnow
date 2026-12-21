"""Validate the static catalog and compare normalized observations for a frozen case set."""
import argparse, json,copy,sys
from pathlib import Path
from inventory import validate
here=Path(__file__).resolve().parent
def load(s):return json.loads((here/s).read_text(encoding="utf-8"))
def index(rows):
    by={}
    for row in rows:
        k=row['id']
        if k in by:raise ValueError('duplicate: '+k)
        by[k]=row
    return by
def compare(cases,actual):
    errors=[]
    for k in sorted(actual.keys()-cases.keys()):errors.append(k+' unexpected case')
    for k,t in cases.items():
        got=actual.get(k)
        if not got:
            errors.append(k+' missing observation');continue
        if not isinstance(got.get('trace'),str) or not got['trace'].strip():errors.append(k+' missing trace reference')
        for field,want in t['expect'].items():
            if field not in got or type(got[field])!=type(want) or got[field]!=want:
                errors.append(f"{k}.{field}: expected {want!r}, observed {got.get(field,'<missing>')!r}")
    return errors
def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--actual',type=Path)
    opt=parser.parse_args()
    d=load('catalog.json');validate(d)
    tests=index(load('cases.json'))
    if opt.actual:
        actual=index(json.loads(opt.actual.read_text(encoding='utf-8-sig')))
        errors=compare(tests,actual)
        print('cases',len(tests),'observations',len(actual),'errors',len(errors))
        for err in errors:print(err)
        return int(bool(errors))
    synthetic={k:dict(id=k,trace='synthetic',**v['expect']) for k,v in tests.items()}
    if compare(tests,synthetic):raise ValueError('self-control failed')
    n=0
    for k,t in tests.items():
        for field in t['expect']:
            bad=copy.deepcopy(synthetic)
            del bad[k][field]
            if not compare(tests,bad):raise ValueError('undetected omitted field')
            n+=1
        bad=copy.deepcopy(synthetic);bad[k]['meaning']='WRONG'
        if not compare(tests,bad):raise ValueError('undetected wrong meaning')
        n+=1
    for mutate in [lambda x:x['activities']['steal'].update(frame='absent'),lambda x:x['views']['Buy']['roles'].pop('beneficiary'),lambda x:x['frames']['trade']['rules'].append('requires owns invalid price'),lambda x:x['events']['Steal']['activities'].clear()]:
        bad=copy.deepcopy(d);mutate(bad)
        try:validate(bad)
        except (KeyError,ValueError):pass
        else:raise ValueError('undetected catalog mutation')
    print(f'SELF-TEST ONLY: {len(tests)} cases, {n} rejected observation mutations, 4 rejected catalog mutations. No game executed.')
    return 0
if __name__=='__main__':sys.exit(main())
