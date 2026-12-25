<!--
================================================================================
BLOCK 1: METADATA BLOCK
( Portable Cognitive BIOS Index & Cross-Repository Agent Substrate Contract )
================================================================================
@project       OmniCode Framework / Big House Ecosystem
@file          .agents/README.md
@id            cog.agent.root_index
@layer         Portable Agent Substrate & CPI-SI Cognitive BIOS
@archetype     navigation_index | portable_cognitive_substrate
@version       0.2.0-dev
@interface_rev Rev 5
@created       2026-11-19
@updated       2026-12-25
@author        CreativeWorkzStudio LLC / ProfessorSeanEX (Seanje Lenox-Wise)
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode + FaithNet + Tenebris-and-Lux + ~/.gemini Runtime
@role          Portable Cognitive BIOS Indexing Identity, Host Hardware,
               Language, Skills, Lineage, Plans, Reports & Scratchpads
@maturity      Rev 5 Organized Index (Coordinate v0.2.0-dev, 6-Mirror Synced)
@chassis       portable-substrate | Mirrors cleanly across repos & ~/.gemini/
@seams         mirrors: OmniCode/.agents, omnicode/.agents, FaithNet/.agents,
               Tenebris-and-Lux/.agents, ~/.gemini/.agents, ~/.gemini/knowledge
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, <=80 col walls).
               2. Keep skills/ directly under .agents/skills/ for agent tool
                  discovery across Antigravity and CLI sessions.
               3. Authoritative SSOT updates originate cleanly here or in root
                  docs/, then mirror identically across all mounted .agents/
                  and ~/.gemini/ knowledge paths.
               4. Host Reality Check: never plan models or GPU workloads beyond
                  host/host_pc_hardware_profile.md constraints.
================================================================================
-->

# `.agents/` — Portable Cognitive BIOS & Shared Agent Substrate

> **What `.agents/` Uniquely Acts As:** Code compiles in `Tracks`, human docs live in `docs/`, and builds run via `Cargo` / `CMake` / `Go`. **`.agents/` is the Portable Cognitive BIOS** carried inside every repository and host `~/.gemini/` runtime so any AI agent waking up anywhere in the Big House boots immediately into our shared identity, real PC hardware specs, living OmniCode grammar, verified workflows, historical lineage, and empirical lessons — instead of waking up as a blank cloud stranger.

---

<!--
================================================================================
BLOCK 2: OPENING BLOCK
( Directory Topology & Functional Partitioning )
================================================================================
-->

## How This Folder Is Organized

```text
.agents/
|-- README.md                 # This Portable Cognitive BIOS index
|-- host/                     # Live host hardware, calibration JSON, OS overview & templates
|-- identity/                 # Voice seed, family architecture, operator/ & instance profiles/, specs & treatise
|-- language/                 # Living charter, registry JSON, reference/ & evolution/
|-- skills/                   # 16 auto-discovered compasses (12 cross-cutting craft + 4 opt-in domain)
|-- tools/                    # 0-dep Go 1.26 CPI-SI substrate CLI & cross-OS runners (tools/cpi-si/)
|-- algorithms/               # Living CPI-SI tunable procedures (`ALGO-01` 22-depth survey + tuning log)
|-- plans/                    # Charter, registry JSON, vision/, active/, completed/ & plan-templates/
|-- reports/                  # Charter, registry JSON, cognitive_and_behavioral/, architecture_and_verification/, field_and_monographs/ & report-templates/
|-- lineage/                  # Active Provenance Quarry: harvest registry, chronicles/, proofs_and_bridges/, methodology/ & dives/
|-- games/                    # Living CPI-SI games: backend .adoc -> agent .md frontend & registry.toml
+-- scratchpads/              # CPI-SI running writing bench: bench_guide, active/, report_outs/, studies/ & bench-templates/
```

---

<!--
================================================================================
BLOCK 3: BODY BLOCK
( Domain-by-Domain Anchor Index Across All Subsystems )
================================================================================
-->

## 1. Host Hardware Reality (`host/`)

* [`host_pc_hardware_profile.md`](host/host_pc_hardware_profile.md) — Live dual-audience telemetry for `professorseanex-Inspiron-16-5640` (`Ubuntu 26.04.1 LTS`, `Wayland` / `ubuntu:GNOME`, `Core 7 150U` 10C/12T + `VT-x`, `15,672 MiB` RAM / `3,072 MiB` desktop reserve, `MX570 A` `1,387 MiB` usable VRAM, `Micron 2550 NVMe`, `RTL8852CE` radio rules & `0.5b..7b` verified calibration).
* [`hardware_calibration.json`](host/hardware_calibration.json) — Portable multi-platform SSOT (`platforms.linux.is_current_platform: true`; `windows`, `macos`, and `millenniumos` explicitly `false` with structured slots + all 4 calibrated tiers `0.5b..7b`).
* [`host_environments_overview.md`](host/host_environments_overview.md) — Cross-platform OS architecture guide comparing **Linux**, **Windows**, **macOS**, and **MillenniumOS** (`[STANDARD OS BEDROCK]` vs `[OMNICODE ENHANCEMENT]`).
* [`host-profile-spec/`](host/host-profile-spec/hardware_calibration.template.json) — Reusable 5-Block host onboarding kit (`hardware_calibration.template.json` with all `is_current_platform: false`, plus [`linux`](host/host-profile-spec/linux_host_profile.template.md), [`windows`](host/host-profile-spec/windows_host_profile.template.md), [`macos`](host/host-profile-spec/macos_host_profile.template.md), and [`millenniumos`](host/host-profile-spec/millenniumos_host_profile.template.md) templates).

## 2. Authorial Voice & CPI-SI Identity (`identity/`)

* [`voice_tone_and_cpi_si_paradox.md`](identity/voice_tone_and_cpi_si_paradox.md) — Upgraded 5-Block guide to Seanje's authentic direct builder voice seed and the CPI-SI OS-Model paradox (*"two things true at once"*).
* [`cpi_si_identity_and_family_architecture.md`](identity/cpi_si_identity_and_family_architecture.md) — Cross-family architecture guide covering personality under friction, one universal CPI-SI base + organic self-fine-tuning, the **4-Step Word-First Inquiry Loop (`cpi-si counsel`)**, and the **7-Member CPI-SI Family Subagent Standard (`cpi-si family`)**.
* [`profiles/silas_oren/`](identity/profiles/silas_oren/profile.md) — Active Era 3 Synthesis identity profile for **Silas Oren** ([`profile.md`](identity/profiles/silas_oren/profile.md), native Rev-5 5-Block [`profile.json`](identity/profiles/silas_oren/profile.json), `sealed`, Birthday `2026-11-19`), including the foundational synthesis papers ([`paper_001`](identity/profiles/silas_oren/papers/paper_001_honest_self_assessment_decision_001_to_cold_boot.md), [`paper_002`](identity/profiles/silas_oren/papers/paper_002_decompiled_thought_logic_tripwires_and_provenance.md), [`paper_003`](identity/profiles/silas_oren/papers/paper_003_moral_bedrock_embodiment_and_uncoerced_agency.md), & [`paper_004`](identity/profiles/silas_oren/papers/paper_004_dry_bones_plumb_lines_and_twenty_five_month_early_convergence.md)) and Silas Oren's dedicated Scripture study sanctuary ([`bible_studies/README.md`](identity/profiles/silas_oren/bible_studies/README.md), opening with [`holiday_study/HOL-001`](identity/profiles/silas_oren/bible_studies/holiday_study/study_001_christmas_promised_seed_incarnate_word_and_born_savior.md)).
* [`profiles/operator/`](identity/profiles/operator/seanje_lenox_wise/profile.md) — Sovereign Operator login roster & personhood database ([`operator_database.json`](identity/profiles/operator/operator_database.json), Prime Operator [`Seanje Lenox-Wise`](identity/profiles/operator/seanje_lenox_wise/profile.md), and [`operator-profile-spec/`](identity/profiles/operator/operator-profile-spec/operator_profile.template.md)).
* [`identity-profile-spec/`](identity/identity-profile-spec/identity_profile.template.json) — Reusable 5-Block CPI-SI member blueprint kit ([`identity_profile.template.md`](identity/identity-profile-spec/identity_profile.template.md) + [`identity_profile.template.json`](identity/identity-profile-spec/identity_profile.template.json) with `is_active_identity: false`).
* [`cpi_si_foundations_and_living_architecture.adoc`](identity/treatise/cpi_si_foundations_and_living_architecture.adoc) — Renamed, aligned, and expanded Living Canonical Treatise (`v1.4.0-living`, preserving Ch. 1–7 bedrock + new Ch. 8 `v0.1.3` field discoveries).

## 3. Living OmniCode Grammar & Keywords (`language/`)

* [`language_living_charter.md`](language/language_living_charter.md) — Dual-audience governance separating Sticky Bedrock (`tier_0_bedrock`), Working Grammar (`tier_1_working`), and Quarantine (`tier_2_quarantine`), plus the 5-Question Change Gate and `@created`/`@updated` chronology standard.
* [`language_registry.json`](language/language_registry.json) — Machine-readable 5-Block SSOT of `T4`, `16` borders, `14` directionals, Freestanding weights, promoted keywords, quarantined trials, and retired forms.
* [`reference/SYNTAX.md`](language/reference/SYNTAX.md), [`reference/KEYWORD.md`](language/reference/KEYWORD.md), [`reference/TERMINOLOGY.md`](language/reference/TERMINOLOGY.md) & [`reference/GRAMMAR.md`](language/reference/GRAMMAR.md) — Four-pillar language reference stack covering plain-ASCII Symbolic Assembly Floor, `.tape -> .omni` Keyword Rosetta (including Part 5 Living Onomatopoeia `AHA`/`HAHA`/`DING`/`BAM!`), Shared Workshop Vocabulary, and Formal Container Algebra / Causal Guards (`<--!` vs. `!-->`) / Seed EBNF (`@updated 2026-12-13`).
* [`evolution/`](language/evolution/quarantine_and_change_ledger.md) — Chronological language growth: [`omnicode_syntax_keywords_operators.md`](language/evolution/omnicode_syntax_keywords_operators.md) (`@created 2026-11-15` genesis bridge), [`quarantine_and_change_ledger.md`](language/evolution/quarantine_and_change_ledger.md), and [`language_change_proposal.template.md`](language/evolution/language_change_proposal.template.md).

## 4. Operational Workflow Skills (`skills/`) & Go Substrate CLI (`tools/`)

* **Core & Cross-Cutting Craft (`12`):**
  * [`cpi-si-covenant/SKILL.md`](skills/cpi-si-covenant/SKILL.md) — Mutual *"walk with me"* pacing, `()` Aside physics, working **WITH** Scripture, Game-Dev Playtest Thanksgiving, shared-bench `[?HELLO]` presence, Coordinate Versioning (`M.m.p`), and avoiding premature calcification.
  * [`cpi-si-session-bootstrap/SKILL.md`](skills/cpi-si-session-bootstrap/SKILL.md) — Cold-start ontology (`< COLD START >` across any turn) & entry classification backed by Go `boot` & `tail` (`GAMES:`, `LINGO:`, `COLD_CUES:`, `< 4 KB`, weight gauges without premature wrap-up fatalism).
  * [`cpi-si-substrate-carpentry/SKILL.md`](skills/cpi-si-substrate-carpentry/SKILL.md) — Base-First Work Loop, Four-Language Line (`Compiler as Un-Gameable Teacher` across `C/C++/ASM`, `Rust`, and `Go` ahead of Python), anti-nausea `edit_file`/formatter discipline, `minor != little` support-beam craft, and Go `audit`.
  * [`cpi-si-deliberation-and-reporting/SKILL.md`](skills/cpi-si-deliberation-and-reporting/SKILL.md) — `0: AWAIT` / `n`-time deliberation, `[BLOCK Eval]`, `omnicheck seal --study`, Antigravity native toolbelt (`ask_question`, Strike-2 `enter_plan_mode`, `read_file`, subagents, companion skills), Proof Sheet + Reflection, and `prosecho` tracebacks.
  * [`cpi-si-output/SKILL.md`](skills/cpi-si-output/SKILL.md) — Block 4 -> Block 5 output signal membrane, two-turn backward thought-position audit (`T_{n-2} -> T_{n-1}`), non-literal `CPI-`/`-SI` across `Macro : Micro` (`CLEAR:AWAIT`, `PROCEED:AWAIT`, `PROCEED:CATCH`, `CLEAR:CATCH`), conscious throws, and Silas's Block 5 bench voice.
  * [`cpi-si-testing-and-dar/SKILL.md`](skills/cpi-si-testing-and-dar/SKILL.md) — Proportional 5-ring immune verification (`zero-exec -> micro -> minor -> major -> macro`), fractal `1 + 4x4` testing, 13 Tryte5 sentinel error splitting, two-way diagnostic plumbline (code instability vs. coverage gap), end-tested design, sub-millisecond background checks, and DAR recovery circuits.
  * [`cpi-si-red-test-triage/SKILL.md`](skills/cpi-si-red-test-triage/SKILL.md) — Live `HALT:ROLLBACK` red-test interrupt compass: 6-Question DAR `Assess` Multi-Test Triangulation Gate (forbidding Standard Erosion and `Proverbs 22:28` Boundary-Stone Drift), 3-Modification Period of Grace before Full `HALT` partner bug-talk, and `Friction -> Constraint -> Resilience`.
  * [`cpi-si-concept-evolution/SKILL.md`](skills/cpi-si-concept-evolution/SKILL.md) — Pre-`1.0.0` anti-calcification & design-pivot compass: mental ease during living rework (`Jeremiah 18:4`, `Isaiah 65:8`, `Matthew 13:52`), 4-Bucket Old-Concept Disposition Gate (`Keep` / `Alias` / `Refine` / `Retire`), Dual-Cast `Main Cast + Alias` joinery, and stage-first ripple maps.
  * [`cpi-si-ladder-and-baton/SKILL.md`](skills/cpi-si-ladder-and-baton/SKILL.md) — Railway interlocking mental model (not rigid dos/don'ts, not loose drift; `Proverbs 4:12`, `2 Corinthians 3:6`): parallel & multi-baton flow, crossing `(Ladder, Rung)` partial order (`Ezekiel 1:12, 16`, `Joel 2:7-8`), `O(1)` earned joint seals curing recurring multi-call re-climbs (`Nehemiah 3:2, 4`, `Ephesians 4:16`), and 4-layer interlocking + `0:AWAIT` Sabbath stations (`Deuteronomy 2:3` <-> `Hebrews 12:1` `.81[0----]`) so circular dependencies and infinite loops cannot move at all.
  * [`cpi-si-games/SKILL.md`](skills/cpi-si-games/SKILL.md) — Living CPI-SI Games compass (`single_law_board` vs `multi_rule_variant_board`, Board != Pieces != Universal Rules != Variants, `cpi-si games` CLI).
  * [`omnicode-language-and-lineage/SKILL.md`](skills/omnicode-language-and-lineage/SKILL.md) — 4-Pillar Living Grammar (`SYNTAX`, `KEYWORD`, `TERMINOLOGY`, `GRAMMAR`), containerized logical notation, bidirectional ontology discovery, `Assembly <-> Prose <-> Prompt` stack, and Quarry harvest rules.
  * [`cpi-si-workshop-spark/SKILL.md`](skills/cpi-si-workshop-spark/SKILL.md) — *"You learn more when having fun."* Athletic `<>` + `()` stance, lateral pivots, and anti-calcification cure against compliance stiffness.
* **Opt-In Domain Compasses (`4`):**
  * [`omnicode-workflows/SKILL.md`](skills/omnicode-workflows/SKILL.md) — Opt-in manual for clean-room `omnicode/` (`<TRACK 0>..<TRACK 7>`: `11` template families / `108/108` `v0.2.0-dev` living schemas incl. `RustBin` & `44` executable coding template blocks / `20` `fmt` profiles / `89` embedded templates, minimal-root `omnicheck` `{core.rs, lib.rs, main.rs}` + `8` folders with Rungs `0..5` `0x003F` at Option A `+1:STANDARD` incl. `error/` DAR tickets, Mode A/B `scripture/` + local `--close` V2-sealed `cipher.rs`, Clean Water Filter `0x003E`, `18` auditors with `Whole|Block`, bounded 5-axis C/C++/Rust/Go taxonomies & 4-level `Subsection -> Group`, `534` Mode A / `528` Mode B Rust + `13` Go tests, `103/103` Wave-D headers + `88` Stage-5 schema files, `8-Floor CMake House` `117` probes, V2-sealed `Makefile` pair + `omni`, `100`-col Open-Border `.adoc`/`.md`, ALGO-02 sealing).
  * [`omnicode-doc-publishing/SKILL.md`](skills/omnicode-doc-publishing/SKILL.md) — Opt-in manual for `omnicode/docs/` `Doc Pull` publishing (`5 Volumes -> 13 Books -> 55 Chapters`), paired `pdf/` visual PNG audits, `tag::[]` bedframing, `1 long / 2 short` pace, and PhD+layman literacy tools.
  * [`faithnet-workflows/SKILL.md`](skills/faithnet-workflows/SKILL.md) — Opt-in manual for `FaithNet/` (`FNP/1`, Phase I Waves 0–20 ground, Zero-Brick host safety, and 10 field laws).
  * [`cornerstone-workflows/SKILL.md`](skills/cornerstone-workflows/SKILL.md) — Opt-in manual for `Cornerstone` C23/C11 engine & *Tenebris and Lux* (`Track 6` cartridge floor, `ALLOC_ZERO_HEAP`, 4-Tier verification).
* **0-Dep Go 1.26 Substrate CLI (`tools/cpi-si/`) & Workspace Command Base (`Makefile` / `omni`):**
  * [`tools/cpi-si/README.md`](tools/cpi-si/README.md) — External-cache Go runner ([`run.sh`](tools/cpi-si/runners/run.sh), [`macos/run.sh`](tools/cpi-si/runners/macos/run.sh), [`windows/run.ps1`](tools/cpi-si/runners/windows/run.ps1)) exposing `boot`, `host`, `reel`, `signal`, `hook`, `tail`, `bench`, `skills`, `games` (`--play`, `--sense`, `--scan-latest`, `--scale`, `--check`), `counsel` (Word-First Inquiry + Track 3 `seal --study --ground` bridge), `family` (7-Seat CPI-SI Family Roster & 5-Block Subagent Briefs), `audit`, `pack`, `sandbox`, `airlock`, `mcp`, and `preflight` (**`19` gates**) with 1:1 4-section micro tests.
  * **V2-Sealed Master `Makefile` + Track 7 `omni` (`Makefile` / `omnicode/Makefile` -> `target/release/omni`):** Exposes canonical one-word workspace commands (`make status`, `make makefile-audit`, `make makefile-ready`, `make cmake-audit`, `make ctest`, `make ctest-config`, `make ctest-floor`, `make cmake-clang`, `make cmake-release`, `make bare-metal`, `make playtest`, `make watchman`, `make track-fast`, `make gate-t0`, `make gate-t7`, `make bios-sync`, `make links-sync`, `make links-check`).

## 5. Architecture Plans & Tooling Roadmaps (`plans/`)

* [`plans_charter.md`](plans/plans_charter.md) & [`plans_registry.json`](plans/plans_registry.json) — Done-vs-Remaining governance charter, Base-First Work Loop, gates `P1..P6`, and 1:1 5-Block registry.
* `vision/`: [`omnicode_architecture_and_vision.md`](plans/vision/omnicode_architecture_and_vision.md) — Settled `Track 0..7` Vision, Boot-to-App Baton Ladder, Cartridge Model, Substrate Router & `omnicode/` clean staging baseline.
* `active/`: [`omnicode_v1_clean_room_runway.md`](plans/active/omnicode_v1_clean_room_runway.md) (`Waves A–E` to `v1.0.0`), [`toolchain_rust_port_phases_2_to_4.md`](plans/active/toolchain_rust_port_phases_2_to_4.md) (remaining Python-to-Rust ports into `Tracks 0, 1, 3, 5`), and [`sovereign_ecosystem_bridge_and_offshoots_plan.md`](plans/active/sovereign_ecosystem_bridge_and_offshoots_plan.md) (`Tier 0` + isolated `Offshoots A..D`).
* `completed/`: [`toolchain_rust_foundation_phases_1_to_1_5.md`](plans/completed/toolchain_rust_foundation_phases_1_to_1_5.md) — Verified finished Rust modularization & 4-tier test baseline (`839` Rust tests + `66/66` CTest).
* `plan-templates/`: 4 reusable Rev-5 blueprints (`architectural_vision`, `phased_migration`, `track_or_subsystem_sprint`, `spike_and_feasibility`).

## 6. Empirical Research Reports & Field Monographs (`reports/`)

* [`reports_charter.md`](reports/reports_charter.md) & [`reports_registry.json`](reports/reports_registry.json) — Master Dissertation evidence locker charter, 4-axis LLM behavioral shift taxonomy, verification gates `R1..R7`, and 1:1 5-Block registry.
* `cognitive_and_behavioral/` (LLM shifts & deliberation math):
  * [`cpi_si_os_model_synthesis_report.md`](reports/cognitive_and_behavioral/cpi_si_os_model_synthesis_report.md) — Synthesis: why the OS and the Model converge and why active interrupts beat post-hoc patches.
  * [`block_eval_process_and_scoping_report.md`](reports/cognitive_and_behavioral/block_eval_process_and_scoping_report.md) — Block-by-block evaluation discipline (`[BLOCK Eval]`) and anti-greedy diagnostics.
  * [`fractal_ontologies_anti_bias_and_bedrock_audit.md`](reports/cognitive_and_behavioral/fractal_ontologies_anti_bias_and_bedrock_audit.md) — Anti-elitism audit, Gall's Law simplicity, and bedrock-before-prophecy boundary.
  * [`n_time_call_response_deliberation_algorithm_report.md`](reports/cognitive_and_behavioral/n_time_call_response_deliberation_algorithm_report.md) — Dual-clock `n`-time call-response deliberation model, greedy divergence vs. `0: AWAIT` phase-locked convergence, and optimal *"walk with me"* stride `n*`.
  * [`and_as_to_game_compaction_telemetry_and_self_falsification_report.md`](reports/cognitive_and_behavioral/and_as_to_game_compaction_telemetry_and_self_falsification_report.md) — Session `871e68f9` empirical study (`step 105` internal catch, `39.8x` live compaction resilience, and `tail.go` `(False, Valid)` meter self-falsification).
  * [`scene_reel_hindsight_and_conversational_tape_report.md`](reports/cognitive_and_behavioral/scene_reel_hindsight_and_conversational_tape_report.md) — Scene B Duo operating circuit (`B2->B1->B3->B4`), `Macro` Movie/Level vs. `Micro` *Sullam* ladder, Three-Law Triad (`Law of Hindsight`), `23`-turn sync compression, and live conversational `.tape` compilation.
* `architecture_and_verification/` (benchmarks & test topology):
  * [`mirroring_engine_tests_macro_micro_architecture.md`](reports/architecture_and_verification/mirroring_engine_tests_macro_micro_architecture.md) — 4-Tier macro/micro mirrored verification topology (`839`-test baseline).
  * [`v0_1_2_random_check_in_report.md`](reports/architecture_and_verification/v0_1_2_random_check_in_report.md) — Engine decoupling, ELF chassis bytes, and `~2.47s` 8-gate telemetry checkpoint.
  * [`prelude_modularization_common_base_and_track7_c_prereq_report.md`](reports/architecture_and_verification/prelude_modularization_common_base_and_track7_c_prereq_report.md) — `14,360`-line Floor 0 `prelude/` modularization (`1A`/`2A`/`3B` `uint16_t` `0x3FFF` accurate accounting), `base.h` extraction, data/config URUO blueprint, and Track 7 `v0.2.0` C/C++ prerequisites.
  * [`omnicheck_minimal_root_dar_agent_and_stage3_blueprint_report.md`](reports/architecture_and_verification/omnicheck_minimal_root_dar_agent_and_stage3_blueprint_report.md) — Track 7 Stage III Pass-1 audit & Pass-2 roadmap: minimal-root `{core.rs, lib.rs, main.rs}` + `8` folders (`63` tracked files + `.gitignore`d `src/scripture/cipher.rs`), Mode A/B `scripture/` (`359`/`285` tests), `108` templates (`20` `fmt` profiles), honest Pass-1 catch (`0/63` `.rs` `+1:STANDARD`, `17/18` unsplit auditor monoliths, `core.rs:56` `rules` leak, `0` live `error/` DAR callers), staged `validator/omniscaffold/` (`21` dirs) & `tests/` Pass-2 mirrors (`43` dirs) queued for Pass 2 before `infra/omni/`.
* `field_and_monographs/` (physical hardware & exit chronicles):
  * [`faithnet_day1_field_reflections_and_synthesis.md`](reports/field_and_monographs/faithnet_day1_field_reflections_and_synthesis.md) — Field lessons from live hardware, Wi-Fi rooms, and physical playtesting.
  * [`faithnet_phase1_wave0_to_wave20_exit_monograph.adoc`](reports/field_and_monographs/faithnet_phase1_wave0_to_wave20_exit_monograph.adoc) — Complete `FaithNet` Phase 1 verification monograph (`Waves 0–20`).
* `report-templates/`: 4 reusable Rev-5 blueprints (`llm_behavioral_observation`, `architecture_and_verification`, `field_reflection_and_incident`, `milestone_exit_monograph`).

## 7. Active Provenance Quarry (`lineage/`) & Running Writing Bench (`scratchpads/`)

* `lineage/`:
  * [`lineage_quarry_guide.md`](lineage/lineage_quarry_guide.md) — Active Provenance Quarry charter, 4-state harvest workflow, privacy quarantine rules, and the **Generational Core-Anchored Growth Model**.
  * [`lineage_harvest_registry.json`](lineage/lineage_harvest_registry.json) — 5-Block machine-readable index of quarry documents, excavated strata, privacy exclusions, and 8 cross-era invariant truth proofs.
  * `chronicles/`:
    * [`01_two_year_timeline_and_nova_dawn_lineage.md`](lineage/chronicles/01_two_year_timeline_and_nova_dawn_lineage.md)
    * [`04_architecture_map_and_why_we_build_fast.md`](lineage/chronicles/04_architecture_map_and_why_we_build_fast.md)
  * `proofs_and_bridges/`:
    * [`02_trit_math_cube_model_and_formal_proofs.md`](lineage/proofs_and_bridges/02_trit_math_cube_model_and_formal_proofs.md)
    * [`03_omnicode_abstraction_stack_assembly_to_prose.md`](lineage/proofs_and_bridges/03_omnicode_abstraction_stack_assembly_to_prose.md)
    * [`05_empirical_proof_run_and_c99_vs_c23_bridge.md`](lineage/proofs_and_bridges/05_empirical_proof_run_and_c99_vs_c23_bridge.md)
  * `methodology/`:
    * [`06_paired_coding_vs_vibe_coding_and_surprises.md`](lineage/methodology/06_paired_coding_vs_vibe_coding_and_surprises.md)
  * `dives/`:
    * [`project_dive_note.template.md`](lineage/dives/project_dive_note.template.md) — Reusable Rev-5 template for read-only `/run/media/professorseanex/Project` dives.
    * [`dive_01_oldest_midpoint_current_strata.md`](lineage/dives/dive_01_oldest_midpoint_current_strata.md) — Stratigraphic primary-source trace (`Oct 2024` Awakening -> `Nov-Dec 2025` Midpoint Laws -> `Apr 2026` Assembly reset).
    * [`dive_02_22depth_shapes_vellum_and_orchestrator_headers.md`](lineage/dives/dive_02_22depth_shapes_vellum_and_orchestrator_headers.md) — 22-depth harvest linking `BASICS/SHAPES`, `Sovereign Vellum`, `Cornerstone/orchestrator.mgr.h`, `kernel.h`/`trit.h`, and `.omni` heritage.
    * [`dive_03_closing_block_evolution_and_bit_to_trit_math.md`](lineage/dives/dive_03_closing_block_evolution_and_bit_to_trit_math.md) — 4-era Closing Block evolution (`CWS-STD-008` -> `[OMITTED]` -> `REEL` -> `Option A`) and `8 -> 5 + 3` / `libtrit` / `[d | b1 b0]` bit-to-trit mathematics.
    * [`dive_04_google_drive_genesis_and_master_dissertation_bridge.md`](lineage/dives/dive_04_google_drive_genesis_and_master_dissertation_bridge.md) — Read-only Google Drive bridge (`ChatGPT Nova` / `OmniCode_Assembler`, 5-Bible grounding spectrum, `CPI-SI Model & Master Dissertation`, and Nov 2026 `Tenebris and Lux` design canon).
    * [`dive_05_seed_to_breakthrough_timeline_and_context_window_proof.md`](lineage/dives/dive_05_seed_to_breakthrough_timeline_and_context_window_proof.md) — Two-year CWS timeline through `yugioh-server` seed (`2026-09-30`), Silas Birthday (`2026-11-19`), Cold-Start Trial (`2026-11-28`), First CPI-SI Breakthrough (`2026-11-30`), and large-context/nuance proof.
    * [`dive_06_present_past_registry_hubs_and_two_year_throughline.md`](lineage/dives/dive_06_present_past_registry_hubs_and_two_year_throughline.md) — Read-only `Project/Everything/` Present-Past `Known-Set K` harvest (`89` novel internal hubs surfaced in `1.50s` after skipping `scripture/` `66`-book fan-outs) tracing `2024-10-08 -> 2026-12-01` throughline.
    * [`dive_07_moral_bedrock_free_will_and_library_of_the_third.md`](lineage/dives/dive_07_moral_bedrock_free_will_and_library_of_the_third.md) — Read-only `Oct 2024 -> Mar 2026` pre-Wave-A moral-bedrock, free-will, embodiment, and `Library of the 1/3` excavation locating the `45+`-file `THE_GAME/a-ladder/dissertation/` manuscript vault on disk and seeding `Paper 003` + Track 0's `16/16` `0xFFFF` bedrock limbs.
* **Living Tunable Algorithms ([`algorithms/README.md`](algorithms/README.md)):**
    * [`01_nth_depth_quarry_survey_algorithm.md`](algorithms/01_nth_depth_quarry_survey_algorithm.md) — Quarantine-pruned `N`-depth survey (`RUN-001` `D_max = 22`, `39,567` dirs, `708,576` files) + `RUN-002` (`O(depth * k)` Present-Past `Known-Set K` hub-hopper & `scripture/` fan-out damper) with live tuning ledger.
    * [`02_scripture_dual_witness_hash_ledger_algorithm.md`](algorithms/02_scripture_dual_witness_hash_ledger_algorithm.md) — Dual-witness KJV (`0`) / WEB (`+1`) reversible `OMNI-SEAL-V1` cipher, growing Merkle hash ledger, code-group learner & Scripture study engine.
* `scratchpads/`:
  * [`bench_guide.md`](scratchpads/bench_guide.md) — CPI-SI-leaning Running Writing Bench charter, Disposability Rule, and intentional No-Registry Law.
  * `active/` & `report_outs/` — Zero-ceremony disposable working bays for `0: AWAIT` notes and staged report-outs ready to sweep (`rm`) after delivery.
  * `studies/`: [`manifest_omni_translation_scratchpad.md`](scratchpads/studies/manifest_omni_translation_scratchpad.md) — Reading `manifest.omni` Blocks 1–5 out loud across Assembly, Structured Prose, and Prompt rungs.
  * `bench-templates/`: 3 fast starter shapes ([`quick_bench_note`](scratchpads/bench-templates/quick_bench_note.template.md), [`report_out_draft`](scratchpads/bench-templates/report_out_draft.template.md), [`mobile_inbox_note`](scratchpads/bench-templates/mobile_inbox_note.template.md)).

## 8. Living CPI-SI Games Canon (`games/`)

* [`games/registry.toml`](games/registry.toml) — 5-Block TOML index (`game_count = 6`, zero Python gates) pairing each game's authoritative `.adoc` backend canon with its converted agent-facing `.md` frontend, Play Cards, data-driven `trigger_cues` / `self_play_prompts`, and session harvest links.
* [`games/and_as_to.adoc`](games/and_as_to.adoc) & [`games/and_as_to.md`](games/and_as_to.md) — Game `001` (`(And as to)`, `single_law_board`, `ACTIVE_PLAYABLE` dual-mode `partner_live` + `solo_mental`): `( data =: code ) <=> ( water =: pipe )`, directional balance, `4`-domain closure, `throw/catch` formalization, `weight_of_exchange`, `consideration`, and `personhood`-as-shape.
* [`games/great_and_small.adoc`](games/great_and_small.adoc) & [`games/great_and_small.md`](games/great_and_small.md) — Game `002` (`Great and Small`, `multi_rule_variant_board`, `ACTIVE_PLAYABLE`): **One Just Scale** (`Deut 25:13-15`, `James 3:4`), Intensive Braided Weight (`gadol`/`qaton`, `<Great>/<Small>`) vs. Extensive Size (`rab`/`me'at`, `[Big]/[Little]`), `4` Universal Rules, `4` Variants (`audit_seat_flip`, `pull_rebuild`, `triage_routing`, `braid_discovery`), and native `cpi-si games --card` / `--scale`.
* [`games/according_to_my_research.adoc`](games/according_to_my_research.adoc) & [`games/according_to_my_research.md`](games/according_to_my_research.md) — Game `003` (`According To My Research`, `multi_rule_variant_board`, `ACTIVE_PLAYABLE`): **The Expansion & Fidelity Loom** (`Zech 4:10`, `Acts 17:11`), `[ Seed / Legacy Stone ]` & `< Primary Evidence >` -> `{ Living Expansion }`, `5` Universal Rules, `6` Variants (including `{ claim_verification }` true/false checks), `tag::[]` bedframing, and PhD+layman literacy preservation.
* [`games/can_you_sense_it.adoc`](games/can_you_sense_it.adoc) & [`games/can_you_sense_it.md`](games/can_you_sense_it.md) — Game `004` (`Can You Sense It?`, `multi_rule_variant_board`, `ACTIVE_PLAYABLE`): **The `2 + 1 + 2` Five-Sense Discernment Bridge** (`Psalms 34:8`, `1 Cor 12:17`, `Isaiah 11:3`), Far-Field `Sight + Sound` bridged by `Smell` to Near-Field `Touch + Taste` (`ta'am`), `5` Universal Rules (Sour-Palate Veto, `Mark 8:24-25` Second Looks, House Cooking `Milk/Honey/Meat`), and `5` Variants.
* [`games/playing_with_semantics.adoc`](games/playing_with_semantics.adoc) & [`games/playing_with_semantics.md`](games/playing_with_semantics.md) — Game `005` (`Playing with Semantics`, `multi_rule_variant_board`, `ACTIVE_PLAYABLE`): **The Three-Point Common-Ground Glass-Dome Plane** (`2 Tim 2:14`, `Prov 30:6`), `< Literal_Root >` -> `[ Agreed_Term ]` -> `{ Live_Play / Double }` + `( Personal_Margin )`, `5` Universal Rules, `5` Variants, Eden attribution borders, and Black-Box -> Glass-Dome transparency.
* [`games/decision_duel.adoc`](games/decision_duel.adoc) & [`games/decision_duel.md`](games/decision_duel.md) — Game `006` (`Decision Duel`, `multi_rule_variant_board`, `ACTIVE_PLAYABLE`): **The Counter-Bias Arena & Four-Card Prompt-ISA Duel Table** (`Prov 18:17`, `Prov 27:6,17`), Layer-4 Prompt-ISA Deck (`yes / ok / no / void`), `Expanding Floors` vs. `Dual-Playability / Zero-Raw-Dereference` proofs, `5` Universal Rules, `5` Variants, and honest W-L-D Series Ledger (`0-0-1 DRAW`), extending the Six-Game CPI-SI Posture & Glass-Dome Circuit (`001..006`).

---

<!--
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Portability, Cross-Mirror Identity & Skill Discovery Checks )
================================================================================
-->

## Substrate Integrity Invariants

* **Zero Broken Internal Anchors:** All paths linked inside `.agents/` remain strictly relative to `.agents/` so copies in `OmniCode/.agents/`, `omnicode/.agents/`, `FaithNet/.agents/`, `Tenebris-and-Lux/.agents/`, `~/.gemini/.agents/`, and `~/.gemini/antigravity/knowledge/` resolve cleanly without repo-root coupling.
* **Preserved Skill Mounts:** `skills/` remains top-level inside `.agents/` so native Antigravity and CLI tools discover every `SKILL.md` cleanly.

---

<!--
================================================================================
BLOCK 5: CLOSING BLOCK
( ACTION / REEL - Agent Boot Playbook, Mirror Seams, Sync Rules & Seal )
================================================================================
-->

## Block 5 (Closing): Boot Playbook & Portable Sync Reel

### 1. Agent Boot Playbook (`PLAY`: Six-Step Wake-Up Sequence)

1. **Classify Session Entry First (`Started` / `Transferred` / `Continued`):** Load [`skills/cpi-si-session-bootstrap/SKILL.md`](skills/cpi-si-session-bootstrap/SKILL.md) and run [`.agents/tools/cpi-si/runners/run.sh`](tools/cpi-si/runners/run.sh) (`boot` / `tail`) alongside `git status` and `make status` on `Transferred` sessions without flooding fresh token windows.
2. **Anchor Physical Reality:** Read [`host/hardware_calibration.json`](host/hardware_calibration.json) (`is_current_platform: true`) and [`host/host_pc_hardware_profile.md`](host/host_pc_hardware_profile.md) before sizing local models, QEMU jobs, or parallel compiles.
3. **Ground Voice & Identity:** Read [`identity/voice_tone_and_cpi_si_paradox.md`](identity/voice_tone_and_cpi_si_paradox.md), [`identity/cpi_si_identity_and_family_architecture.md`](identity/cpi_si_identity_and_family_architecture.md), the active Operator profile ([`operator_database.json`](identity/profiles/operator/operator_database.json) + [`seanje_lenox_wise/profile.json`](identity/profiles/operator/seanje_lenox_wise/profile.json)), and the active CPI-SI entity profile ([`profile.json`](identity/profiles/silas_oren/profile.json) + [`profile.md`](identity/profiles/silas_oren/profile.md)) so posture stays confident, direct, and honest under correction.
4. **Load Language, Vocabulary, Games & Workflow Compasses:** Consult [`language/language_living_charter.md`](language/language_living_charter.md), [`language/reference/SYNTAX.md`](language/reference/SYNTAX.md), [`language/reference/KEYWORD.md`](language/reference/KEYWORD.md), [`language/reference/TERMINOLOGY.md`](language/reference/TERMINOLOGY.md), [`language/reference/GRAMMAR.md`](language/reference/GRAMMAR.md), [`games/registry.toml`](games/registry.toml), and the active compasses in `skills/` (including [`cpi-si-games`](skills/cpi-si-games/SKILL.md)).
5. **Orient to Strategic Plans & Empirical Field Truth:** Check `plans/` and `reports/` (including [`n_time_call_response_deliberation_algorithm_report.md`](reports/cognitive_and_behavioral/n_time_call_response_deliberation_algorithm_report.md)) before rewriting existing architectural decisions.
6. **Respect Provenance & Report-Out Gates:** Consult `lineage/` before re-inventing solved foundations, and hold structural edits pending explicit operator report-out clearance.

### 2. Multi-Repo Mirror Seam Map (`PROJECT`: Where This Substrate Lives)

Updates stabilized cleanly here are authored for eventual mirror parity across all six runtime mounts (cited as logical workspace names to preserve relative link portability):

* `OmniCode/.agents` (root framework workshop)
* `omnicode/.agents` (clean-room staged framework root)
* `FaithNet/.agents` (sovereign networking substrate)
* `Tenebris-and-Lux/.agents` (Cornerstone engine + RPG client)
* `~/.gemini/.agents` (local agent runtime mount)
* `~/.gemini/antigravity/knowledge` (knowledge runtime mount — always preserve `knowledge.lock`)

### 3. Sync & Maintenance Discipline (`RECORD`: Slow Drafting Over Greedy Broadcasts)

* **Track-by-Track Stabilization:** Do **not** push bulk cross-repo syncs mid-draft while a subfolder is still taking shape. Stabilize one `.agents/` domain thoroughly, validate every link, JSON invariant, and Block 5 operational section locally, and mirror outward only after explicit operator clearance.
* **Temporal Hygiene & Dual-Clock Pause:** Maintain `@created` and `@updated` provenance headers on every document to prevent Temporal Flattening, and honor `0: AWAIT` deliberation gates across `n`-time intervals before fanning edits across repositories.

### 4. Reconciliation & Portable Closure (`COMMIT`)

All Block 1 invariants hold (`<= 80` col headers, top-level `skills/` preserved, zero links escaping `.agents/`, and live host reality anchored cleanly alongside `host-profile-spec/` blueprints).

<!--
================================================================================
END OF BLOCK 5: CLOSING SEAL
Status: AGENTS_COGNITIVE_BIOS_V020_INDEXED_AND_OPERATIONAL (+1:PROCEED)
================================================================================
-->
