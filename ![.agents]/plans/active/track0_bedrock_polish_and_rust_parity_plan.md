<!-- ===[ BLOCK 1: METADATA ]=========================================== tag::block-1-metadata[] -->
<!--
WHAT/HOW/WHEN/WHERE/WHY (BLOCK 1 - METADATA):
  WHAT : Invisible 5-Block ledger for the Track 0 Bedrock Polish & Rust Parity Blueprint.
  HOW  : Wrap lines <= 100 ASCII cols; zero side walls; pair 100-col tag::[] / end::[] seams.
  WHEN : Executes directly after Track 7 closure to polish 103/103 C headers & Rust bedrock/.
  WHERE: Directly above Block 2 (Axioms) inside omnicode/.agents/plans/active/.
  WHY  : Locks C99..C23 <-> Rust no_std #[repr(C)] ABI parity before HAL and Boot work begins.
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
@doc-track:         Portable Cognitive BIOS (`omnicode/.agents/plans/active/`)
@doc-file:          .agents/plans/active/track0_bedrock_polish_and_rust_parity_plan.md
@doc-id:            cog.agent.plans.active.track0_bedrock_polish_and_rust_parity
@doc-group:         omnicode.agents.plans
@doc-layer:         Portable Agent Substrate - Track 0 Rank 1 Bedrock Polish & Rust Parity Plan
@doc-archetype:     active_runway | track0_bedrock_parity_blueprint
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
@doc-book:       portable-cognitive-bios-plans
@doc-chapter:    plans/active/track0-bedrock-parity
@doc-role:       Polish 103/103 Bedrock Headers & Expand Zero-Heap Rust bedrock/ + Playtest ABI
@doc-audience:   Everyday Builders + Intermediate Developers + Systems Engineers & CPI-SI Agents
@doc-maturity:   Framing Active (100-Col Tagged Open HTML Borders; +1:STANDARD Blueprint)
@doc-seams:      master: ./track0_master_post_wave_d_to_boot_plan.md | reg: ../plans_registry.json |
                 hal: ./track0_hal_surfaces_and_probes_plan.md | skills: ../../skills/
@doc-invariants: <=100 cols; 7-bit ASCII; LF; ALLOC_ZERO_HEAP; 0 float; 208B RegBank; 16/16 0xFFFF
-->
<!-- --------------------------------------------------------------------- end::meta-placement[] -->
<!-- ---[ M.7: SCRIPTURE GROUNDING & SEAL ]------------------------------- tag::meta-grounding[] -->
<!--
@scripture-kjv:       Daniel 10:6
@scripture-kjv-text:  "His body also was like the beryl, and his face as the appearance of
                       lightning, and his eyes as lamps of fire, and his arms and his feet like
                       in colour to polished brass, and the voice of his words like the voice of
                       a multitude."
@scripture-web:       Job 28:6
@scripture-web-text:  "Sapphires come from its rocks. It has dust of gold."
@scripture-principle: Polished zero-heap C headers and Rust parity lock every ABI cleanly.
@scripture_seal OMNI-SEAL-V2:O:ca54841bd55d6ae74e7b7043:a437571717d29cf73111680353db98e2d2e2061e600b3388
-->
<!-- --------------------------------------------------------------------- end::meta-grounding[] -->
<!-- ---[ M.8: TRI-AUDIENCE PURPOSE ]--------------------------------------- tag::meta-purpose[] -->
<!--
@purpose-layman:       Explains why C headers and Rust bedrock must match byte-for-byte first.
@purpose-intermediate: Maps 103 header polish, 16-limb Rust parity, playtest_abi & watchman.
@purpose-expert:       Pins 208B RegBank, 128B BDK5, 328 valves, 599 codes & 117 GCC/Clang gates.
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
O.1 Title & Epigraph | O.2 Lead & Orientation | O.3 Structural Pillars
O.4 Scope & Admonitions | O.5 Vocabulary | O.6 Bounds Checklist | O.7 Tri-Audience Posture
-->
<!-- ----------------------------------------------------------------------- end::axioms-index[] -->
<!-- ---[ O.1: TITLE & EPIGRAPH ]-------------------------------------- tag::preamble-epigraph[] -->

# Track 0 Rank 1 Plan: Bedrock Header Polish and Zero-Heap Rust Parity

> "His body also was like the beryl... and his arms and his feet like in colour to polished
> brass..."
> -- Daniel 10:6 (KJV)
> "Sapphires come from its rocks. It has dust of gold."
> -- Job 28:6 (WEB)
<!-- ------------------------------------------------------------------ end::preamble-epigraph[] -->
<!-- ---[ O.2: LEAD & ORIENTATION ]------------------------------- tag::preamble-lead-abstract[] -->

**Purpose (`Rank 1` Closure Plan):** Brings all `103/103` Wave-D C99..C23 headers under
`include/bedrock/` to full post-Wave-D polish (`+1:STANDARD`, full docstrings, zero generational
shear) and completes `16/16` limb parity inside `no_std` Rust `bedrock/`, `playtest_abi.rs`, and
`track0_watchman` before Rank 2 HAL surfaces consume them.
<!-- ------------------------------------------------------------- end::preamble-lead-abstract[] -->
<!-- ---[ O.3: STRUCTURAL PILLARS ]----------------------------- tag::axioms-structural-pillar[] -->

## Why Rust `bedrock/` Mirrors C `include/bedrock/` Byte-for-Byte

Track 0 carries two freestanding languages at Rank 1 by design: C99..C23 headers supply universal
ABI reach across `ASM`, `C++20..23`, `Go`, and `Rust`, while `no_std` Rust `bedrock/` supplies
type-safe compile-time invariants and direct `#[repr(C)]` layout tests (`size_of`, `align_of`,
field offsets). Locking both halves to the exact `43/43` `.toml`/`.tablet` contracts stops silent
ABI skew before a single driver or bootloader compiles.
<!-- ----------------------------------------------------------- end::axioms-structural-pillar[] -->
<!-- ---[ O.4: SCOPE & ADMONITIONS ]---------------------------- tag::axioms-scope-admonitions[] -->

> [!IMPORTANT]
> **Single-Block Polish & Zero Regression Law:** Polish headers strictly one block (`Block 1..5`)
> per file per turn; preserve `OMNI_BEDROCK_MASK_PASS1 == 0x003F`, `0xFFFF` capstone closure,
> `ALLOC_ZERO_HEAP`, zero `float`/`double`, and zero external Rust crates.
<!-- ----------------------------------------------------------- end::axioms-scope-admonitions[] -->
<!-- ---[ O.5: VOCABULARY ]-------------------------------------------- tag::axioms-vocabulary[] -->

### Key Rank 1 Parity Terms

* **Generational Shear:** Subtle drift between earlier Floor `0..3` headers and upgraded Floor
  `4..6` Proof Sheet / Flight Card patterns caught during a deliberate bottom-up lookback pass.
* **Watchman & Playtest Interlock:** Native Rust binaries (`track0_playtest`, `track0_watchman`)
  proving C-compiled structs match Rust `#[repr(C)]` PODs across GCC and Clang builds.
<!-- ------------------------------------------------------------------ end::axioms-vocabulary[] -->
<!-- ---[ O.6: BOUNDS CHECKLIST ]-------------------------------- tag::axioms-bounds-checklist[] -->

### Current Rank 1 Standing Ground

- [x] `103/103` C headers populated (`0` stubs); `18/18` Floor 5 `readers/` (`0x1FFFF`) active.
- [x] Core Rust `bedrock/{chassis,scan,trit,sentinels,registers,readers}/` modules standing.
- [ ] Remaining `10/16` limb parity modules (`integrity..quarantine`) + full `BDK5` bridge pending.
<!-- ------------------------------------------------------------ end::axioms-bounds-checklist[] -->
<!-- ---[ O.7: TRI-AUDIENCE MODEL & POSTURE ]------------------------ tag::axioms-mental-model[] -->

> **For Everyday Builders, Intermediate Developers & Systems Architects:** Everyday builders see
> how C and Rust agree like matching blueprints; intermediate developers walk Floors `0..6` limb
> by limb in Block 3; systems architects verify `size_of`, `bare_metal`, and CTest in Block 4.

<!-- :intake-posture: archetype=md_axioms|ceiling_cols=100|open_sides=true|no_leak=true -->
<!-- ---------------------------------------------------------------- end::axioms-mental-model[] -->
<!-- ===================================================================== end::block-2-axioms[] -->

<!-- ===[ BLOCK 3: BODY - THEOREM ]====================================== tag::block-3-theorem[] -->
<!-- ---[ T.0: THEOREM INDEX ]--------------------------------------------- tag::theorem-index[] -->
<!--
T.1 Floor 0..6 C Header Lookback Polish | T.2 16-Limb no_std Rust bedrock/ Parity
T.3 Playtest ABI, Watchman & 4-Tier Verification | T.4 Handoff & Body Contract
-->
<!-- ---------------------------------------------------------------------- end::theorem-index[] -->
<!-- ---[ T.1: CORE PILLARS ]----------------------------------------------- tag::theorem-core[] -->

## 1. Phase E.1 -- Floor `0..6` C Header Lookback Polish (`103/103` Headers)

Wave D populated all `103/103` headers with `0` stubs and `117/117` CTest probes green. Before
expanding Rank 2, run one disciplined bottom-up lookback pass for generational shear:

| Floor | Directory Scope | Count | Polish Checklist |
| :---: | :--- | :---: | :--- |
| `0` | `prelude/` + `prelude.h` | `9` | Full `/** */` docs, zero `\` cont |
| `1` | `include/bedrock/chassis/` | `5` | `TIER_MIN/IDEAL/MAX` valve sync |
| `2` | `sentinels..std` (`6` limbs) | `27` | `16B` Proof Sheets & `Tryte5` |
| `3` | `registers/`, `vault/`, `isa/`, `fs/` | `20` | `208 B` `RegBank`, `576 B` slab |
| `4` | `capabilities/` .. `quarantine/` | `22` | `48`-bit `@whose` rights masks |
| `5..6` | `readers/` (`18`) + `bedrock.h` (`0xFFFF`) | `20` | `0x003F` Pass-1 + `BDK5` lock |

Every touched header must stay strictly `1` block/file/turn, `<= 100` active code cols inside
`143+1` Option A walls, pure 7-bit ASCII, `ALLOC_ZERO_HEAP`, zero `float`/`double`, and V2-sealed.
<!-- ----------------------------------------------------------------------- end::theorem-core[] -->
<!-- ---[ T.2: WORKING MECHANICS ]------------------------------------- tag::theorem-mechanics[] -->

## 2. Phase E.2 -- Full `16/16` Limb Zero-Heap Rust `bedrock/` Parity

Six core Rust modules already stand under `bedrock/` (`chassis`, `scan`, `trit`, `sentinels`,
`registers`, `readers`). Expand the remaining `10` limbs in exact `DualRail16` bit order
(`0x0001..0x8000`) using `omniscaffold` + `#![no_std]` (`0` external crates, `0` `unsafe` where
pure POD math suffices):

1. **Wave E.2a (Floor 2 Twins):** `bedrock/integrity/` (`CRC32C` / `FNV` / `HMAC` PODs),
   `bedrock/time/` (monotonic tick & deadline bounds), `bedrock/std/` (zero-heap slice primitives).
2. **Wave E.2b (Floor 3 Twins):** `bedrock/vault/` (fixed slab layout & arena bounds),
   `bedrock/isa/` (`x86_64`/`aarch64`/`riscv64` feature bitsets), `bedrock/fs/` (VFS header PODs).
3. **Wave E.2c (Floor 4 Twins):** `bedrock/capabilities/` (`48`-bit `@whose` rights),
   `bedrock/embodiment/` & `bedrock/landmarks/` (Track 3 Scripture seam IDs),
   `bedrock/quarantine/` (DAR isolation masks), plus top `bedrock/lib.rs` `BDK5` `0xFFFF` rollup.
<!-- ------------------------------------------------------------------ end::theorem-mechanics[] -->
<!-- ---[ T.3: FIELD LAWS & SEAMS ]---------------------------------------- tag::theorem-seams[] -->

## 3. Phase E.3 -- `playtest_abi.rs`, `track0_watchman` & `.omni`/`.tape` Mirrors

* **C <-> Rust Layout Lock (`verify/playtest_abi.rs`):** For every new `#[repr(C)]` POD, add a
  matching C `sizeof`/`offsetof` probe in `tests/` and assert byte-exact equality in
  `track0_playtest` across both GCC `15.2` and Clang `21.1`.
* **Watchman & Schema Sync (`make watchman-sync`):** Confirm `43/43` `.toml`/`.tablet` pairs,
  `328` config valves (`bedrock_config.gen.h`), `599` Rank-0 error codes, and `bedrock/omni/`
  `.omni`/`.tape` mirrors pass `omnicheck` with `0` drift before handing off to Rank 2 HAL.
<!-- ---------------------------------------------------------------------- end::theorem-seams[] -->
<!-- ---[ T.4: THEOREM HANDOFF & CONTRACT ]----------------------------- tag::theorem-contract[] -->

* **For Everyday Builders:** Polish the foundation and make C and Rust match 100% before adding
  any hardware drivers or bootloaders.
* **For Systems Engineers:** Climb Floors `0..6` and `DualRail16` `0x0001..0x8000` monotonically,
  proving every struct size, alignment, and `bare_metal` build inside Block 4.

<!-- :body-contract: archetype=documentation.theorem|rooms=4|ceiling_cols=100|no_leak=true -->
<!-- ------------------------------------------------------------------- end::theorem-contract[] -->
<!-- ==================================================================== end::block-3-theorem[] -->

<!-- ===[ BLOCK 4: AUDIT - PROOFS ]======================================= tag::block-4-proofs[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 4 - AUDIT: PROOFS):
  WHY : Everyday builders verify C and Rust match with one command; Systems engineers verify
        103/103 headers, GCC+Clang+Release CTest, no_std bare_metal, playtest_abi & V2 seals.
-->
<!-- ---[ P.0: PROOFS INDEX ]----------------------------------------------- tag::proofs-index[] -->
<!--
P.1 Validity vs Soundness | P.2 Hazards | P.3 Rank 1 Bench | P.4 Falsify | P.5 T4 | P.6 End
-->
<!-- ----------------------------------------------------------------------- end::proofs-index[] -->
<!-- ---[ P.1: VALIDITY VS SOUNDNESS ]------------------ tag::proofs-bridge-validity-soundness[] -->

## 4. Rank 1 Bedrock Polish & Rust Parity Verification Bench

Prove both **Structural Validity** (`103/103` Option A `143+1` C headers, `0` `\` continuations,
`16/16` Option A Rust `bedrock/` limbs, `omnicheck c/rust/toml/tablet/seal` `0` errors) and
**Semantic Soundness** (`117+` GCC/Clang/Release CTest probes, `bare_metal` no_std, `playtest`).
<!-- --------------------------------------------------- end::proofs-bridge-validity-soundness[] -->
<!-- ---[ P.2: HAZARDS ]-------------------------------- tag::proofs-hazards-warnings-cautions[] -->

### 4.1 Failure Traps: WARNING and CAUTION

> [!WARNING]
> **Guard `OMNI_BEDROCK_MASK_PASS1 == 0x003F`:** Never renumber lower limb bit positions while
> adding `0x0040..0x8000` Rust twins, or downstream Floor 5/6 readers silently mismatch.

> [!CAUTION]
> **Zero `std`, Zero Heap, Zero Float in Rank 1:** Any accidental `std::vec`, `malloc`, or `f64`
> inside `include/bedrock/` or `bedrock/` breaks freestanding bare-metal compilation immediately.
<!-- --------------------------------------------------- end::proofs-hazards-warnings-cautions[] -->
<!-- ---[ P.3: REPRODUCIBLE BENCH ]---------------------------- tag::proofs-reproducible-bench[] -->

### 4.2 Reproducible Rank 1 Verification Commands

```bash
make ctest && make ctest-config
make cmake-clang && make cmake-release
make bare-metal && make playtest && make watchman-sync
make gate-t0
```
<!-- ---------------------------------------------------------- end::proofs-reproducible-bench[] -->
<!-- ---[ P.4: FALSIFICATION CHECKLIST ]-------------- tag::proofs-falsification-accessibility[] -->

### 4.3 Falsification Criteria

- [x] `103/103` Wave-D headers (`0` stubs) and `117/117` CTest probes stand green on disk.
- [ ] All `16/16` `bedrock/` Rust limbs match C `sizeof`/`offsetof` inside `playtest_abi.rs`.
- [ ] `make bare-metal`, `make playtest`, `make watchman-sync`, and `make gate-t0` exit `0`.
<!-- ------------------------------------------------- end::proofs-falsification-accessibility[] -->
<!-- ---[ P.5: T4 PROOF MATRIX ]-------------------------------- tag::proofs-t4-verdict-matrix[] -->

### 4.4 Quad-State T4 Rank 1 Proof Matrix

| Signal | Closing | Observable Rank 1 State | Required Action |
| :--- | :---: | :--- | :--- |
| `+1:CLEAR` | `+1:PROCEED` | `103/103` polish, `16/16` Rust, `playtest` ok | Unlock Rank 2 HAL |
| `0:CATCH` | `0:AWAIT` | Active single-block floor polish in progress | Hold Rank 2 entry |
| `-1:THROW` | `-1:ROLLBACK` | `offsetof` skew, shear, or Clang warning hit | Fix single block |
| `NULL:TRIPWIRE` | `NULL:HALT` | `0x003F` break, heap/float, or crate dep | Halt & roll back |
<!-- ----------------------------------------------------------- end::proofs-t4-verdict-matrix[] -->
<!-- ---[ P.6: PROOFS CONTRACT ]----------------------------------------- tag::proofs-contract[] -->

<!-- :audit-contract: archetype=md_proofs|lenses=3|t4=4|ceiling_cols=100|open_sides=true -->
<!-- -------------------------------------------------------------------- end::proofs-contract[] -->
<!-- ===================================================================== end::block-4-proofs[] -->

<!-- ===[ BLOCK 5: CLOSING - STATEMENT ]=============================== tag::block-5-statement[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 5 - CLOSING: STATEMENT):
  WHY : Closes the Track 0 Rank 1 Bedrock Polish & Rust Parity Blueprint with execution rhythm,
        outward HAL seams, 4-state T4 switch, reference links, and a derived ALGO-02 V2 3rd key.
-->
<!-- ---[ C.0: STATEMENT INDEX ]----------------------------------------- tag::statement-index[] -->
<!--
C.1 Play, Project & Anchors | C.2 Active T4 Closing Switch | C.3 Refs | C.4 3rd Key Seal
-->
<!-- -------------------------------------------------------------------- end::statement-index[] -->
<!-- ---[ C.1: PREMISE VERDICTS ]------------------------------ tag::statement-premise-verdict[] -->

## 5. Operational Reel & Closing Seal

### 5.1 `PLAY` -- Executing Rank 1 Polish & Parity Smoothly

1. **Walk Floors `0..6` Bottom-Up:** Sweep generational shear on C headers strictly one block per
   file per turn, running `make ctest` after each floor clears.
2. **Mirror Limbs `0x0001..0x8000` in `#![no_std]` Rust:** Stamp each limb via `omniscaffold`,
   lock C `sizeof`/`offsetof` in `playtest_abi.rs`, and keep `[dependencies]` strictly empty.
3. **Sync Schemas & Watchman Last:** Run `make watchman-sync`, `make bare-metal`, and
   `make gate-t0` before unlocking Rank 2 HAL.

### 5.2 `PROJECT` & `RECORD` -- Outward Seams & Linked Anchors

* **Unlocks Rank 2 HAL & Track 1 VM:** Delivers one verified C/Rust `0xFFFF` `BDK5` & `208 B`
  `RegBank` foundation into [HAL Surfaces Plan][p-hal] and [Master Plan][p-master].
* **Linked Anchors:** [Track 0 Master Plan][p-master] | [HAL Surfaces Plan][p-hal] |
  [Boot & Nucleus Plan][p-boot] | [plans_registry.json][plan-reg] | [omnicode-workflows][sk-omni] |
  [cpi-si-testing-and-dar][sk-dar] | [cpi-si-ladder-and-baton][sk-lad] | [.agents/][bios-root]
<!-- ---------------------------------------------------------- end::statement-premise-verdict[] -->
<!-- ---[ C.2: T4 CLOSING SWITCH ]---------------------------- tag::statement-switch-consumers[] -->

### 5.3 Active Quad-State T4 Closing Switch

* **`+1:PROCEED`:** `103/103` headers polished, `16/16` Rust limbs verified, `playtest` & CTest ok.
* **`0:AWAIT`:** Rank 1 Blueprint V2-sealed and parked cleanly ahead of post-Track-7 return
  (`TRACK0_RANK1_BEDROCK_PARITY_READY`).
* **`-1:ROLLBACK`:** Any struct offset drift or GCC/Clang warning repaired single-block.
* **`NULL:HALT`:** `0x003F` breakage, `std`/heap/float leak, or external crate halts cleanly.

`CPI- : -SI (CLEAR:AWAIT)`
<!-- --------------------------------------------------------- end::statement-switch-consumers[] -->
<!-- ---[ C.3: REFERENCE LINKS ]----------------------------------- tag::statement-back-matter[] -->

[bios-root]: ../../README.md
[plan-reg]: ../plans_registry.json
[p-master]: ./track0_master_post_wave_d_to_boot_plan.md
[p-hal]: ./track0_hal_surfaces_and_probes_plan.md
[p-boot]: ./track0_boot_and_kernel_nucleus_plan.md
[sk-omni]: ../../skills/omnicode-workflows/SKILL.md
[sk-dar]: ../../skills/cpi-si-testing-and-dar/SKILL.md
[sk-lad]: ../../skills/cpi-si-ladder-and-baton/SKILL.md
<!-- -------------------------------------------------------------- end::statement-back-matter[] -->
<!-- ---[ C.4: RECONCILIATION & 3RD KEY SEAL ]------------------ tag::statement-seal-third-key[] -->
<!--
Reconciles Block 5 directly with Block 1 (`Daniel 10:6`, `Job 28:6`, `OMNI-SEAL-V2`) in plain
prose for everyday builders while giving systems architects a verified closing witness seal.
@scripture_third_key Numbers 29:1 (open:WEB) [C18.236[+++-+]]
@scripture-third-key-text: "In the seventh month, on the first day of the month, you shall have a
  holy convocation; you shall do no servile work: it is a day of blowing of trumpets to you."
-->
<!-- :closing-contract: archetype=md_statement|t4=4|third_key=true|ceiling_cols=100|no_leak=true -->
<!-- ----------------------------------------------------------- end::statement-seal-third-key[] -->
<!-- ================================================================== end::block-5-statement[] -->
