"""Move `mod x;` lines that sit above the inner `//!` docs of a file to just after those docs."""
import sys
for p in sys.argv[1:]:
    s = open(p, encoding='utf-8', newline='').read()
    nl = '\r\n' if '\r\n' in s else '\n'
    lines = s.split(nl)
    head = []
    i = 0
    while i < len(lines) and (lines[i].strip() == '' or (lines[i].startswith('mod ') or lines[i].startswith('pub mod ') or lines[i].startswith('#[path') or lines[i].startswith('#[cfg'))):
        head.append(lines[i]); i += 1
    if i < len(lines) and lines[i].startswith('//!') and any(h.strip() for h in head):
        docs = []
        while i < len(lines) and lines[i].startswith('//!'):
            docs.append(lines[i]); i += 1
        lines = docs + [''] + [h for h in head if h.strip()] + lines[i:]
        open(p, 'w', encoding='utf-8', newline='').write(nl.join(lines))
        print('fixed', p)
