#!/usr/bin/env python3
"""Repeat real-player demo scenarios in independent, bounded Windows processes."""
import argparse
import concurrent.futures
import csv
import hashlib
import json
import re
import subprocess
import sys
from collections import Counter, deque
from pathlib import Path

U64 = (1 << 64) - 1
SCHEMA = 'uknown-demo-runs-1'
PATHS = (
    ('bread', 'Bread', 'choose:Bread,choose:Wait,choose:Dawn,choose:Finish'),
    ('bench', 'Bench', 'choose:Wait,choose:Dawn,choose:Finish'),
    ('promise', 'Missed', 'choose:Promise,choose:Wait,choose:Dawn,choose:Finish'),
    ('sponsor', 'Sponsor', 'choose:Ask,choose:Share,choose:Sponsor,choose:Wait,choose:Dawn,choose:Finish'),
)
OUTCOMES = {'Bread', 'Sponsor', 'Rent', 'Promise', 'Missed', 'Bench'}
PLACED_OUTCOMES = {'Bread', 'Sponsor', 'Rent', 'Promise'}
WORKERS = {'returned', 'away', 'unknown'}
KINDS = {'RUN', 'END', 'KEY', 'SNAP', 'WORLD', 'GO', 'MOVE', 'HEARD', 'SIT', 'OP', 'DEED', 'SEEN', 'LEARNT', 'REFUTED', 'BOARD', 'READ', 'FADED', 'INTEND'}
EVENT = re.compile(r'#(\d+) d(\d+) (\d{2}):(\d{2})(?::(\d{2}))? (?:-|p\d+) ([A-Z]+)(?: (.*))?')
END = re.compile(r'hash:([0-9a-f]{16}) events:(\d+)')
FIELDS = ('seed', 'span', 'path', 'repeat', 'expected', 'phase', 'outcome', 'place', 'worker', 'log_valid',
          'first_actionable_seconds', 'refusal_count', 'unavailable_choice_count', 'failed_script_count', 'successful_place', 'distinct_place',
          'end_digest', 'bell_count', 'dawn_count', 'result_count', 'replay_match', 'ok', 'failures', 'log_sha256', 'log')


def sha256(path):
    digest = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''): digest.update(chunk)
    return digest.hexdigest()


def inspect(lines):
    """Stream a chronicle; retain only boundary/result fields and failures."""
    result = {'phase': None, 'outcome': None, 'place': None, 'worker': None, 'end_digest': None,
              'bell_count': 0, 'dawn_count': 0, 'result_count': 0, 'first_actionable_seconds': None,
              'refusal_count': 0, 'failures': []}
    count = runs = ends = 0
    last_time = None
    marker_order = []
    arrival = None
    open_count = 0

    def fail(message):
        if message not in result['failures'] and len(result['failures']) < 32: result['failures'].append(message)

    for physical, raw in enumerate(lines, 1):
        line = raw.rstrip('\r\n')
        if not line.strip(): continue
        match = EVENT.fullmatch(line)
        if not match:
            fail(f'malformed chronicle line {physical}')
            continue
        event_id, day, hour, minute, second, kind, text = match.groups()
        event_id, day, hour, minute, second = map(int, (event_id, day, hour, minute, second or '0'))
        if event_id != count or event_id > (1 << 32) - 1: fail('noncontiguous event IDs')
        if hour > 23 or minute > 59 or second > 59: fail('invalid chronicle time')
        at = day * 86400 + hour * 3600 + minute * 60 + second
        if at > U64 or (last_time is not None and at < last_time): fail('chronicle time goes backwards or overflows')
        last_time = at
        if ends: fail('event after END')
        if kind not in KINDS: fail('unknown chronicle event kind')
        text = text or ''
        body, separator, parents = text.rpartition(' because:')
        if separator:
            text = body
            causes = parents.split(',')
            if not 1 <= len(causes) <= 2 or any(not re.fullmatch(r'#\d+', cause) or int(cause[1:]) >= event_id for cause in causes):
                fail('invalid causal link')
        elif kind not in {'RUN', 'END', 'KEY', 'SNAP', 'WORLD', 'GO'}:
            fail('event requires a cause')
        if kind == 'RUN':
            runs += 1
            if count != 0: fail('RUN is not first')
            values = {}
            for item in text.split():
                key, separator, value = item.partition(':')
                if not separator: continue
                if key in ('seed', 'size', 'people', 'demo', 'trial') and key in values: fail('duplicate RUN parameter')
                values[key] = value
            result['run_parameters'] = {key: values.get(key) for key in ('seed', 'size', 'people', 'demo', 'trial')}
            seed = values.get('seed', '')
            if not seed or len(seed) > 20 or not seed.isascii() or not seed.isdecimal() or int(seed) > U64:
                fail('RUN requires a valid seed')
            if values.get('size') != '44' or values.get('people') != '16' or values.get('demo') not in ('1', '7'):
                fail('RUN requires demo span 1 or 7, side 44 and 16 residents')
        elif kind == 'END':
            ends += 1
            trailer = END.fullmatch(text)
            if not trailer: fail('invalid END trailer')
            else:
                result['end_digest'] = trailer[1]
                if int(trailer[2]) != count + 1: fail('END event count mismatch')
        marker = text.split(' ', 1)[0]
        words = text.split()
        if marker == 'BOWL_OPEN':
            open_count += 1
            if arrival is None: arrival = at
        if kind == 'KEY' and 'on:winter' in words and arrival is not None and result['first_actionable_seconds'] is None:
            result['first_actionable_seconds'] = at - arrival
            if at < arrival: fail('winter choice predates arrival')
        # A resident refusing another resident's request is outside the player's route.
        if kind == 'OP' and (marker in ('BOWL_REFUSE', 'BOWL_DENIED') or
                             (marker == 'DECLINE' and 'you' in words[1:3]) or words[:2] == ['SAY', 'refuse']):
            result['refusal_count'] += 1
        if marker in ('BOWL_BELL', 'BOWL_DAWN', 'BOWL_RESULT'):
            key = {'BOWL_BELL': 'bell_count', 'BOWL_DAWN': 'dawn_count', 'BOWL_RESULT': 'result_count'}[marker]
            result[key] += 1
            if len(marker_order) < 4: marker_order.append(marker)
            if marker == 'BOWL_RESULT':
                values = {}
                for item in text.split()[1:]:
                    key, separator, value = item.partition(':')
                    if not separator or key in values: fail('malformed BOWL_RESULT fields')
                    values[key] = value
                if set(values) != {'phase', 'outcome', 'place', 'worker'}: fail('missing or unexpected BOWL_RESULT fields')
                for key in ('phase', 'outcome', 'place', 'worker'): result[key] = values.get(key)
                if result['phase'] != 'Finished': fail('demo did not finish')
                if result['outcome'] not in OUTCOMES: fail('unknown dinner outcome')
                if result['worker'] not in WORKERS: fail('unknown worker status')
                if result['outcome'] == 'Sponsor' and result['worker'] != 'returned': fail('Sponsor outcome requires a returned worker')
                place = result['place']
                if place != '-' and (not place or not re.fullmatch(r'\d+', place) or int(place) > (1 << 32) - 1): fail('invalid dinner place')
                if result['outcome'] in PLACED_OUTCOMES and place == '-': fail('successful winter outcome requires a place')
        count += 1
    if runs != 1: fail('expected exactly one RUN')
    if ends != 1: fail('expected exactly one END')
    for key in ('bell_count', 'dawn_count', 'result_count'):
        if result[key] != 1: fail(f'expected exactly one {key.removesuffix("_count")}')
    if marker_order != ['BOWL_BELL', 'BOWL_DAWN', 'BOWL_RESULT']: fail('invalid bell/dawn/result order')
    if open_count != 1: fail('expected exactly one arrival BOWL_OPEN')
    if result['first_actionable_seconds'] is None: fail('missing actionable winter input')
    return result


def script_diagnostics(path):
    unavailable = failed = 0
    with path.open(encoding='utf-8', errors='replace') as stream:
        for line in stream:
            unavailable += 'scenario choice' in line.lower() and any(word in line.lower() for word in ('not visible', 'requires', 'ambiguous', 'did not move', 'exceeded'))
            failed += 'scenario failed.' in line.lower()
    return unavailable, failed


def compare_replay(row, baseline):
    signature = tuple(row.get(key) for key in ('end_digest', 'phase', 'outcome', 'place', 'worker', 'first_actionable_seconds', 'refusal_count'))
    valid = row.get('log_valid', True)
    if baseline is None:
        row['replay_match'] = True if valid else None
        return valid, signature
    if not valid or not baseline[0]:
        row['replay_match'] = None
    elif signature != baseline[1]:
        row['failures'].append('replay mismatch versus repetition 1')
        row['replay_match'] = False
    else:
        row['replay_match'] = True
    return baseline


def bounded(low, high):
    def number(text):
        try: value = int(text)
        except ValueError: raise argparse.ArgumentTypeError('expected an integer')
        if not low <= value <= high: raise argparse.ArgumentTypeError(f'expected {low}..{high}')
        return value
    return number


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--exe', required=True, type=Path)
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--first', type=bounded(0, U64), default=1)
    parser.add_argument('--count', type=bounded(1, U64), default=128)
    parser.add_argument('--jobs', type=bounded(1, 64), default=4)
    parser.add_argument('--span', choices=('evening', 'week'), default='evening')
    parser.add_argument('--no-trial', action='store_true', help='disable paid substitution in the week')
    parser.add_argument('--repeat', type=bounded(1, 1000), default=2)
    args = parser.parse_args()
    exe, out = args.exe.resolve(), args.out.resolve()
    if not exe.is_file(): parser.error(f'executable not found: {exe}')
    if args.first + args.count - 1 > U64: parser.error('seed range exceeds u64')
    if out.exists(): parser.error(f'output already exists: {out}')
    out.mkdir(parents=True)
    runs = out / 'runs'
    runs.mkdir()
    exe_hash = sha256(exe)
    metadata = {'schema': SCHEMA, 'exe': str(exe), 'exe_sha256': exe_hash,
                'first': args.first, 'count': args.count, 'jobs': args.jobs, 'span': args.span,
                'trial': args.span == 'week' and not args.no_trial, 'repeat': args.repeat, 'size': 44, 'people': 16, 'paths': PATHS,
                'success_definition': 'valid finished log with a concrete winter place; expected-path and replay checks are separate',
                'actionable_time_definition': 'game seconds from BOWL_OPEN to first KEY with on:winter',
                'refusal_definition': 'BOWL_REFUSE, BOWL_DENIED, DECLINE involving you, or SAY refuse'}
    with (out / 'batch.json').open('x', encoding='utf-8') as stream: json.dump(metadata, stream, sort_keys=True)

    def execute(task):
        seed, name, expected, script, repetition = task
        stem = f'seed-{seed}-{name}-{repetition}'
        log = runs / (stem + '.log')
        row = dict.fromkeys(FIELDS)
        row.update(seed=seed, span=args.span, path=name, repeat=repetition, expected=expected,
                   replay_match=None, log_valid=False, ok=False, log=str(log.relative_to(out)), log_sha256=None,
                   bell_count=0, dawn_count=0, result_count=0, refusal_count=0, unavailable_choice_count=0,
                   failed_script_count=0, successful_place=False, distinct_place=None, failures=[])
        stderr_path = runs / (stem + '.stderr')
        try:
            with (runs / (stem + '.stdout')).open('xb') as stdout, stderr_path.open('xb') as stderr:
                process = subprocess.run([str(exe), '--seed', str(seed), '--demo', args.span, '--size', '44', '--people', '16',
                                          *(['--no-trial'] if args.no_trial else []),
                                          '--scenario', script, '--log', str(log)], stdout=stdout, stderr=stderr, timeout=300)
            with log.open(encoding='utf-8') as stream: row.update(inspect(stream))
            row['log_sha256'] = sha256(log)
            if row.pop('run_parameters', None) != {'seed': str(seed), 'size': '44', 'people': '16', 'demo': '1' if args.span == 'evening' else '7', 'trial': str(int(metadata['trial']))}:
                row['failures'].append('RUN parameters differ from requested scenario')
            if process.returncode: row['failures'].append(f'process exit {process.returncode}')
            row['log_valid'] = not row['failures']
            if row['outcome'] != expected: row['failures'].append(f'expected {expected}, observed {row["outcome"]}')
        except (OSError, ValueError, subprocess.TimeoutExpired) as error:
            row.setdefault('failures', []).append(f'run failed: {error}')
        try:
            if stderr_path.is_file():
                row['unavailable_choice_count'], row['failed_script_count'] = script_diagnostics(stderr_path)
                if row['unavailable_choice_count']: row['failures'].append('scenario choice unavailable')
        except OSError as error: row['failures'].append(f'cannot inspect script failure output: {error}')
        return row

    tasks = ((seed, name, expected, script, repetition) for seed in range(args.first, args.first + args.count)
             for name, expected, script in PATHS for repetition in range(1, args.repeat + 1))
    failures = mismatch_count = total = 0
    reasons = Counter()
    baseline = None
    successful_seeds, same_place_seeds = set(), set()
    bread_places = set()
    current_seed = None
    refused = unavailable = failed_scripts = 0
    with (out / 'summary.jsonl').open('x', encoding='utf-8', newline='\n') as jsonl, (out / 'summary.csv').open('x', encoding='utf-8', newline='') as csvfile:
        writer = csv.DictWriter(csvfile, fieldnames=FIELDS)
        writer.writeheader()
        with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
            pending = deque()
            def save(row):
                nonlocal baseline, failures, mismatch_count, total, current_seed, refused, unavailable, failed_scripts
                if current_seed != row['seed']:
                    bread_places.clear()
                    current_seed = row['seed']
                if row['repeat'] == 1: baseline = None
                baseline = compare_replay(row, baseline)
                placed = row['log_valid'] and row['outcome'] in PLACED_OUTCOMES and row['place'] not in (None, '-')
                if placed and row['outcome'] == 'Bread': bread_places.add(row['place'])
                if placed and row['outcome'] == 'Sponsor' and bread_places:
                    row['distinct_place'] = row['place'] not in bread_places
                    if not row['distinct_place']:
                        row['failures'].append('Bread and Sponsor use the same winter place')
                        same_place_seeds.add(row['seed'])
                row['ok'] = not row['failures']
                row['successful_place'] = bool(placed)
                if row['successful_place']: successful_seeds.add(row['seed'])
                refused += row['refusal_count']
                unavailable += row['unavailable_choice_count']
                failed_scripts += row['failed_script_count']
                failures += not row['ok']
                mismatch_count += row['replay_match'] is False
                total += 1
                reasons.update(row['failures'])
                jsonl.write(json.dumps(row, sort_keys=True, separators=(',', ':')) + '\n')
                writer.writerow({**{key: row.get(key) for key in FIELDS}, 'failures': json.dumps(row['failures'], separators=(',', ':'))})
                jsonl.flush(); csvfile.flush()
            for task in tasks:
                pending.append(pool.submit(execute, task))
                if len(pending) >= args.jobs: save(pending.popleft().result())
            for job in pending: save(job.result())
    if sha256(exe) != exe_hash:
        failures += 1
        reasons['executable changed during batch'] += 1
    result = {'schema': SCHEMA, 'runs': total, 'failed_runs': failures, 'replay_mismatches': mismatch_count,
              'refusals': refused, 'unavailable_choices': unavailable, 'failed_scripts': failed_scripts,
              'seeds_without_successful_place': [seed for seed in range(args.first, args.first + args.count) if seed not in successful_seeds],
              'same_place_seeds': sorted(same_place_seeds),
              'reasons': dict(sorted(reasons.items()))}
    with (out / 'result.json').open('x', encoding='utf-8') as stream: json.dump(result, stream, sort_keys=True)
    print(f'{total} runs, {failures} failures, {mismatch_count} replay mismatches: {out}')
    return int(bool(failures))


if __name__ == '__main__': sys.exit(main())
