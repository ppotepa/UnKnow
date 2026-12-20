#!/usr/bin/env python3
"""Run independent UKNOWN worlds, recover completed seeds, or audit a batch."""
import argparse
import concurrent.futures as futures
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

from batch_files import (COMPATIBLE, CONF, POLICY, RUN, SCHEMA, U64, artifacts,
                         audit, check_envelope, check_row, decision_info, file_of, inputs,
                         inspect_log, metadata, read_json, read_output, read_report,
                         regular, require, sha256, write_json)


def bounded(lo, hi):
    def parse(s):
        try:
            n = int(s)
        except ValueError:
            raise argparse.ArgumentTypeError('must be an integer')
        if not lo <= n <= hi:
            raise argparse.ArgumentTypeError(f'must be in {lo}..{hi}')
        return n
    return parse


def process(pool, function, seeds, jobs):
    """Refill a slot as soon as any seed finishes, even if the first is slow."""
    seeds = iter(seeds)
    pending = set()
    for _ in range(jobs):
        seed = next(seeds, None)
        if seed is None:
            break
        pending.add(pool.submit(function, seed))
    while pending:
        done, pending = futures.wait(pending, return_when=futures.FIRST_COMPLETED)
        for job in done:
            yield job.result()
            seed = next(seeds, None)
            if seed is not None:
                pending.add(pool.submit(function, seed))


class Previous:
    """A read-only source. A valid seed may survive a failed or stopped batch."""

    def __init__(self, path, out, m):
        self.root = path.resolve()
        require(self.root != out and self.root not in out.parents,
                'choose an output outside the original batch')
        self.meta = metadata(self.root)
        for key in COMPATIBLE:
            require(self.meta[key] == m[key], f'incompatible reuse setting: {key}')
        locations = [self.root / p for p in ('data', 'quarantine', 'staging')
                     if (self.root / p).exists()]
        require(len(locations) == 1, 'expected one directory of completed or staged seeds')
        self.files = regular(locations[0], directory=True)
        self.receipts = regular(self.root / 'receipts', directory=True)

    def accepted(self, seed):
        if not self.meta['first'] <= seed < self.meta['first'] + self.meta['count']:
            return None
        try:
            row = read_json(file_of(self.receipts, seed, 'json'))
            check_row(self.files, seed, self.meta, row)
            return row
        except (OSError, ValueError, TypeError, KeyError):
            return None

    def copy(self, seed, staging, row):
        for ext in inputs(self.meta):
            src = regular(file_of(self.files, seed, ext))
            dst = staging / src.name
            with src.open('rb') as f, dst.open('xb') as copy:
                shutil.copyfileobj(f, copy)
            require(sha256(dst) == row['artifacts_sha256'][src.name],
                    f'reuse source changed while copying {src.name}')


def verify(tool, args, report, label, failures):
    with report.open('xb') as out:
        result = subprocess.run([str(tool), *args], stdout=out, stderr=subprocess.STDOUT)
    if result.returncode:
        failures.append(f'{label} rejected (exit {result.returncode})')
        return False
    return True


def run_seed(seed, m, exe, trace, staging, previous):
    start = time.perf_counter()
    files = {ext: file_of(staging, seed, ext) for ext in artifacts(m)}
    # The affect model is on by default and makes it a run with options, which keeps no chronicle: off here.
    args = [str(exe), '--seed', str(seed), '--days', str(m['days']),
            '--people', str(m['people']), '--size', str(m['size']), '--affect', 'off']
    if m['logs']:
        args += ['--log', str(files['log'])]
    if m['records']:
        args += ['--record-run', str(files['choices'])]
    old = previous.accepted(seed) if previous else None
    failures = []
    world = state = decisions = None
    hashes = {}
    try:
        if old is not None:
            previous.copy(seed, staging, old)
        else:
            with files['stderr'].open('xb') as err, files['stdout'].open('xb') as out:
                # The child writes directly to the file, with no Python pipe or string copy.
                with subprocess.Popen(args, stdout=out, stderr=err) as proc:
                    rc = proc.wait()
            if rc:
                failures.append(f'exit code {rc}')
        world, state, receipt = read_output(files['stdout'], seed, m)
        if m['logs']:
            valid = verify(trace, ['complete', str(files['log'])], files['trace'], 'chronicle', failures)
            if valid:
                failures.extend(inspect_log(files['log'], seed, m['size'], m['people'], m['days'],
                                            world, state, files['trace']))
        if m['records']:
            valid = verify(exe, ['--verify-run', str(files['choices'])], files['verify'], 'record replay', failures)
            if valid:
                decisions = decision_info(m, seed, world, state, receipt, read_report(files['verify']))
                check_envelope(files['choices'], m, seed, world, state, decisions)
    except (OSError, ValueError) as e:
        failures.append(str(e))
    for path in files.values():
        try:
            hashes[path.name] = sha256(path)
        except (OSError, ValueError) as e:
            failures.append(str(e))
    row = {
        'seed': seed, 'command': args if old is None else None, 'reused': old is not None,
        'config': {k: m[k] for k in CONF}, 'decisions': decisions,
        'world': world, 'state_hash': state, 'failures': failures,
        'elapsed_seconds': round(time.perf_counter() - start, 6),
        'exe_sha256': m['exe_sha256'], 'trace_sha256': m['trace_sha256'],
        'log_sha256': hashes.get(f'seed-{seed}.log'), 'artifacts_sha256': hashes,
    }
    # Publish per-seed receipts immediately, never from a partially written child file.
    write_json(file_of(staging.parent / 'receipts', seed, 'json'), row)
    return bool(failures), old is not None


def run_batch(a):
    exe, out = a.exe.resolve(), a.out.resolve()
    trace = exe.with_name('trace' + exe.suffix)
    require(not out.exists(), f'output directory already exists: {out}')
    require(exe.is_file(), f'executable not found: {exe}')
    require(not a.logs or trace.is_file(), f'build app-trace alongside app-headless first: {trace}')
    m = {
        'schema': SCHEMA, 'status': 'unaccepted until COMPLETE.json exists',
        'first': a.first, 'count': a.count, 'days': a.days, 'people': a.people, 'size': a.size,
        'jobs': a.jobs, 'logs': a.logs, 'records': a.records, 'exe': str(exe),
        'exe_sha256': sha256(exe), 'trace_sha256': sha256(trace) if a.logs else None,
        'record_schema': RUN if a.records else None, 'policy': POLICY if a.records else None,
        'log_validation_schema': 'chronicle-complete-1' if a.logs else None,
        'verification': {'trace_complete': a.logs, 'record_replay': a.records},
        'started_unix': time.time(), 'python': sys.version,
        'reuse_from': str(a.reuse_from.resolve()) if a.reuse_from else None,
    }
    previous = Previous(a.reuse_from, out, m) if a.reuse_from else None
    out.mkdir(parents=True)
    staging = out / 'staging'
    staging.mkdir()
    receipts = out / 'receipts'
    receipts.mkdir()
    write_json(out / 'batch.json', m)
    seeds = range(a.first, a.first + a.count)
    failed = reused = 0

    def run(seed):
        return run_seed(seed, m, exe, trace, staging, previous)

    with futures.ThreadPoolExecutor(max_workers=a.jobs) as pool:
        for bad, copied in process(pool, run, seeds, a.jobs):
            failed += bad
            reused += copied

    # Seed order is a property of the manifest, not a scheduling constraint.
    partial = out / 'summary.partial.jsonl'
    with partial.open('xb') as manifest:
        for seed in seeds:
            receipt = regular(file_of(receipts, seed, 'json'))
            manifest.write(receipt.read_bytes())
        manifest.flush()
        os.fsync(manifest.fileno())
    require(sha256(exe) == m['exe_sha256'] and (not a.logs or sha256(trace) == m['trace_sha256']),
            'tool changed during run, outputs held in staging')
    if failed:
        staging.rename(out / 'quarantine')
        partial.rename(out / 'quarantine.jsonl')
    else:
        staging.rename(out / 'data')
        partial.rename(out / 'summary.jsonl')
        marker = {'schema': SCHEMA, 'runs': a.count, 'completed_unix': time.time(),
                  'summary_sha256': sha256(out / 'summary.jsonl'),
                  'metadata_sha256': sha256(out / 'batch.json')}
        write_json(out / 'COMPLETE.json', marker)
    print(f'{out}: {a.count} runs, {reused} reused, {failed} failures')
    return int(bool(failed))


def main():
    if '--check' in sys.argv[1:]:
        p = argparse.ArgumentParser(description='Check a completed batch offline, without running any tools.')
        p.add_argument('--check', required=True, type=Path)
        folder = p.parse_args().check
        try:
            m = audit(folder)
            print(f'Checked {m["count"]} runs, logs={m["logs"]}, records={m["records"]}')
            return 0
        except (OSError, ValueError, TypeError, KeyError) as e:
            print(f'Batch rejected: {e}', file=sys.stderr)
            return 1
    p = argparse.ArgumentParser(description='Run independent deterministic worlds in parallel.',
                                epilog='Use --check DIR alone to verify a completed batch offline.')
    p.add_argument('--exe', required=True, type=Path)
    p.add_argument('--out', required=True, type=Path)
    p.add_argument('--reuse-from', type=Path, help='reuse verified seeds from a compatible prior run')
    p.add_argument('--first', default=1, type=bounded(0, U64))
    p.add_argument('--count', default=16, type=bounded(1, U64))
    p.add_argument('--days', default=28, type=bounded(1, 10000))
    p.add_argument('--people', default=30, type=bounded(1, 200))
    p.add_argument('--size', default=96, type=bounded(32, 128))
    p.add_argument('--jobs', type=bounded(1, 64), default=8)
    p.add_argument('--logs', action='store_true')
    p.add_argument('--records', action='store_true', help='export and replay complete town decisions, requires --logs')
    a = p.parse_args()
    if a.records and not a.logs:
        p.error('--records requires --logs')
    if a.first + a.count - 1 > U64:
        p.error('seed range exceeds u64')
    try:
        return run_batch(a)
    except (OSError, ValueError, TypeError, KeyError) as e:
        print(f'Batch incomplete: {e}', file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
