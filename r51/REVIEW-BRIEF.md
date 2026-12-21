# R5.1 static review brief (round 7). READ-ONLY on the repo. You write only r51\reviews\<id>.md (<=150 words + findings list).
Range: `git diff 5e9d2178..HEAD` is R5+R5.1; R5.1 only is `git diff 47a7e172..HEAD` (commits 9d9ca0ce, 34cbd082, 7bf81834, d930da39, b56a0338, aceeee20). Per lane: `git log --stat 47a7e172..HEAD -- <paths>`.
Check for each new/changed test and fix in the lane you review:
1. Vacuous or wrong: selects zero items, asserts a string where a typed field exists, passes on old code (can you show the old code would also pass?), compares an arm with itself, forces a masked seed.
2. Rule breaks: string matching/contains/word lists in town; floats, hash-map iteration, clock, threads in core crates; new #[ignore]; deleted/weakened tests; file >600 lines; changed goldens/recorded values; docs written by a worker.
3. Compile risk (we cannot compile): missing imports, wrong paths/names/signatures, moved symbols, unresolved mod lines, type mismatches, borrow errors. Verify each referenced symbol exists with CodeGraph/Read. This is the most valuable check.
4. Control honesty: a report claiming an O-control is served must have a test that really discriminates it.
Output per finding: file:line, severity (COMPILE / WRONG / WEAK / STYLE), one-line fix. Do not fix anything. Final reply 3 lines.
