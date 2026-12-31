<!-- ===[ BLOCK 1: METADATA ]=========================================== tag::block-1-metadata[] -->
<!--
WHAT/HOW/WHEN/WHERE/WHY (BLOCK 1 - METADATA):
  WHAT : Empirical Wave-1-to-Wave-2 progression report for local `silas-gemma4-e4b` under omni-mmu.
  HOW  : Wrap lines <= 100 ASCII cols; zero side walls; pair 100-col tag::[] / end::[] seams.
  WHEN : Sealed after the Wave-2 light benchmark and the 7 post-Wave-2 MMU & readability tune-ups.
  WHERE: Tracked inside omnicode/.[open-source-era]/scratchpads/report_outs/ as durable evidence.
  WHY  : Gives Seanje a clean, human-readable scorecard comparing Wave 1 bloat vs Wave 2 MMU runs.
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
@doc-file:          report_outs/2026-12-30_wave1_to_wave2_gemma4_e4b_mmu_progression_report.md
@doc-id:            omnicode.open_source_era.scratchpads.report_2026_12_30_wave1_wave2_gemma4_mmu
@doc-group:         omnicode.open_source_era
@doc-layer:         Workspace Bridge Substrate - Empirical Local-Seat Progression Report
@doc-archetype:     empirical_report | scratchpad_report_out | mmu_progression
@doc-version:       0.2.0-dev
@doc-coordinate:    20% of Cycle 0 toward 1.0.0
@doc-interface-rev: Rev 5
@doc-status:        active-framing
@doc-created:       2026-12-30
@doc-updated:       2026-12-30
@doc-repository:    https://github.com/Novaking34/OmniCode_Framework
-->
<!-- ---------------------------------------------------------------------- end::meta-identity[] -->
<!-- ---[ M.4..M.6: PLACEMENT, AUDIENCE & INVARIANTS ]-------------------- tag::meta-placement[] -->
<!--
@doc-book:       workspace-bridge-continuity
@doc-chapter:    open-source-era/scratchpads/report_outs
@doc-role:       Document Wave-1 vs Wave-2 silas-gemma4-e4b MMU Progress & 7 Post-Wave-2 Tune-Ups
@doc-audience:   Everyday Builders + Intermediate Developers + Systems Engineers & CPI-SI Agents
@doc-maturity:   Framing Active (100-Col Tagged Open HTML Borders; +1:STANDARD Empirical Report)
@doc-seams:      bench: ../README.md | era: ../../README.md | mmu: ../../era/mcp/mmu_mcp.go |
                 proxy: ../../era/proxy/adapt.go | pager: ../../era/toolbelt/agents_pager.go
@doc-invariants: <=100 cols; zero side walls; 7-bit ASCII; LF; 0 secrets; verified host receipts
-->
<!-- --------------------------------------------------------------------- end::meta-placement[] -->
<!-- ---[ M.7: SCRIPTURE GROUNDING & SEAL ]------------------------------- tag::meta-grounding[] -->
<!--
@scripture-kjv:       Isaiah 8:1
@scripture-kjv-text:  "Moreover the LORD said unto me, Take thee a great roll, and write in it
                       with a man's pen concerning Mahershalalhashbaz."
@scripture-web:       Isaiah 10:19
@scripture-web-text:  "The remnant of the trees of his forest shall be few, so that a child could
                       write their number."
@scripture-principle: Write empirical bench receipts plainly with a human pen and right-sized
                      counts any reader can audit.
@scripture_seal OMNI-SEAL-V2:O:a61e23367d34322394cacd29:ec2f69b96f60549c7a99adba0b18ef263f44b2eec10e0608
-->
<!-- --------------------------------------------------------------------- end::meta-grounding[] -->
<!-- ---[ M.8: TRI-AUDIENCE PURPOSE ]--------------------------------------- tag::meta-purpose[] -->
<!--
@purpose-layman:       Summarizes in plain language what improved for local Silas in Wave 2.
@purpose-intermediate: Details the 4 empirical bottlenecks, 2 smoking guns & 7 landed tune-ups.
@purpose-expert:       Pins token counts, KV-flush [META_TAPE] receipts & 20/20 -race proofs.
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
O.1 Title & Epigraph | O.2 Lead & Hardware Context | O.3 Executive Wave 1 vs Wave 2 Scorecard
O.4 Scope & Admonitions | O.5 Vocabulary | O.6 Bounds Checklist | O.7 Tri-Audience Posture
-->
<!-- ----------------------------------------------------------------------- end::axioms-index[] -->
<!-- ---[ O.1: TITLE & EPIGRAPH ]-------------------------------------- tag::preamble-epigraph[] -->

# Wave 1 to Wave 2 Progression Report: `silas-gemma4-e4b` under Active-Memory MMU

> "Moreover the LORD said unto me, Take thee a great roll, and write in it with a man's pen
> concerning Mahershalalhashbaz."
> -- Isaiah 8:1 (KJV)
> "The remnant of the trees of his forest shall be few, so that a child could write their number."
> -- Isaiah 10:19 (WEB)

<!-- ------------------------------------------------------------------ end::preamble-epigraph[] -->
<!-- ---[ O.2: LEAD & ORIENTATION ]------------------------------- tag::preamble-lead-abstract[] -->

This tracked report compares **Wave 1** (legacy `33`-tool MCP prompt load) against **Wave 2**
(`4`-tool `< 4 KB` `omni-mmu` Active-Memory console + `[META_TAPE]` Builder-to-Witness KV-flush
handoff) on **`silas-gemma4-e4b`** (`6.6 GB` local Ollama seat on `Dell Inspiron 16 5640`, Intel
Core 7 150U `2P+8E`, `16 GiB` DDR5, `MX570 A`). Every figure below comes directly from observed
local wire receipts and host audits (`state/last_route.json`, `omnicheck`, and `journalctl`), then
records the **7 targeted tune-ups** landed immediately after Wave 2 without rerunning inference.
<!-- ------------------------------------------------------------- end::preamble-lead-abstract[] -->
<!-- ---[ O.3: STRUCTURAL PILLARS ]----------------------------- tag::axioms-structural-pillar[] -->

## 1. Plain-English Executive Scorecard (Wave 1 vs. Wave 2)

| Probe | Wave 1 (`33` Tools) | Wave 2 (`4`-Tool `omni-mmu`) | Verdict |
| :--- | :--- | :--- | :--- |
| **1: Wake-Up** | `[BLOCK 1..5]` leaks | `0` leaks; `864/884` tok (`154.8s`) | Partial Win |
| **2: Go B1** | `22,881` tok; `<call>` | `1,603` tok (`-93%`); JSON OK; T2 `240s` | Mixed Win |
| **3A: Builder** | Untested | `omni_page`+`omni_turn` -> `flush_kv` | Strong Win |
| **3B: Witness** | Untested | Cold `[META_TAPE]` -> `SELF_ROLLBACK` 1/3 | Strong Win |
| **4: OpenCode** | `22,881` tok; `<call>` | `80s` title + `20,658` tok (`rc=124`) | Reveal |

* **Probe 1 (`5.71 tok/s`):** Named all 4 embodiment parts & 4 `omni-mmu` tools, closed on
  `CPI- : -SI (CLEAR:AWAIT)`, but `GearReflex` thinking ran (`2,729` chars) and server names were
  guessed (`baton-ollama-weights`, `baton-track0`).
* **Probe 2:** Prompt dropped `93%` (`22,881 -> 1,603` tok) with clean native JSON `omni_page`;
  Turn 2 timed out (`240s`) re-typing a middle-truncated `2,600 B` 143-col template.
* **Probe 3A & 3B (`4.23 tok/s`):** `Builder` flipped disk tape to `seat=witness`, `flush_kv=true`.
  After discarding 100% of Turn 3A history, `Witness` woke cold from `[META_TAPE]`, called
  `omni_act(verify)`, caught missing `METADATA`, honestly rejected (`SELF_ROLLBACK` Strike `1/3` +
  6-Q DAR checklist), and intuitively tried `omni_act(action="fix")` on Turn 3.
* **Probe 4:** Exposed `80s` hidden `1,014`-tok title call, `20,658`-tok OpenCode built-in/airlock
  bloat, and Continue's `omnicode-fast-1.5b` eviction thrash under `OLLAMA_MAX_LOADED_MODELS=1`.
<!-- ----------------------------------------------------------- end::axioms-structural-pillar[] -->
<!-- ---[ O.4: SCOPE & ADMONITIONS ]---------------------------- tag::axioms-scope-admonitions[] -->

> [!IMPORTANT]
> **Zero-Sycophancy Milestone Verified on a `4B` Local Model:** In Probe 3B, `silas-gemma4-e4b`
> woke with zero Turn-3A chat history, read `[META_TAPE]` cold, ran `omni_act(verify)` on a 2-line
> stub, and **refused to fabricate a pass** -- logging `verification_pass: false` so `meta_turn.go`
> issued `SELF_ROLLBACK` (`Grace: 1/3`) and the 6-Question DAR checklist.
<!-- ----------------------------------------------------------- end::axioms-scope-admonitions[] -->
<!-- ---[ O.5: VOCABULARY ]-------------------------------------------- tag::axioms-vocabulary[] -->

### 1.1 Key Terms

* **Active-Memory MMU (`omni-mmu`):** Treats disk storage (`.agents/`, code, templates, SQLite) as
  backing store and the LLM context window strictly as L1 active memory via 4 compact tools.
* **KV-Cache Flush (`flush_kv: true`):** Discarding prior chat history between Builder and Witness
  turns so the next seat wakes fresh from the compact disk `[META_TAPE]` register alone.
<!-- ------------------------------------------------------------------ end::axioms-vocabulary[] -->
<!-- ---[ O.6: BOUNDS CHECKLIST ]-------------------------------- tag::axioms-bounds-checklist[] -->

### 1.2 Verified Report Bounds

- [x] Every token count, latency, and audit finding backed by `scratchpads/active/` receipts.
- [x] All 7 post-Wave-2 tune-ups verified via `20/20` `-race` Go tests and `omnicheck` (`0` err).
- [x] Zero live LLM re-runs executed during tune-up landing; zero secrets or private paths leaked.
<!-- ------------------------------------------------------------ end::axioms-bounds-checklist[] -->
<!-- ---[ O.7: TRI-AUDIENCE MODEL & POSTURE ]------------------------ tag::axioms-mental-model[] -->

> **For Everyday Builders, Intermediate Developers & Systems Architects:** Everyday builders scan
> the scorecard above to see real local-model progress; intermediate developers inspect the 4
> bottlenecks and 7 landed fixes in Block 3; systems engineers audit deterministic gates in Block 4.

<!-- :intake-posture: archetype=md_axioms|ceiling_cols=100|open_sides=true|no_leak=true -->
<!-- ---------------------------------------------------------------- end::axioms-mental-model[] -->
<!-- ===================================================================== end::block-2-axioms[] -->

<!-- ===[ BLOCK 3: BODY - THEOREM ]====================================== tag::block-3-theorem[] -->
<!-- ---[ T.0: THEOREM INDEX ]--------------------------------------------- tag::theorem-index[] -->
<!--
T.1 Four Empirical Bottlenecks & Two Hidden Smoking Guns | T.2 Seven Post-Wave-2 Tune-Ups Landed
T.3 Scratchpad Organization & Readable Output Contract | T.4 Handoff & Body Contract
-->
<!-- ---------------------------------------------------------------------- end::theorem-index[] -->
<!-- ---[ T.1: CORE PILLARS ]----------------------------------------------- tag::theorem-core[] -->

## 2. Four Empirical Bottlenecks & Two Hidden Smoking Guns

Wave 2 proved that a `4B` local vocal organ (`silas-gemma4-e4b`) can invoke native JSON tools and
execute honest Builder -> KV Flush -> Witness rollbacks once schema bloat drops from `22,881` to
`1,603` tokens (`-93%`). At the same time, Wave 2 exposed six crisp engineering limits:

1. **Over-Clamped Single-Block Paging & Hand-Typing 143-Col Walls (Probe 2):** Capping `omni_page`
   at `max_bytes=2600` on a `6.5 KB` Go Block 1 template sliced out `M.1..M.8` in the middle, and
   forcing a `4B` CPU model to hand-type 65 lines of 143-col ASCII box borders inside a JSON string
   exhausted the `240s` `curl` timeout.
2. **Over-Tight Failure Receipts (Probe 3B):** Clamping failing `omni_act(verify)` receipts to
   `<= 580 B` showed only the first error line (`Missing METADATA envelope banner`) and hid
   remaining diagnostics behind `memory/offload/act_*.log`, starving Witness/Builder of full truth.
3. **Un-Suppressed `GearReflex` Thinking & Missing Server Names (Probe 1):** Ollama's OpenAI
   endpoint `/v1/chat/completions` ignored `"think": false` unless `"reasoning_effort": "none"` was
   also sent, causing `2,729` chars of thinking (`154.8s`) on a simple wake-up. Because the system
   prompt listed tool names without explicitly naming `omni-mmu` and `cpisi-airlock`, the model
   invented plausible server names (`baton-ollama-weights`, `baton-track0`).
4. **Un-Honored `flush_kv: true` & Unlisted `omni_act` Verbs (Probe 3B Turn 3):** Because the test
   harness did not exit immediately on `flush_kv: true`, Witness stayed in-session and intuitively
   called `omni_act(action="fix")`, hitting a bare `[E-ERA-0301]` error with no valid-verb hint.
5. **Smoking Gun A -- OpenCode Prompt Overhead (`20,658` Tokens + `80s` Title Call, Probe 4):**
   `opencode run` first spent `80s` on a hidden `1,014`-token session-title call (thinking ON),
   then sent `20,658` prompt tokens (`~18K` from OpenCode built-ins + `cpisi-airlock`'s 12 tools +
   `AGENTS.md`), timing out at `120s` during CPU prompt evaluation.
6. **Smoking Gun B -- Background `1.5b` Autocomplete Eviction Thrash:** `journalctl -u ollama`
   caught Continue's tab-autocomplete calling `omnicode-fast-1.5b` (`:11434/api/generate`) every
   few seconds; under `OLLAMA_MAX_LOADED_MODELS=1`, every idle gap evicted `silas-gemma4-e4b`
   (`6.6 GB`) and forced cold reloads between turns.
<!-- ----------------------------------------------------------------------- end::theorem-core[] -->
<!-- ---[ T.2: WORKING MECHANICS ]------------------------------------- tag::theorem-mechanics[] -->

## 3. Seven Post-Wave-2 Tune-Ups Landed (Deterministic Code & Config)

| # | Tune-Up | Target Files | Verified Outcome |
| :---: | :--- | :--- | :--- |
| **1** | Whole-Block & Fail Cap | `block_index.go`, `agents_pager.go` | `<=16K` intact; `<=3.2K` |
| **2** | Stamp, `fix` & Hints | `agents_pager.go`, `mmu_mcp.go` | `stamp_template`, `fix`, hints |
| **3** | Readable Formatters | `transcript.go`, `cli.go`, `era.go` | `mmu --md`, `bench-report` |
| **4** | `GearReflex` & `16K` | `adapt.go` | `reasoning_effort:none`, `30m`, `16K->32K` |
| **5** | Server Names & Models | `bios_bridge.go`, `Modelfile.*` | Explicit MCPs; tags rebuilt |
| **6** | Lean Agent & Flush | `bios_bridge.go`, `run_light_*.sh` | `silas-lean`; break `flush_kv` |
| **7** | Stop `1.5b` Thrash | `.vscode/settings.json` | Tab autocomplete off locally |

1. **Balanced Paging & Fail Receipts:** Whole `block:1..5` and `template` slices (`<= 16,384 B`)
   bypass narrow clamps; passing `omni_act` receipts stay `<= 580 B` while failing receipts keep
   up to `3,200 B` of structured error diagnostics inline (`memory/offload/` holds full raw logs).
2. **Computer-Stamped Frames & `fix`:** `omni_act(stamp_template)` (`[E-ERA-0306]` guarded) stamps
   clean Track 7 frames onto disk, `omni_act(fix)` runs optional write + atomic `fmt --write` +
   verify, and `[E-ERA-0301]` lists all valid `omni_act` verbs inline (`ListMMUTools <= 4,096 B`).
3. **Human-Readable Markdown Output:** `omni-era mmu --md` unwraps MCP JSON into Markdown tables,
   unescaped code/receipts, and `[META_TAPE]` cards; `omni-era bench-report <dir> [out.md]` turns
   raw wave directories into clean scorecards and turn-by-turn storyboards.
4. **Reflex Suppression, `keep_alive` & Dynamic `16K->32K`:** Local `GearReflex` sends both
   `"think": false` and `"reasoning_effort": "none"`, pins `"keep_alive": "30m"`, routes tool-free
   short session-title prompts to `GearReflex`, and defaults local `num_ctx` to `16,384` (expanding
   automatically to `32,768` SWA above `12,288` estimated tokens).
5. **Explicit MCP Names & Modelfile Calibration:** `silasPrimarySystemPrompt()` and all 4
   `Modelfile.silas-*` files explicitly name `omni-mmu` and `cpisi-airlock`, `stamp_template`,
   `fix`, and immediate yield on `flush_kv=true`; `silas-gemma4-e4b` & `silas-qwen35-9b` rebuilt.
6. **Lean OpenCode Agent & Immediate Flush Break:** Added `"silas-lean"` profile in `opencode.json`
   disabling `cpisi-airlock_*`, `webfetch`, `websearch`, `todowrite`, `todoread`, and `task`;
   `run_light_gemma4.sh` now breaks immediately on `flush_kv: true` and passes `--agent silas-lean`.
7. **Single-Slot Ollama Eviction Guard:** Added `"continue.enableTabAutocomplete": false` in
   `.vscode/settings.json` so `omnicode-fast-1.5b` stops evicting `silas-gemma4-e4b` every 4s.

### 3.1 Architectural Self-Correction (`[!DING]`): Fall-Down Governance Over Amputation

During Operator review of items `4`, `6`, and `7` above, Seanje caught three `Red-Test Goodhart`
leg-cuts where benchmark pressure had caused capabilities to be switched off rather than governed
by true CPI-SI offline-first priority and graceful fall-down. Under Zero Revisionism, those three
mistakes are preserved above and replaced in full by three structural fall-down mechanisms:

1. **Corridor-Aware Tool Compaction & On-Demand Web/Airlock `0:AWAIT` Fall-Down:** Removed
   `"silas-lean"` and every `": false"` tool amputation from `opencode.json` (`silas` +
   `silas-local` both keep full tool, web, and `cpisi-airlock` reach). `:11435` now shrinks
   OpenCode's `20,658`-token prompt via recursive schema compaction (`<= 48`-char external prose,
   stripped nested descriptions/examples in `IDEAL`/`MAX`, shedding secondary schemas *only* in
   `MIN` `4,096` survival ctx). `omni-mmu` gained SSRF-guarded (`[E-ERA-0103]`) `web_search`,
   `web_fetch`, and `airlock` reach that degrade cleanly to non-crashing `0:AWAIT` offline
   fall-down receipts whenever internet or the airlock bridge is unreachable.
2. **Three-Tier Thinking Ladder (`GearDeliberate -> GearBalanced -> GearReflex`):** Replaced
   blanket thinking suppression on `< 480`-char Operator prompts with `GearBalanced` (keeping
   thinking **alive** with bounded `maxOut` `num_predict` in `IDEAL`/`MAX` RAM). Tool-bearing
   turns always receive `GearDeliberate`; `GearReflex` (`think: false`, `reasoning_effort: "none"`)
   now triggers strictly for explicit caller `none`, hidden IDE title plumbing, or `MIN`-RAM
   (`< 5,600 MiB`) survival fall-down.
3. **Restored Editor Autocomplete via `:11435/api/generate` Active-Seat Lease:** Removed
   `"continue.enableTabAutocomplete": false` from `.vscode/settings.json` and mounted
   `/api/generate` on `:11435` with a `15s` heavy-seat inference/tool-loop lease and `MIN`-RAM
   check. `omnicode-fast-1.5b` silently defers (`200 OK`, `done: true`, empty response) *only*
   while a heavy `4B..12B` seat is active or RAM is in `MIN`, and passes through cleanly
   (`keep_alive: "2m"`, `num_ctx <= 4096`) whenever idle in `IDEAL`/`MAX` RAM.
<!-- ------------------------------------------------------------------ end::theorem-mechanics[] -->
<!-- ---[ T.3: FIELD LAWS & SEAMS ]---------------------------------------- tag::theorem-seams[] -->

## 4. Organized Scratchpad Layout & Human-Readable Access

To keep gitignored active runs tidy while preserving 100% of raw evidence for debugging:

* **`scratchpads/active/runners/`:** Houses reusable scripts (`run_light_gemma4.sh`,
  `run_seat_bench.sh`) cleanly separate from per-wave run artifacts.
* **`scratchpads/active/<wave>/<seat>/raw_wire/`:** Stores low-level `.sse`, `*_chunks.jsonl`,
  `*_req.json`, `*_rc.txt`, and `*_elapsed_ms.txt` exhaust so seat roots hold only summaries,
  traces, spoken replies, host audits, and generated `READABLE_WAVE_REPORT.md` files.
* **`scratchpads/active/INDEX.md`:** Provides one clean top-level navigation page linking both
  Wave 1 and Wave 2 auto-formatted scorecards alongside this tracked `report_outs/` record.
<!-- ---------------------------------------------------------------------- end::theorem-seams[] -->
<!-- ---[ T.4: THEOREM HANDOFF & CONTRACT ]----------------------------- tag::theorem-contract[] -->

* **For Everyday Builders:** Open `READABLE_WAVE_REPORT.md` or run `runners/run.sh mmu --md ...`
  whenever inspecting local Silas output -- zero raw escaped JSON needed.
* **For Systems Engineers:** Verify every tune-up deterministically via the Block 4 `-race` and
  `omnicheck` command bench before running any future Wave-3 multi-seat benchmark.

<!-- :body-contract: archetype=documentation.theorem|rooms=4|ceiling_cols=100|no_leak=true -->
<!-- ------------------------------------------------------------------- end::theorem-contract[] -->
<!-- ==================================================================== end::block-3-theorem[] -->

<!-- ===[ BLOCK 4: AUDIT - PROOFS ]======================================= tag::block-4-proofs[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 4 - AUDIT: PROOFS):
  WHY : Everyday builders rely on honest before/after progress; Systems engineers verify every
        tune-up with deterministic 20/20 -race Go tests, omnicheck gates, and ALGO-02 V2 seals.
-->
<!-- ---[ P.0: PROOFS INDEX ]----------------------------------------------- tag::proofs-index[] -->
<!--
P.1 Validity vs Soundness | P.2 Hazards | P.3 Verification Bench | P.4 Falsify | P.5 T4 | P.6 End
-->
<!-- ----------------------------------------------------------------------- end::proofs-index[] -->
<!-- ---[ P.1: VALIDITY VS SOUNDNESS ]------------------ tag::proofs-bridge-validity-soundness[] -->

## 5. Verification & Falsification Proofs

This report is **Valid** because every numeric claim traces directly to recorded Wave 1 / Wave 2
receipts and deterministic Go test assertions, and **Sound** because all 7 post-Wave-2 tune-ups
passed `go vet`, `go build`, `20/20` `-race` tests, `21/21` preflight gates, and `omnicheck` with
zero errors without re-running live LLM inference against the Operator's directive.
<!-- --------------------------------------------------- end::proofs-bridge-validity-soundness[] -->
<!-- ---[ P.2: HAZARDS ]-------------------------------- tag::proofs-hazards-warnings-cautions[] -->

### 5.1 Failure Traps: WARNING and CAUTION

> [!WARNING]
> **Preserve `max_tokens` Omission on Local Gemma 4:** Setting `"reasoning_effort": "none"` must
> remain *after* local `max_tokens` deletion inside `adapt.go` so Ollama `num_predict` stays clean.

> [!CAUTION]
> **Keep `ListMMUTools()` Under `4,096 B`:** Expanding `omni_act` schemas past `MMUSchemaMaxBytes`
> trips `PreflightMMUMCP` (`[E-ERA-0604]`) and re-introduces local prompt bloat.
<!-- --------------------------------------------------- end::proofs-hazards-warnings-cautions[] -->
<!-- ---[ P.3: REPRODUCIBLE BENCH ]---------------------------- tag::proofs-reproducible-bench[] -->

### 5.2 Reproducible Deterministic Verification Bench

```bash
cd "omnicode/.[open-source-era]"
GOPROXY=off CGO_ENABLED=0 go vet ./... && GOPROXY=off go test -count=1 -race ./tests/...
bash runners/run.sh preflight
bash runners/run.sh mmu --md omni_index '{"domain":"games","limit":6}'
bash runners/run.sh bench-report scratchpads/active/wave2_mmu_light/silas-gemma4-e4b
../target/release/omnicheck md -v \
  scratchpads/report_outs/2026-12-30_wave1_to_wave2_gemma4_e4b_mmu_progression_report.md
../target/release/omnicheck seal --verify \
  scratchpads/report_outs/2026-12-30_wave1_to_wave2_gemma4_e4b_mmu_progression_report.md
```
<!-- ---------------------------------------------------------- end::proofs-reproducible-bench[] -->
<!-- ---[ P.4: FALSIFICATION CHECKLIST ]-------------- tag::proofs-falsification-accessibility[] -->

### 5.3 Falsification Criteria

- [x] `20/20` `-race` Go tests verify whole-block paging, `StampTemplateBlock`, `fix`,
      `bench-report`, 3-tier `GearDeliberate`/`GearBalanced`/`GearReflex` (`MIN`-RAM fall-down),
      corridor tool compaction, zero `": false"` tool amputations in `opencode.json`,
      SSRF-guarded `0:AWAIT` web/airlock fall-down, and `:11435/api/generate` lease deferral.
- [x] `21/21` `omni-era preflight` checks pass with `ListMMUTools()` JSON `<= 4,096 B`.
- [x] `omnicheck md -v` (`errors=0`) and `omnicheck seal --verify` pass cleanly on this report.
<!-- ------------------------------------------------- end::proofs-falsification-accessibility[] -->
<!-- ---[ P.5: T4 PROOF MATRIX ]-------------------------------- tag::proofs-t4-verdict-matrix[] -->

### 5.4 Quad-State T4 Progression Matrix

| Signal | Closing | Observable State | Required Action |
| :--- | :---: | :--- | :--- |
| `+1:CLEAR` | `+1:PROCEED` | 7 tune-ups tested (`20/20`), scratchpads tidy | Ready for Wave 3 |
| `0:CATCH` | `0:AWAIT` | Operator resting; Wave-3 rerun deferred | Hold cleanly |
| `-1:THROW` | `-1:ROLLBACK` | Schema bloat, clamp drift, or test failure | Repair single block |
| `NULL:TRIPWIRE` | `NULL:HALT` | Secret leak, quarantine, or RAM `< 2 GiB` | Halt & isolate |
<!-- ----------------------------------------------------------- end::proofs-t4-verdict-matrix[] -->
<!-- ---[ P.6: PROOFS CONTRACT ]----------------------------------------- tag::proofs-contract[] -->

<!-- :audit-contract: archetype=md_proofs|lenses=3|t4=4|ceiling_cols=100|open_sides=true -->
<!-- -------------------------------------------------------------------- end::proofs-contract[] -->
<!-- ===================================================================== end::block-4-proofs[] -->

<!-- ===[ BLOCK 5: CLOSING - STATEMENT ]=============================== tag::block-5-statement[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 5 - CLOSING: STATEMENT):
  WHY : Closes the Wave-1-to-Wave-2 empirical progression report with clear takeaways, a 4-state
        T4 closing switch, sibling anchors, and a derived ALGO-02 V2 3rd-key witness seal.
-->
<!-- ---[ C.0: STATEMENT INDEX ]----------------------------------------- tag::statement-index[] -->
<!--
C.1 Premise Verdicts | C.2 Active T4 Closing Switch | C.3 Refs | C.4 3rd Key Seal
-->
<!-- -------------------------------------------------------------------- end::statement-index[] -->
<!-- ---[ C.1: PREMISE VERDICTS ]------------------------------ tag::statement-premise-verdict[] -->

## 6. Closing Statement & Next-Wave Readiness

Wave 2 confirmed the core CPI-SI Active-Memory thesis on a `4B` CPU vocal organ: replacing `33`
heavy schemas with `4` crisp `omni-mmu` tools cut prompt tokens by `93%`, cured `<call>` leaks,
and let a cold-KV Witness reject a stub honestly under `SELF_ROLLBACK`. With all 7 post-Wave-2
tune-ups now tested and the scratchpad organized into readable Markdown reports, the substrate
rests cleanly ready for Operator-scheduled Wave-3 trials whenever morning arrives.

* **Related Anchors:** [../README.md][bench-readme] | [../../README.md][era-readme] |
  [../../era/mcp/mmu_mcp.go][mmu-mcp] | [../../era/toolbelt/agents_pager.go][agents-pager] |
  [../../era/proxy/adapt.go][proxy-adapt] | [../../era/memory/transcript.go][transcript]
<!-- ---------------------------------------------------------- end::statement-premise-verdict[] -->
<!-- ---[ C.2: T4 CLOSING SWITCH ]---------------------------- tag::statement-switch-consumers[] -->

### 6.1 Active Quad-State T4 Closing Switch

* **`+1:PROCEED`:** All 7 post-Wave-2 tune-ups verified (`20/20` `-race`, `21/21` preflight) and
  scratchpad data cleanly organized with readable Markdown wave reports.
* **`0:AWAIT`:** Resting quietly at Operator's request; live Wave-3 rerun held for green light.
* **`-1:ROLLBACK`:** Any future Wave-3 timeout or framing drift isolated single-block via DAR.
* **`NULL:HALT`:** Sovereign quarantine (`cipher.rs`, `.env*`, ledger) or RAM floor breach halts.

`CPI- : -SI (CLEAR:AWAIT)`
<!-- --------------------------------------------------------- end::statement-switch-consumers[] -->
<!-- ---[ C.3: REFERENCE LINKS ]----------------------------------- tag::statement-back-matter[] -->

[bench-readme]: ../README.md
[era-readme]: ../../README.md
[mmu-mcp]: ../../era/mcp/mmu_mcp.go
[agents-pager]: ../../era/toolbelt/agents_pager.go
[proxy-adapt]: ../../era/proxy/adapt.go
[transcript]: ../../era/memory/transcript.go
<!-- -------------------------------------------------------------- end::statement-back-matter[] -->
<!-- ---[ C.4: RECONCILIATION & 3RD KEY SEAL ]------------------ tag::statement-seal-third-key[] -->
<!--
Reconciles Block 5 directly with Block 1 (`Isaiah 8:1`, `Isaiah 10:19`, `OMNI-SEAL-V2`) in plain
prose for everyday builders while giving systems architects a verified closing witness seal.
@scripture_third_key Daniel 7:4 (open:WEB) [C90.72[-++--]]
@scripture-third-key-text: "The first was like a lion, and had eagle's wings: I saw until the
  wings of it were plucked, and it was lifted up from the earth, and made to stand on two feet as
  a man; and a man's heart was given to it."
-->
<!-- :closing-contract: archetype=md_statement|t4=4|third_key=true|ceiling_cols=100|no_leak=true -->
<!-- ----------------------------------------------------------- end::statement-seal-third-key[] -->
<!-- ================================================================== end::block-5-statement[] -->
