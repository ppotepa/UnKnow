"""PreToolUse hook of this repository (Claude Code): what makes everybody wait is refused, with the form to use instead.

1. A sleep of five seconds or more in the foreground (`sleep 30; cat log`, also in a loop): workers spent 169 hours of
   one week in it. A command may take ten minutes (`.claude/settings.json`), and one started in the background reports
   its end by itself.
2. Heavy cargo (test, build, run, clippy, bench, nextest) and the gate outside `scripts/slot.ps1`: two builds that do not
   know of each other take three to six times as long.

`cargo check` and what builds nothing pass. Whatever this file cannot read it lets through: a fault here blocks nobody.
"""
import json
import re
import shlex
import sys

LONG = 5.0
HEAVY = {'test', 't', 'build', 'b', 'run', 'r', 'clippy', 'bench', 'nextest'}
UNITS = {'': 1, 's': 1, 'm': 60, 'h': 3600, 'd': 86400}
WRAPPERS = {'command', 'builtin', 'exec', 'time', 'nohup', 'env', 'rtk', 'do', 'then', 'else', '{', '!',
            'while', 'until', 'if'}
RTK = (['proxy'], ['err'], ['test'], ['summary'])
SHELLS = {'bash', 'sh', 'pwsh', 'powershell'}

SLEEP = (
    "A sleep of 5 s or more in the foreground is refused here: it only polls. Run the command itself in the foreground "
    "(it may take 10 minutes: timeout 600000), or start it with run_in_background and do other work: its end is reported "
    "to you. To wait for something outside this session, use the Monitor tool."
)
CARGO = (
    "Heavy cargo and the gate run only through the slot (AGENTS.md, \"How we keep it quick\"): "
    "`pwsh -NoProfile -File scripts/slot.ps1 <target folder on the build drive> cargo test -p <crate> <test>`; for the "
    "gate `... slot.ps1 <target> --whole pwsh -NoProfile -File scripts/gate.ps1 -Merge -Target <target>`. "
    "`cargo check` needs no slot."
)


def base(word):
    name = re.split(r'[\\/]', word)[-1].lower()
    return name[:-4] if name.endswith('.exe') else name


def segments(command):
    """The simple commands of a line, each as its words. Text of here-documents is no command."""
    command = re.sub(r"<<-?\s*(['\"]?)(\w+)\1([^\n]*)\n.*?\n\s*\2(?=\s|$)", r'\3', command, flags=re.S)
    lexer = shlex.shlex(command, posix=True, punctuation_chars=';&|()\n')
    lexer.whitespace, lexer.commenters, lexer.whitespace_split = ' \t\r', '', True
    out = [[]]
    for word in lexer:
        if word and all(c in ';&|()\n' for c in word):
            out.append([])
        else:
            out[-1].append(word)
    return [s for s in out if s]


def seconds(words):
    """How long `sleep ...` or `Start-Sleep ...` takes; 0 when it cannot be told."""
    total, scale, args = 0.0, 1.0, words[1:]
    for a in args:
        if re.fullmatch(r'-(m|ms|milliseconds)', a, re.I):
            scale = 0.001
        found = re.fullmatch(r'(\d+(?:\.\d+)?)([smhd]?)', a)
        if found:
            total += float(found[1]) * UNITS[found[2]]
    return total * scale


def refusal(command, background, depth=0):
    for words in segments(command):
        while words and (base(words[0]) in WRAPPERS or re.match(r'^[A-Za-z_]\w*=', words[0])):
            words = words[2:] if base(words[0]) == 'rtk' and words[1:2] in RTK else words[1:]
        if not words:
            continue
        name, rest = base(words[0]), words[1:]
        if name in ('sleep', 'start-sleep') and not background and seconds(words) >= LONG:
            return SLEEP
        if name == 'timeout':
            while rest and re.fullmatch(r'-.*|\d+(\.\d+)?[smhd]?', rest[0]):
                rest = rest[1:]
            why = refusal(shlex.join(rest), background, depth + 1) if depth < 4 else None
            if why:
                return why
        if name == 'cargo':
            verb = next((w for w in rest if not w.startswith(('+', '-'))), '')
            if verb in HEAVY and '--help' not in rest:
                return CARGO
        if name == 'gate.ps1':
            return CARGO
        if name in SHELLS:
            for i, w in enumerate(rest):
                if w.lower() in ('-file', '-f'):
                    if i + 1 < len(rest) and base(rest[i + 1]) == 'gate.ps1':
                        return CARGO
                    break
                if w.lower() in ('-c', '-lc', '-command') and depth < 4:
                    why = refusal(' '.join(rest[i + 1:]), background, depth + 1)
                    if why:
                        return why
                    break
    return None


def main():
    try:
        given = json.load(sys.stdin).get('tool_input') or {}
        why = refusal(given.get('command') or '', bool(given.get('run_in_background')))
    except Exception:
        return
    if why:
        print(json.dumps({'hookSpecificOutput': {
            'hookEventName': 'PreToolUse', 'permissionDecision': 'deny', 'permissionDecisionReason': why}}))


if __name__ == '__main__':
    main()
