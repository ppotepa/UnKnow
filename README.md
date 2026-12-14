# UnKnown

**An experimental micro RPG about how people remember, talk and change their minds.**

UnKnown is a deterministic social simulation in Rust. Each seeded town has its own residents, routines, relationships and trouble. A witness can correct a rumour, a stranger can overhear half a story, and the same news can change one person's plans while leaving another unconvinced. The current build runs offline with rule-based decisions and dialogue. The research direction includes small learned policies for simulated characters.

![A procedurally drawn town scene](docs/art-study/scene-24.png)

## Play One More Bowl

You arrive with a bowl, a loaf and forty coins. Find a place for the winter before the last bell. Offer food, pay rent, take a paid shift when one comes up, or help a neighbour settle a dispute. The story ends at supper and the following morning, even if you spend the night on the public bench.

Install Rust with the stable MSVC toolchain and the MSVC linker on Windows. From the repository root, run the following command.

```powershell
cargo run --release --locked -p app-game -- --demo week --seed 1
```

Use `--demo evening` for the one-evening version. Launch without `--demo` for free play. Arrow keys move or select, **Z** or **Enter** confirms, **X** goes back, and **Tab** opens the book.

In the demos, listen to conversations already taking place. Join, choose whom to address, and share a report publicly or privately. Nearby residents can overhear public speech, and the town keeps moving after you leave.

## Run and inspect the simulation

```powershell
cargo build --release --locked -p app-headless -p app-trace
target/release/uknown-headless.exe --seed 127 --size 44 --people 16 --days 7 --group-conversations --log target/town.log --record-run target/town.run
target/release/trace.exe complete target/town.log
target/release/uknown-headless.exe --verify-run target/town.run
cargo test --workspace --locked
```

The simulation runs headlessly. The interactive graphical build uses a Windows adapter. The game is a prototype with no save and resume support.

## Read more

- [Play guide and verification](docs/demo-play.md)
- [Group conversations](docs/group-conversations.md)
- [Implementation map](docs/demo-implementation.md)
- [Batch runs](docs/batch-runs.md)
- [Procedural art study](docs/art-study/README.md)
