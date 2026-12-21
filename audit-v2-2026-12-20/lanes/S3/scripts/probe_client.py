"""Drives the release game client with the dev probe over TCP (own minimal client; always quits and kills the process).
usage: python -I probe_client.py EXE SEED PORT OUTFILE [extra game args...]   Commands are fixed below; each is logged with its response."""
import socket, subprocess, sys, time, json, os
exe, seed, port, out = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
extra = sys.argv[5:]
def cmd(line, timeout=60):
    s = socket.create_connection(('127.0.0.1', port), timeout=timeout)
    s.sendall((line + '\n').encode()); buf = b''
    while not buf.endswith(b'end\n') and b'\nend\n' not in buf and buf != b'end\n':
        d = s.recv(65536)
        if not d: break
        buf += d
    s.close(); return buf.decode('utf-8', 'replace')
log = []
p = subprocess.Popen([exe, '--probe-port', str(port), '--no-window', '--seed', seed, '--research'] + extra, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
try:
    t0 = time.time()
    while time.time() - t0 < 60:
        try:
            if cmd('ping', 5).startswith('pong'): break
        except OSError: time.sleep(0.5)
    else: raise SystemExit('no answer')
    for c in ['state', 'look', 'inventory', 'goto square', 'look', 'say Hello.', 'wait reply secs=30', 'say Do you have bread?', 'wait reply secs=30', 'speech n=12', 'state']:
        try: r = cmd(c, 120)
        except Exception as e: r = f'EXC {e}'
        log.append(dict(cmd=c, resp=r))
finally:
    try: cmd('quit', 20)
    except Exception: pass
    try: p.wait(20)
    except Exception: p.kill()
    err = p.stderr.read().decode('utf-8', 'replace')[:2000]
json.dump(dict(exe=exe, seed=seed, args=extra, log=log, stderr=err, exit=p.returncode), open(out, 'w', encoding='utf-8'), indent=1)
print('done', out, p.returncode)
