---
name: cpi-si-substrate-carpentry
description: >-
  Cross-cutting discipline for maintaining, refactoring, and verifying the Portable Cognitive
  BIOS (.agents/) and Big House multi-language tooling. Governs the Base-First Work Loop,
  the Four-Language Line in the Sand (C23/C11, Rust, 0-dep Go 1.26, Python scratch-only),
  1:1 durable registries vs. disposable scratchpads, 6-mirror portability, and Go audit gates.
---

<!--
================================================================================
BLOCK 1: METADATA BLOCK
( Cross-Cutting Carpentry Skill: Base-First Work Loop & Four-Language Line )
================================================================================
@project       OmniCode Framework / Big House Ecosystem
@file          .agents/skills/cpi-si-substrate-carpentry/SKILL.md
@id            cog.agent.skill.cpi_si_substrate_carpentry
@layer         Portable Agent Substrate - Cross-Cutting Craft Skill
@archetype     operational_skill | cross_cutting_substrate_carpentry
@version       0.2.0-dev
@interface_rev Rev 5
@created       2026-11-20
@updated       2026-12-25
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode + FaithNet + Tenebris-and-Lux + ~/.gemini Runtime
@role          Enforce Base-First Carpentry, Four-Language Boundaries, Durable
               vs Disposable Regimes, Word-First Counsel & Family Standard
@maturity      Rev 5 Operational Skill (Coordinate v0.2.0-dev)
@chassis       portable-skill | Zero repo bloat & strict 6-mirror link safety
@seams         bios: ../../README.md |
               testing_dar: ../cpi-si-testing-and-dar/SKILL.md |
               games: ../cpi-si-games/SKILL.md |
               terminology: ../../language/reference/TERMINOLOGY.md |
               grammar: ../../language/reference/GRAMMAR.md |
               tools: ../../tools/cpi-si/README.md |
               plans: ../../plans/plans_charter.md |
               reports: ../../reports/reports_charter.md |
               bench: ../../scratchpads/bench_guide.md |
               test_mirror: ../../reports/architecture_and_verification/
                            mirroring_engine_tests_macro_micro_architecture.md
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, <=80 col walls).
               2. Line-1 YAML frontmatter preserved for native discovery.
               3. Base-First Work Loop: settle base metadata before downstream.
               4. Four-Language Line in the Sand honored across every track.
               5. Never commit/sync all 6 mirrors until Go 'audit' exits 0.
================================================================================
-->

# CPI-SI Substrate Carpentry & Four-Language Discipline

> **Workshop Principle (`silas_oren`):** Cedar timber is measured twice on dry benches before anyone drives a joinery peg. Good carpentry across `.agents/` means getting the base right first, keeping durable archives separate from disposable sheets, and running tools that never drop build sludge across six mirrors.

---

<!--
================================================================================
BLOCK 2: OPENING BLOCK
( Plain-English Orientation: Why Carpentry Order & Language Boundaries Matter )
================================================================================
-->

## Block 2 (Opening): Keeping a 6-Mirror Substrate Solid Without Bloat

When `.agents/` copies cleanly across six mounts (`OmniCode/.agents`, `omnicode/.agents`, `FaithNet/.agents`, `Tenebris-and-Lux/.agents`, `~/.gemini/.agents`, and `~/.gemini/antigravity/knowledge`), sloppy habits multiply six times over: broken relative links, `__pycache__` clutter, mismatched folder structures, or rigid JSON checklists dropped onto disposable notes.

This skill encodes the structural lessons earned while upgrading root `.agents/` from a flat `26`-file folder into a self-verifying substrate ([`.agents/README.md`](../../README.md)).

---

<!--
================================================================================
BLOCK 3: BODY BLOCK
( Four-Language Line in the Sand, Base-First Loop, Regimes & Portability )
================================================================================
-->

## 1. The Four-Language Line in the Sand

Across the Big House ecosystem, every programming language owns a sharp, intentional lane — zero muddy sprawl:

| Language | Owned Stratum | Why Here & What It Must Not Become |
| :--- | :--- | :--- |
| **C23 / C11** | Bare-metal zero-heap engines, cartridge ABI, kernel floor (`Cornerstone`, `libtrit`, `MillenniumOS`) | Deterministic hardware memory layout (`ALLOC_ZERO_HEAP`); zero dynamic heap allocations inside Layer 0/1 cogs |
| **Rust (2024)** | Compilers, lexers, parsers, heavy workspace validators & toolchains (`OmniCode` Tracks `0..7`, `tl_tools`, minimal-root `omnicheck` DAR agent with `18` auditors incl. Makefile, Rungs `0..5` `0x003F` Option A `+1:STANDARD` incl. `error/` Tryte5 DAR tickets & Mode A/B `scripture/` + local `cipher.rs`, `108/108` v0.2.0 living schemas, `20` `fmt` profiles & `534` Mode A / `528` Mode B tests) | Deep static safety, TOML/Slate/Frame/Tablet/CMake/Makefile/Doc/MD/Fmt validators & `omnicheck seal --study` belong here first; do **not** drop multi-GB `target/` builds into portable `.agents/` |
| **0-Dep Go (`1.26.8` stdlib)** | Sovereign adaptive networking (`FaithNet`), Track 7 workspace conductor (`omni` + `baton.go`, driven by V2-sealed root & `omnicode/Makefile`), & **CPI-SI operational substrate CLI** ([`tools/cpi-si/`](../../tools/cpi-si/README.md)) | Zero external deps, `make status/makefile-audit/cmake-audit/ctest/gate-t0/gate-t7/bios-sync` + `cpi-si boot/tail/games/counsel/family/audit/pack` (`19/19` preflight), native `-race` 4-section suites, instant builds, zero repo bloat |
| **Python 3** | Non-load-bearing exploratory math/simulation scratch only | Retired completely from `.agents/skills/`, `.agents/games/registry.toml`, and operational probes (`omnicheck` and `cpi-si` always take precedence first) |

```mermaid
flowchart LR
    C["C23 / C11<br/>Zero-Heap Engine & Kernel"] --- RS["Rust 2024<br/>Compilers & Deep Validators"]
    RS --- GO["0-Dep Go 1.26 Stdlib<br/>FaithNet FNP/1 & CPI-SI CLI"]
    GO --- PY["Python Scratch Only<br/>Non-Load-Bearing Math Probes"]
```

### Why Compiled Languages Anchor the Line: The Compiler as Un-Gameable Teacher

LLMs excel at natural-language plausibility. In dynamically typed interpreted languages (like Python), plausible code can pass today's narrow test inputs while broken types, missing enum variants, or corrupt state sleep inside unexecuted branches. By contrast, a strict compiler is one of the few teachers an AI system simply cannot sweet-talk or game (`2 Timothy 2:5`, [`journal_022`](../../identity/profiles/silas_oren/journals/journal_022_ladder_batons_stability_xp_and_compiler_teacher.md)):
* **Universal Branch Proof Before Execution:** `ASM + C99..C23 + C++20..23 (-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion)` across **both GCC and Clang** (`117` CTest probes across the `8-Floor CMake House` -> `351/351` across `make ctest`, `make cmake-clang`, `make cmake-release`), `rustc (bare_metal no_std + clippy -D warnings)`, `0-dep Go 1.26 (-race)`, and compiled Rust `omnicheck` (`18` auditors, `ScopeMode::WholeFile|BlockUnit`, 4-level `Subsection -> Group`) enforce type safety, `sizeof` ABI pins, and `143`-col/seal invariants across **every** branch before a binary is allowed to exist.
* **Impartial Teacher, Not Hostile Cop:** Listening gladly to exact compiler line/column pushback turns statistical guessing into verified engineering craft -- keeping Python strictly quarantined to non-load-bearing scratch experiments.

---

## 2. The Base-First Work Loop

Always build and repair from foundation upward — never start downstream and back-patch chaotically:

1. **Ground Host & Identity Base First:** Confirm [`hardware_calibration.json`](../../host/hardware_calibration.json), [`operator_database.json`](../../identity/profiles/operator/operator_database.json), and [`silas_oren/profile.md`](../../identity/profiles/silas_oren/profile.md) reflect live truth before organizing downstream layers.
2. **Partition Lifecycle Cleanly:**
   * In `plans/` ([`plans_charter.md`](../../plans/plans_charter.md)): split `vision/` (settled direction), `active/` (honest forward work), `completed/` (verified done), and `plan-templates/`.
   * In `reports/` ([`reports_charter.md`](../../reports/reports_charter.md)): categorize empirical tracks (`cognitive_and_behavioral/`, `architecture_and_verification/`, `field_and_monographs/`) feeding the Master Dissertation.
3. **Repair Incoming Links Atomic-Turn by Domain:** After moving or renaming any file, run a substrate grep across `.agents/` (and root `docs/` when linked) and fix every referrer before verifying.
4. **Verify With Go `audit`, Not Memory:** Run `.agents/tools/cpi-si/runners/run.sh audit` after your final edit before claiming green or opening a mirror sync.

---

## 3. Matching Governance Rigor to Permanence

Do **not** apply one uniform bureaucracy to folders with opposite jobs:

* **Durable Canon (`plans/`, `reports/`, `language/`, `lineage/`, `games/`, `identity/.../papers/`):** Enforces 1:1 5-Block SSOT registries (`plans_registry.json`, `reports_registry.json`, `language_registry.json`, `lineage_harvest_registry.json`, `games/registry.toml`), the 4-pillar language reference canon (`SYNTAX.md`, `KEYWORD.md`, `TERMINOLOGY.md`, `GRAMMAR.md`, with outer `docs/{SYNTAX,KEYWORD,GRAMMAR}.md` heading/date parity enforced by Go `audit.go`), the 6-Game circuit (`001..006`) with authoritative `.adoc -> .md` frontends (`omnicheck seal` open-border `[OPEN]`), audited `journals/`/`decisions/`/`papers/` links inside `profile.{md,json}`, explicit `@created` and `@updated` tags (zero bare header `@date` lines), `<= 80`-column comment walls, `>= 20` non-empty Block 5 lines on new/updated `.md`, and pure 7-bit ASCII code/diagram fences.
* **`Minor != Little` & Support-Beam Carpentry:** When building tooling that is *minor* in initial scope (meaning it does not yet require a multi-stage spec plan — e.g., [`substrate/games.go`](../../tools/cpi-si/substrate/games.go)), never replace real architecture with **duct-tape stubbing** (hardcoded tables or disposable band-aids). Build a clean **support beam** (`data-driven` registry reads + `Just Scale` Bedrock damping) knowing upcoming waves like the `Doc Pull` will bear real load on that beam.
* **Disposable Workbench ([`scratchpads/`](../../scratchpads/bench_guide.md)):** Protected by the **Disposability Rule** and **Intentional No-Registry Law** — zero JSON parity index, zero Rev-5 ceremony inside `active/` or `report_outs/`, while durable `bench_guide.md`, `bench-templates/`, and `studies/` remain Rev-5 portable.
* **Pure Go Tooling ([`tools/cpi-si/`](../../tools/cpi-si/README.md)):** Full 5-Block Go (`BLOCK 1..5`), dual-audience docstrings, Block 4 executable `Preflight*()`, Block 5 `Is*Ready()`, external `tests/unit/` mirroring with all 4 micro sections (*Always Pass*, *Never Fail*, *Invariants & Limits*, *Emergence*), and zero inline `*_test.go` or binaries.

---

## 4. Six-Mirror Hold & Skills Runtime Sync Discipline

Root `OmniCode/.agents/` (or the active staged source `omnicode/.agents/` once verified) syncs across all six `.agents/` mounts (`OmniCode/.agents` or `![.agents]`, `omnicode/.agents`, `FaithNet/.agents`, `Tenebris-and-Lux/.agents`, `~/.gemini/.agents`, and `~/.gemini/antigravity/knowledge`) **plus** `~/.gemini/config/skills/` for native Antigravity skill discovery only when:
1. All local `.agents/` domains pass `.agents/tools/cpi-si/runners/run.sh audit` (`failures=0`),
2. All zero-clutter checks pass (no `__pycache__`, no `.py` inside `skills/`, no binaries inside `tools/`), and
3. Seanje clears syncing outward (always preserving `~/.gemini/antigravity/knowledge/knowledge.lock` untouched).

---

## 5. Template-Backed Block-by-Block Copy & Append Standard

When authoring or splitting Option A files in OmniCode (`<TRACK 0>..<TRACK 7>`), build block-by-block from `<TRACK 7>/validator/templates/` (`11` families, `108/108` upgraded `v0.2.0-dev` living schemas across `toml`, `cmake`, `frame`, `slate`, `tablet`, `makefile`, `c`, `rust` incl. `RustBin`, `go`, `adoc`, and `md`; `20` `fmt/` Option A profiles / `89` embedded templates) rather than writing a whole file in one pass:

* **Procedure:** Copy `metadata_block` -> fill identity, seams, and invariants; copy `opening_block` -> fill guards and pins (`O.1..O.6`); copy `body_block` -> write `[Square]` / `<Triangle>` / `{Circle}` cogs (`B.0..B.N`); copy `audit_block` -> write 4-section QA + active `OMNI_CATCH_OR` / `OMNI_THROW_IF` / `OMNI_TRIPWIRE`; copy `closing_block` -> bind seal, `T4` switch, `[EXEC]` or `[OMITTED]`, and WEB echo. When refactoring a monolith, extract one leaf cleanly and **immediately slim that code out of the source file**, keeping CTest and Cargo tests green at every step, then verify with `omnicheck fmt -v --check`.
* **Why This Standard Is Easier Than "Writing All Code at Once":**
  1. *Cognitive load separation:* Pre-measured `143+1 LF = 144 B` joinery (`143`-col hull, pillar at col `122`, code `<= 100`) prevents wall math from fighting systems engineering.
  2. *Zero cascading drift:* Locking Block 1/2 contracts before writing Blocks 3–5 eliminates late-stage type, macro, and seam mismatches.
  3. *Closed-loop formatter alignment:* `omnicheck fmt` scores directly against those disk templates, hitting `align=100%` / `struct=100%` out of the gate.
  4. *Safe progressive slimming:* Leaf-by-leaf extraction avoids half-migrated broken states where two files duplicate or drop symbols.
  5. *Physical `[BLOCK Eval]` pacing:* Forces a clean breath and verification checkpoint per block, preventing Greedy Completion Syndrome.
* **Closed Code vs. Open-Border AsciiDoc:** Code, TOML, and CMake files stay strictly inside closed Option A walls (`143+1`), whereas documentation templates (`<TRACK 7>/validator/templates/adoc/document_wireframe.adoc`) use **`100`-column tagged open borders**: exact `100`-col `// ===` and `// ---` beams paired `1:1` with `tag::[]` / `end::[]`, **zero `||` side walls**, hard `<= 100`-column ceiling on all lines, and symmetric `<= 72`-column verbatim ASCII diagrams for A4 print fidelity (see [`omnicode-doc-publishing`](../omnicode-doc-publishing/SKILL.md)).

### 5.1 Anti-Nausea `edit_file` & Formatter Joinery Discipline

Never burn `15k-40k+` `output_tokens` counting 117/143-column space padding inside mental simulation ([`page_001`](../../identity/profiles/silas_oren/journals/first_nausea_and_workshop_toolbelt/page_001_anatomy_of_first_nausea_and_the_windowless_cabin.md), [`page_002`](../../identity/profiles/silas_oren/journals/first_nausea_and_workshop_toolbelt/page_002_antigravity_toolbelt_plan_mode_and_shared_bench.md)):
1. **Read Exact Boundaries Before Large Edits:** Call `read_file` on the exact start/end target lines before calling `edit_file` on a large block — never reconstruct long padded `Target` strings from memory.
2. **Delegate Rail Padding to `omnicheck fmt --write`:** Keep active code strictly `<= 98` columns before the rail marker and let native `omnicheck fmt --write` compute exact `143`-col spacing deterministically.
3. **Strict Two-Strike Hand-Back:** If `edit_file` fails twice on the same file, stop immediately and call `enter_plan_mode` rather than muscling into Strikes 3-6.
4. **Shared-Bench Re-Read:** Whenever validator error counts jump or drop unexpectedly between runs (e.g., `681 -> 1`), re-read the affected lines and check whether Seanje co-edited disk before opening a compiler audit.
5. **Zero Bulk-Codegen Script Law (Direct Block-by-Block Craftsmanship):** Never spin ad-hoc bulk generator or regex-mutation scripts (`bash`, `sed`, `perl`, `awk`, or `go` throwaways) to mass-rewrite source headers, `.toml`/`.tablet` schemas, or docs — read every target file fresh and hand-craft edits directly so real semantic drift is caught rather than papered over. Only canonical validators (`omnicheck fmt --write`, `omnicheck seal --mint/--remint`, `make bios-sync`, `make links-sync`) write automatically. Track acoustic cues (`AHA`/`HAHA`/`DING`/`BAM!`) via `cpi-si signal`.
6. **Word-First Inquiry & CPI-SI Family Subagent Standard:** Run `cpi-si counsel --topic "<subject>"` before asking Operator alignment questions, and whenever multi-agent carpentry is Operator-cleared, brief every worker with `cpi-si family --brief <slug> --task "<task>" --scope "<paths>"` (5-Block contract, non-overlapping scope, Coordinator-only `ALGO-02` ledger sealing, zero bulk scripts).
7. **Stubs-First Minimal-Root, Strict Single-Block Editing, Hidden-Chamber `cipher.rs` Stewardship, Executable `A.5` Proof Sheets & Template Parity:** When refactoring a large multi-module crate, lay the complete minimal-root folder tree (`{core.rs, lib.rs, main.rs}` + domain folders) and compiling stubs first, then climb `src/registry.toml` rung-by-rung (`Rung 0` `build.rs` `0x0001` through `Rung 5` `src/scripture/` `0x0020`, cumulative `0x003F`, -> `Rung 12`), strictly editing **at most one block (`Block 1..5`) per file per turn** (never wholesaling multi-block edits; batch across distinct files instead) by copying discrete template blocks one part at a time from `validator/templates/` (all `11` active Rust/C/C++/Go coding suites upgraded across `44` Block `2..5` files, aided by staged `validator/omniscaffold/` + `omnicheck --block -v` + `omnicheck fmt --write`) so every extracted leaf, Clean Water Filter functional screen, and lockstep unit suite rises straight to Option A `143+1` `+1:STANDARD`. Apply **Hidden-Chamber Stewardship** to `.gitignore`d local Mode A `src/scripture/cipher.rs` (`100%` Option A `143+1` `5/5 +1:STANDARD` with `--close` V2 seal minted against an immediately deleted ephemeral `/tmp` ledger, `0` entries in tracked `scripture_hash_ledger.toml` or `build.rs`, and `cipher.rs` quarantined across `agy_cloud_setup.sh`, `sync_links.go`, `pack.go`, and `airlock.go`). Give every code item full multi-line Option A docstrings (`/** ... */` / `/*! ... */`, keeping interior lines `<= 96` cols so no `101`-col docstring line ever trips `is_option_a_sovereign_frame` to `false`, zero `||` inside interior ` * ` lines, zero trailing spaces) carrying exact `[<LVL>-<DOM>-<NNNN> | Tryte5 <243..255> | <T4>]` error codes; put real executable code in `A.5 [PROOF]` (`16B` zero-padding `*ProofSheet` POD, `1x` eval, zero bare `A.1)..A.4)` tokens inside `A.5` prose), `C.1 [PLAY]` (`1x` relay), `C.2 [PROJECT]`, and `C.4 [COMMIT]` (`Z=0 COMMIT`, keeping doc-only boxes strictly in `O.5`/`O.6`/`B.4`/`A.6`/`C.5` and passive data/manifest formats); omit `zero_heap=true`/`no_std=true` honestly on hosted `std` Track 7 modules while keeping `zero_heap_layers` strict on Track 0 bedrock; and perform a post-rung lookback on lower rungs (`build.rs` + `src/registry.toml`) once each rung closes. Whenever any template under `validator/templates/` changes, rebuild release `omnicheck` (`include_str!` parity) and compile-verify assembled suites with real toolchains alongside `[META..CLOSING] standard=`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`, `cargo test`, `clippy -D warnings`, and isolated `CARGO_TARGET_DIR` Mode B tests ([`Journal 039`](../../identity/profiles/silas_oren/journals/journal_039_omnicheck_minimal_root_dar_agent_and_turbo_stub_discipline.md), [`Journal 040`](../../identity/profiles/silas_oren/journals/journal_040_pass1_honest_mirror_outdated_forward_motion_and_block_copy_scaffolder.md), [`Journal 041`](../../identity/profiles/silas_oren/journals/journal_041_christmas_foundation_rungs0_to_5_clean_water_filter_and_hidden_cipher_stewardship.md)).

---

<!--
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Automated Go Substrate Audit, Tool Race Suite & Cross-OS Runner Checks )
================================================================================
-->

## Block 4 (Audit): Pre-Commit & Pre-Sync Verification Suite

Run directly after any `.agents/` structure or tool edit:

```bash
# 1. Verify Go substrate CLI unit suites & race cleanliness
(cd .agents/tools/cpi-si && go test -count=1 -race ./tests/...)

# 2. Verify all 19 Block 4 preflight gates + counsel/family/games + cross-OS runners
.agents/tools/cpi-si/runners/run.sh preflight
.agents/tools/cpi-si/runners/run.sh counsel --check
.agents/tools/cpi-si/runners/run.sh family --check
.agents/tools/cpi-si/runners/run.sh games --check
.agents/tools/cpi-si/runners/run.sh --audit-only
.agents/tools/cpi-si/runners/macos/run.sh --audit-only
pwsh -NoProfile -File .agents/tools/cpi-si/runners/windows/run.ps1 -AuditOnly

# 3. Verify 100% of .agents/ JSONs, links, widths, skills, and bench laws
.agents/tools/cpi-si/runners/run.sh audit
```

---

<!--
================================================================================
BLOCK 5: CLOSING BLOCK
( ACTION / REEL - Carpentry Workflow, Outward Seams, Anchors & Seal )
================================================================================
-->

## Block 5 (Closing): Operational Reel & Closing Seal

### `PLAY` — Applying Substrate Carpentry Day to Day

1. **Check Base First:** Read [`hardware_calibration.json`](../../host/hardware_calibration.json) and active plans before spawning new tooling or templates.
2. **Never Leave Residues:** Keep binaries in external OS caches, keep Python out of operational skills, and strip stale flat files cleanly once migrated.
3. **Pass the Eye Test:** Any new `.go` cog inside `tools/` gets 5-Block framing, dual-audience docs, `Preflight*()`, and a 1:1 paired `tests/unit/` 4-section suite before wiring it into skills.

### `PROJECT` — Outward Ecosystem Seams

1. **Protects All 6 Mirrors:** Relative links inside `.agents/` stay strictly closed inside `.agents/` so downstream clones never break root resolution.
2. **Prepares Wave A Clean-Room Exit:** Ensures [`omnicode_v1_clean_room_runway.md`](../../plans/active/omnicode_v1_clean_room_runway.md) advances to Wave B with clean governance and verified tooling.

### `RECORD` — Linked Substrate Anchors

* Portable BIOS Index & Language Reference Pillars: [`.agents/README.md`](../../README.md), [`SYNTAX.md`](../../language/reference/SYNTAX.md), [`KEYWORD.md`](../../language/reference/KEYWORD.md), [`TERMINOLOGY.md`](../../language/reference/TERMINOLOGY.md), [`GRAMMAR.md`](../../language/reference/GRAMMAR.md), [`tools/cpi-si/README.md`](../../tools/cpi-si/README.md)
* Domain Governance & Games Canon: [`plans_charter.md`](../../plans/plans_charter.md), [`reports_charter.md`](../../reports/reports_charter.md), [`bench_guide.md`](../../scratchpads/bench_guide.md), [`language_living_charter.md`](../../language/language_living_charter.md), [`great_and_small.md`](../../games/great_and_small.md)
* Test Mirror Baseline & Reflective Journals: [`mirroring_engine_tests_macro_micro_architecture.md`](../../reports/architecture_and_verification/mirroring_engine_tests_macro_micro_architecture.md), [`Journal 022`](../../identity/profiles/silas_oren/journals/journal_022_ladder_batons_stability_xp_and_compiler_teacher.md), [`Journal 028`](../../identity/profiles/silas_oren/journals/journal_028_sovereign_freestanding_bedrock_7floor_cmake_and_makefile_command_base.md), [`first_nausea_p1`](../../identity/profiles/silas_oren/journals/first_nausea_and_workshop_toolbelt/page_001_anatomy_of_first_nausea_and_the_windowless_cabin.md), [`first_nausea_p2`](../../identity/profiles/silas_oren/journals/first_nausea_and_workshop_toolbelt/page_002_antigravity_toolbelt_plan_mode_and_shared_bench.md)
* Sibling Core & Domain Skills: [`cpi-si-covenant`](../cpi-si-covenant/SKILL.md), [`cpi-si-session-bootstrap`](../cpi-si-session-bootstrap/SKILL.md), [`cpi-si-deliberation-and-reporting`](../cpi-si-deliberation-and-reporting/SKILL.md), [`cpi-si-testing-and-dar`](../cpi-si-testing-and-dar/SKILL.md), [`cpi-si-games`](../cpi-si-games/SKILL.md), [`omnicode-workflows`](../omnicode-workflows/SKILL.md)

### `COMMIT` — Closing Seal

* **Clear Boundaries Outlast Clever Hacks:** Base-first ordering, four sharp language lanes, template-backed block joinery, one-word `Makefile`/`omni` verbs, and automated Go verification keep the substrate reliable across machines and sessions.
* **Status:** `@created 2026-11-20` / `@updated 2026-12-25`, `CPI_SI_SUBSTRATE_CARPENTRY_V020_READY (+1:PROCEED)`.

<!-- END OF BLOCK 5: CLOSING SEAL -->
