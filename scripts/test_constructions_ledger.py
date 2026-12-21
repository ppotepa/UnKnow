"""Tests of `ledger --out PATH` (ID B03F, lingua-graph R3): one row per construction, from inventory, with the optional
none-rows and dialogue-tags files beside the output. Fixture tests write only into a temporary folder outside the tree;
RealTree reads the checkout and writes its ledger to a temporary folder.
"""
import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from constructions_testkit import REPO, RECIPE_BLOCK, WriteCase, run  # noqa: E402

COLUMNS = ["id", "source_path", "line", "means_tag", "recipe", "direction", "handler_anchors", "none_class",
           "dialogue_class", "static_status", "runtime_status", "next_action"]
LEDGER = "ledger.tsv"


def table(path):
    """The rows of a ledger file as lists of cells, the header first."""
    return [line.split("\t") for line in path.read_text(encoding="utf-8").split("\n") if line]


class LedgerOnTheCheckout(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.folder = Path(self._tmp.name) / "lingua-graph"
        self.folder.mkdir()

    def tearDown(self):
        self._tmp.cleanup()

    def test_the_ledger_has_one_row_per_construction_in_the_order_of_inventory(self):
        out_path = self.folder / LEDGER
        code, out = run(REPO, "ledger", "--out", str(out_path))
        self.assertEqual(out["command"], "ledger")
        self.assertTrue(out["written"], out)
        self.assertEqual(out["rows"], 272)
        self.assertEqual((code, out["problems"]), (0, []), out["problems"])
        inventory = run(REPO, "inventory")[1]["constructions"]
        rows = table(out_path)
        self.assertEqual([r[0] for r in rows[1:]], [c["id"] for c in inventory])
        self.assertEqual(len(rows) - 1, 272)

    def test_the_header_names_the_twelve_columns_and_every_row_has_twelve_cells(self):
        out_path = self.folder / LEDGER
        run(REPO, "ledger", "--out", str(out_path))
        rows = table(out_path)
        self.assertEqual(rows[0], COLUMNS)
        self.assertTrue(all(len(r) == 12 for r in rows), {len(r) for r in rows})

    def test_every_row_is_static_and_unmeasured_and_the_recipe_cell_is_true_or_false(self):
        out_path = self.folder / LEDGER
        run(REPO, "ledger", "--out", str(out_path))
        rows = [dict(zip(COLUMNS, r)) for r in table(out_path)[1:]]
        self.assertTrue(all(r["static_status"] == "STATIC" and r["runtime_status"] == "UNMEASURED" for r in rows))
        self.assertTrue(all(r["recipe"] in ("true", "false") for r in rows))
        there = next(r for r in rows if r["id"] == "en/grammar:there-is")
        self.assertEqual((there["recipe"], there["handler_anchors"]), ("true", "UNKNOWN"))

    def test_regenerating_the_ledger_gives_the_same_bytes(self):
        first, second = self.folder / "a.tsv", self.folder / "b.tsv"
        run(REPO, "ledger", "--out", str(first))
        run(REPO, "ledger", "--out", str(second))
        self.assertEqual(first.read_bytes(), second.read_bytes())


class LedgerOnFixtures(WriteCase):
    def setUp(self):
        super().setUp()
        self._out = tempfile.TemporaryDirectory()
        self.folder = Path(self._out.name) / "lingua-graph"
        self.folder.mkdir()
        self.out_path = self.folder / LEDGER

    def tearDown(self):
        self._out.cleanup()
        super().tearDown()

    def ledger(self):
        return run(self.root, "ledger", "--out", str(self.out_path))

    def rows(self):
        return {r[0]: dict(zip(COLUMNS, r)) for r in table(self.out_path)[1:]}

    def test_the_ledger_writes_only_its_output_file(self):
        before = self.snapshot()
        self.ledger()
        self.assertEqual(self.changed(before), [], "the tree is not changed by ledger")
        self.assertTrue(self.out_path.is_file())

    def test_a_recipe_construction_is_true_and_a_means_construction_is_false_with_its_next_step(self):
        self.append_construction(RECIPE_BLOCK + "  example I have bread.\n")
        self.append_construction("\nconstruction told-news\n  seq PRON:S END\n  means told-news\n  example I told.\n")
        self.ledger()
        rows = self.rows()
        self.assertEqual((rows["en/grammar:recipe-one"]["recipe"], rows["en/grammar:recipe-one"]["means_tag"]), ("true", ""))
        self.assertEqual(rows["en/grammar:recipe-one"]["next_action"], "run the runtime check")
        self.assertEqual((rows["en/grammar:told-news"]["recipe"], rows["en/grammar:told-news"]["means_tag"]), ("false", "told-news"))
        self.assertIn("write a meaning recipe", rows["en/grammar:told-news"]["next_action"])

    def test_none_class_comes_from_the_none_rows_file_beside_the_ledger(self):
        (self.folder / "none-rows.tsv").write_text("id\tline\tclass\tmeaning today\taction taken\n"
                                                   "i-see\t13\tintentional-none\tnowhere\tkept\n", encoding="utf-8")
        code, out = self.ledger()
        self.assertTrue(out["none_rows_read"], out)
        row = self.rows()["en/grammar:i-see"]
        self.assertEqual(row["none_class"], "intentional-none")
        self.assertNotIn("classify the means none row", row["next_action"])

    def test_a_means_none_construction_without_a_row_is_told_to_be_classified(self):
        code, out = self.ledger()
        self.assertFalse(out["none_rows_read"])
        self.assertEqual(self.rows()["en/grammar:i-see"]["none_class"], "")
        self.assertIn("classify the means none row", self.rows()["en/grammar:i-see"]["next_action"])

    def test_dialogue_class_comes_from_the_dialogue_tags_file_by_its_header(self):
        self.append_construction("\nconstruction priced\n  seq PRON:S END\n  means price\n  example It costs bread.\n")
        (self.folder / "dialogue-tags.tsv").write_text("means_tag\tclass\nprice\tmessage\n", encoding="utf-8")
        code, out = self.ledger()
        self.assertTrue(out["dialogue_tags_read"], out)
        self.assertEqual(self.rows()["en/grammar:priced"]["dialogue_class"], "message")

    def test_a_dialogue_tags_file_without_a_class_column_is_reported_and_the_rows_are_still_written(self):
        (self.folder / "dialogue-tags.tsv").write_text("tag\tnote\nprice\tx\n", encoding="utf-8")
        code, out = self.ledger()
        self.assertEqual(code, 1)
        self.assertEqual([p["kind"] for p in out["problems"]], ["dialogue_tags"], out)
        self.assertTrue(out["written"])
        self.assertEqual(self.rows()["en/grammar:i-see"]["dialogue_class"], "")

    def test_a_block_that_keeps_both_means_and_a_recipe_is_written_with_no_problem_and_a_run_next_step(self):
        self.append_construction("\nconstruction both-told\n  seq PRON:S END\n  means told-news\n  meaning Assert Have\n"
                                 "  fixed agent = unknown\n  example I have it.\n")
        code, out = self.ledger()
        self.assertEqual((code, out["problems"]), (0, []), out)
        self.assertTrue(out["written"])
        self.assertEqual(self.rows()["en/grammar:both-told"]["next_action"], "run the runtime check")

    def test_the_out_argument_is_required(self):
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as caught:
            run(self.root, "ledger")
        self.assertEqual(caught.exception.code, 2)

    def test_an_out_path_in_a_missing_folder_is_a_tool_error_and_nothing_is_written(self):
        code, out = run(self.root, "ledger", "--out", str(self.folder / "missing" / LEDGER))
        self.assertEqual(code, 2)
        self.assertIn("error", out)
        self.assertFalse((self.folder / "missing").exists())


if __name__ == "__main__":
    unittest.main()
