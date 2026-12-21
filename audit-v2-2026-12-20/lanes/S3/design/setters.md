# Missing setters and the copy patch I would write (Phase 2, copy only, not in any hash)
- trust: new lab command `/trust A B N` calling `know::Minds::adjust(A,B,0,0,N)` (know/lib.rs:266).
- known liar: no setter found; patch = insert a lie record via the deceit log path (deceit.rs) [UNKNOWN exact API].
- mind mask: expose `mind::Mask::off(Module)` through a flag `--mask MODULE` (mind/mask.rs).
- NPC sleep: no setter found; patch = force the activity state in sim [UNKNOWN API]; fallback: set time to night.
- direct Report: lab command `/report MEASURE VALUE DAY` -> `Leadership::report` (town/leader.rs:44).
- sim store pool: `/stores N` -> `Sim::add_stores` (sim/lib.rs:591).
- net_max: constant in `Config::with` (minds.rs) - copy edit.
