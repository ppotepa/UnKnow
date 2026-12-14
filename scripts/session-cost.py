"""Cost of the M0 build per wave, from the coding session's own records.

Usage:
    git log --reverse --format="%H %cI %s" > commits.txt
    python scripts/session-cost.py <session transcript path without .jsonl> commits.txt

It sums the token usage of the coordinating model and of the worker agents
between the commits that ended each wave, prices it at list prices per million
tokens, and compares it with the same token volumes priced at the coordinating
model's rates. The cache-write price is an assumption (twice the input price,
for the one-hour cache). The wave boundaries below are M0's.
"""
import json, io, os, sys, datetime as dt
def ts(s): return dt.datetime.fromisoformat(s.replace('Z','+00:00'))
ends={}
for line in io.open(sys.argv[2],encoding='utf-8'):
    h,t,_=line.split(' ',2); ends[h[:7]]=ts(t)
FAR=dt.datetime(2100,1,1,tzinfo=dt.timezone.utc)
marks=[('wave1',ends['6f7bcbd']),('wave2',ends['d79f03c']),('wave3',ends['46e674e']),('wave4',ends['f1f9d82']),('wave5',ends['3e90ff6']),('after',FAR)]
def wave(t):
    for n,e in marks:
        if t<=e: return n
# $ per MTok: input, output, cache read, cache write (assumed 2x input for the 1-hour cache)
P={'fable':(8,40,0.20,16),'opus':(4,20,0.20,8),'sonnet':(2,10,0.10,4),'haiku':(0.10,0.50,0.01,0.20)}
def fam(m): return 'fable' if 'fable' in m else 'opus' if 'opus' in m else 'sonnet' if 'sonnet' in m else 'haiku'
def cost(f,u): p=P[f]; return (u[0]*p[0]+u[1]*p[1]+u[2]*p[2]+u[3]*p[3])/1e6
K=('input_tokens','output_tokens','cache_read_input_tokens','cache_creation_input_tokens')
main={}; turns={}
base=sys.argv[1]
start=None; seen=set()
for line in io.open(base+'.jsonl',encoding='utf-8',errors='replace'):
    try: e=json.loads(line)
    except Exception: continue
    if start is None:
        if 'Goal set' in line and e.get('timestamp'): start=e['timestamp']
        continue
    m=e.get('message') or {}; u=m.get('usage')
    if e.get('type')=='assistant' and u and not e.get('isSidechain') and m.get('id') not in seen:
        seen.add(m.get('id')); w=wave(ts(e['timestamp']))
        a=main.setdefault(w,[0,0,0,0]); turns[w]=turns.get(w,0)+1
        for i,k in enumerate(K): a[i]+=u.get(k) or 0
sub={}
for root,_,fs in os.walk(base):
    for f in fs:
        if not f.endswith('.jsonl'): continue
        seen=set()
        for line in io.open(os.path.join(root,f),encoding='utf-8',errors='replace'):
            try: e=json.loads(line)
            except Exception: continue
            m=e.get('message') or {}; u=m.get('usage')
            if e.get('type')=='assistant' and u and m.get('id') not in seen and e.get('timestamp'):
                seen.add(m.get('id')); w=wave(ts(e['timestamp']))
                a=sub.setdefault((w,fam(m.get('model',''))),[0,0,0,0])
                for i,k in enumerate(K): a[i]+=u.get(k) or 0
print('wave   turns   main$    sub$  total$  all-on-main$  saved  main_out  sub_out')
T=[0,0,0]
for n,_ in marks:
    mu=main.get(n,[0,0,0,0]); mc=cost('fable',mu)
    subs=[(f,u) for (w,f),u in sub.items() if w==n]
    sc=sum(cost(f,u) for f,u in subs); b=mc+sum(cost('fable',u) for f,u in subs)
    so=sum(u[1] for f,u in subs)
    T[0]+=mc;T[1]+=sc;T[2]+=b
    print(f"{n:6}{turns.get(n,0):6} {mc:7.2f} {sc:7.2f} {mc+sc:7.2f} {b:12.2f} {100*(b-mc-sc)/b if b else 0:5.0f}% {mu[1]:9} {so:8}")
print(f"total        {T[0]:7.2f} {T[1]:7.2f} {T[0]+T[1]:7.2f} {T[2]:12.2f} {100*(T[2]-T[0]-T[1])/T[2]:5.0f}%")
