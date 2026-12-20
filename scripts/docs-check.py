"""Checks the documents (decision 300): the set of Markdown files, their sizes, their headings,
and every reference to docs/ from any text file. Standard library only.

  python -I scripts/docs-check.py          exit 0 when clean, 1 with a list of problems
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
KIB = 1024

# The documents and their size limits in bytes.
LIMITS = {
    'README.md': 6 * KIB,
    'AGENTS.md': 6 * KIB,
    'CLAUDE.md': 2 * KIB,
    'LOG.md': 20 * KIB,
    'docs/FOUNDATION.md': 20 * KIB,
    'docs/lingua.md': 40 * KIB,
    'docs/overmind.md': 25 * KIB,
    'docs/gameplay.md': 20 * KIB,
    'docs/music-knowledge.md': 8 * KIB,
    'docs/plan.md': 8 * KIB,
    'docs/tools.md': 10 * KIB,
    'world/FORMAT.md': 40 * KIB,
}
# Other Markdown allowed: a short README beside data or a tool, and the skills.
ALLOWED = [
    (re.compile(r'^(golden|fixtures|tools)/.+/README\.md$'), 4 * KIB),
    (re.compile(r'^(golden|fixtures)/README\.md$'), 4 * KIB),
    (re.compile(r'^\.claude/skills/[^/]+/SKILL\.md$'), None),
]
SKIP = ('CONCEPTS/',)               # the owner's side work, outside these rules
# Recorded outputs, and the packet ledger whose rows name the files of their time.
NO_SCAN = ('golden/', 'CONCEPTS/', 'docs/packets.tsv')
TEXT = {'.rs', '.py', '.ps1', '.sh', '.cmd', '.toml', '.txt', '.tsv', '.csv', '.json', '.md'}

DATE = re.compile(r'\b20\d\d-\d\d-\d\d\b')
PACKET = re.compile(r'\b[0-9][LSGM][0-9]+[a-z]?\b')
HEADING_WORDS = re.compile(r'\b(proposal|amendments?|research)\b', re.I)
DOC_REF = re.compile(r'(?<![\w/.-])docs/[A-Za-z0-9_./#-]*[A-Za-z0-9_/-]')
OLD_SECTION = re.compile(r'(?<![\w/.-])docs/[A-Za-z0-9_-]+\.md(?:[ ,(]*(?:sections?|§)\s*|\s+)\d+(?:\.\d+)?[a-z]?\b')
MD_LINK = re.compile(r'\]\(([^)\s]+)\)')


def files():
    out = subprocess.run(['git', '-C', str(ROOT), 'ls-files', '-co', '--exclude-standard'],
                         capture_output=True, text=True, check=True).stdout
    return sorted(p for p in out.splitlines() if (ROOT / p).is_file())


def slug(text):
    s = text.strip().lower().replace('`', '')
    s = re.sub(r'[^\w\- ]', '', s)
    return s.replace(' ', '-')


def anchors(path, cache={}):
    if path not in cache:
        seen, found = {}, set()
        in_code = False
        for line in (ROOT / path).read_text(encoding='utf-8', errors='replace').splitlines():
            if line.startswith('```'):
                in_code = not in_code
            if in_code:
                continue
            m = re.match(r'^#{1,6}\s+(.*?)\s*#*\s*$', line)
            if m:
                base = slug(m.group(1))
                n = seen.get(base, 0)
                seen[base] = n + 1
                found.add(base if n == 0 else f'{base}-{n}')
        cache[path] = found
    return cache[path]


def main():
    problems = []
    all_files = files()
    present = set(all_files)

    for p in all_files:
        if not p.endswith('.md') or p.startswith(SKIP):
            continue
        size = (ROOT / p).stat().st_size
        limit = LIMITS.get(p)
        if limit is None:
            rule = next((lim for rx, lim in ALLOWED if rx.match(p)), False)
            if rule is False:
                problems.append(f'{p}: not one of the documents (decision 300)')
                continue
            limit = rule
        if limit is not None and size > limit:
            problems.append(f'{p}: {size} bytes, limit {limit}')
        if p.startswith('docs/'):
            text = (ROOT / p).read_text(encoding='utf-8', errors='replace')
            for n, line in enumerate(text.splitlines(), 1):
                if line.startswith('#') and (DATE.search(line) or HEADING_WORDS.search(line) or PACKET.search(line)):
                    problems.append(f'{p}:{n}: heading carries a date, a packet id or history: {line.strip()}')
                elif p != 'docs/plan.md' and PACKET.search(line):
                    problems.append(f'{p}:{n}: packet id outside docs/plan.md: {PACKET.search(line).group(0)}')

    for p in all_files:
        if p.startswith(NO_SCAN) or Path(p).suffix not in TEXT:
            continue
        text = (ROOT / p).read_text(encoding='utf-8', errors='replace')
        for n, line in enumerate(text.splitlines(), 1):
            for m in OLD_SECTION.finditer(line):
                problems.append(f'{p}:{n}: cite by anchor, not by section number: {m.group(0)}')
            for m in DOC_REF.finditer(line):
                ref = m.group(0)
                target, _, anchor = ref.partition('#')
                target = target.rstrip('/.')
                if target.startswith('docs/') and not any(f == target or f.startswith(target + '/') or f.startswith(target) and ref.endswith('-') for f in present):
                    problems.append(f'{p}:{n}: {ref}: no such file')
                elif anchor and target.endswith('.md') and anchor not in anchors(target):
                    problems.append(f'{p}:{n}: {ref}: no such heading')
            if p.endswith('.md'):
                for m in MD_LINK.finditer(line):
                    link = m.group(1)
                    if re.match(r'^[a-z]+:', link):
                        continue
                    target, _, anchor = link.partition('#')
                    path = (ROOT / p).parent / target if target else ROOT / p
                    try:
                        rel = path.resolve().relative_to(ROOT).as_posix()
                    except ValueError:
                        problems.append(f'{p}:{n}: link outside the repository: {link}')
                        continue
                    if not path.exists():
                        problems.append(f'{p}:{n}: broken link: {link}')
                    elif anchor and rel.endswith('.md') and anchor not in anchors(rel):
                        problems.append(f'{p}:{n}: no such heading: {link}')

    sizes = ', '.join(f'{p} {(ROOT / p).stat().st_size // KIB} KB' for p in LIMITS if p in present)
    print(f'docs-check: {sizes}')
    for line in problems:
        print(line)
    print(f'docs-check: {"clean" if not problems else f"{len(problems)} problems"}')
    return 1 if problems else 0


if __name__ == '__main__':
    sys.exit(main())
