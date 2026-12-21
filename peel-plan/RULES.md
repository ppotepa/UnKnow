# Rules for every agent of the peel plan

Repository: E:\Git\uknown-lingua, branch `main`, one checkout shared by four agents. Base commit: 7a24083 (see `git show --stat 7a24083`). Design: docs/lingua.md section 22.18. Project rules: AGENTS.md.

1. NOTHING is compiled, tested or run from the game in this phase: no cargo (build, check, test, clippy, run), no gate.ps1, no slot.ps1, no game binary. The owner orders the check later. Python scripts of your own and `rustfmt --edition 2021 --emit stdout --config skip_children=true FILE > /dev/null` (syntax only, it writes nothing) are allowed. Never let rustfmt or cargo fmt write a file.
2. Edit only the files your packet names. `concat.txt` belongs to somebody else. A fault you find in another agent's file goes in your report, not in the file.
3. No git commands that change anything: no add, commit, stash, reset, checkout, restore, rebase, push. Reading (log, diff, show) is fine.
4. Never set UPDATE_GOLDEN, never edit golden/ or a recorded result. Never weaken a test or a threshold to make it pass.
5. Core crates: no floats, no iteration over HashMap/HashSet, no clock, threads, files or network. No external crates.
6. English in code, comments and documents. Files have LF line ends. Keep the style of the file you edit (long lines are normal here).
7. The shell shortens some output; `rtk proxy <command>` gives it raw.
8. Drafts go to C:\Users\ppotepa\AppData\Local\Temp\claude\s\893538905386\scratchpad\agents\<your id>\ .
9. If the packet is wrong somewhere obvious, do the right thing and name the deviation. No questions back.
10. Final report, at most 150 words: files, deviations, what was checked and how, what is left. Say plainly what you did not check.
