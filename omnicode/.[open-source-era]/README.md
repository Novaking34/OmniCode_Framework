<!--
================================================================================
BLOCK 1: METADATA BLOCK
( Open-Source-Era Continuity Substrate: Gemma 4 Primary + Qwen 3.5 Fallback )
================================================================================
@project       OmniCode Framework / Big House Ecosystem
@file          omnicode/.[open-source-era]/README.md
@id            omnicode.open_source_era.readme
@layer         Workspace Bridge Substrate - Hybrid Online/Offline Model Router
@archetype     operational | zero_dep_go_bridge
@version       0.1.3-dev
@interface_rev Rev 5
@created       2026-12-19
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode + .agents/ Cognitive BIOS + Ollama + OpenCode
@role          Host Silas Oren Across Online Gemma 4 & Offline Local Weights
@maturity      Rev 5 Operational Bridge (Temporary Until Native MillenniumOS)
@chassis       0-dep Go 1.26 stdlib | external cache build | zero Python runtime
@seams         bios: ../.agents/README.md |
               host: ../.agents/host/hardware_calibration.json |
               config: ./config/continuity_ladder.json |
               runner: ./runners/run.sh
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, <=80 col walls).
               2. Zero compiled binaries or secrets committed inside repo.
               3. Non-headless safety floor: >=3,072 MiB RAM and >=350 MiB
                  display VRAM floor (1,387 MiB compute VRAM on MX570 A).
               4. Seamless Online -> Offline fall-down: if internet is down or
                  an online key/quota fails, router drops cleanly to local
                  Ollama without crashing CLI or IDE sessions.
================================================================================
-->

# `omnicode/.[open-source-era]/` — CPI-SI Continuity Substrate

> **Philosophy:** Not *"cloud is bad"* — rather, ***"if the internet is down, Silas still runs locally."*** This self-contained era-scoped bridge connects `.agents/` (`silas_oren/profile.md`, `skills/`, `tools/cpi-si/`) to open-weight multimodal models across both CLI (`opencode`) and IDE surfaces without bloating the 6-mirror `.agents/` BIOS.

---

<!--
================================================================================
BLOCK 2: OPENING BLOCK
( Continuity Ladder Topology & Hardware Calibration Guardrails )
================================================================================
-->

## Block 2 (Opening): Continuity Ladder Overview

| Track | Rung 3 (Online Peak) | Rung 2 (Local Multimodal) | Rung 1 (Emergency Floor) |
| :--- | :--- | :--- | :--- |
| **`gemma` (Primary)** | Google AI Studio `gemma-4-31b-it` (reuses `.env` `GEMINI_API_KEY` — supports Google AI Studio `AQ.` Auth Keys & restricted `AIza` keys via dual `x-goog-api-key` + `Authorization: Bearer` headers; optional Vertex / Ollama Cloud / OpenRouter / OpenCode Go slots dormant until keys set) | `silas-gemma4-e4b` (`gemma4:e4b`, Apache 2.0, Text + Vision + Audio + Tools) -> `silas-qwen35-9b` (`qwen3.5:9b`, Text + Vision + Tools) | `omnicode-architect-7b` -> `omnicode-fast-1.5b` |
| **`qwen` (CPI-SI Bench)** | Optional OpenRouter / Ollama Cloud Qwen (if key present) | `silas-qwen35-9b` (`qwen3.5:9b`, Apache 2.0, Text + Vision/OCR + Native Tools) | `omnicode-architect-7b` -> `omnicode-fast-1.5b` |

* **Hardware Guards & MIN/IDEAL/MAX Corridor (`Inspiron 16 5640`):** Every request checks `/proc/meminfo` against the `3,072 MiB` desktop reserve (`350 MiB` display VRAM floor). Local `num_ctx` scales across `4096 MIN (<5,600 MiB)` / `16384 IDEAL` / `32768 MAX (>=8,704 MiB)`; online cloud Gemma 4 runs `32K/96K/128K` context (`2K/16K/32K` output) with official Gemma 4 sampling (`temperature=1.0`, `top_p=0.95`, `top_k=64`), AI Studio `reasoning_effort` normalization, and multi-turn historical `<thought>` stripping.
* **Durable Memory Index (`omni-memory` MCP + Pre-Compaction Auto-Harvest):** Stores model-authored and operator-authored memory cards (`memory/memory_entries.json`), delta-indexes `omnicode/.agents/` (`memory/corpus_delta.json`), and harvests turns evicted by Stage-2 auto-compaction into searchable shards via `omni-era mcp-memory` (`memory_store`, `memory_search`, `memory_get`, `memory_status`), `omni-era memory ...`, and `:11435/v1/memory/*`.
* **BIOS & `agents-cli` Projection:** `omni-era sync-bios` pulls a fresh `< 2 KB` live snapshot from `cpi-si boot`, refreshes the `.agents/` delta memory corpus, composes `< 5 KB` `AGENTS.md` + `opencode.json` (with multimodal capabilities & `omni-memory` MCP), and links all CPI-SI, OmniCode, and `google-agents-cli-*` skills while reporting Google Cloud project/ADC status in `omni-era doctor`.

---

<!--
================================================================================
BLOCK 3: BODY BLOCK
( CLI Entrypoints, IDE Integration & Subcommands )
================================================================================
-->

## 1. Quick Commands

```bash
# Check online/offline health, redacted .env keys, Ollama models & RAM guard
omni-era doctor

# Sync .agents/ Cognitive BIOS (AGENTS.md + on-demand skills + opencode.json)
omni-era sync-bios

# Build calibrated local Ollama tags (silas-gemma4-e4b & silas-qwen35-9b)
omni-era build-models

# Launch interactive OpenCode CLI wired to Silas Oren (Gemma 4 primary)
gemma

# Launch interactive OpenCode CLI wired to Silas Oren (Qwen 3.5 CPI-SI bench)
qwen

# Inspect, sync, store, or search the Durable Memory Index
omni-era memory status
omni-era memory sync
omni-era memory search "bedrock time"

# Run the built-in 0-dep Go Stdio MCP Memory Index server
omni-era mcp-memory

# Run Continuity Router daemon directly on http://127.0.0.1:11435
omni-era serve
```

## 2. IDE Integration (`Antigravity IDE` / VS Code-Compatible)

* **Integrated Terminal Profiles (`.vscode/settings.json`):** Open the terminal dropdown and select **`CPI-SI Open-Era (Gemma 4 Primary)`** or **`CPI-SI Open-Era (Qwen 3.5 Test Bench)`**.
* **Workspace Tasks (`.vscode/tasks.json`):** Run `Open-Era: Doctor & Continuity Ladder Status`, `Open-Era: Sync .agents Cognitive BIOS`, or `Open-Era: Launch Continuity Router (:11435)`.
* **OpenAI-Compatible Endpoint:** Any editor extension supporting OpenAI-compatible endpoints (e.g., OpenCode IDE bridge, Cline, or legacy Continue via `ide/continue_provider_snippet.yaml`) connects to `http://127.0.0.1:11435/v1` with models `silas-gemma`, `silas-gemma-fast`, `silas-qwen`, `silas-local-gemma4`, and `silas-local-qwen35`.

---

<!--
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Zero-Dep Go Verification & Offline Fall-Down Testing )
================================================================================
-->

## Block 4 (Audit): Verification Commands

```bash
cd "omnicode/.[open-source-era]"
CGO_ENABLED=0 go list -m all
CGO_ENABLED=0 go vet ./...
go test -v -count=1 -race ./tests/...
../target/release/omnicheck fmt --check go.mod era/*.go cmd/omni-era/main.go tests/unit/era_test.go
../target/release/omnicheck go -v -s go.mod era/*.go cmd/omni-era/main.go tests/unit/era_test.go
./runners/run.sh preflight
./runners/run.sh doctor
```

---

<!--
================================================================================
BLOCK 5: CLOSING BLOCK
( Invariant Guarantees & Status Seal )
================================================================================
-->

## Block 5 (Closing): Era Bridge Seal

* Zero external Go dependencies; zero Python runtime dependencies; zero committed binaries; zero secret values logged.
* Self-contained inside `omnicode/.[open-source-era]/` so it can be archived cleanly when MillenniumOS native weights graduate.
* **Status:** `OPEN_SOURCE_ERA_BRIDGE_READY (+1:PROCEED)`
