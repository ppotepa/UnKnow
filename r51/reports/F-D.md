# F-D (R5.1 round 8, static, HEAD aceeee20) - not compiled or run
Fixed all 7 review findings at the cause, tests only plus one comment; no production behaviour changed. Diff: r51\diffs\F-D.patch. Organic: yes (typed Node/Ent matches replace spell() text matches). Floor.rs doc left alone (outside allowlist).

| Finding | Status |
|---|---|
| spread_cohorts `arms`: opportunity = listener reached, apart from understood; lost-word twin now `Share{0,1}` | done |
| dispute_tests: hash taken after first teach+ground, compared after the dispute | done |
| episodes/tests.rs: settle times renamed `sweep_*` with comment (test stays regression-only, as the report says) | done (style) |
| overhear late joiner: `d` hears the second line in range; its record equals the bystander's second-line entries, nothing of the first | done |
| learning_order d5: added `after(9*60) == (1,0)` so only the window refuses the 11-minute yes | done |
| memory.rs `ended` and layout_tests: typed `Node::Ev{concept}` / `Node::En(Ent::Person)` | done |
| floor deferral: intended = wait ends when the person speaks or is spoken to (`Member.last`); permit.rs comment fixed, new test pins spoken-to vs only-heard | done |
Risk: new overhear and floor tests unrun. Needs: none.
