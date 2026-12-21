"""S3 driver: run `uknown-headless` with an argument list, save the raw output and pick the lines that prove a feature.
usage: python -I abrun.py --engine EXE --label NAME --out DIR [--label-kind dev-smoke|measure] -- ARGS...
Reads nothing but the engine; writes only under --out. One run per call; never repeats a run."""
import argparse, hashlib, json, os, re, subprocess, sys, time
ap = argparse.ArgumentParser()
ap.add_argument('--engine', required=True); ap.add_argument('--label', required=True)
ap.add_argument('--out', required=True); ap.add_argument('--kind', default='dev-smoke')
ap.add_argument('--timeout', type=float, default=600); ap.add_argument('rest', nargs=argparse.REMAINDER)
a = ap.parse_args()
args = a.rest[1:] if a.rest and a.rest[0] == '--' else a.rest
os.makedirs(a.out, exist_ok=True)
env = dict(os.environ)
t = time.time()
try:
    p = subprocess.run([a.engine, *args], capture_output=True, timeout=a.timeout, env=env)
    rc, so, se = p.returncode, p.stdout, p.stderr
except subprocess.TimeoutExpired as e:
    rc, so, se = 'timeout', e.stdout or b'', e.stderr or b''
wall = time.time() - t
base = os.path.join(a.out, a.label)
open(base + '.out', 'wb').write(so); open(base + '.err', 'wb').write(se)
txt = so.decode('utf-8', 'replace')
keys = {}
for pat, k in ((r'^state hash (\w+)', 'state_hash'), (r'^minds decisions (.*)$', 'minds'), (r'^orders:.*$', 'orders'), (r'^memory: .*$', 'memory'), (r'^living: .*$', 'living')):
    m = re.findall(pat, txt, re.M)
    if m: keys[k] = m[-1] if k in ('state_hash', 'minds') else m[-1:]
keys['leader_lines'] = len(re.findall(r'^LEADER day:', txt, re.M))
keys['state_lines'] = len(re.findall(r'^STATE day:', txt, re.M))
rec = dict(label=a.label, kind=a.kind, engine=a.engine, engine_sha256=hashlib.sha256(open(a.engine, 'rb').read()).hexdigest(),
           argv=args, exit=rc, wall_s=round(wall, 2), stdout_sha256=hashlib.sha256(so).hexdigest(), found=keys)
open(base + '.json', 'w').write(json.dumps(rec, indent=1))
print(json.dumps(rec))
