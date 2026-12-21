# S3 copy patches (copy: F:\ukaudit\S3, base: F:\ukaudit\pristine = 39e1cff)
| patch | sha256 | what | hashes touched |
|---|---|---|---|
| S3-001-inject-chainwatch.patch | a262b44c254cc2e570f7e66cc42d76e324089de239cd39735489e927e4efe794 | chat-lab `/inject report MEASURE VALUE [AGO]` (Leadership::report), `/inject stores N` (Sim::add_stores), `/inject trust FROM TO N` (Minds::adjust), read-only `/chainwatch` (believed picture, tasks, errands, chain log, last LEADER line) | none: `/inject` is a Live input (kept in the session log like /coins); `/chainwatch` is a Look. No counter, no new state, no change to any hash_into. |
Digest check (dev-smoke, debug): script sessions/digest-eq.chat, pristine dbg binary (sha 889e4f12...) vs copy build F:\Build\uknown-lingua\audit-v2\S3\target\debug\uknown-headless.exe (sha 88d1de3c...): stdout sha256 identical (9d0ce01bdd00ce92...), both exit 0, tick/world_hash/town_hash lines equal. Logs: smoke/digest-eq2-*.json.
Not built: setters for known liar, mind mask, NPC sleep, shrinking the store pool (add_stores only grows). See design/setters.md.
