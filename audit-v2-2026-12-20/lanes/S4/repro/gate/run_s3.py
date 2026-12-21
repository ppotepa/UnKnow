# S4 gate reproduction: S3 mind cases, same step lists as S3's run_a3.py, seeds 4 and 5, profile full, release ref.
import os, re, subprocess, sys
eng = "F:/Build/uknown-lingua/audit-v2/ref/release/uknown-headless.exe"; out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "s3")
env = dict(os.environ, TEMP="F:/Build/uknown-lingua/audit-v2/tmp/S4", TMP="F:/Build/uknown-lingua/audit-v2/tmp/S4")
S = lambda t: ('say', t); C = lambda t: ('cmd', t)
cases = {
 'T04': dict(steps=[S('What are you selling?'), S('The inn was busy last night.'), S('Anyway, some flour.')]),
 'T12b': dict(steps=[S('I will bring the flour tomorrow.'), C('/wait next day'), C('/wait next day'), S('Do I still have to bring the flour?')]),
 'W17': dict(add=['/add smith at 3'], steps=[S('Do you have bread?'), C('/to {smith} Do you have apples?'), S('What about that?'), C('/mem')]),
 'W18b': dict(time='+1 02:30', steps=[S('Do you have any bread?'), S('Do you have any bread?')]),
 'T19': dict(add=['/add smith at 2', '/add farmer at 10'], steps=[S('My secret price for flour is five coins.'), C('/mem'), C('/mem {smith}'), C('/mem {farmer}')]),
}
def names(seed):
    p = os.path.join(out, "_people-s%d.chat" % seed); open(p, "w").write("/seed %d\n/profile full\n/people\n" % seed)
    t = subprocess.run([eng, "chat", "--script", p], capture_output=True, timeout=120, env=env).stdout.decode("utf-8", "replace")
    d = {}
    for m in re.finditer(r'\(info\) \d+ (\w+) \((\w+)\)', t): d.setdefault(m[2], m[1])
    return d
for seed in (4, 5):
    N = names(seed)
    for name, c in cases.items():
        lines = ['/seed %d' % seed, '/profile full'] + c.get('add', []) + (['/time ' + c['time']] if 'time' in c else [])
        for k, t in c['steps']:
            lines += [t, '/why', '/parse ' + t] if k == 'say' else [t.replace('{smith}', N.get('smith', 'NOBODY')).replace('{farmer}', N.get('farmer', 'NOBODY'))]
        p = os.path.join(out, "%s-full-s%d.chat" % (name, seed)); open(p, "w", newline="\n").write("\n".join(lines) + "\n")
        r = subprocess.run([eng, "chat", "--script", p], capture_output=True, timeout=300, env=env)
        open(os.path.join(out, "%s-full-s%d.txt" % (name, seed)), "wb").write(r.stdout); print(name, seed, r.returncode)
