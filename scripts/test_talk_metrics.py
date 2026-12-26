import csv
import hashlib
import json
from pathlib import Path
import tempfile
import unittest

import talk_metrics as metrics


class QualityEvidence(unittest.TestCase):
    def setUp(self):
        self.rows = [
            dict(case="a", turn=1, player="What happened?", response="Ada gave her a loaf."),
            dict(case="a", turn=2, player="Anything else?", response="Ada shared some bread with her."),
            dict(case="a", turn=3, player="And then?", response="Ada shared some bread with her."),
        ]
        self.evidence = {"rubric": metrics.QUALITY_VERSION, "turns": [
            {"case": "a", "turn": row["turn"], "turn_sha256": metrics.quality_line_hash(row),
             "fact_id": "witnessed-7", "read": "read",
             "initiative_opportunity": True, "initiative_delivered": False,
             "grades": {"naturalness": "pass" if row["turn"] == 1 else "fail"}}
            for row in self.rows[:2]
        ]}

    def test_quality_denominator_fixture(self):
        report = metrics.quality_denominators(self.rows, self.evidence)
        counts = report["counts"]
        self.assertEqual((counts["conversations"], counts["turns"]), (1, 3))
        self.assertEqual((counts["paired_meaning"], counts["repeated_meaning"]), (1, 1))
        self.assertEqual((counts["paired_wording"], counts["repeated_wording"]), (2, 1))
        self.assertEqual((counts["initiative_opportunities"], counts["initiative_delivered"],
                          counts["initiative_opportunity_unknown"]), (2, 0, 1))
        self.assertEqual(counts["missing_read_traces"], 1)
        self.assertEqual(report["grades"]["repair"]["unmeasured"], 3)
        self.assertEqual(report["grades"]["naturalness"], {
            "pass": 1, "fail": 1, "unmeasured": 1, "not-applicable": 0
        })

    def test_quality_denominator_rejects_wrong_or_duplicate_rows(self):
        with self.assertRaisesRegex(ValueError, "duplicate played"):
            metrics.quality_denominators(self.rows + self.rows, self.evidence)
        changed = [dict(self.rows[0], response="She did nothing.")] + self.rows[1:]
        with self.assertRaisesRegex(ValueError, "different transcript"):
            metrics.quality_denominators(changed, self.evidence)

    def test_quality_denominator_binds_conversation_table(self):
        with tempfile.TemporaryDirectory() as where:
            target = Path(where) / "turns.tsv"
            with target.open("w", encoding="utf-8", newline="") as out:
                writer = csv.DictWriter(out, metrics.NEEDED, delimiter="\t")
                writer.writeheader()
                for row in self.rows:
                    writer.writerow(dict(row, issue="", chosen="", decision=""))
            self.evidence["table_sha256"] = hashlib.sha256(target.read_bytes()).hexdigest()
            sidecar = target.with_suffix(".json")
            sidecar.write_text(json.dumps(self.evidence), encoding="utf-8")
            self.assertEqual(metrics.quality_report(target, sidecar)["counts"]["turns"], 3)
            target.write_bytes(target.read_bytes() + b"\n")
            with self.assertRaisesRegex(ValueError, "another transcript"):
                metrics.quality_report(target, sidecar)


if __name__ == "__main__":
    unittest.main()

