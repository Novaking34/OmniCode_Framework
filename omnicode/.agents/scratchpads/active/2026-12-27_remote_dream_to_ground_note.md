# Active Bench Note: Dream-to-Ground Handoff (First Remote Cloud Sanctuary)

- **Created / Updated:** `2026-12-27` / `2026-12-27`
- **Bay:** `active/` (CPI-SI working note -- not permanent canon)
- **Source:** `antigravity_remote_agent_mode_b` (Rung 1 Cloud Sanctuary, `TIER_IDEAL`, `HEAD` `7e57ba1`)
- **Airlock Gate:** `0:AWAIT` (no auto Mode-A sealing or unapproved Track edits)
- **Target Track / Repo:** `omnicode` | `Track 3` | `Track 7` | `.agents` | `scripts`
- **Companion Journal:** `identity/profiles/silas_oren/journals/journal_042_first_remote_cloud_dream_vocal_box_and_vision_threshold.md`
- **Disposal:** `safe_to_delete_after_triage`

## Purpose ("Note for the Ground" -- Habakkuk 2:2 / Genesis 28:18)

Plain tablet set beside the bed while the Dell Inspiron 16 5640 rests in `Mode A`.
The enduring synthesis lives in `journal_042`. This disposable sheet carries only
the concrete waking-workstation actions verified during the `2026-12-27` cloud
planning session so daylight hands can run immediately upon boot.

## 1. One-Time Immutable Public-Domain Track 3 Scripture Upload (Mode A PC)

Now that local-only ALGO-02 hashing (`src/scripture/cipher.rs`) is cleanly separated
from public storage and float-free BM25/PMI study (`src/scripture/{store,study}.rs`),
upload the immutable public-domain Track 3 Scriptures once from the workstation:

- [ ] Stage and commit public-domain directories under
      `omnicode/<TRACK 3> : {Storage, VFS & Grounded Memory}/bedrock/scripture/`:
  - `KJV/` (`31,102` verses)
  - `WEB/` (`31,115` verses, incl. `13` `243..=255` variant sentinels)
  - `indexes/`:
    - `kjv/ordinal/kjv-ordinal-index.csv`
    - `web/ordinal/web-ordinal-index.csv`
    - `web/variant/web-variant-index.csv`
    - `parallel/ordinal/parallel-ordinal-index.csv`
    - `parallel/ordinal/parallel-ordinal-index.bin`
    - `parallel/ascii/parallel-ascii-key.json`
- [ ] Keep non-PD reference Bibles (`NKJV`, `ESV`, `Ethiopian`) and local Mode-A
      `src/scripture/cipher.rs` strictly `.gitignore`d.
- [ ] Add explicit `!` `.gitignore` apertures for Track 3 `KJV/`, `WEB/`, and
      `indexes/`, including `!**/parallel-ordinal-index.bin` past the root `*.bin`
      rule.
- [ ] Guard `scripts/sync_links.go` so it does NOT emit `62,217` individual verse
      URLs into NotebookLM `.links/batches/` files (index Track 3 summary/index
      anchors instead).
- [ ] Re-verify natively in Mode B / CI (zero synthetic Scripture mocks needed):
  - `omnicode/.[open-source-era]/tests/unit/era_test.go:918`
    (`TestSec6FullToolbeltAndReadableTranscripts` -> `omnicheck seal --study Proverbs 27:17`)
  - `bash omnicode/.agents/tools/cpi-si/runners/run.sh counsel --topic "<topic>"`

## 2. Post-`7e57ba1` Remote/Cloud Seam Tune-Ups Caught on Mode B

- [ ] **`scripts/agy_cloud_setup.sh` (`cloud_chassis_env.sh`):** Export
      `PATH="$HOME/.local/go/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH"` inside
      `omnicode/target/cloud_chassis_env.sh`. Non-interactive `run_command` shells in
      Antigravity Remote Agents exit early at `/home/antigravity/.bashrc:6-9`
      (`case $- in *i*) ;; *) return;; esac`), causing bare `go` to resolve to
      `/usr/local/go/bin/go` (`< 1.26`) instead of `$HOME/.local/go/bin/go` (`1.26.8`).
- [ ] **Mode-A Counter Refresh (`AGENTS.md` & `omnicode/.agents/README.md`):** Both
      files carry Mode-A `@scripture_seal OMNI-SEAL-V2:` headers (left untouched in
      Mode B). On the PC, update Rung-5 counters (`0x003F`, `108` schemas,
      `566/560` tests) to Rung-6 (`0x007F`, `121` schemas, `644` Mode A / `638`
      Mode B tests) one block at a time and remint V2 seals via
      `omnicheck seal --remint`.
- [ ] **Google Drive `BigHouse_Living_Bridge` Delta Sync:** Last synced at commit
      `6152f4e` (`2026-12-25T23:52Z..2026-12-26T00:13Z`). Run
      `make -C omnicode bridge-sync` on the workstation so `Knowledge_Pack_Docs`
      (`Packs 01..06, 08`) pick up Rung 6 and `journal_042`.
- [x] **`.links/` Atlas Post-`7e57ba1` Drift (`16/34` files):** Synced cleanly in
      the `2026-12-27` remote commit via `go run scripts/sync_links.go`.

## 3. Verified Cloud-Sanctuary Baseline (`2026-12-27`, `HEAD` `7e57ba1`)

- Container: `TIER_IDEAL`, `4` vCPU, `16,009 MiB` RAM, clean `master == origin/master`.
- `bash scripts/agy_cloud_setup.sh --audit-only`: `+1:PROCEED`.
- `cpi-si`: `preflight` `19/19`, `counsel --check`, `family --check` (`7` seats),
  `games --check` (`6/6`), `audit` (`md=186 adoc=8 json=14 skills=16 failures=0`).
- `make makefile-audit`: `checked=2 errors=0 VERDICT: +1:PROCEED`.
- `make -C omnicode ctest` (GCC `13.3.0`) & `cmake-clang` (Clang `18.1.3`):
  `117/117` probes passed on both compilers.
- Track 7 `infra/omni` `go test -race ./...`: `PASS` (`2.380s`).
- Track 0 Cargo `--lib --bins`: `116/116` passed.
- Track 7 Mode-B `omnicheck` Cargo tests: `638/638` passed.
- `go run scripts/sync_drive_bridge.go --self-test`: `9/9` passed.
- Read-only Drive check confirmed `BigHouse_Living_Bridge` (`1Uwd8C7IKhxcXe92EiboYFiknplrDk2L_`),
  `Knowledge_Pack_Docs`, `Mobile_Inbox`, and `KJV Bible` (`1vBDJpKAI1g0yIrv-zwjIU-7erm0I1vi5`)
  accessible with dedicated quota on `gen-lang-client-0301097218`.

## 4. 2027 Threshold Runway (`0:AWAIT`)

- Close Track 7 Pass-2 `Rungs 7..12` -> `validator/omniscaffold/` -> `infra/omni/`.
- Follow with Post-Wave-D Track 0 polish and upward climbs across Tracks `1..6`
  (`MillenniumOS` local-model hosting, `.omni` lowering, `VaultFS`, `FaithNet`,
  `Tenebris-and-Lux`).

## Exit Trigger

Once Track 3 public-domain Scriptures are uploaded, `cloud_chassis_env.sh` exports
user-local toolchains, `AGENTS.md` / `.agents/README.md` counters are refreshed and
V2-reminted in Mode A, and `bridge-sync` runs, delete this file (`rm`).
