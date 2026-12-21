"""A1 item 5: every `mcl1 ...` string of the given text files read by mclread (independent) and by check-talk.py parse_mcl.
python -I -B mcl_compare.py <copy> <legend> files...   Lists disagreements: mine strict-reject vs oracle accepts, and the reverse."""
import runpy, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import mclread as M
api = runpy.run_path(str(Path(sys.argv[1]) / "scripts" / "check-talk.py"))
leg = M.load_legend(sys.argv[2])
tot = 0; dis = []
for f in sys.argv[3:]:
    for s in M.extract(Path(f).read_text(encoding="utf-8-sig")):
        tot += 1
        mine = None
        try:
            m = M.parse(s, leg); e, w = M.validate(m); mine = "ok" if not e else "bad:" + ";".join(e)
        except M.McError as x:
            mine = "bad:" + str(x)
        theirs = api["parse_mcl"](s)
        t = "ok" if theirs is not None else "None"
        if (mine == "ok") != (t == "ok"): dis.append((Path(f).name, s[:140], "mine=" + mine, "oracle=" + t))
print("strings", tot, "disagreements", len(dis))
for d in dis: print(*d, sep="  |  ")
