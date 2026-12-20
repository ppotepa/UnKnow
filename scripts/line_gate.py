#!/usr/bin/env python3
"""The 600-line rule, one source of it for every gate: counts the lines of the plain text files of Git.

  line_gate.py [--root DIR] [--source commit|index|worktree] [--rev REV] [--base REF] [--limit 600]
               [--mode report|migration|strict|rust]

The files come from a commit (--rev, default HEAD), from the index, or from the working tree (the index plus new
files that are not ignored, minus local deletions). A line is a run of text ended by LF (CRLF is the same) plus a
last line without one; an empty file has 0. UTF-8 (with or without a BOM) and UTF-16 with a BOM are text; a file
with NUL bytes and no UTF-16 BOM is binary and skipped; a file of a known text extension that does not decode is an
error. The strict report (every text file over the limit) is always printed. With --base the migration verdict is
printed too: a new path may have at most LIMIT lines, an existing one at most max(LIMIT, its lines in the base),
a renamed path counts against the path it came from.

--mode report exits 0 whatever the counts; migration exits 1 on a migration violation; strict exits 1 on any file
over the limit; rust exits 1 when a Rust file (.rs) is over the limit, read from the strict rows of the same run (no
second counter), and is blocked (exit 2) when the examined state holds no .rs file at all, because a verdict over zero
files proves nothing. The rust verdict is independent of --base: a migration allowance never waives a Rust file. The
per-file report is printed in every mode. Exit 2 is a failure to read or a BLOCKED check, in every mode (report mode included): a bad base, an
unreadable file, undecodable text, a checkout that lacks what the check needs (not a Git checkout, a missing object),
or an unresolved conflict. The base may not be the examined commit.

Conflict policy. An unmerged path has index stages 1 (base), 2 (ours), 3 (theirs) instead of stage 0, so there is no
single content to count and no stage may be picked silently. --source index and --source worktree read
`git ls-files -u -z` first; any path with a stage other than 0 prints `BLOCKED: unresolved conflict <path> (stages
1,2,3)` (one line per path, sorted) and the exit is 2. The worktree source also blocks, although it reads the file
from the disk (which holds conflict markers), because the index would still refuse to commit it. Once the conflict is
resolved and the path is added (stage 0 only) the count is normal; a plain deletion (no entry at all) is not a
conflict. --source commit (any --rev) never looks at the index, so a commit can be measured during a conflict.
"""

import argparse
import codecs
import os
import subprocess
import sys

LIMIT = 600
TEXT_SUFFIXES = {".rs", ".py", ".ps1", ".md", ".toml", ".txt", ".json", ".yml", ".yaml", ".sh", ".cmd", ".csv", ".tsv",
                 ".lock", ".cfg", ".ini", ".html", ".css", ".js", ".ts", ".gitattributes", ".gitignore"}


class Failure(Exception):
    """A file or a ref that cannot be read: exit 2."""


class Blocked(Exception):
    """The checkout lacks what the check needs: exit 2."""


class Conflict(Blocked):
    """Unresolved conflicts in the index: exit 2. `found` is [(path, stages)] sorted by path."""

    def __init__(self, found):
        self.found = found
        super().__init__("; ".join(conflict_text(p, st) for p, st in found))


def conflict_text(path, stages):
    return f"unresolved conflict {path} (stages {','.join(str(n) for n in stages)})"


def git(root, *args, check=True):
    try:
        done = subprocess.run(["git", "-C", root, *args], capture_output=True)
    except OSError as error:
        raise Blocked(f"git cannot be run: {error}") from error
    if check and done.returncode != 0:
        raise Failure(f"git {' '.join(args)} failed: {done.stderr.decode('utf-8', 'replace').strip()}")
    return done


def resolve(root, ref):
    done = git(root, "rev-parse", "--verify", "--quiet", f"{ref}^{{commit}}", check=False)
    if done.returncode != 0:
        raise Failure(f"'{ref}' is not a commit")
    return done.stdout.decode().strip()


def count_lines(text):
    """LF-ended lines, plus a last line that has no LF. CRLF counts once, an empty text is 0."""
    return text.count("\n") + (1 if text and not text.endswith("\n") else 0)


def decode_text(path, data):
    """(text, None) for text, (None, 'binary') for binary; Failure for declared text that does not decode."""
    declared = os.path.splitext(path)[1].lower() in TEXT_SUFFIXES or os.path.basename(path) in (".gitattributes", ".gitignore")
    for bom, codec in ((codecs.BOM_UTF16_LE, "utf-16"), (codecs.BOM_UTF16_BE, "utf-16")):
        if data.startswith(bom):
            try:
                return data.decode(codec), None
            except UnicodeDecodeError as error:
                raise Failure(f"{path}: undecodable UTF-16 text: {error}") from error
    if b"\0" in data:
        if declared:
            raise Failure(f"{path}: a text file with NUL bytes and no UTF-16 mark (unrecognised encoding)")
        return None, "binary"
    try:
        return data.decode("utf-8-sig"), None
    except UnicodeDecodeError as error:
        if declared:
            raise Failure(f"{path}: not UTF-8 or UTF-16 text (unrecognised encoding): {error}") from error
        return None, "binary"


class BlobReader:
    """Objects of one repository through a single `git cat-file --batch`."""

    def __init__(self, root):
        try:
            self.process = subprocess.Popen(["git", "-C", root, "cat-file", "--batch"], stdin=subprocess.PIPE,
                                            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        except OSError as error:
            raise Blocked(f"git cannot be run: {error}") from error

    def read(self, sha, path):
        self.process.stdin.write(sha.encode() + b"\n")
        self.process.stdin.flush()
        header = self.process.stdout.readline().split()
        if len(header) != 3 or header[1] != b"blob":
            raise Blocked(f"{path}: object {sha} is missing from this checkout")
        data = self.process.stdout.read(int(header[2]))
        self.process.stdout.read(1)
        return data

    def close(self):
        self.process.stdin.close()
        self.process.stdout.close()
        self.process.wait()


def conflicts(root):
    """[(path, [stages])] of the unmerged paths of the index, sorted by path; [] when it is resolved."""
    out = git(root, "ls-files", "-u", "-z").stdout
    found = {}
    for record in filter(None, out.split(b"\0")):
        meta, _, path = record.partition(b"\t")
        stage = int(meta.decode().split()[2])
        found.setdefault(path.decode("utf-8", "replace"), set()).add(stage)
    return [(path, sorted(found[path])) for path in sorted(found)]


def entries(root, source, rev):
    """(path, sha or None, mode) of the regular files of the source; sha is None for files read from the disk."""
    if source == "commit":
        out = git(root, "ls-tree", "-r", "-z", rev).stdout
        for record in filter(None, out.split(b"\0")):
            meta, _, path = record.partition(b"\t")
            mode, kind, sha = meta.decode().split()
            if kind == "blob" and mode in ("100644", "100755"):
                yield path.decode("utf-8", "surrogateescape"), sha, mode
        return
    out = git(root, "ls-files", "-s", "-z").stdout
    for record in filter(None, out.split(b"\0")):
        meta, _, path = record.partition(b"\t")
        mode, sha, stage = meta.decode().split()
        if stage != "0":  # unreachable after conflicts(); never keep "the last stage" of a path
            raise Conflict([(path.decode("utf-8", "replace"), [int(stage)])])
        if mode in ("100644", "100755"):
            yield path.decode("utf-8", "surrogateescape"), sha, mode
    if source == "worktree":
        out = git(root, "ls-files", "-o", "--exclude-standard", "-z").stdout
        for path in filter(None, out.split(b"\0")):
            yield path.decode("utf-8", "surrogateescape"), None, "100644"


def measure(root, source, rev):
    """{path: lines} of the text files, and the list of binary paths."""
    counts, binaries = {}, []
    reader = BlobReader(root)
    try:
        for path, sha, _mode in entries(root, source, rev):
            if source == "worktree":
                full = os.path.join(root, path)
                if os.path.islink(full) or not os.path.exists(full):
                    continue  # a local deletion, or not a regular file
                try:
                    with open(full, "rb") as stream:
                        data = stream.read()
                except OSError as error:
                    raise Failure(f"{path}: cannot be read: {error}") from error
            else:
                data = reader.read(sha, path)
            text, kind = decode_text(path, data)
            if kind == "binary":
                binaries.append(path)
            else:
                counts[path] = count_lines(text)
    finally:
        reader.close()
    return counts, sorted(binaries)


def renames(root, base_sha, source, rev_sha):
    """{new path: old path} of the renames from the base to the examined state."""
    args = ["diff", "-z", "--name-status", "-M", base_sha]
    if source == "commit":
        args.append(rev_sha)
    elif source == "index":
        args.insert(1, "--cached")
    parts = [p.decode("utf-8", "surrogateescape") for p in git(root, *args).stdout.split(b"\0") if p]
    moved, i = {}, 0
    while i < len(parts):
        status = parts[i]
        if status[0] in "RC":
            if status[0] == "R":
                moved[parts[i + 2]] = parts[i + 1]
            i += 3
        else:
            i += 2
    return moved


def migration(counts, base_counts, moved, limit):
    """Violations of the temporary rule: (path, lines, allowed, base lines or None)."""
    found = []
    for path in sorted(counts):
        origin = moved.get(path, path)
        base = base_counts.get(origin)
        allowed = limit if base is None else max(limit, base)
        if counts[path] > allowed:
            found.append((path, counts[path], allowed, base))
    return found


def rust_rows(report):
    """The Rust part of the strict rows of a run() result: [(path, lines)] of the .rs files over the limit."""
    return [(path, lines) for path, lines in report["strict"] if path.lower().endswith(".rs")]


def rust_files(report):
    """How many .rs files the run enumerated, so that a verdict over none can be refused."""
    return sum(1 for path in report["counts"] if path.lower().endswith(".rs"))


def run(root, source, rev, base, limit):
    """The report: a dict with the strict list, the binaries, and the migration verdict when there is a base."""
    if source == "commit":
        rev_sha = resolve(root, rev)
    else:
        rev_sha = resolve(root, "HEAD")
    base_sha = resolve(root, base) if base else None
    if source != "commit":
        unmerged = conflicts(root)
        if unmerged:
            raise Conflict(unmerged)
    if base_sha and source == "commit" and base_sha == rev_sha:
        raise Failure(f"the base '{base}' is the examined commit {rev_sha[:10]}: it would compare the code with itself")
    counts, binaries = measure(root, source, rev_sha)
    report = dict(files=len(counts), binaries=binaries, limit=limit, base=base, counts=counts,
                  strict=[(p, n) for p, n in sorted(counts.items()) if n > limit], migration=None)
    if base_sha:
        base_counts, _ = measure(root, "commit", base_sha)
        report["migration"] = migration(counts, base_counts, renames(root, base_sha, source, rev_sha), limit)
    return report


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--root", default=".")
    parser.add_argument("--source", choices=("commit", "index", "worktree"), default="commit")
    parser.add_argument("--rev", default="HEAD")
    parser.add_argument("--base")
    parser.add_argument("--limit", type=int, default=LIMIT)
    parser.add_argument("--mode", choices=("report", "migration", "strict", "rust"), default="report")
    args = parser.parse_args(argv)
    if args.mode == "migration" and not args.base:
        parser.error("--mode migration needs --base")
    try:
        report = run(os.path.abspath(args.root), args.source, args.rev, args.base, args.limit)
    except Conflict as error:
        for path, stages in error.found:
            print(f"line-gate: BLOCKED: {conflict_text(path, stages)}", file=sys.stderr)
        return 2
    except Blocked as error:
        print(f"line-gate: BLOCKED: {error}", file=sys.stderr)
        return 2
    except Failure as error:
        print(f"line-gate: ERROR: {error}", file=sys.stderr)
        return 2
    origin = args.rev if args.source == "commit" else args.source
    print(f"line-gate: {report['files']} text files of {origin}, {len(report['binaries'])} binary skipped, limit {args.limit}")
    print(f"strict report: {len(report['strict'])} over the limit")
    for path, lines in report["strict"]:
        print(f"  {path}\t{lines}\tlimit {args.limit}")
    if report["migration"] is not None:
        print(f"migration against {args.base}: {len(report['migration'])} violations")
        for path, lines, allowed, base in report["migration"]:
            print(f"  {path}\t{lines}\tallowed {allowed}\tbase {'new' if base is None else base}")
    over = rust_rows(report)
    print(f"rust verdict: {rust_files(report)} .rs files, {len(over)} over {args.limit} lines")
    for path, lines in over:
        print(f"  RUST OVER LIMIT {path}\t{lines}\tlimit {args.limit}")
    if args.mode == "rust" and rust_files(report) == 0:
        print("line-gate: BLOCKED: no .rs file was enumerated, so there is no Rust verdict", file=sys.stderr)
        return 2
    if args.mode == "rust" and over:
        return 1
    if args.mode == "strict" and report["strict"]:
        return 1
    if args.mode == "migration" and report["migration"]:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
