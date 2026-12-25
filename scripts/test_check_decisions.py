"""check_decisions.py on small texts. Run with python -I -B scripts/test_check_decisions.py."""

import contextlib
import io
from pathlib import Path
import runpy
import tempfile
import unittest

api = runpy.run_path(str(Path(__file__).with_name("check_decisions.py")))

CLEAN = """# Foundation
## 3. Rules in force
| 7 | a row of another section |
## 4. Decisions
| # | Decision |
|---|---|
| 7 | one thing |
| 8 | another thing |
## 5. Open questions
| 8 | a row of another section |
"""


class Decisions(unittest.TestCase):
    def test_a_number_in_two_rows_of_section_4_is_found(self):
        text = CLEAN.replace("| 8 | another thing |", "| 8 | another thing |\n| 7 | a third thing |\n|  8| a fourth |")
        self.assertEqual(api["duplicates"](text), [7, 8])

    def test_a_clean_text_passes_and_other_sections_do_not_count(self):
        self.assertEqual(api["duplicates"](CLEAN), [])

    def test_the_program_exits_1_on_a_duplicate_0_without_and_2_without_the_section(self):
        quiet = io.StringIO()
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(quiet), contextlib.redirect_stderr(quiet):
            path = Path(folder) / "FOUNDATION.md"
            path.write_text(CLEAN, encoding="utf-8")
            self.assertEqual(api["main"]([str(path)]), 0)
            path.write_text(CLEAN + "## 4. Decisions\n| 7 | again |\n| 7 | and again |\n", encoding="utf-8")
            self.assertEqual(api["main"]([str(path)]), 1)
            path.write_text("# nothing\n", encoding="utf-8")
            self.assertEqual(api["main"]([str(path)]), 2)
            self.assertEqual(api["main"]([str(Path(folder) / "absent.md")]), 2)


if __name__ == "__main__":
    unittest.main()
