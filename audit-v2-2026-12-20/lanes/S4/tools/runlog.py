"""Run one command and save its evidence log (COMMON §5). Usage: python -I runlog.py <node> -- <cmd...>
cwd = F:/ukaudit/S4 unless --cwd. Never overwrites: numbers the log. Prints the exit code, wall time and the log path."""
import subprocess, sys, time, os
from pathlib import Path
LOGS = Path(__file__).resolve().parents[1] / "logs"
a = sys.argv[1:]
node = a[0]; i = a.index("--"); opts = a[1:i]; cmd = a[i+1:]
cwd = "F:/ukaudit/S4"
if opts[:1] == ["--cwd"]: cwd = opts[1]
n = 1
while (LOGS / f"{node}-{n}.log").exists(): n += 1
t = time.time()
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1", PYTHONIOENCODING="utf-8")
try:
    p = subprocess.run(cmd, cwd=cwd, capture_output=True, timeout=1200, env=env)
    out, err, rc = p.stdout, p.stderr, p.returncode
except subprocess.TimeoutExpired as e:
    out, err, rc = e.stdout or b"", e.stderr or b"", "TIMEOUT"
w = time.time() - t
f = LOGS / f"{node}-{n}.log"
f.write_bytes(("COMMAND: %s\nCWD: %s\nENV: PYTHONDONTWRITEBYTECODE=1 PYTHONIOENCODING=utf-8\nEXIT: %s\nWALL_S: %.2f\n--- STDOUT ---\n" % (" ".join(cmd), cwd, rc, w)).encode() + out + b"\n--- STDERR ---\n" + err)
print(f"{node}-{n} exit={rc} wall={w:.1f}s -> {f}")
