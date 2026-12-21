"""Synthetic tests of tools/gates.py, tools/intake.py, tools/make_run.py. All data generated here; nothing is a result of the audit.
python -I -B test_gates.py   (temp dir on F: as required by the build-output rule)"""
import hashlib, json, os, shutil, subprocess, sys, tempfile, unittest
from pathlib import Path
HERE = Path(__file__).resolve().parent; S4 = HERE.parent; EVID = S4.parents[1]
sys.path.insert(0, str(S4 / "tools"))
import gates, intake, make_run, resultlib as R
TMP = Path("F:/Build/uknown-lingua/audit-v2/tmp/S4"); TMP.mkdir(parents=True, exist_ok=True)
BIN = "a" * 64

def sha(b): return hashlib.sha256(b).hexdigest()

class Tree:
    def __init__(self):
        self.root = Path(tempfile.mkdtemp(dir=TMP, prefix="gt-"))
        (self.root / "manifest").mkdir(); (self.root / "kit").mkdir()
        shutil.copy(EVID / "manifest" / "criteria.json", self.root / "manifest")
        shutil.copy(EVID / "kit" / "cases.json", self.root / "kit")
        self.rows = {}
    def trace(self, ident, ok_steps=True, profile="full"):
        rel = "lanes/S3/traces/%s.json" % ident
        p = self.root / rel; p.parent.mkdir(parents=True, exist_ok=True)
        step = dict(input="x", before="d1", after="d2", decision="reply", evidence="t#1", verdict="PASS" if ok_steps else "UNVERIFIED")
        b = json.dumps(dict(id=ident, build=BIN, profile=profile, steps=[step])).encode(); p.write_bytes(b)
        return rel, sha(b)
    def add(self, lane, ident, status="PASS", cause=None, seed=1, profile="full", reason="read chosen graph and deeds none in the trace", critical=0, trace=True, **extra):
        r = dict(id=ident, profile=profile, seed=seed, binary=BIN, status=status, cause=cause, reason=reason, provenance="reproduced", critical_errors=critical)
        if trace:
            r["trace"], r["sha256"] = self.trace(ident, profile=profile)
        r.update(extra); self.rows.setdefault(lane, []).append(r)
    def write(self):
        for lane, rows in self.rows.items():
            d = self.root / "lanes" / lane / "results"; d.mkdir(parents=True, exist_ok=True)
            (d / "n.jsonl").write_text("\n".join(json.dumps(r) for r in rows) + "\n", encoding="utf-8")
        return self.root
    def done(self): shutil.rmtree(self.root, ignore_errors=True)

G3_KIT = [c["id"] for c in json.loads((EVID / "kit" / "cases.json").read_text(encoding="utf-8"))]

class T(unittest.TestCase):
    def ev(self, tree, **kw):
        root = tree.write()
        try: return gates.evaluate(root, kw.get("profile", "full"), kw.get("weights"), kw.get("plan", []), True)
        finally: tree.done()
    def test_all_pass_small_gate(self):
        t = Tree()
        for i in ("EXT-1", "EXT-2", "EXT-3", "EXT-4", "EXT-5", "EXT-6"): t.add("S1", i)
        o = self.ev(t); g = o["gates"]["G4"]
        self.assertEqual((g["planned"], g["PASS"]), (7, 6))   # T23 is planned in G4 and has no record
        self.assertEqual(g["status"], "PARTIAL")              # one planned id (T23) unmeasured: incomplete, not PASS
        self.assertEqual(g["lower_bound_pct"], round(100 * 6 / 7, 2))
    def test_invalid_pass_is_refused(self):
        t = Tree(); t.add("S1", "EXT-1", reason="exit 0"); t.add("S1", "EXT-2", trace=False); t.add("S1", "EXT-3")
        t.add("S1", "EXT-4", provenance="historical")
        o = self.ev(t); g = o["gates"]["G4"]
        self.assertEqual(g["PASS"], 1)                        # only EXT-3 stands
        self.assertEqual(g["downgraded_pass_records"], 3); self.assertNotEqual(g["status"], "PASS")
        self.assertEqual(len(o["intake_downgraded"]), 3)
    def test_sha_mismatch_refused(self):
        t = Tree(); t.add("S1", "EXT-1")
        t.rows["S1"][0]["sha256"] = "0" * 64
        o = self.ev(t); self.assertEqual(o["gates"]["G4"]["PASS"], 0)
    def test_fail_and_critical_errors(self):
        t = Tree(); t.add("S1", "EXT-1", status="FAIL", cause="engine", trace=False, reason="wrong first move")
        t.add("S1", "EXT-2", critical=1, critical_tags=["tense"])
        o = self.ev(t); g = o["gates"]["G4"]
        self.assertEqual(g["status"], "FAIL"); self.assertEqual(g["FAIL_judged"], 1)
        self.assertEqual(g["PASS"], 0)                        # a PASS with critical_errors 1 is not accepted
    def test_ten_percent_guard_and_causes(self):
        t = Tree()
        for i in G3_KIT[:50]: t.add("S2", i)
        for i in G3_KIT[50:]: pass
        o = self.ev(t, profile="full"); g = o["gates"]["G3"]
        self.assertGreater(g["excluded"]["no_record"], 0)
        self.assertNotEqual(g["status"], "PASS")
        t = Tree()
        for n, i in enumerate(G3_KIT):
            if n % 3 == 0: t.add("S2", i, status="UNVERIFIED", cause="kit-stale", trace=False, reason="kit expects oven")
            else: t.add("S2", i)
        o = self.ev(t); g = o["gates"]["G3"]
        self.assertEqual(g["status"], "PARTIAL"); self.assertTrue(any("10%" in n for n in g["notes"]))
        self.assertEqual(g["causes"].get("kit-stale", 0), g["excluded"]["kit_stale"])
        self.assertGreater(g["second_figure_pct"] or 0, 0)
    def test_seed_worst_wins(self):
        t = Tree(); t.add("S1", "EXT-1", seed=1); t.add("S1", "EXT-1", seed=2, status="FAIL", cause="engine", trace=False, reason="differs on seed 2")
        o = self.ev(t); g = o["gates"]["G4"]
        self.assertEqual(g["FAIL_judged"], 1); self.assertEqual(g["PASS"], 0)
    def test_profile_filter(self):
        t = Tree(); t.add("S1", "EXT-1", profile="dev-talk")
        o = self.ev(t, profile="full"); self.assertEqual(o["gates"]["G4"]["PASS"], 0)
    def test_family_means(self):
        t = Tree()
        for k in range(10): t.add("S2", "HW%02d" % (k + 1), family="Exchange")
        for k in range(10): t.add("S2", "HB%02d" % (k + 1), family="Care", status="FAIL" if k < 5 else "PASS", cause="engine" if k < 5 else None, trace=k >= 5, **({} if k >= 5 else {"reason": "wrong role"}))
        o = self.ev(t, weights={"Exchange": 0.8, "Care": 0.2}); g = o["gates"]["G3"]
        self.assertEqual(g["families"]["Exchange"]["rate"], 100.0); self.assertEqual(g["families"]["Care"]["rate"], 50.0)
        self.assertEqual(g["family_mean_unweighted_pct"], 75.0); self.assertEqual(g["family_mean_traffic_weighted_pct"], 90.0)
    def test_g3_heldout_numbers(self):
        t = Tree()
        for k in range(20): t.add("S2", "HW%02d" % (k + 1), family="Exchange", set="heldout")
        o = self.ev(t); g = o["gates"]["G3"]
        self.assertEqual(g["status"], "PARTIAL")      # held-out all PASS but the 65 other planned ids have no record: guard
        t = Tree()
        for k in range(20): t.add("S2", "HW%02d" % (k + 1), family="Exchange", set="heldout", status="FAIL" if k < 3 else "PASS", cause="engine" if k < 3 else None, trace=k >= 3, **({} if k >= 3 else {"reason": "wrong role"}))
        o = self.ev(t); self.assertEqual(o["gates"]["G3"]["status"], "FAIL")   # 17/20 = 85% < 95%
    def test_g4_count_rule(self):
        t = Tree()
        for n in range(1, 7): t.add("S1", "EXT-%d" % n); t.add("S1", "EXT-%d-revert" % n)
        t.add("S1", "T23")
        o = self.ev(t); g = o["gates"]["G4"]; self.assertEqual(g["status"], "PASS", g["notes"])
        t = Tree()
        for n in range(1, 7): t.add("S1", "EXT-%d" % n)
        t.add("S1", "T23"); o = self.ev(t); self.assertEqual(o["gates"]["G4"]["status"], "PARTIAL")   # reverts missing
        t = Tree()
        for n in range(1, 7): t.add("S1", "EXT-%d" % n, **({"status": "FAIL", "cause": "engine", "trace": False, "reason": "rebuild failed"} if n == 3 else {})); t.add("S1", "EXT-%d-revert" % n)
        t.add("S1", "T23"); self.assertEqual(self.ev(t)["gates"]["G4"]["status"], "FAIL")
    def test_g6_g7_count_rules(self):
        t = Tree()
        for n, s_ in enumerate(("pay-or-not", "lend", "refuse")): t.add("S3", "MIND-%d" % n, situation=s_)
        t.add("S3", "T19")
        self.assertEqual(self.ev(t)["gates"]["G6"]["status"], "PASS")
        t = Tree(); t.add("S3", "MIND-1", situation="a"); t.add("S3", "MIND-2", situation="a"); t.add("S3", "MIND-3", situation="b"); t.add("S3", "T19")
        self.assertEqual(self.ev(t)["gates"]["G6"]["status"], "FAIL")      # all measured, only 2 distinct situations
        t = Tree(); t.add("S3", "OV-1", situation="food", causal=True, effect_and_return=True); t.add("S3", "OV-2", situation="stores", causal=True)
        t.add("S3", "OV-N1", negative_control=True); o = self.ev(t); self.assertEqual(o["gates"]["G7"]["status"], "PASS", o["gates"]["G7"]["notes"])
        t = Tree(); t.add("S3", "OV-1", situation="food", causal=True); t.add("S3", "OV-2", situation="stores", causal=True); t.add("S3", "OV-N1", negative_control=True)
        self.assertEqual(self.ev(t)["gates"]["G7"]["status"], "FAIL")     # no effect-and-return path
    def test_no_data_unverified(self):
        o = self.ev(Tree()); self.assertEqual(o["gates"]["G6"]["status"], "UNVERIFIED")
    def test_markdown_written(self):
        t = Tree(); t.add("S1", "EXT-1"); o = self.ev(t); md = gates.markdown(o)
        self.assertIn("| G4", md); self.assertIn("PASS records refused", gates.markdown(dict(o, intake_downgraded=[("x", "i", ["p"])])))
    def test_intake_lists_missing_fields(self):
        t = Tree(); t.add("S1", "EXT-1"); t.add("S1", "EXT-2", trace=False, status="UNVERIFIED", cause="harness")
        bad = dict(id="EXT-3", profile="full", seed=1, status="PASS", cause=None, provenance=None, reason="", binary="zz", critical_errors=0)
        t.rows["S1"].append(bad)
        root = t.write()
        try:
            recs, _ = R.load_all(root / "lanes")
            p = R.problems([r for r in recs if r["id"] == "EXT-3"][0], root, True)
        finally: t.done()
        for code in ("missing:reason", "missing:provenance", "binary-not-sha256", "missing:trace", "missing-or-bad:sha256"): self.assertIn(code, p)
    def test_make_run_and_evidence_py(self):
        t = Tree()
        for i in G3_KIT[:5] + ["T01"]: t.add("S2", i)
        t.add("S2", G3_KIT[5], trace=False)  # PASS without a trace: refused
        t.add("S2", G3_KIT[6], status="UNVERIFIED", cause="no-observable", trace=False, reason="no output")
        root = t.write()
        try:
            make_run.main(["--evid", str(root), "--binary-sha256", BIN, "--profile", "full", "--seed", "1", "--ext-ids", "EXT-1"])
            d = root / "runs" / BIN[:12] / "full" / "1"
            rows = {r["id"]: r for r in json.loads((d / "results.json").read_text())}
            self.assertEqual(rows[G3_KIT[0]]["status"], "PASS"); self.assertEqual(rows[G3_KIT[5]]["status"], "UNVERIFIED")
            self.assertEqual(len(rows), 60 + 24 + 1)
            ev = EVID / "kit" / "evidence.py"
            code = "import sys,runpy;sys.path.insert(0,r'%s');sys.argv=['evidence.py',r'%s'];runpy.run_path(r'%s',run_name='__main__')" % (EVID / "kit", d, ev)
            # evidence.py reads cases.json next to itself (the real kit); the plan has the 60 ids + T ids
            p = subprocess.run([sys.executable, "-I", "-B", "-c", code], capture_output=True, text=True)
            self.assertIn("Evidence envelope only", p.stdout, p.stderr[-400:])
            self.assertIn("'PASS': 6", p.stdout)
            self.assertEqual(p.returncode, 1)   # not every id is PASS: the exit code is not a verdict
        finally: t.done()

if __name__ == "__main__":
    unittest.main(verbosity=2)
