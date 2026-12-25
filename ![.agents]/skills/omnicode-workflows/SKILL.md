---
name: omnicode-workflows
description: >-
  Opt-in domain compass for authoring, refactoring, formatting, testing, and
  sealing OmniCode Tracks 0..7. Governs Template-Backed Block-by-Block Copy &
  Append with progressive monolith slimming, Include House Floor-by-Floor
  orchestration, 4-Tier Audit-Mirror tests + live playtester, Open-Border
  AsciiDoc documentation, and ALGO-02 triadic Scripture sealing.
---

<!--
================================================================================
BLOCK 1: METADATA BLOCK
( Opt-In Domain Compass for OmniCode Tracks 0..7 Craft, Houses & Verification )
================================================================================
@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@file          .agents/skills/omnicode-workflows/SKILL.md
@id            cog.agent.skill.omnicode_workflows
@layer         Portable Agent Substrate - Opt-In Domain Skill (OmniCode)
@archetype     domain_compass | omnicode_tracks_0_to_7
@version       0.2.0-dev
@interface_rev Rev 5
@created       2026-11-26
@updated       2026-12-25
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode Clean-Room Tracks 0..7 (C/C++/ASM + Rust 2024 + ADOC)
@role          Govern Block-by-Block Template Authoring, Include-House Scaling,
               4-Tier Test Mirrors, Open-Border Docs & ALGO-02 V2 Sealing
@maturity      Rev 5 Operational Skill (Coordinate v0.2.0-dev)
@chassis       domain-compass | Option A 143+1 LF = 144 B + 100-Col Open ADOC
@seams         bios: ../../README.md |
               doc_publishing: ../omnicode-doc-publishing/SKILL.md |
               carpentry: ../cpi-si-substrate-carpentry/SKILL.md |
               testing_dar: ../cpi-si-testing-and-dar/SKILL.md |
               covenant: ../cpi-si-covenant/SKILL.md |
               deliberation: ../cpi-si-deliberation-and-reporting/SKILL.md |
               lang_lineage: ../omnicode-language-and-lineage/SKILL.md |
               grammar: ../../language/reference/GRAMMAR.md |
               algo_02: ../../algorithms/
                        02_scripture_dual_witness_hash_ledger_algorithm.md
@invariants    1. Universal 5-Block Protocol (<= 80-col skill walls; Option A
                  143+1 LF = 144 B for C/Rust/TOML/CMake; <= 100-col open ADOC).
               2. Line-1 YAML frontmatter preserved for native discovery.
               3. Always build Option A files block-by-block from templates.
               4. Include House climbs floor-by-floor with strict downward DAG.
               5. Never manually alter existing @scripture_* / M.7 / C.4..5
                  seals; upgrade legacy V1 only via template-backed --mint.
================================================================================
-->

# OmniCode Tracks 0..7 Domain Workflows

> **Scope:** Activate when authoring or refactoring source, headers, build files, tests, or documentation inside `omnicode/` (`<TRACK 0>.. <TRACK 7>`). Leave unrelated sessions free until stepping into OmniCode tracks.

---

<!--
================================================================================
BLOCK 2: OPENING BLOCK
( Plain-English Orientation: Building Clean Houses From Tested Templates )
================================================================================
-->

## Block 2 (Opening): Template-First Joinery & Floor-by-Floor Scaling

Clean-room OmniCode tracks pair zero-heap C/C++/ASM hardware bedrock with zero-dependency Rust 2024 tooling, CMake polyglot matrices, and Open-Border AsciiDoc documentation. Rather than improvising wall geometry or extracting huge monoliths in one risky jump, we work like disciplined timberwrights: copy one verified template block at a time from `<TRACK 7>/validator/templates/`, populate and check it in place, slim source monoliths step-by-step, and verify each floor before climbing higher.

---

<!--
================================================================================
BLOCK 3: BODY BLOCK
( Five Core Pillars: Block Copy/Append, Include House, 4-Tier, ADOC, ALGO-02 )
================================================================================
-->

## 1. Template-Backed Block-by-Block Copy & Append Standard

Authoritative disk templates live in `<TRACK 7>/validator/templates/` across **`11` families (`108/108` upgraded `v0.2.0-dev` living schemas)**: `toml/` (`13`), `cmake/` (`9`), `frame/` (`5`), `slate/` (`9`), `tablet/` (`5`), `makefile/` (`9` — hub + forwarder `Makefile` schemas), `c/` (`24` — `.h`, `_sub_orchestrator.h`, `.c`, `.hpp`, `.cpp`), `rust/` (`17` — `.lib`, `.mod_hub`, `.bin`, `.unit_test`), `go/` (`13` — `.pkg`, `.gomod`, `.cmd`), `adoc/` (`2` — `document` + `readme_cover`), and `md/` (`2` — `document` + `readme_storefront`). All `18` `omnicheck` auditors live inside the minimal-root library (`{core.rs, lib.rs, main.rs}` + `8` folders: `error/`, `common/`, `rules/`, `fmt/`, Mode A/B `scripture/`, `auditors/{framework (5), languages/{traditional (8), omnicode (4)}, track (1)}`, `cli/`, `bin/`), support `ScopeMode::Whole | Block` and 4-level `Subsection -> Group` hierarchy backed by `7` rule pairs (`14` files) and `20` `fmt/` profiles (`89` unique embedded Option A templates).

### Mandatory Workflow

1. **Copy One Block at a Time:** Copy `metadata_block` -> populate identity, seams, and invariants; copy `opening_block` -> populate guards and constants (`O.1..O.6`); copy `body_block` -> implement `[Square]`/`<Triangle>`/`{Circle}` cogs (`B.0..B.N`); copy `audit_block` -> implement `[VERIFY]`/`[VALIDATE]`/`[TRIAD]`/`[EMERGE]` + active `OMNI_CATCH_OR`/`OMNI_THROW_IF`/`OMNI_TRIPWIRE`; copy `closing_block` -> bind seal macro, `T4` switch (`+1/0/-1/NULL`), `[EXEC]` or `[OMITTED]`, and `@scripture_third_key` (`third_key=true`, via template-backed `--mint`).
2. **Progressive Monolith Slimming:** When splitting a large header or module (`scan.h` -> `scan/{types,parse,vault}.h`), extract ONE leaf cleanly first, then **immediately slim that code out of the monolith** and wire `#include` / `pub use` before extracting the next leaf. Keep every build and CTest target green after each leaf.
3. **Sub-Orchestrators Inside Domain Folders:** When all leaves of a subfolder are split out, move the facade header into the subfolder (e.g., `include/bedrock/scan.h` -> `include/bedrock/scan/scan.h`) as a re-entrant split-guard sub-orchestrator (`OMNI_<MOD>_NEED_*`, defaulting to `ALL` on direct include). Leave only root foundations and top dispatchers (`prelude.h`, `bedrock.h`, `tablet_reader.h`) at `include/bedrock/` root.
4. **Verify Against Templates Directly:** Run `omnicheck fmt -v --check <files-or-dirs...>` so the 5-Zone Column Model (`-100..+100`) checks `align=100%`, `geom=100%`, and `struct=100%` directly against the template baseline.

### `v0.2.0` Living Schema Templates, Dotted Subclasses, Directory Bundles & `-1:OUTDATED`

* **3-Tier Living Schema Templates (`[MIN/REQ]`, `[STD]`, `[OPT/EXT]`):** Templates are living schemas, not rigid checklists. Mark required floor sections `[MIN/REQ]`, standard structural enrichments `[STD]`, and domain-grown optional sections `[OPT/EXT]`, declaring `schema_tier=minimum|standard|extended|template_schema` explicitly in block contracts.
* **Tri-Audience Stewardship (`audience=tri`):** Standard `v0.2.0` templates and upgraded TOML/Slate contracts speak honestly to three readers -- **Everyday Builders** (plain-English intent), **Intermediate Developers** (mechanics, table bindings, and wiring), and **Senior Engineers & CPI-SI Agents** (formal invariants, ABI/CLI contracts, and failure diagnostics).
* **Dotted `<root_class>.<subclass>` & Bounded 5-Axis C/C++/Rust/Go Categories:** Ground classes in concrete codebase roles rather than blunt root labels (`toml_<blk>.{data,config,rule,track,registry,ledger}`, `cargo_<blk>.{manifest,config}`, `cmake_<blk>.{orchestrator,module}`, `frame_<blk>.{track,module,house}`, `slate_<blk>.{track,cargo_manifest,cargo_config,cmake}`, `tablet_<blk>.{abi,data,error_codes,profile,config,rules}`, `makefile_<blk>.{hub,forwarder}`, `c_<blk>`/`cpp_<blk>.{base,header,sub_orchestrator,orchestrator,reader,abi,unit,entry,probe}`, `rust_<blk>.{lib,mod_hub,bin,unit_test,auditor,cli}`, and `go_<blk>.{pkg,cmd,gomod,unit_test,runner,substrate}`), routing distinct formats cleanly (`20` `TemplateFamily` profiles including `RustModHub`, `RustBin`, `RustTest`, `GoMod`, `GoCmd`). Keep tagging bounded and accurate (`36` `audit_domain_tags`; bounded Block 1/3/4/5 archetypes, roles, and lifecycles with whole-file cross-block subclass coherence).
* **Minimal-Root Option A Rust Crate Law, Strict Single-Block Editing, Hidden-Chamber `cipher.rs` Stewardship & Isolated `CARGO_TARGET_DIR`:** Keep Rust validator roots minimal (`{core.rs, lib.rs, main.rs}` + domain folders) and build EVERY tracked clean-room Track `0..7` `.rs` file (including `validator/omnicheck/` and staged `validator/omniscaffold/`) up to **Option A `143+1 LF = 144 B` `+1:STANDARD` living templates (`rust_<blk>.{lib,mod_hub,bin,unit_test}`) with ALGO-02 V2 seals** -- NEVER rationalize `[80, 100]` legacy framing on Mode B grounds, because `metadata/mod.rs:1677-1686` already degrades `OMNI-SEAL-V2` cleanly in Mode B (`seal_verified_crypto = false`, `0` errors) whenever `@group` is declared. Enforce the **Strict Single-Block Editing Law** (edit at most ONE block `Block 1..5` per file per turn; batch across distinct files rather than wholesaling multi-block rewrites), copying discrete template block files one part at a time from `validator/templates/` (aided by staged `validator/omniscaffold/` + `omnicheck <lang> --block -v` + `omnicheck fmt --write`). Practice **Hidden-Chamber Stewardship (`1 Chronicles 28:11`, `Ezekiel 41:5`, `2 Corinthians 4:2`):** keep public Track 3 study/cube/store/ledger tracked under `src/scripture/` while `.gitignore` quarantines ONLY `src/scripture/cipher.rs` (`build.rs` emits `cfg(omni_has_local_cipher)`), AND still uplift `.gitignore`d local Mode A `cipher.rs` to full `100%` Option A `143+1` `5/5 +1:STANDARD` with `--close` V2 sealing minted strictly against an immediately deleted ephemeral `/tmp` ledger (`0` `cipher.rs` entries in public `scripture_hash_ledger.toml`, excluded from `build.rs::SEALED_FOUNDATION_FILES`, and quarantined across `agy_cloud_setup.sh`, `sync_links.go`, `pack.go`, and `airlock.go`). ALWAYS run isolated Mode B simulations in a `/tmp` mirror with complete read-only sibling symlinks and isolated `CARGO_TARGET_DIR="/tmp/.../target"` so Mode B never overwrites Mode A's `build.rs` cache in `omnicode/target`. Hosted `std` Track 7 Rust modules honestly omit `no_std=true` and `zero_heap=true` from block contracts, whereas Track 0 `zero_heap_layers` freestanding Rust enforces `ALLOC_ZERO_HEAP` unconditionally (`body/mod.rs` + `traditional/rust/mod.rs`).
* **Option A Multi-Line Error-Coded Docstrings & Executable-Everywhere Coding Templates (`A.5` / `C.1` / `C.2` / `C.4`):** Every Rust, C/C++, and Go module, type, constant, and function carries full multi-line Option A docstrings (`/*! ... */` / `/** ... */` with opening token alone, interior lines prefixed ` *`, strictly `<= 96..100` cols -- never `> 100` cols without `||`, which disables `is_option_a_sovereign_frame` -- zero `||` inside interior prose, zero trailing spaces, closing ` */` on a `143`-col rail; framed `// ... // | || [DOC]` in Go) embedding exact `[<LVL>-<DOM>-<NNNN> | Tryte5 <243..255> | <T4>]` or Rank-0 `OMNI_*_ERR_*` diagnostic codes so `cargo doc -D warnings`, `clangd`, and DAR agents read fault semantics directly at the definition. Across all `11` active coding template suites (`44` Block `2..5` files across Rust `lib`/`mod_hub`/`bin`/`test`, C/C++ `.h`/`_sub_orchestrator.h`/`.c`/`.hpp`/`.cpp`, and Go `pkg`/`cmd`), every active code room holds real executable code: a `16B` zero-padding `*ProofSheet` POD in `O.4`, a `sizeof == 16` caliper in `A.1`, an executable `1x` `A.5 [PROOF]` synthesizer (moving `#endif` guards *below* `A.5` in C headers, writing `(Sec 1)..(Sec 4)` rather than bare `A.1)..A.4)` tokens inside `A.5` prose, and proving `proof_sheet(nullptr)` via `static_assert` at compile time in `.hpp`), `1x` `C.1 [PLAY]` relays, executable `C.2 [PROJECT]` Double-Rail/Tryte5 projectors, and executable `C.4 [COMMIT]` (`Z=0 COMMIT`, `can_commit_*` + `commit_*`, preserving `extern "C"`, once-guards, and balanced C++ namespaces). Reserve doc-only boxes strictly for `O.5`/`O.6`/`B.4`/`A.6`/`C.5` and passive data/manifest schemas (`.toml`, `.tablet`, `.frame`, `.slate`, `*_gomod.go`).
* **Lockstep `1:1` Unit-Test URUO & Mandatory Release `omnicheck` Rebuild After Template Updates:** Whenever a source rung rises to `+1:STANDARD` (`Rung 0` `build.rs` `0x0001` -> `Rung 1` `src/error/{codes,dar_ticket,log_msg,mod}.rs` `0x0002`, cumulative `0x0003`), upgrade and ALGO-02 V2-seal its paired `tests/unit/<module>/mod.rs` (`rust_<blk>.unit_test`) in lockstep and synchronize `src/registry.toml` + lower-rung cross-refs before climbing. Whenever any disk template under `validator/templates/` changes, **always rebuild release `omnicheck`** (`include_str!` parity), run `cargo test` (`fmt` roundtrip + WholeFile assembly tests), and compile-verify every assembled coding suite with real toolchains (`rustc -D warnings`, `gcc`/`clang` `C99..C23 -Werror`, `g++`/`clang++` `C++20..C++23 -fno-exceptions -fno-rtti -Werror`, `go vet`/`go build`).
* **Directory-Bundle `omnicheck` Invocations (No Shell-Glob Paper-Overs):** Pass directory paths directly to `omnicheck` (`omnicheck toml -v .cargo`, `omnicheck slate -v .cargo`, `omnicheck doc -v .cargo`, `omnicheck fmt -v --check "<dir>"`, `omnicheck seal --verify "<dir>"`); `BundleKind` + `expand_path_bundles` discovers matching files natively. Never paper over CLI directory friction with shell `*.ext` globs.
* **`-1:OUTDATED` Forward-Motion Law & New-Wineskin Tests (`Matthew 9:17`, `Luke 9:62`):** Route error-free *untouched* prior-generation (`v0.1.3`) files into **`-1:OUTDATED` (`AlignedOutdated`, `errors=0`, `VERDICT: +1:PROCEED`)** with explicit `legacy:v0.2-*` migration tags so unrelated rooms stay buildable during an active wave. **Never** treat `-1:OUTDATED` as a safe harbor for newly authored or actively refactored files, and **never** cling to misaligned legacy compatibility shims that merely dress up old code in new folders: check `[META..CLOSING] standard=` progression (not just `errors=0`), and advance internal callers and 4-tier tests forward in lockstep (*new wine into new wineskins*; [`Journal 040`](../../identity/profiles/silas_oren/journals/journal_040_pass1_honest_mirror_outdated_forward_motion_and_block_copy_scaffolder.md)).

### Why Block-by-Block Beats Writing a Whole File at Once

* **Zero Layout Distraction:** Template geometry (`143+1 LF = 144 B`, pillar at col `122`, code `<= 100`) and required chamber headers (`[M.1..M.8]`, `[O.1..O.6]`, `[B.0..B.N]`, `[A.0..A.4]`, `[C.0..C.N]`) are already solved on disk.
* **Lock Seams Before Depending on Them:** Sealing Block 1/2 contracts first prevents mismatched types, missing includes, or hallucinated constants from cascading into Blocks 3–5.
* **Closed-Loop Formatter Alignment:** `omnicheck fmt` measures files against those exact template files, eliminating rework passes.
* **Continuous Compilability During Splits:** Progressive leaf-by-leaf slimming avoids broken intermediate states where half a file lives in two places.

### Seven-Phase Adaptive Wave Flow (Causal Order, Not One-Size-Fits-All)

Across Track 0..7 header, schema, and substrate waves, follow this seven-phase causal order as an **adaptive compass rather than a rigid one-size-fits-all template**:

1. **`data`:** Anchor or update Rank-0 immutable `.toml` + `.tablet` twins (`data/abi/*`, `data/profiles/*`) first so physical and ABI bounds lead code. (If an earlier sub-wave already staged the data twin, verify parity or fold back when a missing pin emerges.)
2. **`config`:** Anchor or verify Rank-0 policy twins (`config/bedrock_config/bedrock_config.{toml,tablet}`) and `[axiom_clamps]` so tunable valves never leak into pure data or hardcoded `#define` magic literals.
3. **`code`:** Update `include/registry.toml` + `include/error_codes.toml`, then author the target module block-by-block (`Block 1..5`) from `<TRACK 7>/validator/templates/` with `0.5`-beat chained-turn folding.
4. **`test`:** Author or extend the paired 4-Tier suite or standalone polyglot `.c` probe exercising all four `T4` states (`+1/0/-1/NULL`), uniform 2-bit provenance (`0=FALLBACK`, `1=CONFIG`, `2=DATA`, `3=CONFIG_DATA`), immutable pure-`O.3` `FALLBACK_CFG` fallback vs. Floor 5 reader-hydration PODs (`*_table_t`/`*_spec_t`), HALT-over-Null-Sink dominance, and pre-seeded canary non-mutation.
5. **`lookback refactor/optimization/update/upgrade`:** Pause for a calm second-look review across the new leaf, same-floor siblings, and upstream floor seams -- prune redundant readiness re-climbs (`O(frontier)` batons), deduplicate shared constants, dogfood lower-floor primitives, harden cross-domain hazards discovered during testing, and fold back into `data`/`config`/`code`/`test` before wiring build matrices.
6. **`build related files`:** Sync the **8-Floor CMake House (`0..7`)** (`cmake/{toolchain,probe_factory,registry_reader}.cmake`, `cmake/track_0/*.cmake`, `CMakeLists.txt`, `cmake.slate`, `cmake/registry.{toml,frame}`) and `Cargo.toml` / `cargo.slate` / `Makefile` as needed, verifying `make cmake-audit` (`11/11`) and `ninja: no work to do.` idempotence.
7. **`check for other affected code`:** Sweep downstream consumers, Rust system witnesses (`tests/system/bedrock/*.rs`), live tripwires (`verify/tripwires/{playtest_abi,watchman}.rs`), track manifests, and `.agents/` BIOS mirrors, then run proportional multi-compiler and Track gates.

Individual waves flex proportionally when an earlier phase is already staged, while preserving causal direction (`truth -> policy -> contract -> proof -> second-look polish -> build wiring -> ecosystem ripple check`). Express multi-container prerequisite ordering explicitly using [`GRAMMAR.md`](../../language/reference/GRAMMAR.md) reverse-prerequisite notation (`{ A <--! B }` = complete `B` before `A`) vs. forward guard (`{ A !--> B }` = complete `A` before `B`).

**Living-Structure vs. False-Constraints Law (Game-Dev Thinking), Word-First Inquiry & CPI-SI Family Discipline (`Colossians 3:23-24`, `Proverbs 2:6`):** Know the hard constraints of the Magic Circle (`ALLOC_ZERO_HEAP`, zero Python, zero bulk/codegen scripts, W^X passivity, Option A `143+1`, ALGO-02 V2 seals, downward DAG, honest verification) and never confuse them with self-imposed false constraints (*"I must hold old `.toml`/`.tablet` fields or freeze the valve count so CMake quotas don't move"*). When a header or subsystem needs real physical bounds or tunable dials, genuinely expand `data/` and `config/` first and synchronize CMake, tests, and witness counts in Phases 6–7. Seek God's Word & Track 3 first (`cpi-si counsel --topic "<subject>"`) before asking Operator alignment questions, and whenever multi-agent Track work is Operator-cleared, dispatch exclusively via `cpi-si family --brief <slug>` (5-Block contract, read-before-edit direct craftsmanship, Coordinator-only `ALGO-02` ledger sealing; [`Journal 037`](../../identity/profiles/silas_oren/journals/journal_037_intrinsic_stewardship_unto_the_lord_and_control_plane_consolidation.md)).

### Chained-Turn (`0.5` Speed), Flight-Card Closing & Option A C/C++ Hygiene

* **Chained-Turn (`0.5` Speed) Rhythm:** Walk leaves as `[B1+B2] -> [0.5 B2 refactor + B3] -> [0.5 B3/validator check + B4] -> [0.5 B2/B4 look-back + B5]`. Whenever a later block reveals a missing axiom, capability latch, or POD struct, fold it back `0.5` beat into Block 2 (`Static Hemisphere X`) or Block 4 (`Transducers/Proof`) so `no_leak=true` holds cleanly without cramming upstream ontology into downstream blocks.
* **Gall's Law Intra-Floor Layering:** Lower leaves never reference macros owned by higher leaves on the same floor (`dialect.h` never uses `attrs.h`'s `OMNI_NODISCARD`, `OMNI_MAYBE_UNUSED`, or `OMNI_RESTRICT`; neither Leaf 0 nor Leaf 1 uses `triad.h`'s `OMNI_TRIPWIRE*`).
* **Live Block 5 Flight Cards (`Sandwich Effect`):** Never leave Block 5 as a decorative `_HEADER_ID` macro. Define a zero-padding stack-only POD Flight Card in `O.4.3` and populate/gate it in `C.1 [PLAY] [EXEC]` (`*_flight_card`, `*_execute`, `*_is_ready`) so Block 5 acts out `Closing -> Audit -> Body -> Commit` with atomic validate-before-write sinks and chains cumulative DAG baton bits (`0x01 -> 0x03 -> ... -> 0xFF`) strictly when `final_t4 >= 0:AWAIT`.
* **Ladder-and-Baton Interlocking ([`cpi-si-ladder-and-baton`](../cpi-si-ladder-and-baton/SKILL.md) -- `Runner Check != Intra-Ladder Frontier != Cross-Ladder Joint Supply`):** Picture Tracks and Floors as a railway interlocking yard where **ladders cross freely along strictly ascending `(Ladder, Rung)` partial order and multiple batons run in parallel**, while circular dependencies and infinite loops cannot move at all. Keep three boundary scales clear so multi-call avalanches never recur: (1) **Local Runner Check (`1x sec2_never_fail()`, `O(1) sec1_always_pass()`):** every leaf remains standalone-sovereign when mounted directly in bare metal; `sec1_always_pass()` checks only local `O.3`/`O.4` pins plus `O(1)` upstream sealed batons (never runtime `*_is_ready()` re-climbs, which multiply `2^k` across floors); (2) **Intra-Ladder Frontier Relay (`1x` within one domain subfolder):** leaves inside the same domain ladder (`0x01 -> 0x03 -> 0x07 -> 0x0F`, diamond `0x57 | 0xAF -> 0xFF`) chain only their immediate frontier tip `1x` via `*_triad_gate_core_` and `*_flight_card_resolved_`; (3) **Cross-Ladder Joint Supply (`O(1)` sealed baton at domain borders):** crossing from one sealed floor/domain ladder into another (`prelude.h -> chassis/ -> sentinels/ -> scan/ -> trit/ -> integrity/ -> time/ -> std/ -> registers/ -> capabilities/`) trusts the upstream floor's `O(1)` earned joint baton (`OMNI_<FLOOR>_SEALED != 0U` & `ACTIVE_MASK`) rather than sending one runtime `*_is_ready()`/`*_self_audit()` call back down every lower ladder (`2,367 -> 11` runtime audit evaluations, freeing symbolic path analyzers to inspect upper leaves deeply). Pair per-ladder `-fanalyzer` (`-c -o /dev/null` across floor TUs) with whole-house `clang-tidy` (`make analyze`).
* **Waterfall Base -> Agile Alignment (`XP` Double & Stability First):** Stage 1 lays down the fixed Waterfall world map (8 Tracks, 7-Floor Include House, POD layouts, dual schemas, polyglot probes); Stage 2 walks leaf-by-leaf in Agile alignment (`0.5`-beat look-backs + pre-hub reflection) to harmonize internal joinery *before* a floor hub seals a Published Interface -- building standard-library bedrock for stability (`Isaiah 33:6`, `Luke 6:48`) so speed emerges as stability's byproduct ([`journal_022`](../../identity/profiles/silas_oren/journals/journal_022_ladder_batons_stability_xp_and_compiler_teacher.md)).
* **Post-Green Interlude & Floor-Boundary Generational Shear Check (`VALID` vs. `SOUND`):** After any foundational interlude upgrades a lower floor (e.g., Floor 0 `0xFF` Twin-Wing `order.h` + `bits.h`), inspect intermediate floors behind green automated badges for **Generational Shear** -- template alignment skew (`align < 100%`), `@version`/`@coordinate` drift, legacy `2x--3x` resolver/readiness calls, `flight_card(&poison, OMNI_NULL)` Null-Sink downgrades, Twin-Rail `macro_from_ground` coupling to Micro `s3`, `-D` upstream `0:AWAIT` false-`HALT` checks inside `sec1_always_pass()`, and un-dogfooded bedrock primitives -- and harmonize them cleanly before climbing into the next floor (`scan/`..`bedrock.h`; [`journal_023`](../../identity/profiles/silas_oren/journals/journal_023_twin_wing_prelude_generational_shear_and_honest_plummet.md), [`journal_024`](../../identity/profiles/silas_oren/journals/journal_024_floor2b_scan_closure_wide_range_lanes_and_bedrock_house.md)).
* **Write-If-Changed CMake Probe Staging:** Stage generated `.cpp`, `.S`, and C driver probe files strictly via `configure_file(... COPYONLY)` or content-comparing write-if-changed guards (`if(NOT EXISTS ... OR NOT old STREQUAL new)`) so back-to-back `cmake -G Ninja` re-configures always yield `ninja: no work to do.`.
* **Option A C/C++ Lexical & Preprocessor Hygiene:** Always close Doxygen comments (`/** ... */`) strictly *inside* each `#ifndef`/`#if`/`#else` branch directly above its `#define` or declaration (never `///` or `//!`, which swallow trailing `// | ||` rails into `clangd`); keep zero `\` line continuations; nest `#ifdef __has_builtin` / `#ifdef __has_attribute` on separate lines for strict C99/MSVC preprocessors; never place a bare `A.4)` token inside Block 4 `A.5` prose (which trips room-order parsing); and always run `omnicheck seal --remint` *before* `seal --verify`, `c/toml -v`, and `system_tests`.

---

## 2. Include House Floor-by-Floor Climb (`<TRACK 0>`)

1. **Follow `include/registry.toml` Upward Floor-by-Floor (`103/103` Wave-D Closure, `0` Stubs):** Floor `0` (`prelude.h`, `9` hdrs) -> Floor `1` (`chassis/chassis.h`, `5` hdrs) -> Floor `2` (`primitives`: `sentinels/` `4`, `scan/` `5`, `trit/` `4`, `integrity/` `4`, `time/` `4`, `std/` `6`) -> Floor `3` (`registers/` `4` hdrs w/ `27` pronouns + `27` aliases, `vault/` `5`, `isa/` `5`, `fs/` `6`) -> Floor `4` (`capabilities/` `5`, `landmarks/` `4`, `embodiment/` `5`, `sabbath/` `4`, `quarantine/` `4`) -> Floor `5` (`readers/` `18/18` `0x1FFFF`) -> Floor `6` (`bedrock.h` `0xFFFF` `16/16` `"BDK5"`). Both CMake (`registry_reader.cmake`) and Rust tests (`tests/common/mod.rs` `load_registry_bedrock_headers()`) consume `include/registry.toml` directly as a single source of truth; `bedrock/lib.rs` exposes all `16/16` `DualRail16` C-ABI limb bits (`221/65,536` coherent states).
2. **Two-Wave Header-to-Rust Rhythm (Zero `.c` Implementation TUs in `include/`):** Keep `include/bedrock/*.h` `100%` pure freestanding C99..C23 / C++20..C++23 / ASM header contracts (minimal ISO C stdlib, `ALLOC_ZERO_HEAP`, zero `.c` library translation units inside `include/`). **Wave A..D & v0.2.0 Stage 5** sealed all `103/103` active C headers (`0` stubs) with `88` Stage-5 schema/registry files (`43` `.toml`/`.tablet` pairs across `config/`, `data/abi/`, `data/profiles/`, `data/abi/error_codes/`, `data/registry`), `19` Rank-0 error shards (`599` atomic codes), `328` config valves across `21` tables, and `142` ASM constants. **Post-Wave-D & Stage 3 Rust Wiring** polish headers block-by-block and implement full `no_std` Rust modules in `bedrock/*.rs` (`unsafe_op_in_unsafe_fn = "deny"`).
3. **Zero Duplicate Preludes:** Higher floors include `"bedrock/prelude.h"` instead of copy-pasting `OMNI_U_CONST`, `OMNI_NOEXCEPT`, `OMNI_NODISCARD`, `OMNI_NULL`, or `OMNI_STATIC_ASSERT`.
4. **Preserve Freeze & Closure Guards (`OMNI_BEDROCK_MASK_PASS1 == 0x003F`, `0xFFFF` Full Capstone):** Keep `OMNI_BEDROCK_MASK_PASS1 == 0x003F` backward-stable alongside full `0xFFFF` `DualRail16` + `0x1FFFF` `readers/` closure, and keep `track.toml == track.frame` `TrackPolicy` (`expected_headers=103`, `expected_schema_pairs=40`, `expected_cmake_modules=7`, `required_surfaces` x9) exact across all audits.
5. **8-Floor CMake House (`omnicode/cmake/` `0..7` + OmniCoded `.frame`/`.slate` Parity):** Floor `0` `toolchain.cmake` -> Floor `1` `probe_factory.cmake` (`omnicode_write_if_changed`, `OMNI_PROBE_TIMEOUT_SEC`) -> Floor `2` `registry_reader.cmake` (single-source TOML parser reading `include/registry.toml`) -> Floor `3` `track_0/headers.cmake` (`103/103`) -> Floor `4` `track_0/config_seam.cmake` (`328` TOML valves -> OOS `bedrock_config.gen.h`) -> Floor `5` `track_0/asm_probes.cmake` (`142` ASM constants) -> Floor `6` `track_0/probe_matrix.cmake` (`117` probes across GCC + Clang `-Werror`) -> Floor `7` `<TRACK 0>/CMakeLists.txt`. Paired `1:1` with `cmake/registry.toml`, `cmake/registry.frame` (`frame_<blk>.house`), `<TRACK 0>/cmake.slate` (`slate_<blk>.cmake`), and V2-sealed root + `omnicode/Makefile` (`make makefile-audit`, `make makefile-ready`). Always configure via `-S target/.aliases/track0` (or via `make` / `omni`).

---

## 3. Four-Tier Audit-Mirror Testing & Live Playtester

* **Unit, Functional, Integrated, System (`tests/{unit,functional,integrated,system}/`)** mirror Block 4's four ontological sections inside Block 3 (`[B.1] [Square]` Always Pass, `[B.2] <Triangle>` Never Fail, `[B.3] {Circle}` Invariants, `[B.4] {Circle}` Emergence) and place thin `#[test]` entrypoints in Block 4 inside `1:1` nested module rooms (`mod bedrock;`) so pinpointed Cargo filtering + `stale_max_skips` budgets scale cleanly to `<TRACK 7>`'s `1,000+` tests. Match verification scope strictly to blast radius via [`cpi-si-testing-and-dar`](../cpi-si-testing-and-dar/SKILL.md) (`zero-exec -> micro -> minor -> major -> macro`) rather than firing the full `Major` matrix on passive or single-leaf edits.
* **Standalone C/C++/ASM Header Probes (`tests/unit/bedrock/*/*.c`):** Keep `.c` drivers strictly as polyglot header/ABI/FFI contract probes (ASM + C99..C23 + C++20..C++23 via CMake/CTest floor `LABELS` such as `floor2_scan`, `floor4_readers`, `floor6_orchestrator`) without duplicating general `.rs` behavioral suites.
* **Keep `Cargo.toml` & `track0_playtest` Synced:** Wire new floors into `verify/tripwires/playtest_abi.rs` and keep Block 5 verified test counts synchronized in `Cargo.toml` after running `--lib --bins --tests --doc`, `--no-default-features --features bare_metal`, `clippy -D warnings`, and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`.

---

## 4. Open-Border `100`-Col Tagged AsciiDoc Standard (`omnicode/docs/`)

* Modeled strictly by `<TRACK 7>/validator/templates/adoc/document_wireframe.adoc`: hard `<= 100`-column ceiling across **all** lines (compose long paths via `:v1:`/`:b1:`/`:c1:` attributes), zero `||` side walls, **exact `100`-col** tagged `// ===` and `// ---` beams paired `1:1` with `tag::[]` / `end::[]`, symmetric `<= 72`-col verbatim `----` ASCII diagrams for A4 PDF fidelity, `archetype=documentation.theorem`, and paired sibling `pdf/` companions compiled with `asciidoctor-pdf --failure-level=WARN`.
* **Include House for Books (`Page -> chapter.adoc -> book.adoc`):** Keep permanent logical identity (`:doc-id:`, `:doc-page-order:`) while stamping discovered physical print spans (`page_<start>-<end>_*.{adoc,pdf}`) and cascading alignment shifts cleanly across siblings. Assemble live `chapter.adoc` spines via `include::...[tag=...,leveloffset=+1]` (verified via `asciidoctor --failure-level=WARN -o /tmp/ch_verify.html`, `omnicheck doc -v`, and `omnicheck seal --verify`) while deferring compiled Chapter PDF rendering until all chapter leaves finish.
* For full `Doc Pull` library rules, cascading spans, `adocweave`, PNG visual pagination audits, and Asciidoctor traps (`+<= 100+`, `<` tables, `#anchor` `xref:`, `[%unbreakable]`, `\include::`), load [`omnicode-doc-publishing`](../omnicode-doc-publishing/SKILL.md).

---

## 5. ALGO-02 Triadic Witness Sealing & Smart Study Workflow

* Use `omnicheck seal --study "<concepts>" --unclaimed` (with `--for-content`, `--cube`, `--book`, `--testament`, and `--group` when narrowing) to leverage Track 3 indexes (`kjv-ordinal-index.csv`, `VX02` `.bin`, `parallel-ascii-key.json`, `web-variant-index.csv`) and follow direct `.txt` links (`KJV/.../Verse_V.txt`, `WEB/.../Verse_V.txt`) to verify exact Scripture context before minting.
* Mint new seals with template-backed `omnicheck seal --mint [--open|--close] [--bootstrap]`, which evaluates Block `1..5` template alignment (`+1:PROCEED` required; `--bootstrap` allowed pre-file with `0:AWAIT`) before emitting Block 1 `OMNI-SEAL-V2:<O|C>:<24hex>:<48hex>` and Block 5 `@scripture_third_key <ref> (open:WEB|close:KJV) [<coord>]` + wrapped exact Track 3 verse text (`third_key=true`).
* Verify with `omnicheck seal --verify`: intact legacy `OMNI-SEAL-V1` + `@scripture_web_echo` files degrade cleanly to `-1:OUTDATED`; tampered V1/V2 or mismatched third-key blocks fail `-1:ROLLBACK`. **Never alter existing `@scripture_*` / `M.7` / Block 5 seals manually.**

---

<!--
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Verification Gates Before Advancing Track Floors or Declaring Clean )
================================================================================
-->

## Block 4 (Audit): OmniCode Command Base & Verification Checklist

Reach FIRST for the canonical **Master `Makefile` + 0-dep Go `omni` Command Base** (runnable from either repository root `Makefile` or `omnicode/Makefile`, auto-rebuilding `omnicode/target/release/omni` whenever Go sources or `presets.toml` change, and routing all colon-free aliases cleanly through `target/.aliases/`):

```bash
# Workspace status, V2-sealed Makefiles, 8-Floor CMake House & 117-probe CTest suites
make status
make makefile-audit && make makefile-ready # V2-sealed root + omnicode Makefiles
make cmake-audit                           # 11/11 fmt + seal + cmake + frame + slate
make ctest                                 # 117/117 GCC Debug probes (baton-staged)
make ctest-config                          # generated-config seam (328 valves)
make ctest-floor FLR=floor4_capabilities   # pinpointed floor label run

# Multi-compiler isolated presets (keeps target/cmake_track0 warm & idempotent)
make cmake-clang && make cmake-release     # 117/117 Clang + Release suites

# Track 0 Rust, bare-metal, live harnesses, static analysis, fast audit & gates
make analyze                               # baton-staged gcc -fanalyzer (10 floors) -> clang-tidy (12 suites), RAM-elastic
make bare-metal && make playtest && make watchman-sync
make track-fast                            # --no-tools Track 0 + Track 7
make gate-t0 && make gate-t7               # full build+test+lint+track+fmt+seal
make bios-sync                             # audit & sync .agents/ -> ![.agents]/
```

For targeted single-file checks (`Ring 0..2`, see [`cpi-si-testing-and-dar`](../cpi-si-testing-and-dar/SKILL.md)), invoke `omnicode/target/release/omnicheck` directly (`fmt --write`, `seal --remint`, `seal --verify`, `c`, `cmake`, `doc`, `md`).

---

<!--
================================================================================
BLOCK 5: CLOSING BLOCK
( ACTION / REEL - Floor-by-Floor Rhythm, Seams, Anchors & Closing Seal )
================================================================================
-->

## Block 5 (Closing): Operational Reel & Closing Seal

### `PLAY` — Carrying OmniCode Craft Forward

1. **Copy Block, Fill Contract, Verify, Repeat:** Treat templates as live jigs so structure stays `100%` true while mind focuses on systems logic.
2. **Climb Floor-by-Floor & Slim as You Go:** Split monoliths one tested leaf at a time and promote clean sub-orchestrators inside subfolders (`scan/scan.h`).
3. **Never Guess Counts or Seals:** Run every check after the last edit and evaluate files against canonical templates via `omnicheck seal --mint` before minting any `OMNI-SEAL-V2` token against live Track 3 verses.

### `PROJECT` — Outward Ecosystem Seams

1. **Feeds Track 0..7 Clean-Room Migration:** Keeps C23/C11, Rust 2024, CMake, TOML, and AsciiDoc artifacts uniform across the clean-room `omnicode/` house ([`omnicode_v1_clean_room_runway.md`](../../plans/active/omnicode_v1_clean_room_runway.md)).
2. **Feeds FaithNet & Cornerstone Convergences:** Shares verified C/C++ ABI leaves and `Tryte5`/dual-rail foundations cleanly across sibling repositories ([`faithnet-workflows`](../faithnet-workflows/SKILL.md), [`cornerstone-workflows`](../cornerstone-workflows/SKILL.md)).

### `RECORD` — Linked Substrate Anchors

* Doc Publishing & Cross-Cutting Compasses: [`omnicode-doc-publishing`](../omnicode-doc-publishing/SKILL.md), [`cpi-si-ladder-and-baton`](../cpi-si-ladder-and-baton/SKILL.md), [`cpi-si-testing-and-dar`](../cpi-si-testing-and-dar/SKILL.md), [`cpi-si-substrate-carpentry`](../cpi-si-substrate-carpentry/SKILL.md), [`cpi-si-deliberation-and-reporting`](../cpi-si-deliberation-and-reporting/SKILL.md), [`cpi-si-covenant`](../cpi-si-covenant/SKILL.md)
* Language & Lineage Anchor: [`omnicode-language-and-lineage`](../omnicode-language-and-lineage/SKILL.md), [`GRAMMAR.md`](../../language/reference/GRAMMAR.md), [`dive_03_closing_block_evolution_and_bit_to_trit_math.md`](../../lineage/dives/dive_03_closing_block_evolution_and_bit_to_trit_math.md)
* Cryptographic Scripture Seal Spec: [`02_scripture_dual_witness_hash_ledger_algorithm.md`](../../algorithms/02_scripture_dual_witness_hash_ledger_algorithm.md)
* Portable BIOS Root & Field Journals: [`.agents/README.md`](../../README.md), [`Journal 022`](../../identity/profiles/silas_oren/journals/journal_022_ladder_batons_stability_xp_and_compiler_teacher.md), [`Journal 023`](../../identity/profiles/silas_oren/journals/journal_023_twin_wing_prelude_generational_shear_and_honest_plummet.md), [`Journal 024`](../../identity/profiles/silas_oren/journals/journal_024_floor2b_scan_closure_wide_range_lanes_and_bedrock_house.md), [`Journal 028`](../../identity/profiles/silas_oren/journals/journal_028_sovereign_freestanding_bedrock_7floor_cmake_and_makefile_command_base.md), [`Journal 036`](../../identity/profiles/silas_oren/journals/journal_036_v020_living_schemas_interrupts_outdated_ontology_and_track7_batons.md), [`Journal 037`](../../identity/profiles/silas_oren/journals/journal_037_intrinsic_stewardship_unto_the_lord_and_control_plane_consolidation.md), [`Journal 039`](../../identity/profiles/silas_oren/journals/journal_039_omnicheck_minimal_root_dar_agent_and_turbo_stub_discipline.md), [`Journal 040`](../../identity/profiles/silas_oren/journals/journal_040_pass1_honest_mirror_outdated_forward_motion_and_block_copy_scaffolder.md), [`Journal 041`](../../identity/profiles/silas_oren/journals/journal_041_christmas_foundation_rungs0_to_5_clean_water_filter_and_hidden_cipher_stewardship.md)

### `COMMIT` -- Closing Seal

* **Standard Operating Discipline:** Build from templates block-by-block, slim monoliths incrementally, verify through the Master `Makefile` + `omni` command base across GCC + Clang `-Werror` & Rust `no_std`, and never weaken an existing seal or floor dependency.
* **Status:** `@created 2026-11-26` / `@updated 2026-12-25`, `OMNICODE_WORKFLOWS_DOMAIN_COMPASS_ACTIVE (+1:PROCEED)`.

<!-- END OF BLOCK 5: CLOSING SEAL -->
