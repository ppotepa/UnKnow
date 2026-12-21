"""Writes the A5 rig pairs as chat-lab scripts: sessions/rigs/<seed>/<NAME>-a.chat and -b.chat (a = base, b = variant, one change).
usage: python -I gen_rigs.py SEED OUTDIR   (people by role: keeper = the one spoken with, smith = the other person)"""
import os, sys
seed, out = sys.argv[1], sys.argv[2]
os.makedirs(out, exist_ok=True)
import re, subprocess
def names(seed):
    p = os.path.join(out, f'_people{seed}.chat'); open(p, 'w').write(f'/seed {seed}\n/profile full\n/people\n')
    t = subprocess.run(['F:/Build/uknown-lingua/audit-v2/ref/release/uknown-headless.exe', 'chat', '--script', os.path.abspath(p)], capture_output=True).stdout.decode('utf-8', 'replace')
    d = {}
    for m in re.finditer(r'\(info\) \d+ (\w+) \((\w+)\)', t): d.setdefault(m[2], m[1])
    return d
NM = names(seed)
SM, FA = NM.get('smith', 'NOBODY'), NM.get('farmer', 'NOBODY')
HEAD = [f'/seed {seed}', '/profile full', '/leader neurotic', '/add smith at 3', '/add farmer at 4']
def days(n, watch=True):
    r = []
    for _ in range(n):
        r += ['/wait next day'] + (['/chainwatch'] if watch else [])
    return r
Q = ['What happened?', '/why']
MSG = 'There is no bread in the town. Tell the leader.'
pairs = {
 # --- Overmind A-H. 'inject' lines are direct injections (downstream half only) and are labelled so in the result.
 'OA-hidden-shortage':      (['/chainwatch'] + days(3), ['/hunger 95', '/chainwatch'] + days(3)),
 'OA-pos-store-notice':     (['/hunger 95', '/chainwatch'] + days(3), ['/hunger 95', '/inject lower 9999', '/chainwatch'] + days(3)),
 'OB-message':              (['/hunger 95', '/chainwatch'] + days(3), ['/hunger 95', MSG, '/chainwatch'] + days(3)),
 'OC-route-cut':            (['/inject lower 9999', '/chainwatch'] + days(3), ['/inject lower 9999', '/inject stores 9999', '/chainwatch'] + days(3)),
 'OD-false-message':        (['/chainwatch'] + days(3), [MSG, '/chainwatch'] + days(3)),
 'OE-two-tellers':          (['/knows "The keeper usually sells bread." from smith', '/mem', '/who', '/chainwatch'] + days(2),
                             ['/knows "The keeper usually sells bread." from smith', '/knows "The keeper usually sells bread." from farmer', '/mem', '/who', '/chainwatch'] + days(2)),
 'OF-newer-contrary [injected]': (['/inject report food 10 0', '/chainwatch'] + days(3), ['/inject report food 10 0', '/inject report food 95 0', '/chainwatch'] + days(3)),
 'OG-store-refilled':       (['/inject lower 9999', '/chainwatch'] + days(4), ['/inject lower 9999', '/chainwatch', '/wait next day', '/inject stores 9999'] + ['/chainwatch'] + days(3)),
 'OH-leader-off':           (['/inject lower 9999', '/chainwatch'] + days(3), ['/leader none'] [0:0] + ['/inject lower 9999', '/chainwatch'] + days(3)),
 # --- mind pairs (chat-lab level); will/learn pairs run through abrun.py (headless flags)
 'M1-trusted-vs-liar':      (['/inject trust keeper smith 40', '/knows "The keeper usually sells bread." from smith', '/mem', '/who', 'Do you sell bread?'] + Q, ['/inject liar smith keeper', '/knows "The keeper usually sells bread." from smith', '/mem', '/who', 'Do you sell bread?'] + Q),
 'M2-mask-social':          (['/hunger 80', 'Can you give me some bread?'] + Q + days(1, False), ['/inject mask Social', '/hunger 80', 'Can you give me some bread?'] + Q + days(1, False)),
 'M3-honesty-swap':         (['Do you have bread?'] + Q, ['Do you have bread?'] + Q),
 'M4-need':                 (['/hunger 10', 'Do you have bread?'] + Q, ['/hunger 90', 'Do you have bread?'] + Q),
 'M5-say-vs-whisper':       (['The keeper usually sells bread.', '/mem', '/who', '/mem '+SM, '/mem '+FA], ['/whisper The keeper usually sells bread.', '/mem', '/who', '/mem '+SM, '/mem '+FA]),
 'M6-sleep':                (['/time +1 14:00', 'Hello.'] + Q, ['/time +1 02:30', 'Hello.'] + Q),
}
# M3: the trait line is a scene line (before the first live line); it goes into the head of the variant.
heads = {'M3-honesty-swap': (['/trait honesty=90'], ['/trait honesty=10']), 'OH-leader-off': ([], ['/leader none'])}
for name, (a, b) in pairs.items():
    ha, hb = heads.get(name, ([], []))
    n = name.split(' ')[0]
    for tag, h, body in (('a', ha, a), ('b', hb, b)):
        # scene lines first, then the rest
        scene = [l for l in body if l.split(' ')[0] in ('/time', '/trait', '/leader')]
        live = [l for l in body if l not in scene]
        open(os.path.join(out, f'{n}-{tag}.chat'), 'w', encoding='utf-8', newline='\n').write('\n'.join(HEAD[:1] + HEAD[1:] + h + scene + live) + '\n')
print(len(pairs), 'pairs in', out)
