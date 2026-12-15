"""Checks a re-record of golden files: every changed line must equal its old line once hashes,
token forms and version digits are masked. Run after `UPDATE_GOLDEN=1 cargo test ...`, before
committing the re-record:

    python -I scripts/golden-diff.py [paths...]          (default: golden docs/ui-baseline)

Prints, per file, the changed lines and how many differ beyond the masks, with the first few of
those (old, then new, masked). Exit code 0 when none differ, 1 otherwise. On 2026-12-15 it caught
a topic choice that 4L1a changed in an overmind pin, which the run comparison (same_run.ps1) could
not see, since no game reaches that scenario.

The masks: runs of 8 or more hex digits (hashes, digests) become H; a token joined by ~ (H~H)
becomes H; the digit after P, TOWN-CHOICE-, TOWN-RUN-, ENGINE headless- and v becomes N. A step
that changes something else on purpose names it in its commit and does not rely on this check.
"""
import re
import subprocess
import sys

MASKS = [
    (re.compile(r'[0-9a-fA-F]{8,}'), 'H'),
    (re.compile(r'H(~H)+'), 'H'),
    (re.compile(r'\b(P|TOWN-CHOICE-|TOWN-RUN-|headless-|v)[0-9]+\b'), r'\1N'),
]


def mask(line):
    for pattern, repl in MASKS:
        line = pattern.sub(repl, line)
    return line


def main():
    paths = sys.argv[1:] or ['golden', 'docs/ui-baseline']
    diff = subprocess.run(['git', 'diff', '-U0', '--', *paths], capture_output=True, text=True, encoding='utf-8').stdout
    report = {}
    current, old, new = None, [], []

    def flush():
        if current is None:
            return
        entry = report.setdefault(current, [0, 0, []])
        entry[0] += max(len(old), len(new))
        for a, b in zip(old, new):
            if mask(a) != mask(b):
                entry[1] += 1
                if len(entry[2]) < 3:
                    entry[2].append((mask(a), mask(b)))
        entry[1] += abs(len(old) - len(new))
        old.clear()
        new.clear()

    for line in diff.splitlines():
        if line.startswith('diff --git'):
            flush()
            current = line.split(' b/', 1)[-1]
        elif line.startswith('@@'):
            flush()
        elif line.startswith('-') and not line.startswith('---'):
            old.append(line[1:])
        elif line.startswith('+') and not line.startswith('+++'):
            new.append(line[1:])
    flush()

    bad = 0
    for name, (changed, differ, examples) in sorted(report.items()):
        print(f'{name}: {changed} lines changed, {differ} differ beyond hashes, tokens and versions')
        bad += differ
        for a, b in examples:
            print(f'    - {a[:220]}')
            print(f'    + {b[:220]}')
    print(f'golden-diff: {"ok" if bad == 0 else "DIFFERS"} ({bad} lines differ in {len(report)} files)')
    return 0 if bad == 0 else 1


if __name__ == '__main__':
    sys.exit(main())
