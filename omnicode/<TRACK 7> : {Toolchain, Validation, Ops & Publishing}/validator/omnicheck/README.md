<!-- ===[ BLOCK 1: METADATA ]=========================================== tag::block-1-metadata[] -->
<!--
WHAT/HOW/WHEN/WHERE/WHY (BLOCK 1 - METADATA):
  WHAT : Invisible 5-Block storefront header for the Track 7 `omnicheck` & `omnitool` Rust crate.
  HOW  : Wrap lines <= 100 ASCII cols; zero side walls; pair 100-col tag::[] / end::[] seams.
  WHEN : Auto-rendered on GitHub, IDE trees, and Cargo crate metadata (`readme = "README.md"`).
  WHERE: Directly above `# Title` and Block 2 (Axioms); renders invisibly on GitHub & Pandoc HTML.
  WHY  : Grounds the zero-dependency 5-Block framework linter & unified CLI with live V2 witness.
-->
<!-- ---[ M.0: METADATA INDEX ]----------------------------------------------- tag::meta-index[] -->
<!--
Maps M.1..M.9 header keys inside Block 1 HTML comments:
  M.1..M.3 Identity, Who & Lifecycle | M.4..M.6 Placement, Audience, Seams & Invariants
  M.7 Triadic Scripture Grounding & Seal | M.8 Tri-Audience Purpose | M.9 Markdown Contract
-->
<!-- ------------------------------------------------------------------------- end::meta-index[] -->
<!-- ---[ M.1..M.3: IDENTITY, WHO & LIFECYCLE ]---------------------------- tag::meta-identity[] -->
<!--
@doc-project:       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@doc-track:         <TRACK 7> : {Toolchain, Validation, Ops & Publishing}
@doc-file:          validator/omnicheck/README.md
@doc-id:            omnicode.track7.validator.omnicheck.readme
@doc-group:         track7.validator.omnicheck
@doc-layer:         Track 7 Layer 1 - Standalone Framework Linter & Unified Toolchain Storefront
@doc-archetype:     crate_storefront | documentation | validator_overview
@doc-version:       0.2.0-dev
@doc-coordinate:    20% of Cycle 0 toward 1.0.0
@doc-interface-rev: Rev 5
@doc-status:        active-framing
@doc-created:       2026-12-29
@doc-updated:       2026-12-30
@doc-repository:    https://github.com/Novaking34/OmniCode_Framework
-->
<!-- ---------------------------------------------------------------------- end::meta-identity[] -->
<!-- ---[ M.4..M.6: PLACEMENT, AUDIENCE & INVARIANTS ]-------------------- tag::meta-placement[] -->
<!--
@doc-book:       track-7-publishing-and-validation
@doc-chapter:    validator/omnicheck
@doc-role:       Complete Operational Manual for `omnicheck` and `omnitool` (Rust 2024)
@doc-audience:   Everyday Builders, Intermediate Developers & Systems Architects / CPI-SI Agents
@doc-maturity:   Pass-2 Active (0x7FFF; 324/324 +1:STANDARD; 28 Auditors; 28 Fmt; 5 Caches)
@doc-seams:      adoc: README.adoc | cargo: Cargo.toml | slate: cargo.slate | reg: registry.toml |
                 track: ../../TRACK.adoc | rules: ../rules/ | templates: ../templates/
@doc-invariants: <=100 cols; zero side walls; 7-bit ASCII; LF; 0 external crates; V2 seal
-->
<!-- --------------------------------------------------------------------- end::meta-placement[] -->
<!-- ---[ M.7: SCRIPTURE GROUNDING & SEAL ]------------------------------- tag::meta-grounding[] -->
<!--
@scripture-kjv:       Judges 3:4
@scripture-kjv-text:  "And they were to prove Israel by them, to know whether they would hearken
                       unto the commandments of the LORD, which he commanded their fathers by the
                       hand of Moses."
@scripture-web:       Judges 9:15
@scripture-web-text:  "The bramble said to the trees, If in truth you anoint me king over you,
                       then come and take refuge in my shade; and if not, let fire come out of
                       the bramble, and devour the cedars of Lebanon."
@scripture-principle: Framework linting proves every file's 5-Block structure and triadic witness
                      cleanly at the gate before inner AST compilation or cross-language
                      transpilation.
@scripture_seal OMNI-SEAL-V2:O:7ad3a04e218d3ab0b4ff9889:f0913f3c076820d08dae05e7d47bde235ee73cf7521ed0b7
-->
<!-- --------------------------------------------------------------------- end::meta-grounding[] -->
<!-- ---[ M.8: TRI-AUDIENCE PURPOSE ]--------------------------------------- tag::meta-purpose[] -->
<!--
@purpose-layman:       Explains what `omnicheck` and `omnitool` check and how to run safe gates.
@purpose-intermediate: Details 37 verbs, 7 omnitool stages, 28 auditors, 28 fmt profiles & 5 caches.
@purpose-expert:       Pins Mode A/B parity, 370 Tryte5 DAR codes, 0x7FFF/0x0FFE & Framework IR.
-->
<!-- ----------------------------------------------------------------------- end::meta-purpose[] -->
<!-- ---[ M.9: MARKDOWN DIALECT & CONTRACT ]------------------------------- tag::meta-markdown[] -->
<!--
@md-dialect:     CommonMark 0.31 + GFM (alerts, tables, tasks) + Mermaid + Safe HTML5
@adoc-twin:      README.adoc
@meta-contract:  archetype=md_metadata|ceiling_cols=100|open_sides=true|tagged=true|no_leak=true
-->
<!-- ---------------------------------------------------------------------- end::meta-markdown[] -->
<!-- =================================================================== end::block-1-metadata[] -->

<!-- ===[ BLOCK 2: OPENING - PREAMBLE & AXIOMS ]========================== tag::block-2-axioms[] -->
<!-- ---[ O.0: AXIOMS INDEX ]----------------------------------------------- tag::axioms-index[] -->
<!--
O.1 Title & Epigraph | O.2 Lead, Scan Card & Drawer TOC | O.3 Crate Role Boundary
O.4 Scope & GFM Alerts | O.5 Vocabulary | O.6 Verified Bounds | O.7 Tri-Audience Model & Gate
-->
<!-- ----------------------------------------------------------------------- end::axioms-index[] -->
<!-- ---[ O.1: TITLE & EPIGRAPH ]-------------------------------------- tag::preamble-epigraph[] -->

# `omnicheck` & `omnitool` -- Track 7 Zero-Dependency Framework Linter

> "And they were to prove Israel by them, to know whether they would hearken unto the commandments
> of the LORD, which he commanded their fathers by the hand of Moses."
> -- Judges 3:4 (KJV)
> "The bramble said to the trees, If in truth you anoint me king over you, then come and take
> refuge in my shade; and if not, let fire come out of the bramble, and devour the cedars of
> Lebanon."
> -- Judges 9:15 (WEB)

<!-- ------------------------------------------------------------------ end::preamble-epigraph[] -->
<!-- ---[ O.2: LEAD, SCAN CARD & TOC ]---------------------------- tag::preamble-lead-abstract[] -->

`omnicheck` is OmniCode's zero-dependency Rust 2024 **Framework Linter**, Option A formatter, and
ALGO-02 Scripture ledger tool, paired with the unified `omnitool` 7-stage validator CLI. Before
inner Track 1+ AST or semantic linters exist, `omnicheck` verifies the **architectural envelope**
of every source, schema, config, and documentation file across `21` file families.

* **Coordinate (`0.2.0-dev`):** Pass-2 Rungs `0..12` + Wings `7A..7C` (`0x7FFF` crate baton /
  `0x3FFF` build-time Proof Sheet; `324/324` Mode A / `323/323` public `.rs` at `5/5 +1:STANDARD`).
* **Active Coverage:** `37` CLI commands, `7` `omnitool` stages, `28` active auditors (`5`
  framework + `16` traditional + `6` omnicode + `1` track), `28` Option A `fmt` profiles (`128`
  embedded / `155/155` disk living schemas across `21` families), and `370` Tryte5 DAR presets.
* **Performance & Verification:** `5` in-process caches + `[profile.dev] opt-level = 1` + external
  `infra/omni` slice batons driving the `0x0FFE` Clean Water Filter (`1,293` Mode A / `1,287` Mode
  B tests, `0` external crates, `#![forbid(unsafe_code)]`).

<details>
<!-- no toc -->
<summary>Crate Manual Map (Quick Navigation)</summary>

1. [1. Framework Linting Scope and Operating Rules][s1]
2. [2. Architecture, Complete CLI/omnitool Reference, Auditors, Fmt, Seal & Caching][s2]
3. [3. Verification Bench, Benchmark Speedup and T4 Proof Matrix][s3]
4. [4. Closing Statement and Active T4 Switch][s4]

</details>
<!-- ------------------------------------------------------------- end::preamble-lead-abstract[] -->
<!-- ---[ O.3: STOREFRONT ROLE BOUNDARY ]----------------------- tag::preamble-format-boundary[] -->

---

*Format Role Note:* This Markdown manual pairs `1:1` with the canonical AsciiDoc tool manual
[README.adoc](README.adoc), [Cargo.toml](Cargo.toml), [cargo.slate](cargo.slate),
[src/registry.toml](src/registry.toml), and [TRACK.adoc](../../TRACK.adoc).
<!-- ----------------------------------------------------------- end::preamble-format-boundary[] -->
<!-- ---[ O.4: SCOPE & GFM ALERTS ]----------------------------- tag::axioms-scope-admonitions[] -->

## 1. Framework Linting Scope and Operating Rules

> [!NOTE]
> **Framework Linting First, AST Linting Later:** `omnicheck` does not yet perform full Track 1+
> inner-language semantic or AST linting. Instead, it enforces the **Universal 5-Block coordinate
> lattice** (`Metadata -> Opening -> Body -> Audit -> Closing`), `143+1` / `100`-col geometry,
> boundary contracts, `370` Tryte5 DAR error links, and triadic `OMNI-SEAL-V2` seals across every
> language -- creating a uniform Framework IR ready for cross-language transpilation.

> [!IMPORTANT]
> **Mode A / Mode B Parity & Zero External Crates:** Both `[dependencies]` and `[dev-dependencies]`
> stay strictly empty (`std` only). Local workstations run Mode A with sovereign `.gitignore`d
> `src/scripture/cipher.rs` (`0` rows in public ledger); cloud sandboxes compile and test Mode B
> cleanly without `cipher.rs` and defer V2 sealing to local PC sign-off.
<!-- ----------------------------------------------------------- end::axioms-scope-admonitions[] -->
<!-- ---[ O.5: VOCABULARY ]-------------------------------------------- tag::axioms-vocabulary[] -->

### 1.1 Shared Crate Vocabulary

* **Framework Linter:** A structural verifier checking 5-Block boundaries, contracts, geometry,
  and witness seals across `21` file families before inner compilers run.
* **Three-Tier Living Grading:** Scores every block as `+1:STANDARD` (`[MIN/REQ]` + `[STD]`),
  `0:MINIMAL`, `-1:OUTDATED` (error-free prior-gen artifact), or `NULL:MISALIGNED`.
* **Clean Water Filter (`0x0FFE`):** Four-tier test ladder (`functional -> unit -> integrated ->
  system`) where lower tiers publish `16B` receipts before upper tiers advance.
* **Mode A vs. Mode B (`cipher_seam`):** Compile-time `build.rs` probe (`omni_has_local_cipher`)
  keeping sovereign ALGO-02 HMAC minting local while keeping public study and verification open.
<!-- ------------------------------------------------------------------ end::axioms-vocabulary[] -->
<!-- ---[ O.6: BOUNDS CHECKLIST ]-------------------------------- tag::axioms-bounds-checklist[] -->

### 1.2 Verified Crate Bounds (`v0.2.0-dev`)

* [x] `324/324` Mode A (`323/323` public) `.rs` files at `5/5 +1:STANDARD` (`0` warnings/unsafe).
* [x] `37` CLI commands, `7` `omnitool` stages, `28` auditors, `28` `fmt` profiles (`128`/`155`).
* [x] `370` Tryte5 DAR diagnostic presets, `5` in-process caches & `[profile.dev] opt-level = 1`.
* [x] `1,293` Mode A / `1,287` Mode B Rust tests passing cleanly (`0` external crates).
<!-- ------------------------------------------------------------ end::axioms-bounds-checklist[] -->
<!-- ---[ O.7: TRI-AUDIENCE MODEL & POSTURE ]------------------------ tag::axioms-mental-model[] -->

> **For Everyday Builders, Intermediate Developers & Systems Architects:** Everyday builders run
> `omnicheck status` and `omnitool gate` for instant green/red truth; intermediate developers use
> the 37-verb CLI, 28-auditor, 28-profile, sealing, and caching tables in Block 3; systems
> architects verify Mode A/B parity, `370` DAR codes, and `0x7FFF` proof contracts in Block 4.

<!-- :intake-posture: archetype=md_axioms|ceiling_cols=100|open_sides=true|no_leak=true -->
<!-- ---------------------------------------------------------------- end::axioms-mental-model[] -->
<!-- ===================================================================== end::block-2-axioms[] -->

<!-- ===[ BLOCK 3: BODY - THEOREM ]====================================== tag::block-3-theorem[] -->
<!-- ---[ T.0: THEOREM INDEX ]--------------------------------------------- tag::theorem-index[] -->
<!--
T.1 Minimal-Root Topology (Rungs 0..12) | T.2 Complete 37-Verb CLI & 7-Stage omnitool Reference
T.3 28 Auditors & 3-Tier Grading | T.4 28 Option A fmt Profiles & Sanctuary Locks
T.5 Mode A/B ALGO-02 Sealing | T.6 5 In-Process Caches, 370 DAR & 0x0FFE | T.7 Contract
-->
<!-- ---------------------------------------------------------------------- end::theorem-index[] -->
<!-- ---[ T.1: WORKSPACE TOPOLOGY & MERMAID ]----------------- tag::theorem-topology-inventory[] -->

## 2. Architecture, CLI, Auditors, Fmt, Seal and Caching

### 2.1 Minimal-Root Topology (`Rungs 0..12` + `Wings 7A..7C`, `0x7FFF`)

`omnicheck` keeps its crate root strictly minimal (`{core.rs, lib.rs, main.rs}` plus `8` domain
folders orchestrated downward as an acyclic DAG in [src/registry.toml](src/registry.toml)). Every
rung synthesizes an executable `16B` `*ProofSheet` POD and `12B` `*FlightCard` POD in Block 4 `A.5`
before releasing its bit into the `0x7FFF` crate baton (`0x3FFF` compile-time Proof Sheet in
[build.rs](build.rs)):

```mermaid
flowchart LR
    R0["R0 error (370 DAR)"] --> R1["R1 common (IO/Text)"]
    R1 --> R2["R2 core (5-Block)"]
    R2 --> R3["R3 rules (7 Twins)"]
    R3 --> R4["R4-5 scripture (A/B)"]
    R4 --> R6["R6-7 auditors (28)"]
    R6 --> R8["R7A fmt (28 Prof)"]
    R8 --> R9["R9 cli (37 Verbs)"]
    R9 --> R10["R10-12 omnitool/lib/main"]
    R10 --> CW["0x0FFE 4-Tier Filter"]
```

| Rung (Bit) | Module Path | Responsibility & Verified Scope (`v0.2.0-dev`) |
| :--- | :--- | :--- |
| `R0 (0x0001)` | [error/mod.rs](src/error/mod.rs) | `370` Tryte5 DAR codes, tickets & logs |
| `R1 (0x0002)` | [common/mod.rs](src/common/mod.rs) | Text, ASCII, lines, decor & file I/O |
| `R2 (0x0004)` | [core.rs](src/core.rs) | `CheckReport`, `ScopeMode` & 5-Block core |
| `R3 (0x0008)` | [rules/mod.rs](src/rules/mod.rs) | `7` `.toml`/`.tablet` twins + parity cache |
| `R4-5 (0x0030)` | [scripture/](src/scripture/mod.rs) | Track 3 study, Cube math & Mode A/B seam |
| `R6 (0x0040)` | [framework/](src/auditors/framework/mod.rs) | `5` Universal Blocks (`B1..B5`) |
| `R7A (0x0080)` | [fmt/mod.rs](src/fmt/mod.rs) | `28` Option A profiles, `128` cached tpls |
| `R7B (0x0100)` | [languages/](src/auditors/languages/mod.rs) | `16` trad + `6` omnicode capsules |
| `R7C (0x0200)` | [track/](src/auditors/track/mod.rs) | Whole-track sweep & `28`-auditor hub |
| `R9 (0x0800)` | [cli/mod.rs](src/cli/mod.rs) | `37` POSIX CLI verbs, bundles & JSON/text |
| `R10-12 (0x7000)` | [lib.rs](src/lib.rs) | `omnitool` (`7` stages), `main.rs`, `build.rs` |
<!-- --------------------------------------------------------- end::theorem-topology-inventory[] -->
<!-- ---[ T.2: COMPLETE CLI & OMNITOOL REFERENCE ]---------------- tag::theorem-quickstart-cli[] -->

### 2.2 Complete `omnicheck` (37 Verbs) & `omnitool` (7 Stages) CLI Reference

* **Global Flags (Accepted Before or After Subcommands Until `--`):**
  * `-v` / `--verbose`: Emit per-file `[TRACE]` provenance and `[META]`..`[CLOSING]` tier counts.
  * `-q` / `--quiet`: Suppress info cards and non-strict warnings; `-s` / `--strict`: warnings fail.
  * `--no-tools`: Skip external compilers (`asciidoctor`, `gcc`/`g++`); `--rules <dir>`: rules path.
  * `-f` / `--format <text|compact|json>`: Deterministic human cards, single-line summary, or JSON
    (`command`, `verdict`, `checked`, `errors`, `warnings`, `issues`).
  * `--scope <auto|whole|block>` / `--block`: Auto-detect or force Whole-File vs single-Block mode.
* **Deterministic POSIX Exit Codes:** `0` (`EXIT_PROCEED`, `+1:PROCEED` / read-only `0:AWAIT`),
  `1` (`EXIT_ROLLBACK`, audit error or strict warning), `2` (`EXIT_USAGE`, syntax/arity/preflight).

| Family | Commands & Aliases (`37` Total) | Scope & Duty |
| :--- | :--- | :--- |
| **System (5)** | `status`, `self-audit`, `auditors`, `version`, `help` | Self-audit & help |
| **Trad: Docs (2)** | `doc` (`adoc`), `md` | 100-col `.adoc`/`.md` |
| **Trad: Build (4)** | `toml`, `cmake`, `make` (`makefile`), `shell` (`sh`) | Build & shell |
| **Trad: Data (2)** | `json`, `jsonc` | JSON & JSONC configs |
| **Trad: Ops (3)** | `systemd` (`unit`), `yaml` (`yml`), `modelfile` | Units, YAML & Ollama |
| **Trad: Code (5)** | `rust`, `c`, `go`, `asm` (`nasm`/`gas`), `ld` (`linker`) | Rust/C/Go/ASM/LD |
| **OmniCode (6)** | `tablet`, `frame`, `slate`, `omni`, `tape`, `omni-tape` | Native formats |
| **Framework (1)** | `framework` (`fw`) | All 5 Blocks (`B1..B5`) |
| **Blocks 1..2 (2)** | `metadata` (`meta`), `opening` (`open`) | Block 1 & 2 capsules |
| **Blocks 3..5 (3)** | `body`, `audit`, `closing` (`close`) | Block 3..5 capsules |
| **Track (1)** | `track <track_dir>` | Whole-track sweep |
| **Tooling (3)** | `rules`, `fmt`, `seal` | Parity, fmt, V2 seal |

* **`omnitool` Top-Level Commands (`7`):** `check <omnicheck args...>`, `all` (`status -> rules`),
  `gate [track_dir]` (`status -> rules -> optional track`), `stages`, `status`, `version`, `help`.
* **`omnitool` Ordered Stages (`7`):** `status -> self-audit -> rules -> auditors -> fmt -> seal ->
  track`.

```bash
BIN="omnicode/target/release/omnicheck"
TOOL="omnicode/target/release/omnitool"

"$BIN" status                                   # Self-audit, rule parity & telemetry card
"$BIN" auditors                                 # List all 28 active auditors & 28 fmt profiles
"$BIN" fmt --check validator/omnicheck/src      # Check 143+1 Option A framing across src/
"$BIN" systemd infra/systemd                    # Audit 5-Block systemd .service/.timer units
"$BIN" yaml -v validator/templates/yaml         # Audit open-border YAML config/CI wireframes
"$BIN" modelfile validator/templates/modelfile  # Audit 5-Block Ollama Modelfile vocal organs
"$BIN" --block asm validator/templates/asm      # Audit 1-block NASM/GAS prefabs in Block scope
"$BIN" --block ld validator/templates/ld        # Audit 1-block GNU ld/lld prefabs in Block scope
"$BIN" --block omni validator/templates/omni    # Audit 1-block .omni prefabs in Block scope
"$BIN" seal --study "plumb line" --unclaimed    # Study Track 3 KJV/WEB verses offline
"$BIN" seal --verify validator/ledger/scripture_hash_ledger.toml
"$TOOL" stages && "$TOOL" gate                  # List 7 stages & run composite Track 7 gate
```

### 2.3 All 28 Active Auditors, 28 Option A `fmt` Profiles & Mode A/B Sealing

* **28 Active Auditors & 3-Tier Grading:** Every directory argument works as a native **Directory
  Bundle** (transparently listing auditable vs. skipped siblings). Each block grades as
  `+1:STANDARD` (`[MIN/REQ]` + `[STD]` + 4-level `Subsection -> Group`), `0:MINIMAL`,
  `-1:OUTDATED` (error-free prior-gen artifact, `errors=0`), or `NULL:MISALIGNED` (`-1:ROLLBACK`).
* **28 Option A `fmt` Profiles (`128` Embedded / `155` Disk Schemas across `21` Families):**
  * `C` (`2`): `C`, `CSubOrch` | `Rust` (`4`): `Rust`, `RustModHub`, `RustBin`, `RustTest`
  * `Go` (`3`): `Go`, `GoCmd`, `GoMod` | `Shell` (`2`): `Shell`, `ShellRunner`
  * `ASM/LD` (`3`): `Asm` (NASM `;`), `AsmGas` (GAS `/* */`), `Ld` (GNU ld / LLVM lld `/* */`)
  * `TOML/Build/Ops` (`8`): `Toml`, `TomlCargo`, `TomlCargoConfig`, `CMake`, `CMakeModule`,
    `Makefile`, `MakefileForwarder`, `Systemd` (column-1 `#` + bare INI `<= 100` cols)
  * `OmniCode` (`6`): `Frame`, `Slate`, `SlateCmake`, `Tablet`, `Omni`, `Tape`
  * **Three-Tier Sanctuary Locks:** **Tier 1 (`AutoFixable`)** fixes horizontal rail padding to
    exact `143+1` cols; **Tier 2 (`ReportOnly`)** reports `> 100`-col active code/docstrings
    without auto-wrapping syntax; **Tier 3 (`SanctuaryLocked`)** locks `M.7` Scripture & V2 seals.
* **Mode A vs. Mode B `ALGO-02 V2` Sealing & `cipher.rs`:** `--study`, `--ground` (BM25 + KJV/WEB
  PMI + `0:SELAH_DEFER`), and `--verify` run openly in both Mode A and Mode B over Track 3 `KJV` +
  `WEB` (`[OPEN]` / `[KJV-ANCHOR]` / `[WEB-LINK]` + `13` barred `243..=255` Tryte5 cross-locks).
  `--mint [--open|--close]` and `--remint` run in Mode A with `.gitignore`d local
  `src/scripture/cipher.rs` (kept at `5/5 +1:STANDARD` via ephemeral `/tmp` `--close` sealing, `0`
  public ledger rows) and refuse cleanly with `[W-SEAL-0701 | 0:AWAIT]` in Mode B.

### 2.4 Five In-Process Caches, `370` Tryte5 DAR Codes & `0x0FFE` Clean Water Filter

| Cache Layer | Source File | Key / Invalidation & Role |
| :--- | :--- | :--- |
| **1. `fmt` Profiles** | `fmt/profiles.rs` | `(dir, profile, len, mtime)` on `28`/`128` tpls |
| **2. `RuleSet` Parity** | `rules/parity.rs` | Dir + `(len, mtime)` of `14` files; replays report |
| **3. Scripture Corpus** | `scripture/study.rs` | CSV `(len, mtime)` -> pre-lowercased `Arc<Vec>` |
| **4. Indexed Ledger** | `scripture/ledger.rs` | `(path, len, mtime)` -> `O(log N)` map index |
| **5. V2 Unseal Cache** | `cipher_seam.rs` | Bounded (`<= 4096`) Mode A verified V2 memo |
| **External Batons** | `infra/omni/baton.go` | SHA-256 tool stamps + `9` domain slice batons |

Every diagnostic emits a `6B` `OmniDiagCode` (`370` presets across `13` Tryte5 sentinels
`243..255`, incl. `1301..1304` ASM, `1401..1404` LD, `1501..1504` Systemd, `1601..1604` YAML, and
`1701..1704` Modelfile), a `DarRepairTicket`, and structured log records. The **`0x0FFE` 4-Tier
Clean Water Filter** layers `functional` (`328` tests / `328` diag links) -> `unit` (`166` / `88`)
-> `integrated` (`56` / `88`) -> `system` (`56` / `86`) plus `667` `--lib` and `20` `--bins` tests
(`1,293` Mode A / `1,287` Mode B).
<!-- ------------------------------------------------------------- end::theorem-quickstart-cli[] -->
<!-- ---[ T.3: SIBLING NAVIGATION ]--------------------------- tag::theorem-sibling-navigation[] -->

### 2.5 Sibling Manuals, Manifests and Canonical References

* Canonical AsciiDoc manual: [README.adoc](README.adoc)
* Crate build contract & passive twin: [Cargo.toml](Cargo.toml) and [cargo.slate](cargo.slate)
* Rung `0..12` baton ledger & build script: [src/registry.toml](src/registry.toml) and
  [build.rs](build.rs)
* Track 7 specification: [TRACK.adoc](../../TRACK.adoc)
* Active rules & living templates: [../rules/](../rules/) (`14` files) and
  [../templates/](../templates/) (`155` files across `21` families)
<!-- --------------------------------------------------------- end::theorem-sibling-navigation[] -->
<!-- ---[ T.4: THEOREM HANDOFF & CONTRACT ]----------------------------- tag::theorem-contract[] -->

* **For Everyday Builders:** Run `omnicheck status` and `omnitool gate` for plain green/red truth
  without touching internal crate plumbing.
* **For Systems Architects:** Enforce Rung `0..12` acyclic layering, `370` DAR codes, `5`
  in-process caches, Mode A/B parity, and `0x0FFE` Clean Water Filter contracts inside Block 4.

<!-- :body-contract: archetype=documentation.theorem|rooms=4|ceiling_cols=100|no_leak=true -->
<!-- ------------------------------------------------------------------- end::theorem-contract[] -->
<!-- ==================================================================== end::block-3-theorem[] -->

<!-- ===[ BLOCK 4: AUDIT - PROOFS ]======================================= tag::block-4-proofs[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 4 - AUDIT: PROOFS):
  WHY : Everyday builders rely on reproducible green commands; Systems architects verify Mode A/B
        parity, 324/324 +1:STANDARD framing, 1,293/1,287 Rust tests, and ALGO-02 V2 ledger seals.
-->
<!-- ---[ P.0: PROOFS INDEX ]----------------------------------------------- tag::proofs-index[] -->
<!--
P.1 Validity vs Soundness | P.2 Hazards | P.3 Verification Bench | P.4 Falsify | P.5 T4 | P.6 End
-->
<!-- ----------------------------------------------------------------------- end::proofs-index[] -->
<!-- ---[ P.1: VALIDITY VS SOUNDNESS ]------------------ tag::proofs-bridge-validity-soundness[] -->

## 3. Verification Bench, Benchmark Speedup and T4 Proof Matrix

* **Structural Validity:** Zero lines `> 143` cols in Option A code (`<= 100` active cols) and
  `<= 100` cols in Markdown/AsciiDoc, zero third-party crates, zero `unsafe`, exact `5/5` block
  tags across `324/324` Mode A (`323/323` public) `.rs` files, and clean `cargo clippy -D warnings`.
* **Semantic Soundness:** All `1,293` Mode A tests and `1,287` Mode B isolated tests pass across
  the `0x0FFE` 4-stage Clean Water Filter (`functional -> unit -> integrated -> system`) while
  `omnicheck seal --verify` confirms intact ALGO-02 V2 hashes with `0` `cipher.rs` ledger leaks.

*Worked Counterexample:* Before Step 4 closed `Rung 9`, `omni/verify.rs` and `tape/verify.rs`
called all five framework block auditors without checking `scope.has_block(1..=5)`, causing
`omnicheck --block omni validator/templates/omni/metadata_block.omni` to fail on missing Blocks
`2..5`. Adding explicit block-scope guards plus per-block `.tape` spine filtering fixed single-
block template verification immediately across all `21` families.

### 3.1 Baseline Caching & Test Optimization Speedup (Mode A, 1,173-Test Baseline)

| Verification Suite | Pre-Cache Baseline | Optimized (`opt-level=1` + 5 Caches) | Speedup |
| :--- | :---: | :---: | :---: |
| `--lib` (`587` tests) | `~39.3s` | `7.93s` | `~5.0x` |
| `functional_tests` (`308`) | `~39.4s` | `3.37s` | `~11.7x` |
| `unit_tests` (`146`) | `~8.1s` | `2.64s` | `~3.1x` |
| `integrated_tests` (`56`) | `~39.8s` | `4.02s` | `~9.9x` |
| `system_tests` (`56`) | `~104.6s` | `15.13s` | `~6.9x` |
| **Combined 5-Suite Total** | **`~231.2s`** | **`33.09s`** | **`~7.0x`** |
<!-- --------------------------------------------------- end::proofs-bridge-validity-soundness[] -->
<!-- ---[ P.2: HAZARDS ]-------------------------------- tag::proofs-hazards-warnings-cautions[] -->

### 3.2 Failure Traps: WARNING and CAUTION

> [!WARNING]
> **Rebuild Release Binaries After Any Template Edit:** Disk templates under `../templates/` embed
> via `include_str!` inside `src/fmt/profiles.rs`. Always run `cargo build --release --bins` after
> modifying any template file so `omnicheck fmt` and `system_tests` match live disk templates.

> [!CAUTION]
> **Isolate Mode B Target & Guard `cipher.rs`:** Never run Mode B tests without an isolated
> `CARGO_TARGET_DIR="/tmp/.../target"`, and never commit local `src/scripture/cipher.rs` or record
> any `cipher.rs` entry inside the public `scripture_hash_ledger.toml`.
<!-- --------------------------------------------------- end::proofs-hazards-warnings-cautions[] -->
<!-- ---[ P.3: REPRODUCIBLE BENCH ]---------------------------- tag::proofs-reproducible-bench[] -->

### 3.3 Reproducible Mode A & Mode B Verification Bench

```bash
export CARGO_TARGET_DIR="omnicode/target"
OC="omnicode/<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/validator/omnicheck"

cargo build --manifest-path "$OC/Cargo.toml" --release --bins
cargo test --manifest-path "$OC/Cargo.toml" --all-targets
cargo clippy --manifest-path "$OC/Cargo.toml" --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --manifest-path "$OC/Cargo.toml" --no-deps \
  --document-private-items
./omnicode/target/release/omnicheck rust "$OC/build.rs" "$OC/src" "$OC/tests"
./omnicode/target/release/omnicheck doc -v "$OC/README.adoc"
./omnicode/target/release/omnicheck md -v "$OC/README.md"
```
<!-- ---------------------------------------------------------- end::proofs-reproducible-bench[] -->
<!-- ---[ P.4: FALSIFICATION CHECKLIST ]-------------- tag::proofs-falsification-accessibility[] -->

### 3.4 Falsification Criteria

* [x] `324/324` Mode A (`323/323` public) `.rs` files score `5/5 +1:STANDARD` with `0` errors.
* [x] `cargo test --all-targets`, `clippy -D warnings`, and `cargo doc -D warnings` exit `0`.
* [x] Mode B isolated build without `src/scripture/cipher.rs` passes all `1,287` public tests.
* [x] `omnicheck doc -v README.adoc`, `md -v README.md`, and `seal --verify` report `+1:STANDARD`.
<!-- ------------------------------------------------- end::proofs-falsification-accessibility[] -->
<!-- ---[ P.5: T4 PROOF MATRIX ]-------------------------------- tag::proofs-t4-verdict-matrix[] -->

### 3.5 Quad-State T4 Validator Proof Matrix

| Signal | Closing | Observable Crate State | Required Action |
| :--- | :---: | :--- | :--- |
| `+1:CLEAR` | `+1:PROCEED` | `0x7FFF`, `324/324` std, Mode A/B & seals green | Release baton |
| `0:CATCH` | `0:AWAIT` | Mode B sandbox running without local `cipher.rs` | Defer V2 mint to PC |
| `-1:THROW` | `-1:ROLLBACK` | Framing, clippy, or DAR code (`E-CLI/FMT/LANG`) | Fix single block |
| `NULL:TRIPWIRE` | `NULL:HALT` | External crate, `unsafe`, or `cipher.rs` leak | Lock & isolate |
<!-- ----------------------------------------------------------- end::proofs-t4-verdict-matrix[] -->
<!-- ---[ P.6: PROOFS CONTRACT ]----------------------------------------- tag::proofs-contract[] -->

<!-- :audit-contract: archetype=md_proofs|lenses=3|t4=4|ceiling_cols=100|open_sides=true -->
<!-- -------------------------------------------------------------------- end::proofs-contract[] -->
<!-- ===================================================================== end::block-4-proofs[] -->

<!-- ===[ BLOCK 5: CLOSING - STATEMENT ]=============================== tag::block-5-statement[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 5 - CLOSING: STATEMENT):
  WHY : Closes the `omnicheck` crate storefront in plain prose for everyday builders while giving
        systems architects a verified T4 closing switch, reference links, and 3rd-key witness seal.
-->
<!-- ---[ C.0: STATEMENT INDEX ]----------------------------------------- tag::statement-index[] -->
<!--
C.1 Premise Verdicts | C.2 Active T4 Closing Switch | C.3 Reference Links | C.4 3rd Key Seal
-->
<!-- -------------------------------------------------------------------- end::statement-index[] -->
<!-- ---[ C.1: PREMISE VERDICTS ]------------------------------ tag::statement-premise-verdict[] -->

## 4. Closing Statement and Active T4 Switch

Closing Pass-2 `Rungs 0..12` (`0x7FFF`) proves four foundational guarantees for Track 7 and the
coming Track `0..6` compiler and transpiler layers:

1. **Framework Linting Creates a Coordinate IR:** Enforcing identical 5-Block boundaries, contracts,
   and `16B` Proof Sheets across `21` file families prepares every host language for cell-by-cell
   cross-language transpilation (`Metadata -> Opening -> Body -> Audit -> Closing`).
2. **Zero-Dependency Sovereignty (Mode A & Mode B):** Compiling strictly against Rust `std` keeps
   local V2 sealing intact while letting cloud sandboxes build and test `1,287` checks offline.
3. **Structured DAR Partnership:** `370` Tryte5 diagnostic codes and the `0x0FFE` 4-stage Clean
   Water Filter localize structural drift to exact `(File, Block, Chamber, Code)` coordinates.
4. **Measured `~7.0x` Speedup (`~231.2s -> 33.09s`):** Five in-process mtime/bounded caches,
   `[profile.dev] opt-level = 1`, and deduplicated Track sweeps accelerate development without
   weakening a single verification assertion.
<!-- ---------------------------------------------------------- end::statement-premise-verdict[] -->
<!-- ---[ C.2: T4 CLOSING SWITCH ]---------------------------- tag::statement-switch-consumers[] -->

### 4.1 Active Quad-State T4 Closing Switch

* **`+1:PROCEED`:** `0x7FFF` crate baton, `324/324` `.rs` `+1:STANDARD`, `5` caches, Mode A/B &
  V2 seals green alongside canonical [README.adoc](README.adoc).
* **`0:AWAIT`:** Cloud Mode B sandbox builds & tests cleanly while deferring local V2 minting.
* **`-1:ROLLBACK`:** Any framing drift, clippy warning, or DAR fault returns to single-block repair.
* **`NULL:HALT`:** Any external crate, `unsafe` block, or `cipher.rs` ledger leak locks the gate.
<!-- --------------------------------------------------------- end::statement-switch-consumers[] -->
<!-- ---[ C.3: REFERENCE LINKS ]----------------------------------- tag::statement-back-matter[] -->

[s1]: #1-framework-linting-scope-and-operating-rules
[s2]: #2-architecture-cli-auditors-fmt-seal-and-caching
[s3]: #3-verification-bench-benchmark-speedup-and-t4-proof-matrix
[s4]: #4-closing-statement-and-active-t4-switch
<!-- -------------------------------------------------------------- end::statement-back-matter[] -->
<!-- ---[ C.4: RECONCILIATION & 3RD KEY SEAL ]------------------ tag::statement-seal-third-key[] -->
<!--
Reconciles Block 5 directly with Block 1 (`Judges 3:4`, `Judges 9:15`, `OMNI-SEAL-V2`) in plain
prose for everyday builders while giving systems architects a verified closing witness seal.
@scripture_third_key Genesis 30:17 (open:WEB) [C3.118[000-0]]
@scripture-third-key-text: "God listened to Leah, and she conceived, and bore Jacob a fifth son."
-->
<!-- :closing-contract: archetype=md_statement|t4=4|third_key=true|ceiling_cols=100|no_leak=true -->
<!-- ----------------------------------------------------------- end::statement-seal-third-key[] -->
<!-- ================================================================== end::block-5-statement[] -->
