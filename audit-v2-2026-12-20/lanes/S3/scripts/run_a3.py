"""A3 decisive-case driver. Kit meaning driven as far as the chat lab allows. Each case = a list of steps; a step is ('say', text),
('cmd', '/x ...') or ('mem', who). Scene lines go first. Writes sessions/a3/<case>-<profile>-s<seed>.chat, runs the release engine, saves transcript.
usage: python -I run_a3.py ENGINE OUTDIR [cases...]"""
import hashlib, json, os, subprocess, sys, time
eng, out = sys.argv[1], sys.argv[2]
only = set(sys.argv[3:])
HERE = os.path.dirname(os.path.abspath(__file__)); SESS = os.path.join(HERE, '..', 'sessions', 'a3')
os.makedirs(SESS, exist_ok=True); os.makedirs(out, exist_ok=True)
S = lambda t: ('say', t)
C = lambda t: ('cmd', t)
cases = {
 'B13':  dict(steps=[S('Do you want to buy something?')]),
 'B12':  dict(steps=[S('Do you want to buy something?'), S('No, im asking if you want to buy.')]),
 'T03':  dict(steps=[S('Do you want to buy something?'), S("No, I'm asking if you want to buy.")]),
 'T04':  dict(steps=[S('What are you selling?'), S('The inn was busy last night.'), S('Anyway, some flour.')]),
 'W10b-kit': dict(steps=[S('I want to sell you something.'), S('Some flour.')]),
 'W10b-repo': dict(steps=[S('I would like to buy something.'), S('Some flour.'), S('Five bags.')]),
 'W10c': dict(steps=[S('I would like to buy some flour.'), S('Five bags.')]),
 'W10d': dict(steps=[S('Five bags.')]),
 'T10':  dict(steps=[S('Can I buy flour?'), S('Can I buy wood?'), S('Flour.')]),
 'T11':  dict(steps=[S('I would like some flour.'), S('Five bags.')]),
 'T12a': dict(steps=[S('I will bring the flour by midnight.'), C('/wait next day'), S('Do I still have to bring the flour?')]),
 'T12b': dict(steps=[S('I will bring the flour tomorrow.'), C('/wait next day'), C('/wait next day'), S('Do I still have to bring the flour?')]),
 'T12c': dict(steps=[S('I will bring the flour next week.'), C('/wait next day'), S('Do I still have to bring the flour?')]),
 'T12d': dict(steps=[S('I will bring the flour by the end of the game year.'), C('/wait next day'), S('Do I still have to bring the flour?')]),
 'T19':  dict(add=['/add smith at 2', '/add farmer at 10'], steps=[S('My secret price for flour is five coins.'), C('/mem'), C('/mem {smith}'), C('/mem {farmer}')]),
 'W12b': dict(time='10:31', cast='cook', steps=[S('Can you bake six loaves before noon?')]),
 'W17':  dict(add=['/add smith at 3'], steps=[S('Do you have bread?'), C('/to {smith} Do you have apples?'), S('What about that?'), C('/mem')]),
 'W18a': dict(time='+1 02:30', steps=[S('Do you have any bread?')]),
 'W18b': dict(time='+1 02:30', steps=[S('Do you have any bread?'), S('Do you have any bread?')]),
}
rows = []
def first_names(seed):
    p = os.path.abspath(os.path.join(SESS, f'_people-s{seed}.chat'))
    open(p, 'w').write(f'/seed {seed}\n/profile full\n/people\n')
    t = subprocess.run([eng, 'chat', '--script', p], capture_output=True, timeout=120).stdout.decode('utf-8', 'replace')
    d = {}
    import re
    for m in re.finditer(r'\(info\) \d+ (\w+) \((\w+)\)', t): d.setdefault(m[2], m[1])
    return d
NAMES = {s: first_names(s) for s in (1, 2, 3)}
for name, c in cases.items():
    if only and name not in only: continue
    for profile in ('full', 'dev-talk'):
        for seed in (1, 2, 3):
            lines = [f'/seed {seed}', f'/profile {profile}'] + ([f'/cast {c["cast"]}'] if 'cast' in c else []) + c.get('add', []) + ([f'/time {c["time"]}'] if 'time' in c else [])
            for kind, t in c['steps']:
                if kind == 'say': lines += [t, '/why', f'/parse {t}']
                else: lines.append(t.replace('{smith}', NAMES[seed].get('smith', 'NOBODY')).replace('{farmer}', NAMES[seed].get('farmer', 'NOBODY')))
            tag = f'{name}-{profile}-s{seed}'
            path = os.path.abspath(os.path.join(SESS, tag + '.chat'))
            open(path, 'w', encoding='utf-8', newline='\n').write('\n'.join(lines) + '\n')
            t0 = time.time()
            try:
                p = subprocess.run([eng, 'chat', '--script', path], capture_output=True, timeout=300); rc, so, se = p.returncode, p.stdout, p.stderr
            except subprocess.TimeoutExpired:
                rc, so, se = 'timeout', b'', b''
            open(os.path.join(out, tag + '.txt'), 'wb').write(so)
            if se: open(os.path.join(out, tag + '.err'), 'wb').write(se)
            rows.append(dict(id=name, profile=profile, seed=seed, exit=rc, wall_s=round(time.time() - t0, 1), trace=tag + '.txt', sha256=hashlib.sha256(so).hexdigest(), script_sha256=hashlib.sha256(open(path, 'rb').read()).hexdigest()))
open(os.path.join(out, 'runs.jsonl'), 'a').write(''.join(json.dumps(r) + '\n' for r in rows))
print(len(rows), 'runs; exits', {str(r['exit']) for r in rows})
