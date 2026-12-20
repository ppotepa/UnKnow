"""Rebuild concat.txt from the checkout with ppotepa/codecat. Run: python scripts/concat.py"""

from pathlib import Path
import os
import re
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "concat.txt"
HEADER = re.compile(rb'^<<<FILE path="([^"]+)" [^\r\n]*>>>$', re.MULTILINE)


def sources():
    """Git owns the inventory. Read working copies so local edits are included."""
    inventory = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT)
    paths = {os.fsdecode(name) for name in inventory.split(b"\0") if name}
    paths.add(Path(__file__).resolve().relative_to(ROOT).as_posix())
    for name in sorted(paths):
        path = ROOT / name
        if path == OUTPUT or path.is_symlink() or not path.is_file():
            continue
        data = path.read_bytes()
        try:
            data.decode("utf-8-sig")
        except UnicodeDecodeError:
            continue
        if any(byte < 32 and byte not in (9, 10, 12, 13) for byte in set(data)):
            continue
        yield name, data


def main():
    exe = shutil.which("codecat")
    if not exe:
        raise SystemExit("Install Codecat from https://github.com/ppotepa/codecat")
    with tempfile.TemporaryDirectory() as folder:
        stage = Path(folder) / "sources"
        lengths = {}
        for name, data in sources():
            staged = stage / name
            staged.parent.mkdir(parents=True, exist_ok=True)
            staged.write_bytes(data)
            lengths[name] = len(data)

        native = Path(folder) / "native.txt"
        subprocess.run([exe, str(stage), "--all", "--no-copy", "--quiet",
                        "--max-file-bytes", str(max(lengths.values()) + 1),
                        "-o", str(native)], check=True)
        body = native.read_bytes().replace(b"\r\n", b"\n")
        body = body.replace(b"ROOT: " + str(stage).encode(), b"ROOT: " + str(ROOT).encode(), 1)
        included = [path.decode().replace("\\", "/") for path in HEADER.findall(body)]
        if len(set(included)) != len(included) or set(included) - lengths.keys():
            raise SystemExit("Unexpected or duplicate Codecat file headers")
        count = re.search(rb"^TOTAL_FILES: (\d+)$", body, re.MULTILINE)
        if not count or int(count[1]) != len(included):
            raise SystemExit("Codecat inventory could not be verified")
        extra = sorted(lengths.keys() - set(included))
        # Codecat's plugins omit domain data, hidden directories and extensionless hooks.
        # Keep its native report intact and label the additional text separately.
        with tempfile.NamedTemporaryFile(dir=ROOT, delete=False) as out:
            temp = Path(out.name)
        try:
            with temp.open("wb") as out:
                out.write(body)
                out.write(f"\n<<<REPOSITORY_TEXT native={len(included)} extra={len(extra)} total={len(lengths)}>>>\n".encode())
                for name in extra:
                    out.write(f'\n<<<EXTRA_FILE path="{name}" bytes="{lengths[name]}">>>\n'.encode())
                    out.write((stage / name).read_bytes())
                    out.write(b"\n<<<END_EXTRA_FILE>>>\n")
            os.replace(temp, OUTPUT)
        finally:
            temp.unlink(missing_ok=True)
    print(f"{OUTPUT}: {len(lengths)} text files ({len(included)} Codecat, {len(extra)} additional)")


if __name__ == "__main__":
    main()
