# §10 note: formal power of the system (S4)

**Status: NOT ESTABLISHED. No constructive proof or refutation of Turing completeness is claimed.** Everything below is a fact about bounds read in code at HEAD 39e1cff, read-only, nothing run. Tags: [code], [docs], UNKNOWN.

## Facts
1. Frame contracts: a frame has typed roles, `requires` (Owns, Consents, State) and `predicts` (Transfer, State, Relation, Clears). `Contract::evaluate` is one pass over `requires` with a caller-supplied lookup and returns the effects unchanged (crates/worldgraph/src/source.rs:239-249). No frame names another frame; no loop over effects; no state [code].
2. Concept parent tree: **cycles are refused at build.** `data.rs:197-204` walks each node's ancestors and returns `"<id> is a kind of itself"` when the step count exceeds the node count. Depth is stored saturated at 255 (`data.rs:204`). The domain walk (`data.rs:211-214`) terminates on the same tree [code]. Closes the earlier UNKNOWN.
3. Thing containment is guarded separately: `check_dest` refuses a move that would make a thing its own ancestor (`Refuse::Cycle`, crates/world/src/things.rs:351-358) and `root()` is bounded by the slot count (things.rs:507-519) [code].
4. Language grammar `languages/en/complex.txt` (53 lines): the constructions are fixed `seq` lists of named rules (e.g. `opened-question`, `coordinated-questions`, `three-coordinated-questions`, complex.txt:34-52); none of the rules `Direct`, `Embedded`, `Join`, `Request`, `Opening` names itself or a rule that names it, in the lines read (1-53). Coordination is capped by writing one construction for two and one for three joined questions. So no recursion was found there; the full chart grammar (languages/en/grammar.txt, 230 lines) was not re-read for mutual recursion beyond `Np`/`Pp` (not mutually recursive, grammar.txt:8-9). The lab inspection also bounds traversal: 65,536 visits, depth 64, 4,096 results (docs/lingua.md:2982) [code, docs].
5. MCL: at most 32 nodes, depth 6 (crates/lingua/src/mcl/mod.rs:67-69), no quantifier or binder, operators only logical, conditional, causal, temporal, attitude (text.rs:128-155) [code].
6. Methods (planning of how to get something): `MAX_DEPTH = 3` goals inside another goal's method, `MAX_EXPANSIONS = 32` goals per search, `MAX_ALTERNATIVES = 4` methods per goal (crates/town/src/methods/mod.rs:26-30); the search checks `expansions >= MAX_EXPANSIONS` (methods/how.rs:89) and `depth < MAX_DEPTH` (how.rs:236, 248) [code]. Closes the earlier UNKNOWN for methods.
7. Projects: one project has a fixed list of tiles to build (`plan: Vec<Pos>`), at most `MAX_PLEDGES = 4` pledges, `DEADLINE = 20` days and `STALL_LIMIT = 10` (crates/town/src/project.rs:51-67, 142-154). A project cannot start another project in the code read here; this was not proved across the file [code, partial].
8. One decision carries at most 12 operations (overmind/src/apply.rs:24; lingua/src/mcl/answer.rs:9). The simulation core has no floats, hash-map iteration, clock or threads (AGENTS.md rule 4) [code, docs].

## What this says, and what it does not
Every loop found is bounded by a constant or by a finite structure, and each rule fires once per pass. That is the evidence that the data language was *designed* not to compute freely. It is **not** a proof of non-universality: unbounded growth of town state over time (beliefs, memory, ledger) combined with a rule that can trigger another rule has not been excluded for the whole game.

## Questions I could not close
1. Whether anything outside methods and projects lets one rule's effect enable another rule's firing without a bounded counter (the overmind/town event chain was not traced end to end).
2. Whether the size of memory, belief and ledger stores is bounded (ledger.rs, know/ crates not read for caps).
3. Whether `grammar.txt` has recursion beyond `Np`/`Pp` (only lines 8-18 read) and whether any construction outside complex.txt repeats without limit.
4. Whether a project can spawn a project (project.rs read only at the struct and constants; `propose` not traced).
5. Whether the pack loader (worldgraph/src/source.rs) caps include or inherit chains other than the parent tree.
6. The formal question itself (a reduction to or from a known machine) needs a model of the whole tick; none is written. Needs the owner's decision whether it is worth doing.
