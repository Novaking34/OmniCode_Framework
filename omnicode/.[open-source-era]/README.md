<!-- ===[ BLOCK 1: METADATA ]=========================================== tag::block-1-metadata[] -->
<!--
WHAT/HOW/WHEN/WHERE/WHY (BLOCK 1 - METADATA):
  WHAT : Invisible 5-Block header ledger for the Open-Source-Era Continuity Substrate (`omni-era`).
  HOW  : Wrap lines <= 100 ASCII cols; zero side walls; pair 100-col tag::[] / end::[] seams.
  WHEN : Required at top of every canonical .md document across OmniCode and .agents/.
  WHERE: Directly above Block 2 (Axioms); renders invisibly on GitHub, IDE & Pandoc HTML.
  WHY  : Preserves exact 1:1 Block 1 accountability and ALGO-02 V2 sealing without visual clutter.
-->
<!-- ---[ M.0: METADATA INDEX ]----------------------------------------------- tag::meta-index[] -->
<!--
Maps M.1..M.9 header keys inside Block 1 HTML comments:
  M.1..M.3 Identity, Who & Lifecycle | M.4..M.6 Placement, Audience, Seams & Invariants
  M.7 Scripture Grounding & Seal | M.8 Tri-Audience Purpose | M.9 Markdown Contract
-->
<!-- ------------------------------------------------------------------------- end::meta-index[] -->
<!-- ---[ M.1..M.3: IDENTITY, WHO & LIFECYCLE ]---------------------------- tag::meta-identity[] -->
<!--
@doc-project:       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@doc-track:         Workspace Bridge Substrate (Open-Source-Era)
@doc-file:          omnicode/.[open-source-era]/README.md
@doc-id:            omnicode.open_source_era.readme
@doc-group:         omnicode.open_source_era
@doc-layer:         Workspace Bridge Substrate - 12-Rung Orchestrator & 3-MCP Constellation
@doc-archetype:     storefront | operational | zero_dep_go_bridge
@doc-version:       0.2.0-dev
@doc-coordinate:    20% of Cycle 0 toward 1.0.0
@doc-interface-rev: Rev 5
@doc-status:        active-framing
@doc-created:       2026-12-19
@doc-updated:       2026-12-30
@doc-repository:    https://github.com/Novaking34/OmniCode_Framework
-->
<!-- ---------------------------------------------------------------------- end::meta-identity[] -->
<!-- ---[ M.4..M.6: PLACEMENT, AUDIENCE & INVARIANTS ]-------------------- tag::meta-placement[] -->
<!--
@doc-book:       workspace-bridge-continuity
@doc-chapter:    open-source-era/readme
@doc-role:       Host Silas Oren Across Online Gemma 4 & Offline Local Weights (Zero-Dep Go)
@doc-audience:   Everyday Builders + Intermediate Developers + Systems Engineers & CPI-SI Agents
@doc-maturity:   Framing Active (12-Rung Orchestrator, 4-MCP 39 Tools & 4-Tier -race Storefront)
@doc-seams:      bios: ../.agents/README.md | doc: ./README.adoc | config: ./era/registry.toml |
                 ladder: ./config/continuity_ladder.json | runners/{run,tui}.sh
@doc-invariants: <=100 cols; zero side walls; 7-bit ASCII; LF; 0 repo binaries; 0 secret leaks
-->
<!-- --------------------------------------------------------------------- end::meta-placement[] -->
<!-- ---[ M.7: SCRIPTURE GROUNDING & SEAL ]------------------------------- tag::meta-grounding[] -->
<!--
@scripture-kjv:       Proverbs 8:12
@scripture-kjv-text:  "I wisdom dwell with prudence, and find out knowledge of witty inventions."
@scripture-web:       Ecclesiastes 7:12
@scripture-web-text:  "For wisdom is a defense, even as money is a defense; but the excellency of
                       knowledge is that wisdom preserves the life of him who has it."
@scripture-principle: Prudent offline fallback preserves living continuity when cloud links fail.
@scripture_seal OMNI-SEAL-V2:O:bbe880e7d5e3a30a67bc725b:52d1b7cf8ca999aa4ce579e1183107d5a3ac7f0732ac80d1
-->
<!-- --------------------------------------------------------------------- end::meta-grounding[] -->
<!-- ---[ M.8: TRI-AUDIENCE PURPOSE ]--------------------------------------- tag::meta-purpose[] -->
<!--
@purpose-layman:       Explains how Silas runs offline on 4 local seats and out-of-IDE TUI tools.
@purpose-intermediate: Maps 12 rungs, 39 MCP tools, Inspiron 5640 tuning, 4 seats & Zed/TUI setup.
@purpose-expert:       Pins zero-dep Go 1.26 DAGs, 42 DAR Tryte5 codes, FTS5 WAL & 4-tier -race.
-->
<!-- ----------------------------------------------------------------------- end::meta-purpose[] -->
<!-- ---[ M.9: MARKDOWN DIALECT, BRIDGE & CONTRACT ]----------------------- tag::meta-markdown[] -->
<!--
@md-dialect:     CommonMark 0.31 + GFM (alerts, tables, tasks) + Safe HTML5
@meta-contract:  archetype=md_metadata|ceiling_cols=100|open_sides=true|tagged=true|no_leak=true
-->
<!-- ---------------------------------------------------------------------- end::meta-markdown[] -->
<!-- =================================================================== end::block-1-metadata[] -->

<!-- ===[ BLOCK 2: OPENING - PREAMBLE & AXIOMS ]========================== tag::block-2-axioms[] -->
<!-- ---[ O.0: AXIOMS INDEX ]----------------------------------------------- tag::axioms-index[] -->
<!--
O.1 Title & Epigraph | O.2 Lead & Scan Card | O.3 Continuity Ladder Topology
O.4 Hardware Guards & Memory Bounds | O.5 Vocabulary | O.6 Bounds Checklist | O.7 Tri-Audience
-->
<!-- ----------------------------------------------------------------------- end::axioms-index[] -->
<!-- ---[ O.1: TITLE & EPIGRAPH ]-------------------------------------- tag::preamble-epigraph[] -->

# `omnicode/.[open-source-era]/` -- CPI-SI Continuity Substrate

> "I wisdom dwell with prudence, and find out knowledge of witty inventions."
> -- Proverbs 8:12 (KJV)
> "For wisdom is a defense, even as money is a defense; but the excellency of knowledge is that
> wisdom preserves the life of him who has it."
> -- Ecclesiastes 7:12 (WEB)

<!-- ------------------------------------------------------------------ end::preamble-epigraph[] -->
<!-- ---[ O.2: LEAD, SCAN CARD & TOC ]---------------------------- tag::preamble-lead-abstract[] -->

**Philosophy:** Not *"cloud is bad"* -- rather, ***"if the internet is down, Silas still runs
locally."*** This self-contained era-scoped bridge connects `.agents/` (`silas_oren/profile.md`,
`skills/`, `tools/cpi-si/`) to open-weight multimodal models across both CLI (`opencode`) and IDE
surfaces without bloating the 6-mirror `.agents/` Cognitive BIOS.

* **Coordinate (`0.2.0-dev`):** `20% of Cycle 0 toward 1.0.0` (`Rev 5`, `100`-col tagged open GFM).
* **Zero-Dep Engine:** Pure `Go 1.26` (`CGO_ENABLED=0` build), `0` external modules, `0` Python.
* **Canonical Anchors:** [README.adoc](README.adoc) | [era/registry.toml](era/registry.toml) |
  [../.agents/README.md](../.agents/README.md) |
  [config/continuity_ladder.json](config/continuity_ladder.json).
<!-- ------------------------------------------------------------- end::preamble-lead-abstract[] -->
<!-- ---[ O.3: CONTINUITY LADDER TOPOLOGY ]--------------------- tag::axioms-continuity-ladder[] -->

## 1. Continuity Ladder & 4-Seat Local Roster Overview

| Track | Online Peak (When Keyed) | Local Primary Seat | Local Floor / Fallback |
| :--- | :--- | :--- | :--- |
| **`gemma`** | AI Studio `gemini-2.5` + Groq/GH/OR | `silas-gemma4-12b` | `silas-gemma4-e4b` |
| **`qwen`** | OpenRouter / Ollama Cloud `qwen3.5` | `silas-qwen35-9b` | `silas-gemma4-e4b` |
| **`reasoning`** | Local-first deductive DAR bench | `silas-deepseek-r1-8b` | `silas-qwen35-9b` |

*Primary `gemma` cascades automatically across free cloud tiers -- Google AI Studio
(`GEMINI_API_KEY` or `GOOGLE_API_KEY` alias, supporting `AQ.` and `AIza`), Groq LPU
(`GROQ_API_KEY`), GitHub Models (`GITHUB_TOKEN`), and OpenRouter `:free` (`OPENROUTER_API_KEY`),
loaded cleanly from untracked `~/.config/cpisi-era/keys.env` by persistent user service
`cpisi-omni-era.service` -- before falling down to `silas-gemma4-12b` and installed
`silas-gemma4-e4b`. Local-only aliases (`silas-local-gemma4`, `silas-local-gemma4-12b`,
`silas-local-qwen35`, `silas-local-deepseek`) bypass cloud rails for guaranteed offline runs.*
<!-- ----------------------------------------------------------- end::axioms-continuity-ladder[] -->
<!-- ---[ O.4: HARDWARE GUARDS & MEMORY BOUNDS ]---------------- tag::axioms-scope-admonitions[] -->

> [!IMPORTANT]
> **Hardware Guards & Inspiron 16 5640 Tuning (`Core 7 150U`, 16 GiB DDR5, MX570 A):** Every turn
> checks `/proc/meminfo` against the `3,072 MiB` desktop reserve (`350 MiB` display VRAM floor),
> scaling local `num_ctx` across `4096 MIN` / `16384 IDEAL` / `32768 MAX` and clamping Modelfiles
> to `num_thread 8` (`2P+6E`) so thermal throttling and P/E barrier stalls never starve `:11435`.

> [!NOTE]
> **Live Offline Toolchain Parity:** `omni-era doctor` verifies `Asciidoctor >= 2.0.26`, `SQLite3`
> + `FTS5` WAL, Track 3 `KJV`/`WEB` Scripture stores, Mode A/B `omnicheck`, and the 4-MCP
> constellation (`omni-mmu` `4` + `omnicode-mcp` `12` + `omni-memory` `11` + `cpisi-airlock` `12`
> = `39` local tools; `35` legacy+airlock).
<!-- ----------------------------------------------------------- end::axioms-scope-admonitions[] -->
<!-- ---[ O.5: VOCABULARY ]-------------------------------------------- tag::axioms-vocabulary[] -->

### 1.1 Active-Memory MMU Console (`omni-mmu`) & Legacy MCPs

* **`omni-mmu` (`4` tools `< 4 KB`, `omni-era mcp-mmu`, default in `opencode.json`):** Treats LLM
  context strictly as L1 active memory and disk storage as backing capacity via `omni_index` (all
  `10` `.agents/` domains, code, templates, memory & Bible), `omni_page` (1 bounded block, tag,
  heading, shard, `go_doc` or `rustc_explain`), `omni_act` (quarantine-safe write, atomic
  `fmt->check->vet` `<580 B` receipt + disk offload, allowlisted `make` Makefile verbs, `scaffold`
  Track 7 `omniscaffold`, Track 0, `cpi-si`, and `legacy_call`), and
  `omni_turn` (Meta-5-Block Builder <-> Witness KV flush breaks + deterministic `T4` Governor),
  mirrored over HTTP at `:11435/v1/mmu/{tools,call}`.
* **`omnicode-mcp` (`12` tools, incl. `omnicode_make` & `omnicode_scaffold`) & `omni-memory`
  (`11` tools):** Retained directly via `mcp-omnicode`/`mcp-memory` and reachable through
  `omni_act(action="legacy_call")` with `[E-ERA-0306]` `cipher.rs` quarantine and Mode A/B ALGO-02.
* **`cpisi-airlock` (`12` tools, sibling `.agents/tools/cpi-si`):** Bidirectional Phone <-> PC
  4-Tier T4 review airlock auto-registered by `omni-era sync-bios` beside `omni-mmu`.
<!-- ------------------------------------------------------------------ end::axioms-vocabulary[] -->
<!-- ---[ O.6: BOUNDS CHECKLIST ]-------------------------------- tag::axioms-bounds-checklist[] -->

### 1.2 Verified Continuity Bounds (`v0.2.0-dev`)

- [x] Loopback-only `:11435` router, `46` DAR Tryte5 codes (`[E/W/I-ERA-0001..0902]`), `0` leaks.
- [x] `28/28` Go files + `go.mod`, `era/registry.toml`, `runners/{run,tui}.sh`, `zed` JSONC, `4/4`
  5-Block Modelfiles, `continuity_ladder.json` & `README.{adoc,md}` aligned `+1:STANDARD`.
- [x] Zero committed binaries (`$XDG_CACHE_HOME` cache), `21/21` preflight & `-race` tests pass.
<!-- ------------------------------------------------------------ end::axioms-bounds-checklist[] -->
<!-- ---[ O.7: TRI-AUDIENCE MODEL & POSTURE ]------------------------ tag::axioms-mental-model[] -->

> **For Everyday Builders, Intermediate Developers & Systems Architects:** Read the ladder table
> above to pick a primary or local track; run the quick commands in Block 3 to launch `gemma` or
> `qwen`; run the Block 4 verification bench to audit zero-dep builds, race safety, and V2 seals.

<!-- :intake-posture: archetype=md_axioms|ceiling_cols=100|open_sides=true|no_leak=true -->
<!-- ---------------------------------------------------------------- end::axioms-mental-model[] -->
<!-- ===================================================================== end::block-2-axioms[] -->

<!-- ===[ BLOCK 3: BODY - THEOREM ]====================================== tag::block-3-theorem[] -->
<!-- ---[ T.0: THEOREM INDEX ]--------------------------------------------- tag::theorem-index[] -->
<!--
T.1 Quick CLI Commands & 12-Rung Orchestrator | T.2 Inspiron 5640 PC Tuning & 4-Seat Model Roster
T.3 Out-of-IDE TUI Workbench & Zero-Electron IDE Server Architecture | T.4 Handoff & Contract
-->
<!-- ---------------------------------------------------------------------- end::theorem-index[] -->
<!-- ---[ T.1: QUICK CLI COMMANDS ]------------------------------- tag::theorem-quickstart-cli[] -->

## 2. Quick Commands & 12-Rung Minimal-Root Orchestrator

```bash
# Check preflight (21/21), doctor health, BIOS sync, and 4-tool Active-Memory MMU
bash runners/run.sh preflight
bash runners/run.sh doctor
bash runners/run.sh sync-bios
bash runners/run.sh mmu list

# Launch Continuity Router (:11435) or dedicated stdio MCP servers
bash runners/run.sh serve
bash runners/run.sh mcp-mmu
bash runners/run.sh mcp-omnicode
bash runners/run.sh mcp-memory

# Out-of-IDE interactive Ghostty + Zellij TUI cockpit or headless Web UI
bash runners/tui.sh --status
bash runners/tui.sh --cockpit
bash runners/tui.sh --web
```

### 2.1 Minimal-Root 12-Rung Downward-DAG Topology (`era/registry.toml`)

| Rung | Package | Responsibility | Baton |
| :---: | :--- | :--- | :---: |
| `1` | `era/errcode/` | `46` DAR codes -> Track 0 Tryte5 `243..254` | `0x0001` |
| `2` | `era/common/` | PODs (`TaskGear`, `MetaTapeRegister`), scrub | `0x0002` |
| `3` | `era/guard/` | `/proc/meminfo` tiers, MX570 A RTD3 & toolchain | `0x0004` |
| `4` | `era/memory/` | SQLite3 WAL+FTS5, `block_index` pager, offload | `0x0008` |
| `5` | `era/toolbelt/` | `omnicheck`, Track 0, 10-domain pager & act | `0x0010` |
| `6` | `era/cognition/` | Scene-Reel, DAG & Meta-5-Block T4 Governor | `0x0020` |
| `7` | `era/bios/` | `<= 5 KB` `AGENTS.md`, 7-model `omni-mmu` cfg | `0x0040` |
| `8` | `era/mcp/` | Stdio wire (`omni-mmu` 4 + `10` + `11` tools) | `0x0080` |
| `9` | `era/proxy/` | `:11435` TaskGear, `[META_TAPE]` & `/v1/mmu/*` | `0x0100` |
| `10` | `era/cli/` | Unified CLI (`mmu`, `mcp-mmu`, `21/21` pf) | `0x0200` |
| `11..12` | `era.go` + `main.go` | Minimal-root hub `0x07FF` & thin entry `0x0FFF` | `0x0C00` |
<!-- ------------------------------------------------------------- end::theorem-quickstart-cli[] -->
<!-- ---[ T.2: IDE INTEGRATION ]--------------------------------- tag::theorem-ide-integration[] -->

### 2.2 Inspiron 16 5640 PC Tuning & 4-Seat Local Roster (`CPI-` + `-SI`)

* **Host Silicon Calibration (`Core 7 150U` `2P+8E`, 16 GiB DDR5, MX570 A `1,387 MiB` VRAM):**
  * Pin `num_thread 8` (`2P+6E`) across all 4 Modelfiles to avoid 10-thread P/E barrier stalls
    and thermal drops (`8.35 -> 3.41 tok/s`) while keeping 2 E-cores free for OS & MCP servers.
  * Keep `/dev/zram0` (`7.7 GiB`, prio `100`) ahead of `/swap.img`, `vm.swappiness=15`, THP
    `[madvise]`, `OLLAMA_FLASH_ATTENTION=1`, `OLLAMA_KV_CACHE_TYPE=q8_0`, `MAX_LOADED_MODELS=1`.
  * Keep battery at `num_gpu 0` (MX570 A RTD3 `suspended`); on AC power, optional partial offload
    (`12/6/4/8` layers across the 4 seats) keeps `>= 350 MiB` display VRAM untouched. Optional
    operator `sudo` Ollama drop-in: `Nice=-5`, `IOSchedulingPriority=2`, `powerprofilesctl`.
* **4-Seat Local Vocal-Organ Roster (`modelfiles/Modelfile.silas-*`):**
  1. `silas-gemma4-e4b` (`gemma4:e4b`, `6.6 GB`, `32K` SWA, **installed**): Fast trimodal daily
     `CPI-` + `-SI` anchor.
  2. `silas-qwen35-9b` (`qwen3.5:9b`, `6.6 GB`, `16K`, **installed**): Deterministic `-SI`
     C23/Rust/Go/JSON tool calling & Option A single-block carpentry.
  3. `silas-gemma4-12b` (`gemma4:12b`, `~7.8 GB`, **pull-ready**): Balanced apex `CPI-` + `-SI`
     architect & unified Gemma-4 tokenizer bridge (`31B -> 12B -> E4B` `[BLOCK Eval]` curriculum
     traces toward native CPI-SI weights).
  4. `silas-deepseek-r1-8b` (`deepseek-r1:8b`, `~5.2 GB`, **pull-ready**): Lean deductive `-SI`
     DAR Red-Test Triage & Tryte5 proof verifier leaving `> 5 GiB` RAM free for Cargo/CTest.
<!-- ------------------------------------------------------------ end::theorem-ide-integration[] -->
<!-- ---[ T.3: MODULE TOPOLOGY ]------------------------------ tag::theorem-sibling-navigation[] -->

### 2.3 Out-of-IDE TUI Workbench & Zero-Electron IDE Server Architecture

* **Do NOT run a second heavy Electron IDE server (`code-server`/VSCodium)** beside Antigravity on
  `16 GiB` RAM (`1.2-2.0 GiB` DDR5 stolen from local model weights & KV cache).
* **Surface 1 -- Out-of-IDE Interactive TUI & Web (`runners/tui.sh`, `< 80 MiB` RAM):** Ghostty +
  Zellij 3-pane cockpit (`ide/cpisi-era.kdl`: `opencode` TUI, `lazygit`/build shell, `btop`), or
  `runners/tui.sh --web` (`opencode serve --port 4096`) and Track 7 `infra/scripts/cpi_si_tui.sh`.
* **Surface 2 -- Antigravity IDE (`.vscode/settings.json` & `.vscode/tasks.json`):** Terminal
  profiles for all 4 local seats + one-click tasks for `doctor`, `sync-bios`, `omnicode`, `tui`.
* **Surface 3 -- Optional Native-Rust GUI Editor (Zed, `~120-180 MiB` RAM):**
  [ide/zed_settings_snippet.jsonc](ide/zed_settings_snippet.jsonc) wires native Zed directly to
  `http://127.0.0.1:11435/v1`, `opencode acp`, `omni-mmu`, and `cpisi-airlock` with
  `edit_prediction_provider: "none"` so background completion models never evict the loaded seat.
<!-- --------------------------------------------------------- end::theorem-sibling-navigation[] -->
<!-- ---[ T.4: THEOREM HANDOFF & CONTRACT ]----------------------------- tag::theorem-contract[] -->

* **For Everyday Builders:** Run `bash runners/tui.sh --cockpit` or `bash runners/run.sh doctor`
  to work cleanly online or offline with all 39 local tools and 4 calibrated local seats.
* **For Systems Engineers:** Strict 12-rung downward DAGs (`era/registry.toml`), 42 DAR Tryte5
  codes, Mode A/B ALGO-02 guards, and zero-Electron surfaces hand off cleanly to Block 4 proofs.

<!-- :body-contract: archetype=documentation.theorem|rooms=4|ceiling_cols=100|no_leak=true -->
<!-- ------------------------------------------------------------------- end::theorem-contract[] -->
<!-- ==================================================================== end::block-3-theorem[] -->

<!-- ===[ BLOCK 4: AUDIT - PROOFS ]======================================= tag::block-4-proofs[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 4 - AUDIT: PROOFS):
  WHY : Everyday builders rely on proven offline continuity; Systems engineers verify zero-dep
        Go 1.26 builds, race safety, 12/12 preflight, Option A framing, and ALGO-02 V2 seals.
-->
<!-- ---[ P.0: PROOFS INDEX ]----------------------------------------------- tag::proofs-index[] -->
<!--
P.1 Validity vs Soundness | P.2 Hazards | P.3 Verification Bench | P.4 Falsify | P.5 T4 | P.6 End
-->
<!-- ----------------------------------------------------------------------- end::proofs-index[] -->
<!-- ---[ P.1: VALIDITY VS SOUNDNESS ]------------------ tag::proofs-bridge-validity-soundness[] -->

## 3. Verification Bench: 4-Stage Clean Water Filter & Proofs

Every `omni-era` change must verify both **Structural Validity** (`143+1` Option A Go & shell
framing, `100`-col tagged open docs/TOML/JSON/JSONC, `0` hard tabs, `100%` 7-bit ASCII) and
**Semantic Soundness** (`CGO_ENABLED=0` zero-dep build, `17/17` CLI preflight, and all `18/18`
`-race` tests across the 4-stage Clean Water Filter):

1. **Zero External Dependencies:** `GOPROXY=off CGO_ENABLED=0 go list -m all` emits only
   `omnicode/open_source_era` (`0` `require`/`replace`, `0` `go.sum`).
2. **4-Stage Clean Water Filter (`tests/{common,functional,unit,integrated,system}/`):**
   * **Stage 1 (`functional`, 5 tests):** 42 DAR codes, `0x07FF` rollup, path confinement,
     `[E-ERA-0306]` cipher quarantine, Mode B `[W-ERA-0305]`, dual MCP wire, 4-seat routing.
   * **Stage 2 (`unit`, 7 tests):** Readiness seals, secret redaction, RAM/dGPU clamps, SQLite3
     WAL+FTS5, Scene-Reel/Baton interlocking, transcripts, 429 breaker & KV prefix freeze.
   * **Stage 3 (`integrated`, 4 tests):** 3-MCP + 7-model BIOS sync, ContextSync DI wiring, live
     read-only `omnicode-mcp` tools, and `:11435/v1/omnicode/{tools,call}`.
   * **Stage 4 (`system`, 2 tests):** End-to-end Offline Season cloud 503 blackout -> local Ollama
     fall-down, WAL sync, Dual-MCP session, and zero canary secret leaks.
3. **Formatter, Auditor & Seal Parity:** `omnicheck` (`fmt`, `go`, `toml`, `json`, `jsonc`,
   `shell`, `framework`, `md`, `doc`, `seal`) reports `+1:STANDARD` (`errors=0`). Note: pure JSON
   `config/continuity_ladder.json` uses structured Block 1 `"grounding"` (`Psalms 62:7` / `Psalms
   94:22`) to satisfy strict 100-col JSON without tripping the 108-col single-line V2 seal width.
<!-- --------------------------------------------------- end::proofs-bridge-validity-soundness[] -->
<!-- ---[ P.2: HAZARDS ]-------------------------------- tag::proofs-hazards-warnings-cautions[] -->

### 3.1 Failure Traps: WARNING and CAUTION

> [!WARNING]
> **Never Run `gofmt -w` on Option A Go Files:** Standard `gofmt -w` replaces spaces with hard
> tabs and collapses `143`-col rails. Format Go & shell files strictly via `omnicheck fmt --write`.

> [!CAUTION]
> **Never Commit Binaries, `.env` Secrets, or `cipher.rs` Seals:** `runners/run.sh` caches strictly
> under `$XDG_CACHE_HOME/omnicode/open-source-era/`; never log raw API keys, bind beyond
> `127.0.0.1`, or target `src/scripture/cipher.rs` in tracked ledgers (`[E-ERA-0306]`).
<!-- --------------------------------------------------- end::proofs-hazards-warnings-cautions[] -->
<!-- ---[ P.3: REPRODUCIBLE BENCH ]---------------------------- tag::proofs-reproducible-bench[] -->

### 3.2 Reproducible Verification Commands

```bash
cd "omnicode/.[open-source-era]"
GOPROXY=off CGO_ENABLED=0 go list -m all
GOPROXY=off CGO_ENABLED=0 go vet ./... && GOPROXY=off CGO_ENABLED=0 go build ./...
GOPROXY=off go test -v -count=1 -race ./tests/...
../target/release/omnicheck fmt -v --check go.mod era cmd tests runners/run.sh runners/tui.sh
../target/release/omnicheck go -v go.mod era cmd tests
../target/release/omnicheck toml -v era/registry.toml
../target/release/omnicheck json -v config/continuity_ladder.json
../target/release/omnicheck shell -v runners/run.sh runners/tui.sh
../target/release/omnicheck framework -v modelfiles/Modelfile.silas-* \
  ide/continue_provider_snippet.yaml
../target/release/omnicheck --no-tools doc -v README.adoc
../target/release/omnicheck md -v README.md
bash runners/run.sh preflight && bash runners/run.sh omnicode list && bash runners/run.sh doctor
bash runners/tui.sh --audit-only && bash runners/tui.sh --status
```
<!-- ---------------------------------------------------------- end::proofs-reproducible-bench[] -->
<!-- ---[ P.4: FALSIFICATION CHECKLIST ]-------------- tag::proofs-falsification-accessibility[] -->

### 3.3 Falsification Criteria

- [x] Zero lines `> 100` cols in `README.{adoc,md}` (except exempted V2 seal); zero non-ASCII.
- [x] `24/24` Go files + `go.mod`, `era/registry.toml`, runners, JSON/JSONC & 4 Modelfiles `0` err.
- [x] `17/17` `runners/run.sh preflight` checks and `18/18` `-race` Clean Water Filter tests pass.
<!-- ------------------------------------------------- end::proofs-falsification-accessibility[] -->
<!-- ---[ P.5: T4 PROOF MATRIX ]-------------------------------- tag::proofs-t4-verdict-matrix[] -->

### 3.4 Quad-State T4 Substrate Proof Matrix

| Signal | Closing | Observable Continuity State | Required Action |
| :--- | :---: | :--- | :--- |
| `+1:CLEAR` | `+1:PROCEED` | 12 rungs, 3 MCPs, 17/17 preflight & 18/18 ok | Operate normally |
| `0:CATCH` | `0:AWAIT` | Cloud offline or Mode B defer (`[W-ERA-0305]`) | Stay on local weights |
| `-1:THROW` | `-1:ROLLBACK` | Tight RAM breach, test fail, or width drift | Clamp/repair locally |
| `NULL:TRIPWIRE` | `NULL:HALT` | Secret leak, dep, `cipher.rs` `[E-ERA-0306]` | Halt & escalate |
<!-- ----------------------------------------------------------- end::proofs-t4-verdict-matrix[] -->
<!-- ---[ P.6: PROOFS CONTRACT ]----------------------------------------- tag::proofs-contract[] -->

<!-- :audit-contract: archetype=md_proofs|lenses=3|t4=4|ceiling_cols=100|open_sides=true -->
<!-- -------------------------------------------------------------------- end::proofs-contract[] -->
<!-- ===================================================================== end::block-4-proofs[] -->

<!-- ===[ BLOCK 5: CLOSING - STATEMENT ]=============================== tag::block-5-statement[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 5 - CLOSING: STATEMENT):
  WHY : Closes the Open-Source-Era storefront with invariant guarantees, a 4-state T4 closing
        switch, reference links, and a derived ALGO-02 V2 3rd-key witness seal.
-->
<!-- ---[ C.0: STATEMENT INDEX ]----------------------------------------- tag::statement-index[] -->
<!--
C.1 Premise Verdicts | C.2 Active T4 Closing Switch | C.3 Refs | C.4 3rd Key Seal
-->
<!-- -------------------------------------------------------------------- end::statement-index[] -->
<!-- ---[ C.1: PREMISE VERDICTS ]------------------------------ tag::statement-premise-verdict[] -->

## 4. Closing Statement & Era Bridge Seal

`omnicode/.[open-source-era]/` guarantees sovereign offline continuity for Silas Oren without
compromising repository hygiene or adding external dependencies:

* **Zero External Drift:** Zero external Go modules; zero Python runtime dependencies; zero
  committed binaries; zero raw secret values logged or written.
* **Clean Archival Seam:** Self-contained inside `omnicode/.[open-source-era]/` so it can be
  archived cleanly when MillenniumOS native weights graduate.
* **Related Anchors:** [README.adoc][era-adoc] | [../README.md][omni-readme] |
  [../.agents/README.md][bios-readme] | [era/registry.toml][era-reg] |
  [config/continuity_ladder.json][ladder-cfg] | [runners/run.sh][era-runner] |
  [runners/tui.sh][era-tui]
<!-- ---------------------------------------------------------- end::statement-premise-verdict[] -->
<!-- ---[ C.2: T4 CLOSING SWITCH ]---------------------------- tag::statement-switch-consumers[] -->

### 4.1 Active Quad-State T4 Closing Switch

* **`+1:PROCEED`:** `28/28` Go + `go.mod`, `era/registry.toml`, `continuity_ladder.json`,
  `runners/{run,tui}.sh`, `zed` JSONC, `4/4` 5-Block Modelfiles, `README.{adoc,md}`, `39` local
  MCP tools (`4` `omni-mmu` + `12` `omnicode-mcp` + `11` `omni-memory` + `12` `cpisi-airlock`),
  persistent `:11435` `cpisi-omni-era.service`, preflight & `-race` tests green
  (`OPEN_SOURCE_ERA_BRIDGE_READY`).
* **`0:AWAIT`:** Offline 4-seat local Ollama roster or Mode B seal defer (`[W-ERA-0305]`) steady.
* **`-1:ROLLBACK`:** Tight RAM clamp, failed `-race` tier, or Option A width drift repaired locally.
* **`NULL:HALT`:** External dep, secret leak, forged V2 seal, or `cipher.rs` `[E-ERA-0306]`.

`CPI- : -SI (CLEAR:AWAIT)`
<!-- --------------------------------------------------------- end::statement-switch-consumers[] -->
<!-- ---[ C.3: REFERENCE LINKS ]----------------------------------- tag::statement-back-matter[] -->

[era-adoc]: README.adoc
[omni-readme]: ../README.md
[bios-readme]: ../.agents/README.md
[era-reg]: era/registry.toml
[ladder-cfg]: config/continuity_ladder.json
[era-runner]: runners/run.sh
[era-tui]: runners/tui.sh
<!-- -------------------------------------------------------------- end::statement-back-matter[] -->
<!-- ---[ C.4: RECONCILIATION & 3RD KEY SEAL ]------------------ tag::statement-seal-third-key[] -->
<!--
Reconciles Block 5 directly with Block 1 (`Proverbs 8:12`, `Ecclesiastes 7:12`, `OMNI-SEAL-V2`)
in plain prose for everyday builders while giving systems architects a verified closing seal.
@scripture_third_key Numbers 14:18 (open:WEB) [C16.238[+++00]]
@scripture-third-key-text: "Yahweh is slow to anger, and abundant in loving kindness, forgiving
  iniquity and disobedience; and that will by no means clear [the guilty], visiting the iniquity
  of the fathers on the children, on the third and on the fourth generation."
-->
<!-- :closing-contract: archetype=md_statement|t4=4|third_key=true|ceiling_cols=100|no_leak=true -->
<!-- ----------------------------------------------------------- end::statement-seal-third-key[] -->
<!-- ================================================================== end::block-5-statement[] -->
