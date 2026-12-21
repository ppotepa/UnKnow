"""Offline inspection of the UnKnow export format as of e861d90. Python 3.10+.
AUDIT S4 ADAPTATION (technical layer only): validate() accepts `predicts clears <relation> <roles>`; see inventory_head.diff."""
import argparse, re, json, zipfile, hashlib
from pathlib import Path
from collections import Counter

def source(root):
    if root.is_dir():
        return lambda f:(root/f).read_text(encoding='utf-8-sig')
    if root.suffix.lower()=='.zip':
        with zipfile.ZipFile(root) as z:
            s=z.read('concat.txt').decode('utf-8-sig')
    else:
        s=root.read_text(encoding='utf-8-sig')
    data={}
    for _,path,txt in re.findall(r'^<<<(FILE|EXTRA_FILE) path="([^"]+)" [^\n]+\n(.*?)^<<<END_\1>>>',s.replace('\r\n','\n'),re.M|re.S):
        if path in data: raise ValueError('duplicate file '+path)
        data[path]=txt
    return data.__getitem__

def build(src):
    hashes={}
    def read(f):
        data=src(f).replace('\r\n','\n').rstrip('\n')
        hashes[f]=hashlib.sha256(data.encode()).hexdigest()
        return data
    def rows(f):
        return [(i,s.split('#')[0].rstrip()) for i,s in enumerate(read(f).splitlines(),1) if s.split('#')[0].strip()]
    legend={}
    for i,line in enumerate(read('docs/mcl-legend.tsv').splitlines()[1:]):
        name,kind,signature,joins=line.split('\t')
        if name in legend: raise ValueError('duplicate '+name)
        legend[name]=dict(id=i,kind=kind,signature=signature,joins=joins)
    frames={}; acts={};lex={};views={};attachments=[];inventory=[]
    for i,s in rows('world/packs/core/frames.txt'):
        if s.startswith('frame '):
            key=s.split()[1]
            if key in frames: raise ValueError(key)
            frame=frames[key]=dict(line=i,roles={},rules=[])
        elif s.startswith('  role '):
            _,r,t,*more=s.split()
            if r in frame['roles']: raise ValueError(r)
            frame['roles'][r]=dict(types=t.split('|'),constraints=more)
        elif s.startswith('  '):frame['rules'].append(s.strip())
    for pack,file in [('core','80-activities.txt'),('demo','glass-and-ferry.txt')]:
        path='world/packs/'+pack+'/'
        for i,s in rows(path+'concepts/'+file):
            if not s.startswith(' '):
                node=dict(pack=pack,origin=file,line=i,defaults={},legend=[],events=[])
                key=s
            elif s.startswith('  is: '):node['parent']=s.split()[1]
            elif s.startswith('  frame: '):
                if key in acts:raise ValueError(key)
                node['frame']=s.split()[1];acts[key]=node
            elif s.startswith('    '):
                r,t=s.strip().split(': ',1);node['defaults'][r]=t
        for i,s in rows(path+'en/words.txt'):
            if s.startswith('v '):
                w,c=s[1:].strip().split(' = ');lex.setdefault(c,[]).append(w)
    if set(acts)!=set(lex):raise ValueError('Review new or inherited activity sources '+str(set(acts)^set(lex)))
    for k,node in acts.items():node['verbs']=lex[k]
    for i,s in rows('world/packs/core/game.txt'):
        if s.startswith('legend '):
            name,k=s[7:].split(' = ')
            if k in acts:
                acts[k]['legend'].append(name)
                if legend[name]['kind']=='event':acts[k]['events'].append(name)
    for i,s in rows('languages/en/families.txt'):
        w=s.split()
        if w[0]=='view':
            views[w[1]]=dict(family=w[3],event=w[5],roles=dict(x.split('=') for x in w[6:]),line=i)
        elif w[0]=='attach':
            _,view,prep,kind,role=w;attachments.append(dict(view=view,prep=prep,kind=kind,role=role,line=i))
    ev={k:dict(**e,activities=[a for a,d in acts.items() if k in d['events']],views=[n for n,w in views.items() if w['event']==k]) for k,e in legend.items() if e['kind']=='event'}
    for k,d in acts.items():d['views']=[v for n in d['events'] for v in ev[n]['views']]
    enums={'world/src/capabilities':'Object Action Change','world/src/things':'Operation Reason','world/src/terrain':'Edit','town/src/handle':'Deed Done Why','town/src/ledger':'Recipe Entry No','town/src/reply':'Deed','overmind/src/op':'Op','overmind/src/leader':'Deed Act TaskState','town/src/intent':'Intent','world/src/lib':'Activity','sim/src/errand':'Goal','lingua/src/mcl/mod':'Act','town/src/project':'Event State Stall','town/src/report':'Act Answer','town/src/admit':'Intent','town/src/methods/mod':'What Goal State Why'}
    for module,types in enums.items():
        path='crates/'+module+'.rs';txt=read(path)
        for t in types.split():
            b=re.search(r'(?m)^pub(?:\(crate\))? enum '+t+r' \{([\s\S]*?)^\}',txt)
            if not b: raise ValueError('check enum '+path+' '+t)
            body=re.sub(r'//[^\n]*','',b[1])
            flat=re.sub(r'\{[^{}]*\}|\([^()]*\)','',body)
            variants=[x.strip() for x in flat.split(',') if x.strip()]
            if not all(re.fullmatch('[A-Z]\\w*',v) for v in variants):raise ValueError((t,variants))
            inventory.append(dict(path=path,type=t,line=txt[:b.start()].count('\n')+1,variants=variants))
    return dict(schema=1,scope='core + demo, explicit frames, direct legend event mappings, selected enums',activities=acts,events=ev,frames=frames,views=views,attachments=attachments,enums=inventory,inputs=hashes)

def validate(d):
    def require(ok,label):
        if not ok: raise ValueError(label)
    for k,a in d['activities'].items():
        require(a['frame'] in d['frames'],k+' frame')
        require(set(a['defaults'])<=set(d['frames'][a['frame']]['roles']),k+' defaults')
        for e in a['events']:require(e in d['events'] and k in d['events'][e]['activities'],k+' event')
    for k,e in d['events'].items():
        for a in e['activities']:require(k in d['activities'][a]['events'],k+' activity')
    for k,v in d['views'].items():require(v['event'] in d['events'],k+' event')
    for b in d['attachments']:require(b['role'] in d['views'][b['view']]['roles'].values(),str(b))
    for k,f in d['frames'].items():
        for row in f['rules']:
            x=row.split()
            if x[0] in ('requires','predicts','view'):
                words=x[3:] if x[:2]==['predicts','clears'] else x[2:]  # HEAD change: `clears <relation> <roles>`
                require(set(words)<=set(f['roles']),k+' unknown role '+row)
    print({k:len(d[k]) for k in ('activities','frames','events','views','attachments','enums')})
    print('activity -> direct event -> view',sum(bool(a['events']) for a in d['activities'].values()),sum(bool(a['views']) for a in d['activities'].values()))
    print('families',Counter(a['parent'] for a in d['activities'].values()))
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('source',type=Path);p.add_argument('--out',type=Path);p.add_argument('--compare',type=Path);a=p.parse_args()
    d=build(source(a.source));validate(d)
    if a.out:
        with a.out.open('x',encoding='utf-8') as f:json.dump(d,f,ensure_ascii=False,indent=2)
    if a.compare:
        ref=json.loads(a.compare.read_text(encoding='utf-8'))
        for k in ['activities','events','views','frames','inputs']:
            old,new=ref[k],d[k]
            print(k,'added',sorted(new.keys()-old.keys()),'removed',sorted(old.keys()-new.keys()),'changed',sorted(n for n in new.keys()&old.keys() if new[n]!=old[n]))
        if ref!=d:raise SystemExit('Inventory differs. Review before updating the reference.')
