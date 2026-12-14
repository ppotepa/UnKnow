"""Compare the town in a scripted Windows game and in the headless driver."""
import argparse
from itertools import zip_longest
from pathlib import Path
import re
import subprocess
import tempfile


def shared_events(path):
    """Project onto common fields and translate each causal link into that order."""
    ids = {}
    with path.open(encoding="utf-8") as lines:
        for row in lines:
            number, day, at, place, kind, desc = row.rstrip().split(" ", 5)
            clock = list(map(int, at.split(":")))
            # The player arrives at noon on day 63, after the three-day warp.
            if (int(day[1:]), *(clock + [0])[:3]) > (63, 12, 0, 0):
                break
            if kind in {"RUN", "END"}:
                continue
            if kind == "SNAP":
                if desc.startswith(("you ", "rel:")):
                    continue
                desc = re.sub(r" coins:\d+", "", desc.split(" top:")[0])
            desc = re.sub(r' said:".*"(?= because:|$)', "", desc)
            body, sep, causes = desc.partition(" because:")
            parents = tuple(ids[parent] for parent in causes.split(",")) if sep else ()
            ids[number] = len(ids)
            yield day, at, place, kind, body, parents


def compare(bin_dir, folder, seed):
    def run(program, *args):
        subprocess.run([bin_dir / (program + ".exe"), *map(str, args)],
                       cwd=folder, stdout=subprocess.DEVNULL, check=True)

    params = ["--seed", seed, "--people", 16, "--size", 44]
    run("uknown", *params, "--warp", 4320, "--frames", 1, "--shot", "play.bmp", "--log", "play.log")
    run("uknown-headless", *params, "--days", 4, "--log", "town.log")
    for path in ("play.log", "town.log"):
        run("trace", "complete", path)
    total = mornings = 0
    pairs = zip_longest(shared_events(folder / "play.log"), shared_events(folder / "town.log"))
    for total, (a, b) in enumerate(pairs, 1):
        if a != b:
            raise ValueError(f"seed {seed}, shared event {total}\nplay {a}\ntown {b}")
        if a[3] == "SNAP" and a[4].startswith("mood:"):
            mornings += 1
    if mornings != 4:
        raise ValueError(f"seed {seed}, expected four mornings, found {mornings}")
    return total


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", type=Path, default=Path("target/release"))
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(dir=args.bin.resolve()) as temp:
        counts = [compare(args.bin.resolve(), Path(temp), seed) for seed in range(1, 9)]
    print(f"{len(counts)} worlds, {sum(counts)} identical shared events and causes")
