import json, os, re, subprocess
EVID="E:/uknown-lingua-evidence/audit-v2-2026-12-20"; eng="F:/Build/uknown-lingua/audit-v2/ref/release/uknown-headless.exe"
env=dict(os.environ,TEMP="F:/Build/uknown-lingua/audit-v2/tmp/S4",TMP="F:/Build/uknown-lingua/audit-v2/tmp/S4")
crit=json.load(open(EVID+"/manifest/criteria.json")); cs={c["id"]:c for c in crit["cases"]}
recs={}
for l in open(EVID+"/lanes/S4/results/S2-adapter.jsonl"):
    r=json.loads(l)
    if r["profile"]=="full" and r["seed"]==1: recs[r["id"]]=r
ids=["B10","B11","C03","C05","C08","S02","S06","S08","B13","C12"]
out=[]
for i in ids:
    if i not in cs or i not in recs: print("skip",i); continue
    t=cs[i]["input"]
    for seed in (4,5):
        p=os.path.join("s2","%s-s%d.chat"%(i,seed)); open(p,"w",newline="\n").write("/seed %d\n/profile full\n/time 10:00\n/cast keeper\n%s\n/why\n"%(seed,t))
        so=subprocess.run([eng,"chat","--script",p],capture_output=True,timeout=120,env=env).stdout.decode("utf-8","replace")
        open(p.replace(".chat",".txt"),"w",encoding="utf-8").write(so)
        ch=re.findall(r"^\s+chosen: (.*)$",so,re.M)
        out.append((i,seed,t,recs[i]["status"],recs[i]["cause"],(recs[i]["engine_mcl"] or "")[:200],(ch[-1] if ch else "none")[:200]))
for o in out: print("\n".join(map(str,o)),"\n")
json.dump(out,open("s2/summary.json","w"))
