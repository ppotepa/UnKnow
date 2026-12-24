#!/usr/bin/env python3
"""The standing check of the town: what a resident answers the player, and what sixty days leave behind.

    python -I scripts/town_check.py --engine PATH --out DIR [--seeds 1,2,3] [--jobs 6] [--skip-life]

Runs `game_talk.py` twice (on the first day of a town with no past, and in one that has lived sixty days, which is
how the game starts), then `town_life.py` on each seed at once, and holds them against the targets of
docs/overmind.md ("The town that lives", "How it is judged"). Nothing here builds: the engine is a ready
`uknown-headless`. Exit 0 when every target is met, 1 when one is missed, 2 when a run failed.
"""
import argparse
import concurrent.futures
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MIN_FIT, MAX_REFUSED = 75, 0


def script(name, *args):
    """The output and the exit code of one of the measuring scripts."""
    done = subprocess.run([sys.executable, "-I", os.path.join(HERE, name), *args], capture_output=True, text=True, encoding="utf-8")
    return done.stdout + done.stderr, done.returncode


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--engine", required=True)
    p.add_argument("--out", required=True)
    p.add_argument("--seeds", default="1,2,3")
    p.add_argument("--jobs", type=int, default=6)
    p.add_argument("--skip-life", action="store_true")
    a = p.parse_args()
    missed = failed = False
    for days in (0, 60):
        text, code = script("game_talk.py", "run", "--engine", a.engine, "--out", os.path.join(a.out, "talk-%d" % days),
                            "--days", str(days), "--jobs", str(a.jobs), "--min-fit", str(MIN_FIT), "--max-refused", str(MAX_REFUSED))
        print(text)
        missed |= code == 1
        failed |= code not in (0, 1)
    if not a.skip_life:
        folders = [os.path.join(a.out, "life-" + seed) for seed in a.seeds.split(",")]
        with concurrent.futures.ThreadPoolExecutor(len(folders)) as pool:
            runs = list(pool.map(lambda f: script("town_life.py", "run", "--engine", a.engine, "--out", f, "--seed", f.rsplit("-", 1)[1]), folders))
        for folder, (text, code) in zip(folders, runs):
            print(os.path.basename(folder) + ": " + text.strip().split("\n")[0])
            failed |= code != 0
        if not failed:
            text, code = script("town_life.py", "judge", *folders)
            print(text)
            missed |= code == 1
            failed |= code not in (0, 1)
    print("town check: " + ("a run FAILED" if failed else "targets MISSED" if missed else "ok"))
    return 2 if failed else 1 if missed else 0


if __name__ == "__main__":
    sys.exit(main())
