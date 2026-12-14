import contextlib
import io
import json
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import demo_runs as demo


def chronicle(outcome='Bread', worker=None, digest='0123456789abcdef', seed=1, span='evening', place=None, delay=0):
    days = 1 if span == 'evening' else 7
    worker = worker if worker is not None else 'returned' if outcome == 'Sponsor' else 'unknown'
    place = place if place is not None else {'Bread': '5', 'Sponsor': '7', 'Rent': '8', 'Promise': '9'}.get(outcome, '-')
    last = 60 + days - 1
    time = f'{12 + delay // 3600:02}:{delay // 60 % 60:02}:{delay % 60:02}'
    return (f'#0 d60 06:00 - RUN seed:{seed} size:44 people:16 demo:{days} trial:{int(days == 7)}\n'
            f'#1 d60 12:00 p0 OP BOWL_OPEN days:{days} bell:{last * 86400 + 72000} because:#0\n'
            f'#2 d60 {time} p0 KEY Z on:winter pick:Bread\n'
            f'#3 d{last} 20:00 - WORLD BOWL_BELL\n'
            f'#4 d{last + 1} 07:00 - WORLD BOWL_DAWN\n'
            f'#5 d{last + 1} 07:00 - WORLD BOWL_RESULT phase:Finished outcome:{outcome} place:{place} worker:{worker}\n'
            f'#6 d{last + 1} 07:00 - END hash:{digest} events:7\n')


class LogTests(unittest.TestCase):
    def test_all_outcomes_and_worker_states_parse_and_unknown_is_allowed(self):
        for outcome in demo.OUTCOMES:
            for worker in demo.WORKERS:
                row = demo.inspect(io.StringIO(chronicle(outcome, worker)))
                if outcome == 'Sponsor' and worker != 'returned':
                    self.assertIn('Sponsor outcome requires a returned worker', row['failures'])
                    continue
                self.assertEqual(row['failures'], [])
                self.assertEqual((row['outcome'], row['worker'], row['end_digest']), (outcome, worker, '0123456789abcdef'))
        row = demo.inspect(io.StringIO(chronicle(place='3').replace('\n', '\r\n')))
        self.assertEqual(row['place'], '3')
        self.assertFalse(row['failures'])

    def test_missing_duplicate_malformed_and_wrongly_ordered_markers_fail(self):
        good = chronicle()
        cases = [
            '', good.replace('BOWL_BELL', 'other'), good.replace('BOWL_DAWN', 'BOWL_BELL'),
            good.replace('BOWL_RESULT', 'BOWL_DAWN'),
            good.replace('BOWL_BELL', 'TEMP').replace('BOWL_DAWN', 'BOWL_BELL').replace('TEMP', 'BOWL_DAWN'),
            good.replace('phase:Finished', 'phase:Dinner'), good.replace('worker:unknown', 'worker:invalid'),
            good.replace('outcome:Bread', 'outcome:Impossible'), good.replace('place:5', 'place:-1'),
            good.replace('worker:unknown', 'worker:unknown worker:away'), good.replace('worker:unknown', ''),
            good.replace('events:7', 'events:6'), good.replace('hash:0123456789abcdef', 'hash:bad'),
            '\n'.join(good.splitlines()[:-1]), good + '#7 d61 07:00 - WORLD late\n',
            good.replace('#2', '#1'), good.replace('d61 07:00 - WORLD BOWL_DAWN', 'd59 07:00 - WORLD BOWL_DAWN'),
            good.replace('20:00', '24:00'), good.replace('WORLD BOWL_BELL', 'UNKNOWN BOWL_BELL'),
            good.replace('BOWL_RESULT phase:', 'BOWL_RESULT extra:field phase:'),
            good.replace('demo:1', 'demo:2'), good.replace('seed:1', 'seed:18446744073709551616'),
            good.replace('size:44', 'size:96'), good.replace('people:16', 'people:17'),
            good.replace('demo:1', 'demo:1 demo:7'), good.replace('place:5', 'place:-'),
        ]
        for text in cases:
            with self.subTest(text=text): self.assertTrue(demo.inspect(io.StringIO(text))['failures'])

    def test_replay_compares_digest_and_semantic_result(self):
        first = demo.inspect(io.StringIO(chronicle()))
        first['replay_match'] = True
        baseline = demo.compare_replay(first, None)
        for changed in [chronicle(digest='fedcba9876543210'), chronicle(outcome='Bench'), chronicle(worker='away')]:
            row = demo.inspect(io.StringIO(changed))
            row['replay_match'] = True
            demo.compare_replay(row, baseline)
            self.assertFalse(row['replay_match'])
            self.assertIn('replay mismatch versus repetition 1', row['failures'])
        invalid = {'log_valid': False, 'failures': []}
        demo.compare_replay(invalid, baseline)
        self.assertIsNone(invalid['replay_match'], 'invalid data cannot demonstrate parity')

    def test_arrival_to_first_winter_key_and_explicit_refusals_are_counted(self):
        row = demo.inspect(io.StringIO(chronicle(delay=125)))
        self.assertEqual(row['first_actionable_seconds'], 125)
        lines = chronicle().splitlines()
        # Insert ordinary refusal records before the bell, then renumber events.
        lines[3:3] = ['#0 d60 12:00 p0 OP BOWL_REFUSE because:#0', '#0 d60 12:00 p0 OP SAY refuse plain because:#0', '#0 d60 12:00 p0 OP DECLINE ada bob r1 because:#0']
        lines = ['#' + str(i) + ' ' + line.split(' ', 1)[1] for i, line in enumerate(lines)]
        lines[-1] = lines[-1].replace('events:7', 'events:10')
        row = demo.inspect(io.StringIO('\n'.join(lines)))
        self.assertEqual(row['refusal_count'], 2)
        self.assertFalse(row['failures'])


class RunnerTests(unittest.TestCase):
    def run_batch(self, root, mismatch=False, bad_outcome=False, same_place=False, unavailable=False, wrong_identity=False):
        exe = root / 'game.exe'
        exe.write_bytes(b'fake selected game')
        out = root / 'output'
        calls = []
        def produce(cmd, **kwargs):
            calls.append(cmd)
            seed = int(cmd[cmd.index('--seed') + 1])
            span = cmd[cmd.index('--demo') + 1]
            script = cmd[cmd.index('--scenario') + 1]
            expected = next(expected for _, expected, candidate in demo.PATHS if candidate == script)
            log = Path(cmd[cmd.index('--log') + 1])
            if unavailable:
                kwargs['stderr'].write(b'Scenario failed. scenario choice is not visible: Sponsor\n')
                return subprocess.CompletedProcess(cmd, 1)
            digest = 'fedcba9876543210' if mismatch and log.stem.endswith('-2') else '0123456789abcdef'
            log.write_text(chronicle('Rent' if bad_outcome else expected, digest=digest, seed=seed + int(wrong_identity), span=span,
                                     place='5' if same_place and expected == 'Sponsor' else None))
            return subprocess.CompletedProcess(cmd, 0)
        args = ['demo_runs.py', '--exe', str(exe), '--out', str(out), '--first', '2', '--count', '2', '--jobs', '2', '--span', 'week', '--repeat', '2']
        with patch('sys.argv', args), patch('demo_runs.subprocess.run', produce), contextlib.redirect_stdout(io.StringIO()):
            code = demo.main()
        return code, out, calls, args

    def test_parallel_runs_have_unique_paths_and_deterministic_ordered_summaries(self):
        with tempfile.TemporaryDirectory() as temp:
            code, out, calls, args = self.run_batch(Path(temp))
            self.assertEqual(code, 0)
            self.assertEqual(len(calls), 16)
            self.assertEqual(len({cmd[-1] for cmd in calls}), 16)
            rows = [json.loads(line) for line in (out / 'summary.jsonl').read_text().splitlines()]
            self.assertEqual([(row['seed'], row['path'], row['repeat']) for row in rows],
                             [(seed, name, repetition) for seed in [2, 3] for name, _, _ in demo.PATHS for repetition in [1, 2]])
            self.assertTrue(all(row['ok'] and row['replay_match'] for row in rows))
            self.assertTrue(all(row['first_actionable_seconds'] == 0 for row in rows))
            self.assertTrue(all(row['distinct_place'] for row in rows if row['path'] == 'sponsor'))
            self.assertEqual(json.loads((out / 'result.json').read_text())['seeds_without_successful_place'], [])
            self.assertEqual(len((out / 'summary.csv').read_text().splitlines()), 17)
            with patch('sys.argv', args), contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit): demo.main()

    def test_wrong_outcomes_and_changed_replays_have_nonzero_exit_and_reasons(self):
        for mismatch, wrong in [(True, False), (False, True)]:
            with self.subTest(mismatch=mismatch, wrong=wrong), tempfile.TemporaryDirectory() as temp:
                code, out, _, _ = self.run_batch(Path(temp), mismatch, wrong)
                self.assertEqual(code, 1)
                result = json.loads((out / 'result.json').read_text())
                self.assertEqual(result['failed_runs'], 8 if mismatch else 16)
                self.assertEqual(result['replay_mismatches'], 8 if mismatch else 0)
                self.assertTrue(result['reasons'])
                self.assertEqual(result['seeds_without_successful_place'], [], 'a path mismatch is separate from an observed valid place')

    def test_launch_failures_remain_explicit_rows_without_claiming_replay_parity(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            exe = root / 'game.exe'
            exe.write_bytes(b'fake selected game')
            out = root / 'failed'
            args = ['demo_runs.py', '--exe', str(exe), '--out', str(out), '--count', '1', '--jobs', '2', '--repeat', '2']
            with patch('sys.argv', args), patch('demo_runs.subprocess.run', side_effect=OSError('injected launch failure')), contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(demo.main(), 1)
            rows = [json.loads(line) for line in (out / 'summary.jsonl').read_text().splitlines()]
            self.assertEqual(len(rows), 8)
            for row in rows:
                self.assertFalse(row['ok'])
                self.assertIsNone(row['replay_match'])
                self.assertIsNone(row['end_digest'])
                self.assertIn('injected launch failure', row['failures'][0])

    def test_shared_tables_wrong_identity_and_unavailable_choices_are_reported(self):
        for option in ['same_place', 'unavailable', 'wrong_identity']:
            with self.subTest(option=option), tempfile.TemporaryDirectory() as temp:
                code, out, _, _ = self.run_batch(Path(temp), **{option: True})
                self.assertEqual(code, 1)
                result = json.loads((out / 'result.json').read_text())
                if option == 'same_place':
                    self.assertEqual(result['same_place_seeds'], [2, 3])
                    self.assertEqual(result['failed_runs'], 4)
                else:
                    self.assertEqual(result['seeds_without_successful_place'], [2, 3])
                if option == 'unavailable':
                    self.assertEqual(result['unavailable_choices'], 16)
                    self.assertEqual(result['failed_scripts'], 16)


if __name__ == '__main__': unittest.main()
