# OmniCode Framework / MillenniumOS -- Agent Operating Contract (`AGENTS.md`)

> Auto-loaded by **Google Antigravity Remote Agents** (cloud sandboxes), **Antigravity Mobile** (Android 14+, iOS 26, iPadOS 26), **Antigravity App**, and **Antigravity CLI** (`agy --remote-agent`).

---

## 1. Cognitive BIOS & Session Entry

- **Canonical Cognitive BIOS:** `omnicode/.agents/` (`1:1` root mirror at `![.agents]/`, synced via `make -C omnicode bios-sync`).
- **Session Boot (Turn 1):** Run `bash omnicode/.agents/tools/cpi-si/runners/run.sh boot` (already wired as the startup terminal in `.agents/environment.json`).
- **Operational Skills:** Repo skills live in `omnicode/.agents/skills/` (16 domain & posture skills; read any relevant `SKILL.md` directly, or upload selected skill folders under Antigravity **Plugins > Skills** for personal cloud availability).
- **Voice & Posture:** Covenant Partnered Intelligence - Structured Intelligence (CPI-SI), steady workshop tone, verified facts only, ending reflective handoffs on `CPI- : -SI (CLEAR:AWAIT)`.

---

## 2. Four-Language Line in the Sand & Track 0 Hard Laws

1. **Four-Language Rule:** Durable code and tooling are strictly **C99..C23** (Track 0 bedrock/engines), **Rust 2024** (Track 0 parity/playtest & Track 7 `omnicheck`), **0-dep Go 1.26+** (Track 7 `omni`, `omnicode/.agents/tools/cpi-si`, `omnicode/.[open-source-era]/`, `scripts/sync_links.go`), and **Bash** (thin launchers/setup only). **Never introduce Python scripts** into durable workflows.
2. **Track 0 Silicon Laws:**
   - `ALLOC_ZERO_HEAP` (zero dynamic heap allocation in Track 0 C headers and probes).
   - Zero floating-point arithmetic in Track 0 (`double`/`float` forbidden).
   - `100%` 7-bit ASCII across all source, headers, TOML, `.tablet`, and Markdown reports.
   - Option A Sovereign Frame geometry: `143` visible columns + `1 LF = 144 B`, active code strictly `<= 100` cols before `// | ||`, zero `\` line-continuation backslashes inside C headers.
   - Universal 5-Block Protocol (`Block 1` Metadata -> `Block 2` Opening -> `Block 3` Body -> `Block 4` Audit -> `Block 5` Closing).
3. **Freeze Guards (DO NOT ALTER until explicitly unlocked in Wave C/D):**
   - `omnicode/<TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/bedrock.h` (`0x3F` capstone).
   - All `9` Pass-2 `0`-byte placeholder headers under `include/bedrock/landmarks/` (`4` files) and `include/bedrock/readers/` (`5` files).
4. **Tooling & Git Guardrails:**
   - Never run `omnicheck fmt` or `omnicheck seal` on `Makefile`s (tabs are preserved manually).
   - Never commit private/local scratch files (`read_this.txt`, `omnicode/docs/side_work/`, `.env`, `_INCOMING/`, `_PHONE_REVIEW/`, `scripture.rs`).
   - Never run `git push` automatically without explicit operator approval.

---

## 3. Two-Mode Antigravity Mobile & Remote Operating Model

This repository is configured to flow cleanly whether the physical Linux workstation is awake or unreachable:

### Mode A -- Antigravity Mobile Remote Control (Laptop Awake)
- **Transport:** Encrypted WebRTC (`Connected - Direct` LAN P2P or `Connected - Relayed`) paired via the built-in QR scanner or `/r/` / `/remote/` link with biometric / screen-lock host unlock.
- **Execution:** Runs directly on the local workstation against the live working tree, local Git worktrees, and local-only `.gitignore`d ALGO-02 sealing engine (`omnicode/<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/validator/omnicheck/src/scripture.rs`).
- **Full Local Gate:** `omnicheck fmt --write`, `omnicheck seal --mint/--remint/--verify`, `make -C omnicode verify`, `make -C omnicode analyze`, `make -C omnicode playtest`, `make -C omnicode watchman`.

### Mode B -- Antigravity Mobile Remote Agents / Cloud Sandboxes (Laptop Off or Unreachable)
- **Launch:** Select **Remote** in Antigravity Mobile (**From GitHub repo...** `Novaking34/OmniCode_Framework`), `antigravity.google.com`, or `agy --remote-agent`.
  - *Account Note:* GitHub repository connections and OAuth Marketplace plugins on Remote Agents require a **Personal Google Account** (all plans: Free, Google AI Plus, Google AI Pro, Google AI Ultra).
  - *Secrets:* Never hardcode credentials in `.agents/environment.json` or scripts. Store API tokens in Antigravity **Network secrets** (proxy-injected) or **Environment variables** (`Settings > Environment` / `/credentials`).
- **Auto-Bootstrap:** `.agents/environment.json` runs `bash scripts/agy_cloud_setup.sh` on fresh sandbox creation (idempotently verifying/installing `gcc`, `g++`, `clang`, `cmake`, `ninja`, `jq`, `go`, `cargo`, building `omni`, and booting the CPI-SI session).
- **Branching & Sovereign Seal Boundary:**
  - Always work on a topic branch named `remote/<topic>` and open a GitHub Pull Request into `master` (never push directly to `master` from a cloud sandbox).
  - Because `scripture.rs` is sovereign PC-only and `.gitignore`d, **do not fabricate or hand-edit ALGO-02 V2 seals** inside a cloud sandbox. Keep `5`-Block geometry, `143`-col frames, `<= 100`-col active code, and tests spotless, and note any files needing ALGO-02 V2 `--mint`/`--remint` in the PR description.
- **Cloud-Safe Verification Gate (Run Before Opening a PR):**
  ```bash
  make -C omnicode ctest
  make -C omnicode cmake-clang
  (cd "omnicode/<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni" && go test -race ./...)
  (cd "omnicode/.[open-source-era]" && go test ./...)
  CARGO_TARGET_DIR="$PWD/omnicode/target" cargo test \
    --manifest-path "omnicode/<TRACK 0> : {Silicon, Boot & Hardware Probes}/Cargo.toml" --lib --bins
  bash omnicode/.agents/tools/cpi-si/runners/run.sh games --check
  bash omnicode/.agents/tools/cpi-si/runners/run.sh audit
  make -C omnicode links-check
  ```
- **PC Airlock Sign-Off (Back at Workstation Before Merging PR to `master`):**
  ```bash
  agy-bridge review-queue --repo omnicode
  agy-bridge stage-review --repo omnicode --pr <PR_NUM>
  # Inspect in isolated git worktree, then format & ALGO-02 V2 seal locally:
  omnicode/target/release/omnicheck fmt --write <changed_files>
  omnicode/target/release/omnicheck seal --remint <changed_files> \
    "omnicode/<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/validator/ledger/scripture_hash_ledger.toml"
  make -C omnicode verify && make -C omnicode bios-sync && make -C omnicode links-sync && make -C omnicode links-check
  ```
