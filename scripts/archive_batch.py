#!/usr/bin/env python3
"""Pack or restore an audited UKNOWN v2 batch using a verified standard ZIP."""

import argparse
import hashlib
import json
import os
import re
import shutil
import stat
import sys
import tempfile
import zipfile
from pathlib import Path, PurePosixPath

import batch_files

CHUNK = 1024 * 1024
MAX_METADATA = 16 * 1024 * 1024
ROOT_FILES = ("batch.json", "COMPLETE.json", "summary.jsonl")
SEED_FILE = re.compile(r"(?:receipts/seed-(0|[1-9][0-9]*)\.json|data/seed-(0|[1-9][0-9]*)\.(stdout|stderr|log|choices|trace|verify))\Z")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def regular_file(path):
    return batch_files.regular(Path(path))


def regular_dir(path):
    return batch_files.regular(Path(path), directory=True)


def ensure_parent(path):
    parent = Path(path).absolute().parent
    require(parent.exists(), "destination parent does not exist")
    regular_dir(parent)
    return parent.resolve()


def archive_names(metadata):
    names = list(ROOT_FILES)
    first = metadata['first']
    stop = first + metadata['count']
    for seed in range(first, stop):
        names.append(f"receipts/seed-{seed}.json")
    for seed in range(first, stop):
        for ext in batch_files.artifacts(metadata):
            names.append(f"data/seed-{seed}.{ext}")
    return names


def stream_sha256(source, sink=None):
    digest = hashlib.sha256()
    size = 0
    while True:
        chunk = source.read(CHUNK)
        if not chunk:
            break
        digest.update(chunk)
        size += len(chunk)
        if sink is not None:
            sink.write(chunk)
    return digest.hexdigest(), size


def _zip_file_ok(info):
    name = info.filename
    require(name and "\\" not in name and "\x00" not in name and ":" not in name,
            f"unsafe ZIP member name: {name!r}")
    p = PurePosixPath(name)
    require(not p.is_absolute() and all(part not in ("", ".", "..") for part in p.parts),
            f"unsafe ZIP member path: {name!r}")
    require(not info.is_dir(), f"directory entries are not allowed: {name}")
    require(not (info.flag_bits & 1), f"encrypted ZIP member: {name}")
    require(info.compress_type in (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED),
            f"unsupported ZIP compression: {name}")
    mode = (info.external_attr >> 16) & 0xFFFF
    kind = stat.S_IFMT(mode)
    require(kind in (0, stat.S_IFREG), f"non-regular ZIP member: {name}")
    require(name in ROOT_FILES or SEED_FILE.fullmatch(name) is not None,
            f"unexpected ZIP member name: {name}")


def _temp_file(parent):
    fd, name = tempfile.mkstemp(prefix=".batch-archive-", suffix=".partial", dir=str(parent))
    os.close(fd)
    return Path(name)


def pack(source, destination):
    source_arg = Path(source)
    regular_dir(source_arg)
    source = source_arg.resolve()
    dest_arg = Path(destination).absolute()
    parent = ensure_parent(dest_arg)
    dest = parent / dest_arg.name
    require(not os.path.lexists(str(dest)), f"destination already exists: {dest}")
    require(dest != source and source not in dest.parents,
            "archive destination must be outside the source batch")

    metadata = batch_files.audit(source)
    names = archive_names(metadata)
    paths = {name: source.joinpath(*name.split("/")) for name in names}
    before = {name: batch_files.sha256(path) for name, path in paths.items()}
    temp = _temp_file(parent)
    fallback_created = False
    try:
        with zipfile.ZipFile(temp, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6, allowZip64=True) as archive:
            for name in names:
                regular_file(paths[name])
                archive.write(paths[name], arcname=name, compress_type=zipfile.ZIP_DEFLATED, compresslevel=6)

        # Re-audit and compare every stored member with the source after packing.
        if batch_files.audit(source) != metadata:
            raise ValueError("source batch changed while packing")
        with zipfile.ZipFile(temp, "r") as archive:
            infos = archive.infolist()
            actual_names = [info.filename for info in infos]
            require(len(actual_names) == len(set(actual_names)), "duplicate ZIP member")
            require(actual_names == names, "archive member list is incomplete or reordered")
            for info in infos:
                _zip_file_ok(info)
                with archive.open(info, "r") as packed, paths[info.filename].open("rb") as original:
                    packed_hash, packed_size = stream_sha256(packed)
                    source_hash, source_size = stream_sha256(original)
                require(packed_size == source_size and packed_hash == source_hash == before[info.filename],
                        f"packed file differs from source: {info.filename}")

        # Publish only the already verified file, without replacing an existing path.
        try:
            os.link(str(temp), str(dest))
        except FileExistsError:
            raise ValueError(f"destination already exists: {dest}")
        except OSError:
            # Some filesystems disallow hard links. Exclusive creation still prevents overwrite.
            try:
                with temp.open("rb") as src, dest.open("xb") as out:
                    fallback_created = True
                    shutil.copyfileobj(src, out, length=CHUNK)
                    out.flush()
                    os.fsync(out.fileno())
            except Exception:
                if fallback_created:
                    try:
                        dest.unlink()
                    except OSError:
                        pass
                raise
        size = dest.stat().st_size
        print(f"{dest}: {size} bytes, {len(names)} files")
        return size, len(names)
    finally:
        try:
            temp.unlink()
        except FileNotFoundError:
            pass


def _zip_infos(archive):
    infos = archive.infolist()
    names = []
    for info in infos:
        _zip_file_ok(info)
        names.append(info.filename)
    require(len(names) == len(set(names)), "duplicate ZIP member")
    require("batch.json" in names, "archive is missing batch.json")
    return infos, names


def _read_small(archive, info):
    require(info.file_size <= MAX_METADATA, "batch metadata is too large")
    with archive.open(info, "r") as stream:
        data = stream.read(MAX_METADATA + 1)
        require(len(data) <= MAX_METADATA and len(data) == info.file_size, "invalid batch metadata size")
        return data


def _expected_target(stage, name):
    if name in ROOT_FILES:
        return stage / name
    match = SEED_FILE.fullmatch(name)
    require(match is not None, f"unexpected archive path: {name}")
    directory, leaf = name.split("/", 1)
    return stage / directory / leaf


def _write_member(archive, info, target):
    target.parent.mkdir(exist_ok=True)
    total = 0
    with archive.open(info, "r") as src, target.open("xb") as out:
        while True:
            chunk = src.read(CHUNK)
            if not chunk:
                break
            total += len(chunk)
            require(total <= info.file_size, f"ZIP member exceeded declared size: {info.filename}")
            out.write(chunk)
        require(total == info.file_size, f"ZIP member size mismatch: {info.filename}")
        out.flush()
        os.fsync(out.fileno())
    return total


def _cleanup_stage(stage, parent):
    if stage is None:
        return
    try:
        resolved = stage.resolve()
        if resolved.parent == parent.resolve() and resolved.name.startswith(".batch-unpack-"):
            shutil.rmtree(resolved)
    except OSError:
        pass


def unpack(archive_path, destination):
    archive_arg = Path(archive_path)
    regular_file(archive_arg)
    archive_path = archive_arg.resolve()
    dest_arg = Path(destination).absolute()
    parent = ensure_parent(dest_arg)
    destination = parent / dest_arg.name
    require(not os.path.lexists(str(destination)), f"destination already exists: {destination}")
    require(destination != archive_path, "unpack destination cannot be the archive file")

    stage = Path(tempfile.mkdtemp(prefix=".batch-unpack-", dir=str(parent)))
    try:
        with zipfile.ZipFile(archive_path, "r") as archive:
            infos, names = _zip_infos(archive)
            info_by_name = {info.filename: info for info in infos}
            batch_data = _read_small(archive, info_by_name["batch.json"])
            (stage / "batch.json").write_bytes(batch_data)
            metadata = batch_files.metadata(stage)
            expected_count = len(ROOT_FILES) + metadata["count"] * (1 + len(batch_files.artifacts(metadata)))
            require(len(names) == expected_count, "archive member count differs from v2 batch schema")
            expected = archive_names(metadata)
            require(set(names) == set(expected), "archive files differ from v2 batch schema")

            (stage / "data").mkdir()
            (stage / "receipts").mkdir()
            total_size = len(batch_data)
            for name in expected:
                if name == "batch.json":
                    continue
                target = _expected_target(stage, name)
                total_size += _write_member(archive, info_by_name[name], target)

        batch_files.audit(stage)
        require(not os.path.lexists(str(destination)), f"destination already exists: {destination}")
        os.rename(str(stage), str(destination))
        stage = None
        print(f"{destination}: {total_size} bytes, {len(expected)} files")
        return total_size, len(expected)
    finally:
        _cleanup_stage(stage, parent)


def main(argv=None):
    parser = argparse.ArgumentParser(description="Archive or restore a completed UKNOWN batch.")
    commands = parser.add_subparsers(dest="command", required=True)
    pack_parser = commands.add_parser("pack", help="audit and pack a v2 batch")
    pack_parser.add_argument("source", type=Path)
    pack_parser.add_argument("archive", type=Path)
    unpack_parser = commands.add_parser("unpack", help="verify and restore a ZIP into a new directory")
    unpack_parser.add_argument("archive", type=Path)
    unpack_parser.add_argument("destination", type=Path)
    args = parser.parse_args(argv)
    try:
        if args.command == "pack":
            pack(args.source, args.archive)
        else:
            unpack(args.archive, args.destination)
        return 0
    except (OSError, ValueError, TypeError, KeyError, zipfile.BadZipFile, json.JSONDecodeError) as error:
        print(f"archive rejected: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
