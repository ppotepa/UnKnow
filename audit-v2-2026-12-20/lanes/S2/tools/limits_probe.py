# S2 limits probe (A4). One process per run; startup (setup only) is measured separately and subtracted from the
# total wall time of a run that also reads one input. Writes raw transcripts under lanes/S2/a4/limits/.
import subprocess, time, os, sys, json, statistics, argparse
OUT = r"E:/uknown-lingua-evidence/audit-v2-2026-12-20/lanes/S2/a4/limits"
ENG = r"F:/Build/uknown-lingua/audit-v2/ref/release/uknown-headless.exe"
SETUP = ["/seed 1", "/profile full", "/time 10:00", "/cast keeper"]
FILLER = ["Good morning.", "What is your name?", "Where is the inn?", "Do you have any bread?", "Thank you."]
def long_sentence(n):
    words = "I bought some flour and some bread and some salt and some wood and some rope and some nails".split()
    return " ".join((words * 5)[:n]) + "."
CLASSES = {
    "len10": ["I want to buy some flour."],
    "len24": [long_sentence(24)],
    "len25": [long_sentence(25)],
    "len40": [long_sentence(40)],
    "leads3": ["No, but yes. No, but I know. No, but I can, and I will."],
    "pron2": ["I bought some bread.", FILLER[0], "Is it fresh?"],
    "pron14": ["I bought some bread."] + (FILLER * 3)[:14] + ["Is it fresh?"],
    "candidates": ["Do you mean it?"],
}
def run(script_lines, tag):
    os.makedirs(OUT, exist_ok=True)
    path = os.path.join(OUT, tag + ".chat")
    open(path, "w", encoding="utf-8").write("\n".join(script_lines) + "\n/why\n")
    t = time.perf_counter()
    p = subprocess.run([ENG, "chat", "--script", path], capture_output=True, text=True, encoding="utf-8", errors="replace")
    dt = time.perf_counter() - t
    open(os.path.join(OUT, tag + ".txt"), "w", encoding="utf-8").write(p.stdout)
    return dt, p.returncode, p.stdout
def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--runs", type=int, default=30); a = ap.parse_args()
    summary = {}
    start = [run(SETUP, "startup-%03d" % i)[0] for i in range(a.runs)]
    s_med = statistics.median(start)
    summary["startup"] = {"n": a.runs, "p50": s_med, "p95": sorted(start)[int(0.95 * (a.runs - 1))], "p99": sorted(start)[int(0.99 * (a.runs - 1))]}
    for name, lines in CLASSES.items():
        readings = []; codes = set()
        for i in range(a.runs):
            dt, rc, _ = run(SETUP + lines, "%s-%03d" % (name, i))
            readings.append(dt - s_med); codes.add(rc)
        r = sorted(readings)
        q = lambda x: r[min(len(r) - 1, int(round(x * (len(r) - 1))))]
        summary[name] = {"n": a.runs, "exit_codes": sorted(codes), "p50": q(0.5), "p95": q(0.95), "p99": q(0.99)}
        print(name, summary[name], flush=True)
    s = json.dumps({"engine": ENG, "startup_p50": s_med, "classes": summary}, indent=1)
    open(os.path.join(OUT, "summary.json"), "w", encoding="utf-8").write(s)
    print(s[:400])
if __name__ == "__main__":
    main()
