# sampler.py SECONDS OUT EXE ARGS... : starts a program, samples the stacks of its threads every few ms with dbghelp,
# and writes the functions by inclusive and by self share. Read-only on the program; needs its PDB beside the exe.
import sys, time, subprocess, ctypes, collections
import ctypes.wintypes as w

k32 = ctypes.WinDLL('kernel32', use_last_error=True)
dbg = ctypes.WinDLL('dbghelp', use_last_error=True)
seconds, out_path, cmd = float(sys.argv[1]), sys.argv[2], sys.argv[3:]

TH32CS_SNAPTHREAD = 4
class THREADENTRY32(ctypes.Structure):
    _fields_ = [('dwSize', w.DWORD), ('cntUsage', w.DWORD), ('th32ThreadID', w.DWORD), ('th32OwnerProcessID', w.DWORD),
                ('tpBasePri', w.LONG), ('tpDeltaPri', w.LONG), ('dwFlags', w.DWORD)]

k32.OpenThread.restype = w.HANDLE; k32.OpenThread.argtypes = [w.DWORD, w.BOOL, w.DWORD]
k32.OpenProcess.restype = w.HANDLE; k32.OpenProcess.argtypes = [w.DWORD, w.BOOL, w.DWORD]
k32.CreateToolhelp32Snapshot.restype = w.HANDLE; k32.CreateToolhelp32Snapshot.argtypes = [w.DWORD, w.DWORD]
k32.SuspendThread.argtypes = [w.HANDLE]; k32.ResumeThread.argtypes = [w.HANDLE]
k32.GetThreadContext.argtypes = [w.HANDLE, ctypes.c_void_p]; k32.CloseHandle.argtypes = [w.HANDLE]
dbg.SymInitializeW.argtypes = [w.HANDLE, w.LPCWSTR, w.BOOL]
dbg.SymRefreshModuleList.argtypes = [w.HANDLE]
dbg.SymFromAddr.argtypes = [w.HANDLE, ctypes.c_uint64, ctypes.POINTER(ctypes.c_uint64), ctypes.c_void_p]
dbg.SymFunctionTableAccess64.restype = ctypes.c_void_p; dbg.SymFunctionTableAccess64.argtypes = [w.HANDLE, ctypes.c_uint64]
dbg.SymGetModuleBase64.restype = ctypes.c_uint64; dbg.SymGetModuleBase64.argtypes = [w.HANDLE, ctypes.c_uint64]
dbg.StackWalk64.argtypes = [w.DWORD, w.HANDLE, w.HANDLE, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p]
dbg.SymSetOptions.argtypes = [w.DWORD]

def threads_of(pid):
    snap = k32.CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)
    e = THREADENTRY32(); e.dwSize = ctypes.sizeof(e); ids = []
    ok = k32.Thread32First(w.HANDLE(snap), ctypes.byref(e))
    while ok:
        if e.th32OwnerProcessID == pid: ids.append(e.th32ThreadID)
        ok = k32.Thread32Next(w.HANDLE(snap), ctypes.byref(e))
    k32.CloseHandle(snap)
    return ids

attached = cmd[0] == '--pid'
if attached:
    class _P:  # a process that is not ours: sampled, never killed
        pid = int(cmd[1])
        def poll(self): return None
        def kill(self): pass
    proc = _P(); cmd = cmd[2:]
else:
    proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(0.3)
hp = k32.OpenProcess(0x1F0FFF, False, proc.pid)
dbg.SymSetOptions(0x2 | 0x4)
if not dbg.SymInitializeW(hp, None, True): sys.exit(f'SymInitialize failed {ctypes.get_last_error()}')
ps = ctypes.WinDLL('psapi'); mods = (w.HMODULE * 2)(); need = w.DWORD()
ps.EnumProcessModules(w.HANDLE(hp), mods, ctypes.sizeof(mods), ctypes.byref(need))
class MODINFO(ctypes.Structure): _fields_ = [('base', ctypes.c_void_p), ('size', w.DWORD), ('entry', ctypes.c_void_p)]
info = MODINFO(); ps.GetModuleInformation(w.HANDLE(hp), w.HMODULE(mods[0]), ctypes.byref(info), ctypes.sizeof(info))
base, size = info.base, info.size

raw = ctypes.create_string_buffer(1232 + 32)
ctx = (ctypes.addressof(raw) + 15) & ~15
frame = ctypes.create_string_buffer(512)
u64 = lambda addr: ctypes.c_uint64.from_address(addr)
stacks = collections.Counter(); handles = {}; n = 0; tids = []; listed = 0
end = time.time() + seconds
while time.time() < end and proc.poll() is None:
    if time.time() - listed > 2: tids = threads_of(proc.pid); listed = time.time()
    for tid in tids:
        h = handles.get(tid) or handles.setdefault(tid, k32.OpenThread(0x1FFFFF, False, tid))
        if not h or k32.SuspendThread(h) == 0xFFFFFFFF: continue
        try:
            ctypes.memset(ctx, 0, 1232)
            ctypes.c_uint32.from_address(ctx + 0x30).value = 0x10000B
            if not k32.GetThreadContext(h, ctx): continue
            ctypes.memset(frame, 0, 512); f = ctypes.addressof(frame)
            u64(f).value = u64(ctx + 0xF8).value; ctypes.c_uint32.from_address(f + 12).value = 3
            u64(f + 32).value = u64(ctx + 0xA0).value; ctypes.c_uint32.from_address(f + 44).value = 3
            u64(f + 48).value = u64(ctx + 0x98).value; ctypes.c_uint32.from_address(f + 60).value = 3
            pcs = []
            for _ in range(128):
                if not dbg.StackWalk64(0x8664, hp, h, f, ctx, None, dbg.SymFunctionTableAccess64, dbg.SymGetModuleBase64, None): break
                pc = u64(f).value
                if not pc: break
                pcs.append(pc)
            if pcs: stacks[tuple(pcs)] += 1; n += 1
        finally:
            k32.ResumeThread(h)
    time.sleep(0.002)
if not attached and proc.poll() is None: proc.kill()

# system frames by dbghelp (exports), the program's own by llvm-symbolizer from its PDB
sym = ctypes.create_string_buffer(88 + 2048)
def export(pc):
    ctypes.memset(sym, 0, len(sym)); s_ = ctypes.addressof(sym)
    ctypes.c_uint32.from_address(s_).value = 88; ctypes.c_uint32.from_address(s_ + 80).value = 2000
    d = ctypes.c_uint64()
    return ctypes.string_at(s_ + 84).decode('utf-8', 'replace') if dbg.SymFromAddr(hp, pc, ctypes.byref(d), s_) else 'sys?'
own = sorted({(pc - base - (1 if i else 0)) for pcs in stacks for i, pc in enumerate(pcs) if base <= pc < base + size})
import os, shutil
symbolizer = os.environ.get('LLVM_SYMBOLIZER') or shutil.which('llvm-symbolizer') or r'C:\Program Files\LLVM\bin\llvm-symbolizer.exe'
r = subprocess.run([symbolizer, '--obj=' + cmd[0], '--relative-address', '-f', '-C', '-s'],
                   input='\n'.join(hex(x) for x in own) + '\n', capture_output=True, text=True, encoding='utf-8', errors='replace')
blocks = [b.strip().split('\n') for b in r.stdout.replace('\r', '').strip().split('\n\n')]
names = {x: [l for l in b[0::2]] for x, b in zip(own, blocks)}   # innermost inlined first
import re
short = lambda s_: re.sub(r'::h[0-9a-f]{16}$', '', re.sub(r'<[^<>]*>', '<>', re.sub(r'<[^<>]*>', '<>', s_)))
def frames(pcs):
    out = []
    for i, pc in enumerate(pcs):
        if base <= pc < base + size: out += [short(x) for x in names.get(pc - base - (1 if i else 0), ['own?'])]
        else: out.append(export(pc))
    return out
incl, self_, idle, folded = collections.Counter(), collections.Counter(), 0, collections.Counter()
for pcs, c in stacks.items():
    ns = frames(pcs)
    if any(x.startswith(('NtWait', 'ZwWait', 'NtDelay', 'NtRemoveIoCompletion', 'NtReadFile')) for x in ns[:2]): idle += c; continue
    self_[ns[0]] += c
    for x in set(ns): incl[x] += c
    folded[';'.join(reversed(ns))] += c
busy = n - idle
with open(out_path, 'w', encoding='utf-8') as o:
    o.write(f'samples {n}, busy {busy}, idle {idle}\n== inclusive\n')
    for x, c in incl.most_common(500): o.write(f'{100*c/busy:6.1f}%  {x}\n')
    o.write('== self\n')
    for x, c in self_.most_common(200): o.write(f'{100*c/busy:6.1f}%  {x}\n')
with open(out_path + '.folded', 'w', encoding='utf-8') as o:
    for k, c in folded.most_common(): o.write(f'{k} {c}\n')
print(f'samples {n}, busy {busy}, idle {idle}, own addresses {len(own)}, named {len(blocks)}')
