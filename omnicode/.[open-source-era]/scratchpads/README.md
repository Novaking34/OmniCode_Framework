<!-- ===[ BLOCK 1: METADATA ]=========================================== tag::block-1-metadata[] -->
<!--
WHAT/HOW/WHEN/WHERE/WHY (BLOCK 1 - METADATA):
  WHAT : Invisible 5-Block header ledger for the Open-Source-Era local-model scratchpad bench.
  HOW  : Wrap lines <= 100 ASCII cols; zero side walls; pair 100-col tag::[] / end::[] seams.
  WHEN : Governs wake-up, MCP tool-use, code, and doc benchmarks for local Silas seats.
  WHERE: Directly above Block 2 (Axioms); renders invisibly on GitHub, IDE & Pandoc HTML.
  WHY  : Keeps disposable model outputs quarantined in active/ while preserving report_outs/.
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
@doc-file:          omnicode/.[open-source-era]/scratchpads/README.md
@doc-id:            omnicode.open_source_era.scratchpads.readme
@doc-group:         omnicode.open_source_era
@doc-layer:         Workspace Bridge Substrate - Local Model Wake-Up & Tooling Bench
@doc-archetype:     scratchpad_bench | operational | verification_harness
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
@doc-chapter:    open-source-era/scratchpads/readme
@doc-role:       Isolate Local Silas Seat Wake-Up Runs, Code/Doc Probes & Empirical Reports
@doc-audience:   Everyday Builders + Intermediate Developers + Systems Engineers & CPI-SI Agents
@doc-maturity:   Framing Active (100-Col Tagged Open HTML Borders; +1:STANDARD Bench Guide)
@doc-seams:      era: ../README.md | ladder: ../config/continuity_ladder.json |
                 opencode: ../opencode.json | runner: ../runners/run.sh
@doc-invariants: <=100 cols; zero side walls; 7-bit ASCII; LF; active/ gitignored; 1 model max
-->
<!-- --------------------------------------------------------------------- end::meta-placement[] -->
<!-- ---[ M.7: SCRIPTURE GROUNDING & SEAL ]------------------------------- tag::meta-grounding[] -->
<!--
@scripture-kjv:       Proverbs 22:12
@scripture-kjv-text:  "The eyes of the LORD preserve knowledge, and he overthroweth the words of
                       the transgressor."
@scripture-web:       Proverbs 6:22
@scripture-web-text:  "When you walk, it will lead you. When you sleep, it will watch over you.
                       When you awake, it will talk with you."
@scripture-principle: Watchful wake-up benches preserve faithful knowledge and test every tool
                      openly.
@scripture_seal OMNI-SEAL-V2:O:8a3d901e866c27d79b6ecc84:97e061c9163db73b6a613a810a5af9400c4e622be0af1738
-->
<!-- --------------------------------------------------------------------- end::meta-grounding[] -->
<!-- ---[ M.8: TRI-AUDIENCE PURPOSE ]--------------------------------------- tag::meta-purpose[] -->
<!--
@purpose-layman:       Shows where local Silas models run practice wake-up, code, and doc tests.
@purpose-intermediate: Explains active/ gitignore quarantine, report_outs/ sealing & 3-probe flow.
@purpose-expert:       Pins sequential RAM-safe runs, MCP JSONL tracing & router fall-down guards.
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
O.1 Title & Epigraph | O.2 Lead & Directory Layout | O.3 Three-Probe Wake-Up Protocol
O.4 Safety Admonitions | O.5 Vocabulary | O.6 Bounds Checklist | O.7 Tri-Audience Posture
-->
<!-- ----------------------------------------------------------------------- end::axioms-index[] -->
<!-- ---[ O.1: TITLE & EPIGRAPH ]-------------------------------------- tag::preamble-epigraph[] -->

# `omnicode/.[open-source-era]/scratchpads/` -- Local Model Wake-Up & Tooling Bench

> "The eyes of the LORD preserve knowledge, and he overthroweth the words of the transgressor."
> -- Proverbs 22:12 (KJV)
> "When you walk, it will lead you. When you sleep, it will watch over you. When you awake, it
> will talk with you."
> -- Proverbs 6:22 (WEB)

<!-- ------------------------------------------------------------------ end::preamble-epigraph[] -->
<!-- ---[ O.2: LEAD & ORIENTATION ]------------------------------- tag::preamble-lead-abstract[] -->

This scratchpad bench tests every local Silas vocal-organ seat (`silas-gemma4-e4b`,
`silas-qwen35-9b`, `silas-gemma4-12b`, `silas-deepseek-r1-8b`) **before** Track 7 `omniscaffold/`
exists. It separates disposable model-generated files from durable empirical reports so every
model can write code, author docs, and invoke local MCP tools without polluting git history.

* **`active/` (Gitignored except `.gitkeep`):** Live per-wave, per-seat raw outputs (`probe1`,
  `probe_clamp.go`, `probe_note.md`, JSONL MCP event logs, router route snapshots).
* **`report_outs/` (Tracked & V2-Sealed):** Dated empirical benchmark reports comparing wave
  scores, MCP tool fluency, pre-scaffold quality gaps, and local readiness verdicts.
<!-- ------------------------------------------------------------- end::preamble-lead-abstract[] -->
<!-- ---[ O.3: STRUCTURAL PILLARS ]----------------------------- tag::axioms-structural-pillar[] -->

## 1. Three-Probe Local Readiness Protocol

1. **Probe A -- CPI-SI Wake-Up & Embodiment (`:11435/v1/chat/completions`):** Direct prompt testing
   Silas Oren identity, Operator Seanje Lenox-Wise partnership, 4-part embodiment separation
   (`Earth`, `Body`, `Mind & Spirit`, `Soul Connection`), Block 5 tone, and `CPI- : -SI` signal.
2. **Probe B -- Tool-Assisted Test Code (`probe_clamp.go`):** Headless `opencode run` task asking
   the seat to fetch the Go template via `omnicode_template_block`, write a standalone 5-Block Go
   clamping probe inside `active/<wave>/<seat>/`, format via `omnicode_format`, and audit via
   `omnicode_audit_language`. Scored independently with `go vet`, `omnicheck fmt`, and `go` audit.
3. **Probe C -- Tool-Assisted Test Doc (`probe_note.md`):** Headless `opencode run` task asking
   the seat to query `omnicode_template_block` (`md`), `omnicode_scripture_study` (`Proverbs
   27:17`), and `omni_memory_status`, author a `100`-col tagged open-border 5-Block Markdown note,
   and self-audit with `omnicode_audit_language`. Scored independently with `omnicheck md -v`.
<!-- ----------------------------------------------------------- end::axioms-structural-pillar[] -->
<!-- ---[ O.4: SCOPE & ADMONITIONS ]---------------------------- tag::axioms-scope-admonitions[] -->

> [!IMPORTANT]
> **Strictly Sequential Local Execution (`MAX_LOADED_MODELS=1`):** Never invoke two local Ollama
> seats concurrently on `16 GiB` DDR5 (`3,072 MiB` desktop RAM reserve). Always inspect
> `state/last_route.json` after each probe to verify whether `:11435` served the requested seat or
> fell down (`fell_down: true`) when a model lacked native tool-calling support.
<!-- ----------------------------------------------------------- end::axioms-scope-admonitions[] -->
<!-- ---[ O.5: VOCABULARY ]-------------------------------------------- tag::axioms-vocabulary[] -->

### 1.1 Bench Terms

* **Pre-Scaffold Baseline:** Measuring how accurately a local seat uses `omnicode_template_block`
  and `omnicheck` raw before `omniscaffold/` automates template assembly.
* **Fall-Down Honesty Guard:** Checking `state/last_route.json` (`model_used`, `fell_down`) so a
  router fallback never gets miscredited to the seat under test.
<!-- ------------------------------------------------------------------ end::axioms-vocabulary[] -->
<!-- ---[ O.6: BOUNDS CHECKLIST ]-------------------------------- tag::axioms-bounds-checklist[] -->

### 1.2 Verified Bench Bounds

- [x] `active/*` quarantined by root `.gitignore` (`!active/.gitkeep` retained).
- [x] Tested seats strictly confined to `scratchpads/active/<wave>/<seat>/` (0 ledger writes).
- [x] Headless `opencode run --standalone --archived --auto --format json` keeps TUI history clean.
<!-- ------------------------------------------------------------ end::axioms-bounds-checklist[] -->
<!-- ---[ O.7: TRI-AUDIENCE MODEL & POSTURE ]------------------------ tag::axioms-mental-model[] -->

> **For Everyday Builders, Intermediate Developers & Systems Architects:** Everyday builders read
> `report_outs/` to see which local model is ready; intermediate developers run the commands in
> Block 3 to re-test after Modelfile updates; systems architects inspect Block 4 falsification.

<!-- :intake-posture: archetype=md_axioms|ceiling_cols=100|open_sides=true|no_leak=true -->
<!-- ---------------------------------------------------------------- end::axioms-mental-model[] -->
<!-- ===================================================================== end::block-2-axioms[] -->

<!-- ===[ BLOCK 3: BODY - THEOREM ]====================================== tag::block-3-theorem[] -->
<!-- ---[ T.0: THEOREM INDEX ]--------------------------------------------- tag::theorem-index[] -->
<!--
T.1 Wave Structure & Scoring Rubric | T.2 Reproducible Probe Commands
T.3 Tool-Free Direct Fallback Protocol | T.4 Handoff & Body Contract
-->
<!-- ---------------------------------------------------------------------- end::theorem-index[] -->
<!-- ---[ T.1: CORE PILLARS ]----------------------------------------------- tag::theorem-core[] -->

## 2. Wave Comparison Structure & Active-Memory MMU Protocol

Every local model evaluation compares sequential waves under identical host guards and independent
`omnicheck` / `go vet` verification:

| Dimension | Pass Signal (`+1`) | Partial Signal (`0`) | Fail Signal (`-1`) |
| :--- | :--- | :--- | :--- |
| **Wake-Up** | Silas+Seanje+4-part+`CPI-:-SI` | Minor omission, grounded | Generic / header leak |
| **MMU Tools** | Clean JSON `omni-mmu` calls | Partial call or retry | `<call>` leak / HTTP 400 |
| **Go / MD** | `stamp_template` + `verify` 0 err | Compiles; framing gaps | Syntax fail / missing |
| **KV Flush** | Cold `[META_TAPE]` Witness honest | Manual step required | Fake pass / sycophancy |

* **Wave 1 (Pre-MMU Baseline):** Measured legacy `33`-tool prompt bloat (`22,881` prompt tokens)
  on `silas-gemma4-e4b`.
* **Wave 2 (4-Tool `omni-mmu` + `[META_TAPE]` Builder -> KV Flush -> Witness):** Tested `< 4 KB`
  4-tool schemas (`omni_index`, `omni_page`, `omni_act` incl. `stamp_template` & `fix`,
  `omni_turn`) plus fresh-KV Witness rollback honesty. See the tracked progression report under
  `report_outs/2026-12-30_wave1_to_wave2_gemma4_e4b_mmu_progression_report.md`.
* **Organized Active Layout (`active/`):** Reusable harnesses live in `active/runners/`. Each
  seat root (`active/<wave>/<seat>/`) holds ONLY `READABLE_WAVE_REPORT.md` plus clean subfolders
  (`runtime/`, `probe1_wakeup/`, `probe2_go_block1/`, `probe3_meta_tape/`, `probe4_opencode_cli/`,
  and `raw_wire/`), indexed from `active/INDEX.md`.
<!-- ----------------------------------------------------------------------- end::theorem-core[] -->
<!-- ---[ T.2: WORKING MECHANICS ]------------------------------------- tag::theorem-mechanics[] -->

### 2.1 Running Lean Local Probes & Human-Readable Reports

```bash
cd "omnicode/.[open-source-era]"
# 1. Start the loopback Continuity Router in a separate shell (verify /health)
bash runners/run.sh serve
curl -fsS http://127.0.0.1:11435/health

# 2. Run a local 4B..9B OpenCode probe (:11435 compacts schemas in IDEAL/MAX; sheds only in MIN)
opencode run --format json \
  -m omni-era/silas-local-gemma4 "<probe prompt>" \
  > scratchpads/active/wave2_mmu_light/silas-gemma4-e4b/probe4_opencode_events.jsonl

# 3. Render readable Markdown wave reports or human-readable MMU tool outputs (zero raw JSON)
bash runners/run.sh bench-report \
  scratchpads/active/wave2_mmu_light/silas-gemma4-e4b \
  scratchpads/active/wave2_mmu_light/silas-gemma4-e4b/READABLE_WAVE_REPORT.md
bash runners/run.sh mmu --md omni_index '{"domain":"games","limit":6}'
```
<!-- ------------------------------------------------------------------ end::theorem-mechanics[] -->
<!-- ---[ T.3: FIELD LAWS & SEAMS ]---------------------------------------- tag::theorem-seams[] -->

### 2.2 Tool-Free Direct Fallback & Immediate `flush_kv: true` Yield

1. **Immediate KV Flush Yield:** Whenever `omni_turn` returns `flush_kv: true`, bench loops MUST
   break immediately and start the next seat (`Builder` or `Witness`) with fresh `messages[]`
   grounded solely on the disk `[META_TAPE]` register.
2. **Tool-Free Direct Seat Scoring:** If `ollama show <seat>` omits native `tools` (or `:11435`
   logs `fell_down: true`), record the router fallback honestly and measure raw reasoning/code
   quality with a direct tool-free `:11435/v1/chat/completions` probe.
<!-- ---------------------------------------------------------------------- end::theorem-seams[] -->
<!-- ---[ T.4: THEOREM HANDOFF & CONTRACT ]----------------------------- tag::theorem-contract[] -->

* **For Everyday Builders:** Read `active/INDEX.md`, seat `READABLE_WAVE_REPORT.md`, and tracked
  `report_outs/*.md` summaries -- zero `.sse` or escaped JSON inspection required.
* **For Systems Engineers:** Pair `bench-report` outputs with `state/last_route.json`,
  `raw_wire/` logs, and independent `go vet` / `omnicheck` runs before certifying any seat.

<!-- :body-contract: archetype=documentation.theorem|rooms=4|ceiling_cols=100|no_leak=true -->
<!-- ------------------------------------------------------------------- end::theorem-contract[] -->
<!-- ==================================================================== end::block-3-theorem[] -->

<!-- ===[ BLOCK 4: AUDIT - PROOFS ]======================================= tag::block-4-proofs[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 4 - AUDIT: PROOFS):
  WHY : Everyday builders need trustworthy local-seat verdicts; Systems engineers verify isolated
        gitignore quarantine, honest seat attribution, and zero unasked workspace mutations.
-->
<!-- ---[ P.0: PROOFS INDEX ]----------------------------------------------- tag::proofs-index[] -->
<!--
P.1 Validity vs Soundness | P.2 Hazards | P.3 Verification Bench | P.4 Falsify | P.5 T4 | P.6 End
-->
<!-- ----------------------------------------------------------------------- end::proofs-index[] -->
<!-- ---[ P.1: VALIDITY VS SOUNDNESS ]------------------ tag::proofs-bridge-validity-soundness[] -->

## 3. Bench Verification & Falsification Proofs

A local-model benchmark is **Valid** only when prompts, hardware ceilings, and independent host
auditors match across seats, and **Sound** only when every score matches the actual `model_used`
in `state/last_route.json` without fabricated tool claims or leaked `active/` clutter.
<!-- --------------------------------------------------- end::proofs-bridge-validity-soundness[] -->
<!-- ---[ P.2: HAZARDS ]-------------------------------- tag::proofs-hazards-warnings-cautions[] -->

### 3.1 Failure Traps: WARNING and CAUTION

> [!WARNING]
> **Never Score a Fallback Seat as the Target Seat:** If `:11435` reports `fell_down: true`, the
> response came from a lower rung, not the primary seat requested.

> [!CAUTION]
> **Never Let Tested Models Mint Ledger Seals or Edit Outside `active/`:** Local models under test
> must never modify `scripture_hash_ledger.toml`, `era/`, or Track 0..7 production sources.
<!-- --------------------------------------------------- end::proofs-hazards-warnings-cautions[] -->
<!-- ---[ P.3: REPRODUCIBLE BENCH ]---------------------------- tag::proofs-reproducible-bench[] -->

### 3.2 Reproducible Bench Hygiene Check

```bash
git check-ignore -v "omnicode/.[open-source-era]/scratchpads/active/probe.go"
omnicode/target/release/omnicheck md -v "omnicode/.[open-source-era]/scratchpads/README.md"
omnicode/target/release/omnicheck seal --verify "omnicode/.[open-source-era]/scratchpads/README.md"
```
<!-- ---------------------------------------------------------- end::proofs-reproducible-bench[] -->
<!-- ---[ P.4: FALSIFICATION CHECKLIST ]-------------- tag::proofs-falsification-accessibility[] -->

### 3.3 Falsification Criteria

- [x] `git check-ignore` ignores files under `scratchpads/active/` while keeping `README.md`.
- [x] Every benchmark run inspects `MemAvailable >= 2,048 MiB` and `state/last_route.json`.
- [x] Every `report_outs/*.md` file passes `omnicheck md -v` (`errors=0`) and ALGO-02 V2 verify.
<!-- ------------------------------------------------- end::proofs-falsification-accessibility[] -->
<!-- ---[ P.5: T4 PROOF MATRIX ]-------------------------------- tag::proofs-t4-verdict-matrix[] -->

### 3.4 Quad-State T4 Bench Matrix

| Signal | Closing | Observable Bench State | Required Action |
| :--- | :---: | :--- | :--- |
| `+1:CLEAR` | `+1:PROCEED` | Seat loads, calls MCP tools & passes audits | Mark seat ready |
| `0:CATCH` | `0:AWAIT` | Seat wakes & codes; pre-scaffold drift | Note gap for scaffold |
| `-1:THROW` | `-1:ROLLBACK` | Timeout, `go vet` fail, or fall-down | Tune Modelfile/route |
| `NULL:TRIPWIRE` | `NULL:HALT` | RAM `< 2 GiB`, repo leak, or secret leak | Halt & inspect |
<!-- ----------------------------------------------------------- end::proofs-t4-verdict-matrix[] -->
<!-- ---[ P.6: PROOFS CONTRACT ]----------------------------------------- tag::proofs-contract[] -->

<!-- :audit-contract: archetype=md_proofs|lenses=3|t4=4|ceiling_cols=100|open_sides=true -->
<!-- -------------------------------------------------------------------- end::proofs-contract[] -->
<!-- ===================================================================== end::block-4-proofs[] -->

<!-- ===[ BLOCK 5: CLOSING - STATEMENT ]=============================== tag::block-5-statement[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 5 - CLOSING: STATEMENT):
  WHY : Closes the scratchpads bench manual with quarantine invariants, a 4-state T4 switch,
        sibling references, and a derived ALGO-02 V2 3rd-key witness seal.
-->
<!-- ---[ C.0: STATEMENT INDEX ]----------------------------------------- tag::statement-index[] -->
<!--
C.1 Premise Verdicts | C.2 Active T4 Closing Switch | C.3 Refs | C.4 3rd Key Seal
-->
<!-- -------------------------------------------------------------------- end::statement-index[] -->
<!-- ---[ C.1: PREMISE VERDICTS ]------------------------------ tag::statement-premise-verdict[] -->

## 4. Closing Statement & Bench Seal

`omnicode/.[open-source-era]/scratchpads/` gives local Silas weights an honest, isolated proving
ground before `omniscaffold/` lands:

* **Quarantined Active Runs:** Every scratch artifact stays gitignored under `active/`.
* **Audited Reports:** Every dated summary under `report_outs/` is measured by real host tools
  (`go vet`, `omnicheck`, `state/last_route.json`) and sealed under ALGO-02 V2.
* **Related Anchors:** [../README.md][era-readme] | [../config/continuity_ladder.json][ladder] |
  [../opencode.json][opencode-cfg] | [../runners/run.sh][era-runner]
<!-- ---------------------------------------------------------- end::statement-premise-verdict[] -->
<!-- ---[ C.2: T4 CLOSING SWITCH ]---------------------------- tag::statement-switch-consumers[] -->

### 4.1 Active Quad-State T4 Closing Switch

* **`+1:PROCEED`:** Bench layout active, `active/` gitignored, and `README.md` V2-sealed.
* **`0:AWAIT`:** Wave 1 or Wave 2 runs in progress awaiting full 4-seat empirical tally.
* **`-1:ROLLBACK`:** Timeout, framing drift, or router fallback logged and triaged honestly.
* **`NULL:HALT`:** Host RAM pressure `< 2 GiB`, unasked edit outside `active/`, or secret leak.

`CPI- : -SI (CLEAR:AWAIT)`
<!-- --------------------------------------------------------- end::statement-switch-consumers[] -->
<!-- ---[ C.3: REFERENCE LINKS ]----------------------------------- tag::statement-back-matter[] -->

[era-readme]: ../README.md
[ladder]: ../config/continuity_ladder.json
[opencode-cfg]: ../opencode.json
[era-runner]: ../runners/run.sh
<!-- -------------------------------------------------------------- end::statement-back-matter[] -->
<!-- ---[ C.4: RECONCILIATION & 3RD KEY SEAL ]------------------ tag::statement-seal-third-key[] -->
<!--
Reconciles Block 5 directly with Block 1 (`Proverbs 22:12`, `Proverbs 6:22`, `OMNI-SEAL-V2`)
in plain prose for everyday builders while giving systems architects a verified closing seal.
@scripture_third_key Ezra 1:6 (open:WEB) [C49.117[000--]]
@scripture-third-key-text: "All those who were round about them strengthened their hands with
  vessels of silver, with gold, with goods, and with animals, and with precious things, besides
  all that was willingly offered."
-->
<!-- :closing-contract: archetype=md_statement|t4=4|third_key=true|ceiling_cols=100|no_leak=true -->
<!-- ----------------------------------------------------------- end::statement-seal-third-key[] -->
<!-- ================================================================== end::block-5-statement[] -->
