"""Independent batch-v2 audit and recovery regressions; no external binaries."""
import contextlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import batch_files as files
import bulk


def write_json(path, value):
    path.write_text(json.dumps(value, sort_keys=True) + '\n', encoding='utf-8')


def receipt(seed, m):
    return (f'run seed:{seed} size:{m["size"]} people:{m["people"]} days:{m["days"]} '
            f'world:{seed:016x} state:{seed + 100:016x} choices:2 '
            f'digest:{seed + 200:016x} policy:town-rules-1')


def envelope(seed, m):
    return (f'{files.RUN}|{seed}|{m["size"]}|{m["people"]}|{m["days"]}|{seed:016x}|town-rules-1\n'
            f'TOWN-CHOICE-1|mock-1\nTOWN-CHOICE-1|mock-2\n'
            f'TOWN-END-2|2|{seed+200:016x}|{seed+100:016x}\n')


def primary(folder, seed, m):
    identity = receipt(seed, m)
    (folder / f'seed-{seed}.stdout').write_text(
        f'world town-{seed} seed {seed} hash {seed:016x}\n'
        f'state hash {seed + 100:016x}\nrecorded {identity}\n', encoding='utf-8')
    (folder / f'seed-{seed}.stderr').write_bytes(b'')
    (folder / f'seed-{seed}.log').write_text(
        f'#0 d60 06:00 - RUN seed:{seed} size:{m["size"]} people:{m["people"]} days:{m["days"]} headless build:{seed:016x}\n'
        f'#1 d61 06:00 - END hash:{seed + 100:016x} events:2\n', encoding='utf-8')
    # Stand-in validator protocol: real envelope semantics are tested in Rust.
    (folder / f'seed-{seed}.choices').write_text(envelope(seed, m), encoding='utf-8')
    return identity


class StandInTools:
    """In-process substitutes for producer, trace and record verification."""
    def __init__(self):
        self.started = []
        self.checked = []

    def launch(self, cmd, **kwargs):
        seed = int(cmd[cmd.index('--seed') + 1])
        self.started.append(seed)
        m = {key: int(cmd[cmd.index('--' + key) + 1]) for key in files.CONF}
        identity = receipt(seed, m)
        if '--log' in cmd:
            Path(cmd[cmd.index('--log') + 1]).write_text(
                f'#0 d60 06:00 - RUN seed:{seed} size:{m["size"]} people:{m["people"]} days:{m["days"]} headless build:{seed:016x}\n'
                f'#1 d61 06:00 - END hash:{seed + 100:016x} events:2\n')
        if '--record-run' in cmd:
            Path(cmd[cmd.index('--record-run') + 1]).write_text(envelope(seed, m))
        output = [f'world town-{seed} seed {seed} hash {seed:016x}\n',
                  f'state hash {seed + 100:016x}\n', f'recorded {identity}\n']
        kwargs['stdout'].write(''.join(output).encode())
        class Process:
            returncode = 0
            def __enter__(self): return self
            def __exit__(self, *args): pass
            def wait(self, *args, **kwargs): return 0
        return Process()

    def validate(self, cmd, **kwargs):
        self.checked.append(tuple(cmd))
        text = Path(cmd[-1]).read_text()
        if '--verify-run' in cmd:
            _, seed, size, people, days, *_ = text.splitlines()[0].split('|')
            m = dict(size=size, people=people, days=days)
            valid = text == envelope(int(seed), m)
            output = 'verified ' + receipt(int(seed), m) + '\n' if valid else 'invalid stand-in record\n'
        else:
            valid = ' RUN seed:' in text and ' END hash:' in text
            output = '2 events, 0 faults\n' if valid else '1 events, 1 faults\n'
        kwargs['stdout'].write(output.encode())
        return subprocess.CompletedProcess(cmd, 0 if valid else 1)


def finish_marker(folder, m):
    write_json(folder / 'COMPLETE.json', {'schema': files.SCHEMA, 'runs': m['count'],
               'summary_sha256': files.sha256(folder / 'summary.jsonl'),
               'metadata_sha256': files.sha256(folder / 'batch.json')})


def fixture(folder, count=3):
    folder.mkdir()
    data = folder / 'data'
    receipts = folder / 'receipts'
    data.mkdir()
    receipts.mkdir()
    m = {'schema': files.SCHEMA, 'first': 1, 'count': count, 'size': 44, 'people': 16,
         'days': 1, 'jobs': 2, 'logs': True, 'records': True,
         'exe_sha256': 'a' * 64, 'trace_sha256': 'b' * 64,
         'record_schema': files.RUN, 'policy': files.POLICY,
         'log_validation_schema': 'chronicle-complete-1',
         'verification': {'trace_complete': True, 'record_replay': True},
         'exe': 'DO-NOT-EXECUTE', 'command': ['DO-NOT-EXECUTE']}
    write_json(folder / 'batch.json', m)
    rows = []
    for seed in range(1, count + 1):
        identity = primary(data, seed, m)
        (data / f'seed-{seed}.trace').write_text('2 events, 0 faults\n', encoding='utf-8')
        (data / f'seed-{seed}.verify').write_text('verified ' + identity + '\n', encoding='utf-8')
        row = {'seed': seed, 'reused': False, 'failures': [], 'config': {key: m[key] for key in files.CONF},
               'exe_sha256': m['exe_sha256'], 'trace_sha256': m['trace_sha256'],
               'world': {'name': f'town-{seed}', 'hash': f'{seed:016x}'}, 'state_hash': f'{seed + 100:016x}',
               'command': ['DO-NOT-EXECUTE'],
               'log_sha256': files.sha256(data / f'seed-{seed}.log'),
               'decisions': {'count': 2, 'digest': f'{seed + 200:016x}', 'policy': files.POLICY},
               'artifacts_sha256': {f'seed-{seed}.{ext}': files.sha256(data / f'seed-{seed}.{ext}') for ext in files.artifacts(m)}}
        write_json(receipts / f'seed-{seed}.json', row)
        rows.append(row)
    (folder / 'summary.jsonl').write_text(''.join(json.dumps(row) + '\n' for row in rows), encoding='utf-8')
    finish_marker(folder, m)
    return m, rows


class AuditRecoveryTests(unittest.TestCase):
    def test_completed_audit_is_offline_and_ignores_command_paths(self):
        with tempfile.TemporaryDirectory() as temp:
            out = Path(temp) / 'complete'
            m, _ = fixture(out)
            with patch('subprocess.Popen', side_effect=AssertionError('audit executed a path')), patch('subprocess.run', side_effect=AssertionError('audit executed a path')):
                self.assertEqual(files.audit(out), m)

    def test_corrupt_missing_and_extra_artifacts_are_rejected(self):
        for mutation in ['corrupt', 'missing', 'extra-file', 'extra-receipt']:
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as temp:
                out = Path(temp) / 'complete'
                fixture(out)
                log = out / 'data' / 'seed-2.log'
                if mutation == 'corrupt': log.write_text('broken\n')
                elif mutation == 'missing': log.unlink()
                elif mutation == 'extra-file': (out / 'data' / 'unexpected.txt').write_text('unexpected')
                else: write_json(out / 'receipts' / 'seed-99.json', {})
                with self.assertRaises((ValueError, OSError)): files.audit(out)


class RunnerRecoveryTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.exe = self.root / 'headless.exe'
        self.exe.write_bytes(b'known stand-in headless build')
        (self.root / 'trace.exe').write_bytes(b'known stand-in trace build')
        self.tools = StandInTools()

    def invoke(self, out, *extra):
        args = ['bulk.py', '--exe', str(self.exe), '--out', str(out), '--logs', '--records',
                '--first', '1', '--count', '3', '--people', '16', '--days', '1', '--size', '44', '--jobs', '2', *extra]
        with patch('sys.argv', args), patch('bulk.subprocess.Popen', self.tools.launch), patch('bulk.subprocess.run', self.tools.validate), contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            try: return bulk.main()
            except SystemExit as error: return error.code

    def rows(self, out):
        return [json.loads(line) for line in (out / 'summary.jsonl').read_text().splitlines()]

    def completed(self):
        out = self.root / 'prior'
        self.assertEqual(self.invoke(out), 0)
        files.audit(out)
        self.tools.started.clear()
        self.tools.checked.clear()
        return out

    def test_success_and_complete_reuse_validate_again_without_launching_worlds(self):
        prior = self.completed()
        source = {path.relative_to(prior): path.read_bytes() for path in prior.rglob('*') if path.is_file()}
        out = self.root / 'reuse'
        self.assertEqual(self.invoke(out, '--reuse-from', str(prior)), 0)
        self.assertEqual(self.tools.started, [])
        self.assertEqual(sum(row['reused'] is True for row in self.rows(out)), 3)
        self.assertTrue(all(type(row['reused']) is bool for row in self.rows(out)))
        self.assertEqual(len(self.tools.checked), 6)
        self.assertEqual(source, {path.relative_to(prior): path.read_bytes() for path in prior.rglob('*') if path.is_file()})
        files.audit(out)

    def test_corrupt_primary_and_cross_seed_receipt_recompute_only_bad_seed(self):
        for mutation in ['corrupt', 'missing', 'receipt']:
            with self.subTest(mutation=mutation):
                # Each attempt has its own complete source and destination.
                self.tools.started.clear()
                prior = self.root / ('prior-' + mutation)
                self.assertEqual(self.invoke(prior), 0)
                if mutation == 'corrupt': (prior / 'data' / 'seed-2.choices').write_text('corrupt\n')
                elif mutation == 'missing': (prior / 'data' / 'seed-2.log').unlink()
                else: shutil.copyfile(prior / 'receipts' / 'seed-1.json', prior / 'receipts' / 'seed-2.json')
                original = {path.relative_to(prior): path.read_bytes() for path in prior.rglob('*') if path.is_file()}
                self.tools.started.clear()
                out = self.root / ('reuse-' + mutation)
                self.assertEqual(self.invoke(out, '--reuse-from', str(prior)), 0)
                self.assertEqual(self.tools.started, [2])
                self.assertEqual([row['reused'] for row in self.rows(out)], [True, False, True])
                self.assertEqual(original, {path.relative_to(prior): path.read_bytes() for path in prior.rglob('*') if path.is_file()})
                files.audit(out)

    def test_aborted_staging_and_quarantine_sources_reuse_receipts(self):
        for folder in ['staging', 'quarantine']:
            with self.subTest(folder=folder):
                prior = self.root / ('aborted-' + folder)
                self.assertEqual(self.invoke(prior), 0)
                (prior / 'COMPLETE.json').unlink()
                (prior / 'data').rename(prior / folder)
                (prior / 'summary.jsonl').rename(prior / 'summary.partial.jsonl')
                self.tools.started.clear()
                out = self.root / ('recovered-' + folder)
                self.assertEqual(self.invoke(out, '--reuse-from', str(prior)), 0)
                self.assertEqual(self.tools.started, [])
                self.assertEqual([row['reused'] for row in self.rows(out)], [True] * 3)
                self.assertFalse((prior / 'COMPLETE.json').exists())
                files.audit(out)

    def test_wrong_parameters_flags_schema_and_binary_refuse_reuse(self):
        for mutation in ['parameters', 'flags', 'schema', 'binary']:
            with self.subTest(mutation=mutation):
                prior = self.root / ('wrong-' + mutation)
                self.assertEqual(self.invoke(prior), 0)
                extra = ['--reuse-from', str(prior)]
                if mutation == 'parameters': extra += ['--days', '2']
                elif mutation == 'binary': self.exe.write_bytes(b'changed build')
                else:
                    m = files.read_json(prior / 'batch.json')
                    if mutation == 'schema': m['schema'] = 'uknown-batch-1'
                    else: m['records'] = False
                    write_json(prior / 'batch.json', m)
                self.tools.started.clear()
                out = self.root / ('refused-' + mutation)
                self.assertNotEqual(self.invoke(out, *extra), 0)
                self.assertEqual(self.tools.started, [])
                self.assertFalse((out / 'COMPLETE.json').exists())

    def test_check_cli_never_runs_metadata_commands(self):
        out = self.completed()
        with patch('sys.argv', ['bulk.py', '--check', str(out)]), patch('subprocess.Popen', side_effect=AssertionError('audit launched process')), patch('subprocess.run', side_effect=AssertionError('audit launched process')), contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(bulk.main(), 0)

    def test_reuse_uses_selected_tools_and_never_manifest_command_paths(self):
        prior = self.completed()
        m = files.read_json(prior / 'batch.json')
        m['exe'] = 'DO-NOT-EXECUTE-FROM-METADATA'
        write_json(prior / 'batch.json', m)
        rows = self.rows(prior)
        for row in rows:
            row['command'] = ['DO-NOT-EXECUTE-FROM-RECEIPT']
            write_json(prior / 'receipts' / f'seed-{row["seed"]}.json', row)
        (prior / 'summary.jsonl').write_text(''.join(json.dumps(row) + '\n' for row in rows))
        finish_marker(prior, m)
        out = self.root / 'safe-reuse'
        self.assertEqual(self.invoke(out, '--reuse-from', str(prior)), 0)
        self.assertEqual(self.tools.started, [])
        allowed = {str(self.exe.resolve()), str((self.root / 'trace.exe').resolve())}
        self.assertTrue(all(cmd[0] in allowed for cmd in self.tools.checked))
        files.audit(out)

    def test_missing_extra_duplicate_and_reordered_manifest_rows_fail(self):
        for mutation in ['missing', 'extra', 'duplicate', 'reorder']:
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as temp:
                out = Path(temp) / 'complete'
                m, rows = fixture(out)
                if mutation == 'missing': rows.pop()
                elif mutation == 'extra': rows.append(rows[-1])
                elif mutation == 'duplicate': rows[1] = rows[0]
                else: rows.reverse()
                (out / 'summary.jsonl').write_text(''.join(json.dumps(row) + '\n' for row in rows))
                finish_marker(out, m)
                with self.assertRaises(ValueError): files.audit(out)

    def test_cross_seed_receipts_and_untrusted_artifact_paths_fail(self):
        for mutation in ['receipt', 'artifact-path']:
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as temp:
                out = Path(temp) / 'complete'
                m, rows = fixture(out)
                if mutation == 'receipt':
                    shutil.copyfile(out / 'receipts' / 'seed-1.json', out / 'receipts' / 'seed-2.json')
                else:
                    rows[0]['artifacts_sha256']['../DO-NOT-READ'] = 'f' * 64
                    write_json(out / 'receipts' / 'seed-1.json', rows[0])
                    (out / 'summary.jsonl').write_text(''.join(json.dumps(row) + '\n' for row in rows))
                    finish_marker(out, m)
                with self.assertRaises(ValueError): files.audit(out)

    def test_missing_completion_marker_and_incompatible_schema_flags_fail(self):
        for mutation in ['aborted', 'schema', 'flags', 'receipt-policy']:
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as temp:
                out = Path(temp) / 'complete'
                m, _ = fixture(out)
                if mutation == 'aborted':
                    (out / 'COMPLETE.json').unlink()
                    (out / 'data').rename(out / 'staging')
                else:
                    if mutation == 'schema': m['schema'] = 'uknown-batch-1'
                    elif mutation == 'flags': m['logs'] = False
                    else: m['policy'] = 'unknown-policy'
                    write_json(out / 'batch.json', m)
                    finish_marker(out, m)
                with self.assertRaises((ValueError, OSError)): files.audit(out)

    def test_receipt_reuse_status_must_be_boolean(self):
        for value in [None, 0, 'true', [], {}]:
            with self.subTest(value=value), tempfile.TemporaryDirectory() as temp:
                out = Path(temp) / 'complete'
                m, rows = fixture(out)
                rows[0]['reused'] = value
                write_json(out / 'receipts' / 'seed-1.json', rows[0])
                (out / 'summary.jsonl').write_text(''.join(json.dumps(row) + '\n' for row in rows))
                finish_marker(out, m)
                with self.assertRaises(ValueError): files.audit(out)


@unittest.skipUnless(os.environ.get('UKNOWN_TEST_BIN'), 'set UKNOWN_TEST_BIN for real binary recovery integration')
class RealRecoveryTests(unittest.TestCase):
    def test_snapshot_pair_exports_audits_and_reuses_then_recomputes_corruption(self):
        source = Path(os.environ['UKNOWN_TEST_BIN']).resolve()
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            binary = root / 'bin'
            binary.mkdir()
            for name in ['uknown-headless.exe', 'trace.exe']:
                shutil.copyfile(source / name, binary / name)
            script = Path(__file__).with_name('bulk.py').resolve()

            def invoke(*args):
                result = subprocess.run([sys.executable, '-B', str(script), *map(str, args)], capture_output=True, text=True, timeout=90)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                return result.stdout

            def generate(out, *args):
                return invoke('--exe', binary / 'uknown-headless.exe', '--out', out, '--logs', '--records',
                              '--first', 1, '--count', 3, '--people', 16, '--days', 1, '--size', 44, '--jobs', 2, *args)

            prior = root / 'prior'
            self.assertIn('0 reused', generate(prior))
            invoke('--check', prior)
            reused = root / 'reused'
            self.assertIn('3 reused', generate(reused, '--reuse-from', prior))
            invoke('--check', reused)
            self.assertTrue(all(json.loads(line)['reused'] for line in (reused / 'summary.jsonl').read_text().splitlines()))
            (prior / 'data' / 'seed-2.choices').write_bytes(b'truncated record export\n')
            repaired = root / 'repaired'
            self.assertIn('2 reused', generate(repaired, '--reuse-from', prior))
            invoke('--check', repaired)
            rows = [json.loads(line) for line in (repaired / 'summary.jsonl').read_text().splitlines()]
            self.assertEqual([row['reused'] for row in rows], [True, False, True])


if __name__ == '__main__': unittest.main()
