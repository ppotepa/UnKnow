"""The two ways check-talk.py plays talks: all in one process (`chat --batch`) or each in a process of its own."""

import concurrent.futures
import hashlib
import subprocess


def play_alone(path, engine):
    """One talk in a process of its own."""
    return subprocess.run([engine, "chat", "--script", path], stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=300)


def play_batch(chosen, engine, out, jobs, write_script):
    """Every talk in one process (`chat --batch`): each case id to what a process of its own would have returned."""
    for case in chosen:
        write_script(case, out)
    ran = subprocess.run([engine, "chat", "--batch", out, "--jobs", str(jobs)], stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE, stdin=subprocess.DEVNULL, timeout=max(3600, 30 * len(chosen)))
    if ran.stderr:
        (out / "batch.stderr").write_bytes(ran.stderr)
    if ran.returncode:
        raise RuntimeError(f"the program does not take `chat --batch DIR --jobs N`, or failed in it: chat --batch exited {ran.returncode}: {ran.stderr.decode('utf-8', 'replace')[-2000:]}")
    codes = {}
    for row in (out / "batch.tsv").read_text(encoding="utf-8").splitlines():
        name, code, _ = row.split("\t")
        codes[name] = int(code)
    played = {}
    for case in chosen:
        path = out / case["id"]
        said, errors = path.with_suffix(".out"), path.with_suffix(".err")
        stdout = said.read_bytes() if said.is_file() else b""
        said.unlink(missing_ok=True)
        stderr = errors.read_bytes() if errors.is_file() else b""
        if case["id"] not in codes:
            raise RuntimeError(f"batch.tsv has no row for {case['id']}")
        played[case["id"]] = subprocess.CompletedProcess([], codes[case["id"]], stdout, stderr)
    return played


def sample_names(names, count):
    """The talks played a second time: a fixed rule from their names, the same whatever the order or the machine."""
    return sorted(names, key=lambda name: (hashlib.sha256(name.encode()).hexdigest(), name))[:count]


def verify(names, played, engine, out, jobs):
    """Plays the named talks in processes of their own and returns the names whose output or exit code differ."""
    folder = out / "alone"
    folder.mkdir()

    def differs(name):
        path = folder / f"{name}.chat"
        path.write_bytes((out / f"{name}.chat").read_bytes())
        try:
            alone = play_alone(path, engine)
        except subprocess.TimeoutExpired:
            return name
        path.with_suffix(".txt").write_bytes(alone.stdout)
        same = alone.returncode == played[name].returncode and alone.stdout == played[name].stdout
        return None if same else name

    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
        return [name for name in pool.map(differs, names) if name]
