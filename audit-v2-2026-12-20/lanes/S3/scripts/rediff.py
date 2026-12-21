"""Re-diffs saved pair transcripts (no engine run). Blocks are aligned on commands present in BOTH scripts; commands only in one
script are reported with their own output. usage: python -I rediff.py DIR   (reads DIR/*.a.txt .b.txt .a2.txt, writes DIR/*.v2.json)"""
import glob, json, os, re, sys
def blocks(txt):
    out = []; cur = None
    for l in txt.replace('\r\n', '\n').split('\n'):
        if l.startswith('> '): cur = [l[2:], []]; out.append(cur)
        elif cur is not None: cur[1].append(l)
    return [(c, '\n'.join(b).rstrip()) for c, b in out]
def fields(body): return dict(re.findall(r'^  ([\w.]+): (.*)$', body, re.M))
for fa in sorted(glob.glob(os.path.join(sys.argv[1], '*.a.txt'))):
    base = fa[:-6]; lab = os.path.basename(base)
    ta = open(fa, encoding='utf-8').read(); tb = open(base + '.b.txt', encoding='utf-8').read()
    t2 = open(base + '.a2.txt', encoding='utf-8').read() if os.path.exists(base + '.a2.txt') else None
    ba, bb = blocks(ta), blocks(tb)
    ca, cb = {c for c, _ in ba}, {c for c, _ in bb}
    only_a = [(c, b) for c, b in ba if c not in cb]; only_b = [(c, b) for c, b in bb if c not in ca]
    sa = [(c, b) for c, b in ba if c in cb]; sb = [(c, b) for c, b in bb if c in ca]
    diffs = []
    for i, ((c, x), (c2, y)) in enumerate(zip(sa, sb)):
        if c != c2: diffs.append(dict(i=i, cmd=c, misaligned=c2)); break
        if x != y:
            fx, fy = fields(x), fields(y)
            keys = sorted({k for k in set(fx) | set(fy) if fx.get(k) != fy.get(k)})
            d = dict(i=i, cmd=c, fields=keys)
            if keys: d['a'] = {k: fx.get(k) for k in keys[:8]}; d['b'] = {k: fy.get(k) for k in keys[:8]}
            else:
                xl, yl = x.split('\n'), y.split('\n'); d['lines_a'] = [l for l in xl if l not in yl][:6]; d['lines_b'] = [l for l in yl if l not in xl][:6]
            diffs.append(d)
    res = dict(label=lab, control_identical=(t2 == ta) if t2 is not None else None, n_common_blocks=len(sa), n_diff_blocks=len(diffs),
               cmds_only_a=[c for c, _ in only_a], cmds_only_b=[c for c, _ in only_b], only_b_output={c: b[:300] for c, b in only_b}, only_a_output={c: b[:300] for c, b in only_a},
               errors_a=[l for l in ta.split('\n') if l.startswith('error')][:3], errors_b=[l for l in tb.split('\n') if l.startswith('error')][:3],
               first_diff=diffs[0] if diffs else None, diffs=diffs[:40])
    json.dump(res, open(base + '.v2.json', 'w', encoding='utf-8'), indent=1, ensure_ascii=False)
print('ok')
