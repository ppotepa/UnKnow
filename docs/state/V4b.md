# V4b: the long tests of app-headless (2026-12-25)

- The G7 tests make each arm once per test binary (key: the whole Spec) and run the arms they will read at once, at most six (`dialogs/g7_tests.rs`, `together`). Assertions and printed rows keep their order.
- Save, verify, ladder and pairs tests play independent runs at once (`golden::par`, scoped threads); threads give back plain data. A visitor scene and a speech record that two tests read are made once.
- The window test of the pairs now writes the first day alone, the only day its assertions read.
- The two slow speech-log tests share one six-day run of town 201.
- Tested by the same test names; state hashes and G7 rows are unchanged. The 20-seed G7 test took 1325 s of wall time on six threads of a loaded machine.
- On an exFAT TEMP four publishing tests fail (no hard links), before and after alike.
- Left: the organic dialog test and the typed-line test were already parallel and are unchanged; a full-profile G7 arm still costs about 50 processor seconds.
