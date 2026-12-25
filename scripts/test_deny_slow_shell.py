"""Tests of scripts/hooks/deny_slow_shell.py: python -I -B scripts/test_deny_slow_shell.py"""
import json
import pathlib
import subprocess
import sys
import unittest

HOOK = pathlib.Path(__file__).resolve().parent / 'hooks' / 'deny_slow_shell.py'


sys.path.insert(0, str(HOOK.parent))
import deny_slow_shell  # noqa: E402

KIND = {None: None, deny_slow_shell.SLEEP: 'sleep', deny_slow_shell.CARGO: 'cargo'}


def said(command, background=False):
    return KIND[deny_slow_shell.refusal(command, background)]


def answered(text):
    """What the program prints for what it is given, as the harness runs it."""
    run = subprocess.run([sys.executable, '-I', '-B', str(HOOK)], input=text, capture_output=True, text=True)
    assert run.returncode == 0 and not run.stderr, run.stderr
    return json.loads(run.stdout)['hookSpecificOutput'] if run.stdout else None


class Hook(unittest.TestCase):
    def check(self, want, commands):
        for c in commands:
            with self.subTest(command=c):
                self.assertEqual(said(c), want)

    def test_a_long_sleep_is_refused(self):
        self.check('sleep', [
            'sleep 30; cat build.log', 'cat a; sleep 1m', 'sleep 5', '/usr/bin/sleep 90',
            'while ! grep -q done log; do sleep 20; done', 'until test -f x\ndo\n  sleep 10\ndone',
            "bash -c 'sleep 60; tail log'", 'timeout 600 sleep 30', 'timeout -k 5 600 sleep 30', 'Start-Sleep -Seconds 30; Get-Content log',
            'Start-Sleep 15', 'start-sleep -Milliseconds 9000', 'rtk proxy sleep 45', 'pwsh -NoProfile -Command "Start-Sleep 60"',
        ])

    def test_a_short_sleep_and_the_word_pass(self):
        self.check(None, [
            'sleep 2; curl localhost', 'Start-Sleep -Milliseconds 500', 'rg "sleep 30" scripts', "echo 'sleep 30; cat x'",
            'git commit -m "no sleep 60 any more"', 'cat sleep 30', "cat > x.sh <<'E'\nsleep 30\ncargo test\nE\nls",
        ])

    def test_a_sleep_in_the_background_passes(self):
        self.assertIsNone(said('until test -f x; do sleep 10; done', background=True))

    def test_heavy_cargo_outside_the_slot_is_refused(self):
        self.check('cargo', [
            'cargo test -p kernel', 'cd x && cargo build --release', 'rtk cargo clippy', 'rtk test cargo test', 'timeout 600 cargo test', 'rtk proxy cargo run -p lingua-bench',
            'CARGO_TARGET_DIR=/f/x cargo test', '$env:A = "b"; cargo t', 'cargo +nightly bench', 'cargo.exe nextest run',
            'cargo --quiet test', 'time cargo b', 'cargo test 2>&1 | tail -5', '& cargo test',
            'pwsh -NoProfile -File scripts/gate.ps1 -Merge', './scripts/gate.ps1 -Fast', "bash -c 'cargo test'",
        ])

    def test_heavy_cargo_in_the_background_is_refused_too(self):
        self.assertEqual(said('cargo test', background=True), 'cargo')

    def test_light_cargo_and_the_slot_pass(self):
        self.check(None, [
            'cargo check -p town --tests', 'cargo metadata', 'cargo tree -p town', 'cargo --version', 'cargo test --help',
            'pwsh -NoProfile -File scripts/slot.ps1 F:/Build/x cargo test -p town',
            'pwsh -NoProfile -File scripts/slot.ps1 F:/Build/x --whole pwsh -NoProfile -File scripts/gate.ps1 -Merge',
            'rg "cargo test" AGENTS.md', 'git log --grep "cargo build"',
        ])

    def test_the_program_answers_as_the_harness_reads_it(self):
        out = answered(json.dumps({'tool_input': {'command': 'sleep 30; cat x'}}))
        self.assertEqual((out['hookEventName'], out['permissionDecision']), ('PreToolUse', 'deny'))
        self.assertEqual(out['permissionDecisionReason'], deny_slow_shell.SLEEP)

    def test_what_cannot_be_read_passes(self):
        for text in ('not json', '[]', json.dumps({'tool_input': {'command': "sleep 30; echo 'open"}})):
            with self.subTest(text=text):
                self.assertIsNone(answered(text))


if __name__ == '__main__':
    unittest.main()
