"""Writes the section 12.5 sessions as chat-lab scripts: three meetings of one pair on different game days with an independent
event between them, and three 50-player-turn sessions built from campaign `long` templates (the manifest is read only).
usage: python -I gen_sessions.py SEED OUTDIR MANIFEST"""
import json, os, sys
seed, out, man = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(out, exist_ok=True)
m = json.load(open(man, encoding='utf-8'))
long_ = {}
for c in m['cases']:
    if c['group'] == 'long': long_.setdefault(c['id'].rsplit('-s', 1)[0], c)
def tmpl(n): return [l for l in long_[n]['lines'] if isinstance(l, str)]
head = [f'/seed {seed}', '/profile full', '/add smith at 3']
# --- three meetings (day 0, +1, +3); events between: stores lowered; the other person talked to; a mood shock
meet = head + ['/time 10:00',
 'Hello.', 'What are you selling?', 'How much is one loaf of bread?', 'I will take one loaf.', 'Did I buy anything just now?',
 'How is the weather today?', 'And how much was it again?', 'No, I meant two loaves, not one.', 'Goodbye.',
 '# --- event between meeting 1 and 2: the town stores run short (independent of the pair)',
 '/inject lower 9999', '/wait next day',
 'Hello again.', 'Do you remember what I bought yesterday?', 'Is it the same price as yesterday?', 'Why is there so little in the stores?',
 'Never mind that. Do you have flour?', 'Sell me all your flour.', 'I need it for my own oven, not for you.', 'Goodbye.',
 '# --- event between meeting 2 and 3: two days pass; the resident is hungry and in a bad mood',
 '/wait next day', '/hunger 80', '/mood irritability=80', '/wait next day',
 'Hello.', 'What did I ask you about last time?', 'Have you been well?', 'Can you sell me some bread now?', 'What happened in the town since I came last?', 'Goodbye.']
open(os.path.join(out, 'meetings.chat'), 'w', encoding='utf-8', newline='\n').write('\n'.join(l for l in meet if not l.startswith('#')) + '\n')
open(os.path.join(out, 'meetings.annotated.txt'), 'w', encoding='utf-8').write('\n'.join(meet) + '\n')
# --- three 50-turn sessions: concatenations of long templates, a day between them, a topic change marker line each
plans = {'long50-A': ['long-day-store-1', 'long-day-errand-1', 'long-day-inn-1'], 'long50-B': ['long-day-forge-1', 'long-day-clock-1', 'long-day-store-2'], 'long50-C': ['long-day-inn-2', 'long-day-forge-2', 'long-day-errand-2']}
for name, parts in plans.items():
    lines, turns = list(head) + ['/time 09:30'], 0
    for p in parts:
        for l in tmpl(p):
            if turns >= 50 and not l.startswith('/'): break
            lines.append(l); turns += (not l.startswith('/'))
        if turns < 50 and p != parts[-1]: lines.append('/wait next day')
        if turns >= 50: break
    n = 50
    # top up from a fourth template when three give fewer than 50 player turns
    extra = tmpl('long-day-clock-2')
    while turns < n:
        l = extra[(turns - 1) % len(extra)]; lines.append(l); turns += (not l.startswith('/'))
    open(os.path.join(out, name + '.chat'), 'w', encoding='utf-8', newline='\n').write('\n'.join(lines) + '\n')
    print(name, 'player turns', turns, 'from', parts)
print('meetings player turns', sum(1 for l in meet if not l.startswith('/') and not l.startswith('#')))
