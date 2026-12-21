# Swaps two top-level blocks (bake and mill_grain) in the COPY's 80-activities.txt. Writes only the copy file.
import sys
p = sys.argv[1]
t = open(p, encoding="utf-8").read().split("\n")
def block(name):
    s = t.index(name)
    e = s + 1
    while e < len(t) and (t[e].startswith(" ") or t[e] == ""):
        if t[e] == "" and e + 1 < len(t) and not t[e + 1].startswith(" "):
            break
        e += 1
    return s, e
a0, a1 = block("bake")
b0, b1 = block("mill_grain")
A = t[a0:a1]; B = t[b0:b1]
assert a1 <= b0
t = t[:a0] + B + A + t[b1:]
open(p, "w", encoding="utf-8", newline="\n").write("\n".join(t))
print("swapped", len(A), len(B))
