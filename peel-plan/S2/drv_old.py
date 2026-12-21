import sys
sys.path.insert(0, r"C:\Users\ppotepa\AppData\Local\Temp\claude\s\893538905386\scratchpad\agents\S2")
import peelport_old as p
names=sys.argv[1].split(",")
for line in sys.stdin.read().split("\n"):
    if line=="" : continue
    r=p.peel(line,names)
    if r is None: print(f"{line!r:56} -> (none)")
    else: print(f"{line!r:56} -> {r[0]!r}  {[(m[0],m[1]) for m in r[1]]}")
