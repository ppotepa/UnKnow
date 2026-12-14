import json
import tempfile
import subprocess
import unittest
from pathlib import Path
from unittest.mock import patch
import bulk


class BulkTests(unittest.TestCase):
    def test_strict_manifest_agreement_and_truncation(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / 'run.log'
            good = '#0 d1 00:00 - RUN seed:1 size:44 people:16 days:1 headless build:0123456789abcdef\n#1 d2 00:00 - END hash:fedcba9876543210 events:2\n'
            world = {'hash': '0123456789abcdef'}
            check = lambda: bulk.inspect_log(path, 1, 44, 16, 1, world, 'fedcba9876543210')
            path.write_text(good)
            self.assertEqual(check(), [])
            for bad in [good.replace('events:2', 'events:3'), good.replace('seed:1', 'seed:2'), good.replace('build:0123', 'build:abcd'), good.splitlines()[0] + '\n']:
                path.write_text(bad)
                self.assertTrue(check())

    def test_records_require_logs(self):
        with patch('sys.argv', ['bulk.py', '--exe', 'missing', '--out', 'unused', '--records']):
            with self.assertRaises(SystemExit) as caught: bulk.main()
            self.assertEqual(caught.exception.code, 2)

    def test_failed_process_never_creates_acceptance_marker(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            exe = root / 'missing-runtime.exe'
            exe.write_bytes(b'not executable')
            out = root / 'batch'
            with patch('sys.argv', ['bulk.py', '--exe', str(exe), '--out', str(out), '--count', '1']), patch('bulk.subprocess.Popen', side_effect=OSError('injected launch failure')):
                self.assertEqual(bulk.main(), 1)
            self.assertFalse((out / 'COMPLETE.json').exists())
            self.assertFalse((out / 'summary.jsonl').exists())
            rows = [json.loads(line) for line in (out / 'quarantine.jsonl').read_text().splitlines()]
            self.assertTrue(rows[0]['failures'])
            self.assertTrue((out / 'quarantine').is_dir())

    def test_bad_record_export_quarantines_the_entire_batch(self):
        class FakeProcess:
            def __init__(self, cmd, **kwargs):
                log = Path(cmd[cmd.index('--log') + 1])
                log.write_text('#0 d1 00:00 - RUN seed:1 size:44 people:16 days:1 headless build:0123456789abcdef\n#1 d2 00:00 - END hash:fedcba9876543210 events:2\n')
                Path(cmd[cmd.index('--record-run') + 1]).write_text('malformed\n')
                kwargs['stdout'].write(b'world test seed 1 hash 0123456789abcdef\nstate hash fedcba9876543210\n')
            def __enter__(self): return self
            def __exit__(self, *args): pass
            def wait(self): return 0
        def verify(cmd, **kwargs):
            bad = '--verify-run' in cmd
            kwargs['stdout'].write(b'rejected\n' if bad else b'2 events, 0 faults\n')
            return subprocess.CompletedProcess(cmd, int(bad))
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            exe = root / 'headless.exe'
            exe.write_bytes(b'fake binary')
            (root / 'trace.exe').write_bytes(b'fake trace')
            out = root / 'batch'
            args = ['bulk.py', '--exe', str(exe), '--out', str(out), '--count', '1', '--days', '1', '--people', '16', '--size', '44', '--logs', '--records']
            with patch('sys.argv', args), patch('bulk.subprocess.Popen', FakeProcess), patch('bulk.subprocess.run', verify):
                self.assertEqual(bulk.main(), 1)
            self.assertFalse((out / 'COMPLETE.json').exists())
            self.assertFalse((out / 'data').exists())
            row = json.loads((out / 'quarantine.jsonl').read_text())
            self.assertIn('record replay rejected (exit 1)', row['failures'])
            self.assertIn('seed-1.choices', row['artifacts_sha256'])


if __name__ == '__main__': unittest.main()
