import hashlib
import json
import os
import stat
import tempfile
import unittest
import warnings
import zipfile
from pathlib import Path

import archive_batch
import batch_files


class ArchiveBatchTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.source = self.root / "source"
        self.source.mkdir()
        self._make_batch(self.source)

    def tearDown(self):
        self.temp.cleanup()

    @staticmethod
    def _json(path, value):
        path.write_text(json.dumps(value, sort_keys=True, separators=(",", ":")) + "\n", encoding="utf-8")

    @staticmethod
    def _hash(path):
        return hashlib.sha256(path.read_bytes()).hexdigest()

    def _make_batch(self, folder):
        data = folder / "data"
        receipts = folder / "receipts"
        data.mkdir()
        receipts.mkdir()
        params = {"size": 32, "people": 1, "days": 1}
        m = {
            "schema": batch_files.SCHEMA, "status": "complete", "first": 1, "count": 1,
            **params, "jobs": 1, "logs": False, "records": False,
            "exe": "fixture", "exe_sha256": "a" * 64, "trace_sha256": None,
            "record_schema": None, "policy": None, "log_validation_schema": None,
            "verification": {"trace_complete": False, "record_replay": False},
            "started_unix": 1.0, "python": "fixture", "reuse_from": None,
        }
        self._json(folder / "batch.json", m)
        stdout = data / "seed-1.stdout"
        stderr = data / "seed-1.stderr"
        stdout.write_bytes(b"world Vale seed 1 hash 0123456789abcdef\nstate hash fedcba9876543210\n")
        stderr.write_bytes(b"")
        hashes = {p.name: self._hash(p) for p in (stdout, stderr)}
        row = {
            "seed": 1, "command": ["fixture"], "reused": False, "config": params,
            "decisions": None, "world": {"name": "Vale", "hash": "0123456789abcdef"},
            "state_hash": "fedcba9876543210", "failures": [], "elapsed_seconds": 0.1,
            "exe_sha256": "a" * 64, "trace_sha256": None, "log_sha256": None,
            "artifacts_sha256": hashes,
        }
        self._json(receipts / "seed-1.json", row)
        (folder / "summary.jsonl").write_text(json.dumps(row, sort_keys=True, separators=(",", ":")) + "\n", encoding="utf-8")
        marker = {
            "schema": batch_files.SCHEMA, "runs": 1,
            "summary_sha256": batch_files.sha256(folder / "summary.jsonl"),
            "metadata_sha256": batch_files.sha256(folder / "batch.json"),
        }
        self._json(folder / "COMPLETE.json", marker)
        batch_files.audit(folder)

    def _rewrite_zip(self, source, target, transform):
        with zipfile.ZipFile(source, "r") as old, zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as new:
            for info in old.infolist():
                action = transform(info, old.read(info))
                if action is None:
                    continue
                name, data, attrs = action
                if attrs is None:
                    new.writestr(name, data)
                else:
                    zi = zipfile.ZipInfo(name)
                    zi.create_system = 3
                    zi.external_attr = attrs
                    new.writestr(zi, data, compress_type=zipfile.ZIP_DEFLATED)

    def test_roundtrip_preserves_every_audited_byte_and_source(self):
        archive = self.root / "batch.zip"
        restored = self.root / "restored"
        before = {p.relative_to(self.source).as_posix(): p.read_bytes() for p in self.source.rglob("*") if p.is_file()}
        size, count = archive_batch.pack(self.source, archive)
        self.assertEqual(size, archive.stat().st_size)
        self.assertEqual(count, 6)
        self.assertEqual(batch_files.audit(self.source)["count"], 1)
        self.assertEqual(before, {p.relative_to(self.source).as_posix(): p.read_bytes() for p in self.source.rglob("*") if p.is_file()})
        unpacked_size, unpacked_count = archive_batch.unpack(archive, restored)
        self.assertEqual((unpacked_size, unpacked_count), (sum(map(len, before.values())), count))
        self.assertEqual(before, {p.relative_to(restored).as_posix(): p.read_bytes() for p in restored.rglob("*") if p.is_file()})
        self.assertEqual(batch_files.audit(restored), batch_files.audit(self.source))

    def test_pack_rejects_incomplete_source_without_publishing(self):
        (self.source / "data" / "seed-1.stderr").unlink()
        archive = self.root / "bad.zip"
        with self.assertRaises((ValueError, OSError)):
            archive_batch.pack(self.source, archive)
        self.assertFalse(archive.exists())

    def test_pack_rejects_existing_output_and_output_inside_source(self):
        existing = self.root / "exists.zip"
        existing.write_bytes(b"keep")
        with self.assertRaises(ValueError):
            archive_batch.pack(self.source, existing)
        self.assertEqual(existing.read_bytes(), b"keep")
        with self.assertRaises(ValueError):
            archive_batch.pack(self.source, self.source / "inside.zip")

    def test_unpack_rejects_modified_and_incomplete_archives_without_destination(self):
        good = self.root / "good.zip"
        archive_batch.pack(self.source, good)
        cases = []
        changed = self.root / "changed.zip"
        self._rewrite_zip(good, changed, lambda info, data: (info.filename, data + b"x", None) if info.filename == "data/seed-1.stdout" else (info.filename, data, None))
        cases.append(changed)
        missing = self.root / "missing.zip"
        self._rewrite_zip(good, missing, lambda info, data: None if info.filename == "summary.jsonl" else (info.filename, data, None))
        cases.append(missing)
        for i, archive in enumerate(cases):
            dest = self.root / f"failed-{i}"
            with self.assertRaises((ValueError, OSError, zipfile.BadZipFile)):
                archive_batch.unpack(archive, dest)
            self.assertFalse(dest.exists())
        self.assertEqual(list(self.root.glob(".batch-unpack-*")), [])

    def test_unpack_accepts_different_member_order(self):
        good = self.root / "good.zip"
        archive_batch.pack(self.source, good)
        reordered = self.root / "reordered.zip"
        with zipfile.ZipFile(good, "r") as old, zipfile.ZipFile(reordered, "w", zipfile.ZIP_DEFLATED) as new:
            for info in reversed(old.infolist()):
                new.writestr(info.filename, old.read(info))
        dest = self.root / "restored-reordered"
        archive_batch.unpack(reordered, dest)
        self.assertEqual(batch_files.audit(dest), batch_files.audit(self.source))

    def test_unpack_rejects_extra_duplicate_traversal_and_link_members(self):
        good = self.root / "good.zip"
        archive_batch.pack(self.source, good)
        variants = []
        extra = self.root / "extra.zip"
        with zipfile.ZipFile(good) as old, zipfile.ZipFile(extra, "w", zipfile.ZIP_DEFLATED) as new:
            for info in old.infolist():
                new.writestr(info.filename, old.read(info))
            new.writestr("unexpected", b"extra")
        variants.append(extra)

        duplicate = self.root / "duplicate.zip"
        with warnings.catch_warnings():
            warnings.simplefilter("ignore", UserWarning)
            with zipfile.ZipFile(good) as old, zipfile.ZipFile(duplicate, "w", zipfile.ZIP_DEFLATED) as new:
                for info in old.infolist():
                    new.writestr(info.filename, old.read(info))
                new.writestr("batch.json", old.read("batch.json"))
        variants.append(duplicate)

        traversal = self.root / "traversal.zip"
        self._rewrite_zip(good, traversal, lambda info, data: ("../escape", b"x", None) if info.filename == "batch.json" else (info.filename, data, None))
        variants.append(traversal)

        link = self.root / "link.zip"
        self._rewrite_zip(good, link, lambda info, data: (info.filename, data, (stat.S_IFLNK | 0o777) << 16) if info.filename == "batch.json" else (info.filename, data, None))
        variants.append(link)

        for i, archive in enumerate(variants):
            dest = self.root / f"unsafe-{i}"
            with self.assertRaises((ValueError, OSError, zipfile.BadZipFile)):
                archive_batch.unpack(archive, dest)
            self.assertFalse(dest.exists())

    def test_unpack_refuses_existing_destination_without_changing_it(self):
        archive = self.root / "batch.zip"
        archive_batch.pack(self.source, archive)
        dest = self.root / "existing"
        dest.mkdir()
        marker = dest / "keep.txt"
        marker.write_text("keep", encoding="utf-8")
        with self.assertRaises(ValueError):
            archive_batch.unpack(archive, dest)
        self.assertEqual(marker.read_text(encoding="utf-8"), "keep")


if __name__ == "__main__":
    unittest.main()
