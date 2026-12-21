"""Reads the older text sources of the English language package, from the working folder or from a git commit.

The package in languages/en is the only source of English. The converters still take the older text files as input
so that a change made to them on another branch can be carried into the package: they pass `--rev REV`, and the
text is then read from that commit with `git show REV:PATH` (reading only; nothing is written to the repository).
Without a revision the file is read under the root, which is the working folder.

Both ways give the text decoded as UTF-8 with line ends as `\\n`. A file that cannot be read raises SourceError,
whose message names the path, and the revision when one is given. Standard library only.
"""
import os
import subprocess


class SourceError(Exception):
    """A source that cannot be read; the message names the path, and the revision when one is given."""


def read(root: str, rel: str, rev: str | None = None) -> str:
    """The text of `rel` (a path with forward slashes, under the repository root `root`).

    With `rev`, the text of the file in that commit; without it, the file under `root`.
    """
    if rev is None:
        try:
            with open(os.path.join(root, *rel.split("/")), encoding="utf-8") as handle:
                return handle.read()
        except OSError as error:
            raise SourceError(f"{rel}: cannot read it: {error.strerror}") from error
    try:
        done = subprocess.run(["git", "-c", "safe.directory=*", "-C", root, "show", f"{rev}:{rel}"],
                              capture_output=True, check=False)
    except OSError as error:
        raise SourceError(f"{rel} at {rev}: cannot run git: {error.strerror}") from error
    if done.returncode != 0:
        detail = done.stderr.decode("utf-8", "replace").strip()
        raise SourceError(f"{rel} at {rev}: the file is not in that commit ({detail})")
    try:
        text = done.stdout.decode("utf-8")
    except UnicodeDecodeError as error:
        raise SourceError(f"{rel} at {rev}: the file is not UTF-8") from error
    return text.replace("\r\n", "\n").replace("\r", "\n")
