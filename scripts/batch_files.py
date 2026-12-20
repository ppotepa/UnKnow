"""Independent checks for UKNOWN batch artifacts. Paths come from integer seed IDs."""
import hashlib
import json
import os
import re
import stat
from pathlib import Path

SCHEMA = 'uknown-batch-2'
# The plain record of a run with no options (`--affect off`, nothing else); a run with options writes TOWN-RUN-6/7,
# with no chronicle and no world or state line, so a batch never records one.
RUN = 'TOWN-RUN-5'
# Historical manifests remain readable. Full reproduction uses their own binary.
TRAILERS = {'TOWN-RUN-1': 'TOWN-END-1', 'TOWN-RUN-2': 'TOWN-END-2', RUN: 'TOWN-END-2'}
POLICY = 'town-rules-1'
U64 = (1 << 64) - 1
WORLD = re.compile(r'world (.+) seed (\d+) hash ([0-9a-f]{16})')
STATE = re.compile(r'state hash ([0-9a-f]{16})')
CONF = ('size', 'people', 'days')
COMPATIBLE = (*CONF, 'logs', 'records', 'exe_sha256', 'trace_sha256', 'record_schema', 'policy',
              'log_validation_schema')
CHECKSUM = re.compile('[0-9a-f]{64}')


def require(ok, message):
    if not ok:
        raise ValueError(message)


def regular(path, directory=False):
    """Refuse links and Windows junctions for files selected from an old batch."""
    info = path.lstat()
    matches = stat.S_ISDIR if directory else stat.S_ISREG
    require(matches(info.st_mode) and not getattr(info, 'st_file_attributes', 0) & 0x400,
            f'unexpected file type: {path}')
    return path


def sha256(path):
    digest = hashlib.sha256()
    with regular(path).open('rb') as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b''):
            digest.update(chunk)
    return digest.hexdigest()


def read_json(path):
    with regular(path).open(encoding='utf-8') as f:
        obj = json.load(f)
    require(isinstance(obj, dict), f'expected metadata object: {path}')
    return obj


def write_json(path, obj):
    """Publish only a closed file. Each seed has one private destination."""
    temp = path.with_suffix('.partial.json')
    with temp.open('x', encoding='utf-8', newline='\n') as f:
        json.dump(obj, f, sort_keys=True, separators=(',', ':'))
        f.write('\n')
        f.flush()
        os.fsync(f.fileno())
    temp.rename(path)


def metadata(folder):
    m = read_json(folder / 'batch.json')
    require(m.get('schema') == SCHEMA, 'unsupported batch format')
    for key, lo, hi in [('first', 0, U64), ('count', 1, U64), ('size', 32, 128),
                        ('people', 1, 200), ('days', 1, 10000), ('jobs', 1, 64)]:
        require(type(m.get(key)) is int and lo <= m[key] <= hi, f'invalid {key}')
    require(m['first'] + m['count'] - 1 <= U64, 'seed range exceeds u64')
    require(all(type(m.get(k)) is bool for k in ('logs', 'records')), 'invalid export flags')
    require(not m['records'] or m['logs'], 'records require chronicles')
    require(m.get('verification') == {'trace_complete': m['logs'], 'record_replay': m['records']},
            'inconsistent validation settings')
    require((m.get('record_schema') in tuple(TRAILERS) if m['records'] else m.get('record_schema') is None)
            and m.get('policy') == (POLICY if m['records'] else None)
            and m.get('log_validation_schema') == ('chronicle-complete-1' if m['logs'] else None),
            'inconsistent tool schemas')
    for key in ('exe_sha256', 'trace_sha256'):
        value = m.get(key)
        if key == 'trace_sha256' and not m['logs']:
            require(value is None, 'unexpected trace hash')
        else:
            require(isinstance(value, str) and CHECKSUM.fullmatch(value), f'invalid {key}')
    return m


def inputs(m):
    return ['stdout', 'stderr'] + ['log'] * m['logs'] + ['choices'] * m['records']


def artifacts(m):
    return inputs(m) + ['trace'] * m['logs'] + ['verify'] * m['records']


def file_of(folder, seed, ext):
    return folder / f'seed-{seed}.{ext}'


def boundaries(path):
    """Count complete lines in chunks, retaining only the two envelope lines."""
    with regular(path).open('rb') as f:
        first = f.readline(4096)
        require(first.endswith(b'\n'), f'missing or oversized header: {path.name}')
        count = 1
        tail = b''
        for block in iter(lambda: f.read(256 * 1024), b''):
            count += block.count(b'\n')
            tail = (tail + block[-4096:])[-4096:]
        if not tail:
            return count, first[:-1].rstrip(b'\r').decode('utf-8'), ''
        require(tail.endswith(b'\n'), f'missing final newline: {path.name}')
        last = tail[:-1].rsplit(b'\n', 1)[-1]
        return count, first[:-1].rstrip(b'\r').decode('utf-8'), last.rstrip(b'\r').decode('utf-8')


def inspect_log(path, seed, size, people, days, world, state, report=None):
    """Match the exact headless envelope. The Rust reader checks the event stream."""
    try:
        count, first, last = boundaries(path)
    except ValueError as error:
        return [str(error)]
    failures = []
    header = re.fullmatch(r'#0 d(\d+) (\d\d:\d\d) - RUN seed:(\d+) size:(\d+) people:(\d+) '
                          r'days:(\d+) headless build:([0-9a-f]{16})', first)
    if not header or header.groups()[2:6] != tuple(map(str, (seed, size, people, days))):
        failures.append('RUN does not match requested parameters')
    if not header or not world or header[7] != world['hash']:
        failures.append('RUN world hash disagrees with process world header')
    end = re.fullmatch(r'#(\d+) d(\d+) (\d\d:\d\d) - END hash:([0-9a-f]{16}) events:(\d+)', last)
    if not end:
        failures.append('missing final END record')
    else:
        if int(end[1]) + 1 != count or int(end[5]) != count:
            failures.append('log line count mismatch')
        if end[4] != state:
            failures.append('final END hash mismatch')
        if header and (int(end[2]) != int(header[1]) + days or end[3] != header[2]):
            failures.append('completed duration differs from requested days')
    if report is not None and read_report(report) != f'{count} events, 0 faults':
        failures.append('trace report differs from the chronicle')
    return failures


def check_envelope(path, m, seed, world, state, decisions):
    """Cross-check the archived run against its replay result even when offline."""
    count, first, last = boundaries(path)
    schema = m["record_schema"]
    expected = f'{schema}|{seed}|{m["size"]}|{m["people"]}|{m["days"]}|{world["hash"]}|{POLICY}'
    require(first == expected, 'wrong decision header')
    require(count == decisions['count'] + 2, 'missing or extra decision records')
    require(last == f'{TRAILERS[schema]}|{count - 2}|{decisions["digest"]}|{state}', 'wrong decision trailer')


def read_output(path, seed, m):
    world = state = receipt = None
    with regular(path).open(encoding='utf-8') as f:
        for line in f:
            line = line.rstrip('\r\n')
            if line.startswith('world '):
                match = WORLD.fullmatch(line)
                require(not world and match and match[2] == str(seed), 'invalid or duplicate world header')
                world = {'name': match[1], 'hash': match[3]}
            elif line.startswith('state hash '):
                match = STATE.fullmatch(line)
                require(not state and match, 'invalid or duplicate state hash')
                state = match[1]
            elif line.startswith('recorded run '):
                require(receipt is None and m['records'], 'unexpected decision receipt')
                receipt = line[len('recorded '):]
    require(world and state, 'missing world or state hash')
    return world, state, receipt


def read_report(path):
    with regular(path).open(encoding='utf-8') as report:
        text = report.read(1024)
    require(len(text) < 1024 and len(text.splitlines()) == 1, f'invalid report: {path.name}')
    return text.rstrip('\n')


def decision_info(m, seed, world, state, receipt, verified):
    prefix = (f'run seed:{seed} size:{m["size"]} people:{m["people"]} days:{m["days"]} '
              f'world:{world["hash"]} state:{state} ')
    require(receipt and receipt.startswith(prefix) and verified == 'verified ' + receipt,
            'decision receipt differs from producer, seed, world or state')
    match = re.fullmatch(r'choices:(0|[1-9]\d*) digest:([0-9a-f]{16}) policy:' + POLICY, receipt[len(prefix):])
    require(match, 'invalid decision count, digest or policy')
    return {'count': int(match[1]), 'digest': match[2], 'policy': POLICY}


def check_row(folder, seed, m, row):
    """Read only fixed file names. Manifest command strings are provenance."""
    require(isinstance(row, dict) and type(row.get('seed')) is int and row['seed'] == seed,
            f'expected seed {seed} in order')
    require(type(row.get('reused')) is bool, 'invalid reuse flag')
    require(row.get('failures') == [] and row.get('exe_sha256') == m['exe_sha256'],
            'failed seed or wrong executable')
    require(row.get('config') == {k: m[k] for k in CONF}, 'wrong run parameters')
    require(row.get('trace_sha256') == m['trace_sha256'], 'wrong trace executable')
    hashes = row.get('artifacts_sha256')
    paths = [file_of(folder, seed, ext) for ext in artifacts(m)]
    require(isinstance(hashes, dict) and set(hashes) == {p.name for p in paths},
            'incomplete or unexpected artifact set')
    for path in paths:
        require(hashes[path.name] == sha256(path), f'checksum mismatch: {path.name}')
    world, state, receipt = read_output(file_of(folder, seed, 'stdout'), seed, m)
    require(world == row.get('world') and state == row.get('state_hash'), 'different world or state')
    if m['logs']:
        log = file_of(folder, seed, 'log')
        require(row.get('log_sha256') == hashes[log.name], 'inconsistent log digest')
        issues = inspect_log(log, seed, m['size'], m['people'], m['days'], world, state,
                             file_of(folder, seed, 'trace'))
        require(not issues, ', '.join(issues))
    if m['records']:
        result = decision_info(m, seed, world, state, receipt, read_report(file_of(folder, seed, 'verify')))
        require(result == row.get('decisions'), 'decision receipt mismatch')
        check_envelope(file_of(folder, seed, 'choices'), m, seed, world, state, result)


def audit(out):
    """Offline integrity check. Never execute commands in batch metadata."""
    marker = read_json(out / 'COMPLETE.json')
    require(marker.get('schema') == SCHEMA, 'invalid completion marker')
    for name, key in [('summary.jsonl', 'summary_sha256'), ('batch.json', 'metadata_sha256')]:
        require(marker.get(key) == sha256(out / name), f'checksum mismatch: {name}')
    m = metadata(out)
    require(marker.get('runs') == m['count'], 'different run counts')
    data = regular(out / 'data', directory=True)
    receipts = regular(out / 'receipts', directory=True)
    with (out / 'summary.jsonl').open(encoding='utf-8') as manifest:
        for seed in range(m['first'], m['first'] + m['count']):
            line = manifest.readline()
            require(bool(line), f'missing seed {seed}')
            row = json.loads(line)
            require(row == read_json(file_of(receipts, seed, 'json')), f'seed {seed} receipt mismatch')
            check_row(data, seed, m, row)
        require(not manifest.read(1), 'extra rows in manifest')
    require(sum(1 for _ in data.iterdir()) == m['count'] * len(artifacts(m)), 'unexpected files in data')
    require(sum(1 for _ in receipts.iterdir()) == m['count'], 'unexpected receipts')
    return m
