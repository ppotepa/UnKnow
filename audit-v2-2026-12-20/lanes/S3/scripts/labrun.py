"""S3 driver: run a chat-lab script (`uknown-headless chat --script`) and save transcript, stderr, exit status.
usage: python -I labrun.py --engine EXE --label NAME --out DIR --script FILE [--kind dev-smoke|measure]
Lines in the script are chat-lab commands (/seed /profile /leader /trait /mood /hunger /switch /wait /to ... and in the S3 copy /inject, /chainwatch)."""
import argparse, hashlib, json, os, subprocess, time
ap = argparse.ArgumentParser()
ap.add_argument('--engine', required=True); ap.add_argument('--label', required=True)
ap.add_argument('--out', required=True); ap.add_argument('--script', required=True)
ap.add_argument('--kind', default='dev-smoke'); ap.add_argument('--timeout', type=float, default=300)
a = ap.parse_args()
os.makedirs(a.out, exist_ok=True)
t = time.time()
try:
    p = subprocess.run([a.engine, 'chat', '--script', a.script], capture_output=True, timeout=a.timeout)
    rc, so, se = p.returncode, p.stdout, p.stderr
except subprocess.TimeoutExpired as e:
    rc, so, se = 'timeout', e.stdout or b'', e.stderr or b''
base = os.path.join(a.out, a.label)
open(base + '.txt', 'wb').write(so); open(base + '.err', 'wb').write(se)
txt = so.decode('utf-8', 'replace').replace('\r\n', '\n')
digests = [l.split(': ', 1)[-1] if ': ' in l else l for l in txt.splitlines() if 'town_hash' in l]
rec = dict(label=a.label, kind=a.kind, engine_sha256=hashlib.sha256(open(a.engine, 'rb').read()).hexdigest(),
           script=a.script, script_sha256=hashlib.sha256(open(a.script, 'rb').read()).hexdigest(), exit=rc,
           wall_s=round(time.time() - t, 2), stdout_sha256=hashlib.sha256(so).hexdigest(), digest_lines=digests)
open(base + '.json', 'w').write(json.dumps(rec, indent=1))
print(json.dumps(rec))
