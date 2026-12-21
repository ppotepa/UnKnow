"""Rewrite super::X to super::super::X at the error sites rustc names (one pass)."""
import re, sys, collections
log = open(sys.argv[1], encoding='utf-8', errors='replace').read().splitlines()
pat = re.compile(r"^(crates[^:]+):(\d+):(\d+): error\[E04(?:32|33|25|12)\]: .*?`super::([A-Za-z_][A-Za-z0-9_]*)|^(crates[^:]+):(\d+):(\d+): error\[E04(?:32|33|25|12)\]: cannot find (?:type |value |function |struct |trait |macro )?`([A-Za-z_][A-Za-z0-9_]*)` in (?:module )?`super`")
sites = collections.defaultdict(set)
for l in log:
    m = pat.match(l)
    if not m: continue
    if m.group(1): f, ln, name = m.group(1), int(m.group(2)), m.group(4)
    else: f, ln, name = m.group(5), int(m.group(6)), m.group(8)
    sites[f.replace('\\', '/')].add((ln, name))
done = left = 0
for f, ss in sites.items():
    text = open(f, encoding='utf-8', newline='').read()
    nl = '\r\n' if '\r\n' in text else '\n'
    lines = text.split(nl)
    for ln, name in sorted(ss):
        s = lines[ln - 1]
        new = re.sub(r"(?<![A-Za-z0-9_:])super::" + re.escape(name) + r"\b", "super::super::" + name, s)
        if new != s:
            lines[ln - 1] = new; done += 1
        else:
            left += 1; print(f"LEFT {f}:{ln} {name}: {s.strip()[:120]}")
    open(f, 'w', encoding='utf-8', newline='').write(nl.join(lines))
print("fixed", done, "left", left)
