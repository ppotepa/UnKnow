import json,sys,collections,hashlib
p=sys.argv[1]
m=json.load(open(p,encoding='utf-8'))
cs=m['cases']
def turns(c):
    n=0
    for l in c['lines']:
        o=[l] if isinstance(l,str) else [l['then'],l['else']]
        n+=all(not x.startswith('/') or x.startswith('/to @') or x.startswith('/whisper ') for x in o)
    return n
g=collections.Counter(c['group'] for c in cs)
print('sessions',len(cs),dict(g))
tt=[turns(c) for c in cs]
print('player turns total',sum(tt),'min',min(tt),'max',max(tt),'mean %.2f'%(sum(tt)/len(tt)))
print('literal 1000x25 =',1000*25,'; ratio',round(sum(tt)/25000,3))
for k in g:
    t=[turns(c) for c in cs if c['group']==k];print(k,len(t),'turns',sum(t),min(t),max(t))
print('distinct seeds',sorted({c['seed'] for c in cs}))
print('distinct base scenarios (role,goal,lines)',len({(c['role'],c['goal'],json.dumps(c['lines']),) for c in cs}))
print('distinct goals',len({c['goal'] for c in cs}),'roles',dict(collections.Counter(c['role'] for c in cs)))
print('unique originals core',len({c['id'].rsplit('-s',1)[0] for c in cs if c['group']=='core'}))
print('adaptive branch lines',sum(isinstance(l,dict) for c in cs for l in c['lines']))
print('sha256',hashlib.sha256(open(p,'rb').read()).hexdigest())
