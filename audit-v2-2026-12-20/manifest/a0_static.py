"""A0, static part: facts that need no build. Reads the repository, writes manifest-static.json beside this file."""
import hashlib, json, subprocess, sys
from pathlib import Path
REPO = Path(r"E:\Git\uknown-lingua"); EV = Path(__file__).resolve().parents[1]
def git(*a): return subprocess.run(["git", "-C", str(REPO), *a], capture_output=True, text=True, encoding="utf-8").stdout
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
inputs = {}
for pat in ["Cargo.lock", "Cargo.toml", "docs/dialogs/*", "world/FORMAT.md", "languages/en/families.txt",
            "world/packs/core/frames.txt", "world/packs/core/game.txt", "docs/mcl-legend.tsv", "scripts/check-talk.py",
            "scripts/dialogue-campaign.py", "scripts/analyze-dialogue-campaign.py", "scripts/gen-matrix.py"]:
    for f in sorted(REPO.glob(pat)):
        if f.is_file(): inputs[f.relative_to(REPO).as_posix()] = sha(f)
for f in sorted(REPO.glob("world/packs/*/concepts/*.txt")) + sorted(REPO.glob("world/packs/*/en/words.txt")):
    inputs[f.relative_to(REPO).as_posix()] = sha(f)
m = {
  "sha_ref": git("rev-parse", "HEAD").strip(), "branch": git("branch", "--show-current").strip(),
  "dirty_status": git("status", "--short").splitlines(),
  "dirty_diff_sha256": hashlib.sha256(git("diff").encode()).hexdigest(),
  "note": "Only static facts. Builds, binary hashes, rustc and cargo metadata are added after the owner's green light.",
  "kit": {p.name: sha(p) for p in sorted((EV / "kit").iterdir())},
  "audit_text_sha256": sha(EV / "UnKnow_AUDIT_MASTER_v2_PL.md"),
  "criteria_sha256": sha(EV / "manifest" / "criteria.json"),
  "profiles_source": "crates/town/src/profile.rs (read at build time of the manifest)",
  "seeds": [1, 2, 3], "inputs": inputs,
}
out = EV / "manifest" / "manifest-static.json"
out.write_text(json.dumps(m, indent=2, ensure_ascii=False), encoding="utf-8")
print("wrote", out, "inputs", len(inputs), "dirty", m["dirty_status"])
