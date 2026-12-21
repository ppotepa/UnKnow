"""Mechanical counters for a chat-lab transcript (technical review, not a human result).
usage: python -I score_counters.py TRANSCRIPT.txt   -> JSON: turns, replies, max run of identical replies, repeated-after-changed-input count,
clarification replies (a reply ending in '?'), 'Go away'/'Never mind' endings, replies per player line."""
import json, re, sys
txt = open(sys.argv[1], encoding='utf-8').read().replace('\r\n', '\n')
blocks = []; cur = None
for l in txt.split('\n'):
    if l.startswith('> '): cur = [l[2:], []]; blocks.append(cur)
    elif cur is not None: cur[1].append(l)
said = [(c, [x for x in b if re.match(r'^[A-Z][a-z]+: ', x)]) for c, b in blocks if not c.startswith('/')]
replies = [(c, ' | '.join(r)) for c, r in said]
run = best = 1; same_changed = 0
for i in range(1, len(replies)):
    if replies[i][1] and replies[i][1] == replies[i - 1][1]:
        run += 1; best = max(best, run)
        if replies[i][0] != replies[i - 1][0]: same_changed += 1
    else: run = 1
res = dict(player_turns=len(said), silent=sum(1 for _, r in replies if not r), max_identical_run=best,
           identical_reply_after_changed_input=same_changed, clarifying_replies=sum(1 for _, r in replies if r.rstrip().endswith('?')),
           endings=sum(1 for _, r in replies if re.search(r'Go away|Never mind|Goodbye|Farewell', r)))
print(json.dumps(res))
