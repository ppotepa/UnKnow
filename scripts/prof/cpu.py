# cpu.py OUT EXE ARGS... : runs a program, prints its wall and processor seconds (user and kernel, every thread), and
# keeps what it printed in the file OUT. The processor seconds are the measure on a machine that other builds share.
import sys, subprocess, time, ctypes, ctypes.wintypes as w
path, cmd = sys.argv[1], sys.argv[2:]
out = open(path, 'wb')
t = time.time(); p = subprocess.Popen(cmd, stdout=out, stderr=subprocess.STDOUT); p.wait()
c, e, k, u = w.FILETIME(), w.FILETIME(), w.FILETIME(), w.FILETIME()
ctypes.windll.kernel32.GetProcessTimes(w.HANDLE(int(p._handle)), ctypes.byref(c), ctypes.byref(e), ctypes.byref(k), ctypes.byref(u))
f = lambda x: ((x.dwHighDateTime << 32) | x.dwLowDateTime) / 1e7
print(f'{path}: wall {time.time()-t:.1f} s, cpu {f(k)+f(u):.1f} s (kernel {f(k):.1f}), exit {p.returncode}', flush=True)
