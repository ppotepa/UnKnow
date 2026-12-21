"""S3 A5 rig: run a pair of chat-lab scripts (A = base, B = variant) from the same seed on one engine, plus a determinism control
(A run twice), and diff the blocks of the transcripts. Same seed + same inputs = same draws, so a difference comes from the changed lines.
usage: python -I pairdiff.py --engine EXE --a A.chat --b B.chat --out DIR --label NAME [--kind dev-smoke|measure] [--no-control]
Output: DIR/NAME.json (verdict fields) and DIR/NAME.{a,a2,b}.txt (raw transcripts). Lines starting with '/inject' or '/leader' etc. in B only
shift block positions, so blocks are aligned by a key: the command text with the injected-line set removed (commands present in both)."""
import argparse, hashlib, json, os, re, subprocess, time
ap = argparse.ArgumentParser()
for k in ('engine', 'a', 'b', 'out', 'label'): ap.add_argument('--' + k, required=True)
ap.add_argument('--kind', default='dev-smoke'); ap.add_argument('--no-control', action='store_true'); ap.add_argument('--timeout', type=float, default=600)
a = ap.parse_args(); os.makedirs(a.out, exist_ok=True)
def run(script, tag):
    t = time.time()
    p = subprocess.run([a.engine, 'chat', '--script', script], capture_output=True, timeout=a.timeout)
    txt = p.stdout.decode('utf-8', 'replace').replace('\r\n', '\n')
    open(os.path.join(a.out, f'{a.label}.{tag}.txt'), 'w', encoding='utf-8').write(txt)
    return p.returncode, txt, round(time.time() - t, 1)
def blocks(txt):
    out = []; cur = None
    for l in txt.split('\n'):
        if l.startswith('> '):
            cur = [l[2:], []]; out.append(cur)
        elif cur is not None: cur[1].append(l)
    return [(c, '\n'.join(b).rstrip()) for c, b in out]
def fields(body):
    return dict(re.findall(r'^  ([\w.]+): (.*)$', body, re.M))
ra, ta, wa = run(a.a, 'a'); rb, tb, wb = run(a.b, 'b')
res = dict(label=a.label, kind=a.kind, engine_sha256=hashlib.sha256(open(a.engine, 'rb').read()).hexdigest(),
           a_script_sha256=hashlib.sha256(open(a.a, 'rb').read()).hexdigest(), b_script_sha256=hashlib.sha256(open(a.b, 'rb').read()).hexdigest(),
           exit_a=ra, exit_b=rb, wall_s=[wa, wb])
if not a.no_control:
    r2, t2, _ = run(a.a, 'a2'); res['control_identical'] = (t2 == ta); res['exit_a2'] = r2
ba, bb = blocks(ta), blocks(tb)
only_b = [c for c, _ in bb if c not in {x for x, _ in ba}]
res['commands_only_in_b'] = only_b
shared = [(c, body) for c, body in bb if c not in only_b]
res['aligned'] = len(shared) == len(ba) and all(x[0] == y[0] for x, y in zip(ba, shared))
diffs = []
for i, ((c, x), (_, y)) in enumerate(zip(ba, shared)):
    if x != y:
        fx, fy = fields(x), fields(y)
        keys = sorted({k for k in fx if fx.get(k) != fy.get(k)} | {k for k in fy if fx.get(k) != fy.get(k)})
        d = dict(i=i, cmd=c, fields=keys)
        if not keys:
            xl, yl = x.split('\n'), y.split('\n'); d['lines_a'] = [l for l in xl if l not in yl][:6]; d['lines_b'] = [l for l in yl if l not in xl][:6]
        else:
            d['a'] = {k: fx.get(k) for k in keys[:8]}; d['b'] = {k: fy.get(k) for k in keys[:8]}
        diffs.append(d)
res['n_blocks_a'] = len(ba); res['n_diff_blocks'] = len(diffs); res['first_diff'] = diffs[0] if diffs else None; res['diffs'] = diffs[:40]
res['verdict_hint'] = 'identical' if not diffs and ta.split('\n') and not only_b else ('differs (from changed lines)' if diffs else 'identical outputs on shared commands')
open(os.path.join(a.out, a.label + '.json'), 'w', encoding='utf-8').write(json.dumps(res, indent=1, ensure_ascii=False))
print(json.dumps({k: res[k] for k in res if k not in ('diffs',)}, ensure_ascii=False)[:1500])
