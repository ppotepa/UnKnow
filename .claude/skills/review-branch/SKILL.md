---
name: review-branch
description: Use to review a worker's commits in the uknown repository before it is merged, by a fixed checklist; read-only.
---

# Reviewing a worker's branch before the merge

The reviewer changes no file. It reads the packet and its commits on the epic's branch: `git -C <the epic's worktree> show <commit>`, or `git diff main...epic/<number>` for the whole branch. It makes no worktree.

## The checklist

Report only defects you can show from the code, each with the state or input that shows it and how sure you are (sure / likely). For each area you checked and found clean, say "no defect found".

1. **Does what the packet says.** Every named test exists and tests what its name says (a test with an escape such as `|| some_condition` that makes it pass anyway is a defect). Every rule of the packet is in the code; every deviation is named in the report.
2. **Behaviour against the documents.** The doc comments and the brief section the packet cites say the same as the code (a "two days" computed as one, a margin of a third computed as a quarter).
3. **Determinism** in core crates (`kernel`, `world`, `sim`, `overmind`, `town`, `lingua`, `genesis`, `mind`): no floating point, no iteration over HashMap or HashSet, no clock, no threads, no files, no network; order by ids only; chance only through seeded draws.
4. **Conservation** where things, food or coins move: every move recorded in the ledger; integer remainders kept, not lost.
5. **Bounds and panics** reachable in play (not in tests): indexing, `unwrap`, `expect`, subtraction below zero on unsigned numbers, loops without a bound, u16 piles that can overflow.
6. **One rule, one place.** A rule copied instead of called (a private function mirrored in another file) is a defect when the two can drift.
7. **Saves and digests.** A new field that changes behaviour is in the digest and the save, with old saves still loading.
8. **Hashes.** Golden files or digest CSVs changed by the branch: the worker should not have re-recorded them; name them.
9. **English** in game text: forms a native speaker would say in speech.

Do not report style or wishes.

## Report

At most 200 words: each defect as `file:line: what is wrong; the state that shows it; sure / likely`, most serious first; then the clean areas.
