<!-- ===[ BLOCK 1: METADATA ]=========================================== tag::block-1-metadata[] -->
<!--
WHAT/HOW/WHEN/WHERE/WHY (BLOCK 1 - METADATA):
  WHAT : Invisible 5-Block ledger for the Track 0 Rank 2 HAL Surfaces & Probes Blueprint.
  HOW  : Wrap lines <= 100 ASCII cols; zero side walls; pair 100-col tag::[] / end::[] seams.
  WHEN : Executes once Rank 1 Bedrock Polish & Rust Parity clears CTest + bare_metal gates.
  WHERE: Directly above Block 2 (Axioms) inside omnicode/.agents/plans/active/.
  WHY  : Locks the Option-4 HAL bus, 7 elastic surfaces, 6 BodyProbes & raw MMIO contracts.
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
@doc-file:          .agents/plans/active/track0_hal_surfaces_and_probes_plan.md
@doc-id:            cog.agent.plans.active.track0_hal_surfaces_and_probes
@doc-group:         omnicode.agents.plans
@doc-layer:         Portable Agent Substrate - Track 0 Rank 2 HAL Surfaces & BodyProbe Blueprint
@doc-archetype:     active_runway | track0_hal_blueprint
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
@doc-chapter:    plans/active/track0-hal-surfaces
@doc-role:       Specify Option-4 HAL Bus, 7 Elastic Surfaces, 6 Read-Only Probes & Raw MMIO
@doc-audience:   Everyday Builders + Intermediate Developers + Systems Engineers & CPI-SI Agents
@doc-maturity:   Framing Active (100-Col Tagged Open HTML Borders; +1:STANDARD Blueprint)
@doc-seams:      master: ./track0_master_post_wave_d_to_boot_plan.md | host: ../../host/ |
                 boot: ./track0_boot_and_kernel_nucleus_plan.md | reg: ../plans_registry.json
@doc-invariants: <=100 cols; 7-bit ASCII; LF; Zero-Brick read-only probes; MIN/IDEAL/MAX elastic
-->
<!-- --------------------------------------------------------------------- end::meta-placement[] -->
<!-- ---[ M.7: SCRIPTURE GROUNDING & SEAL ]------------------------------- tag::meta-grounding[] -->
<!--
@scripture-kjv:       1 Chronicles 9:29
@scripture-kjv-text:  "Some of them also were appointed to oversee the vessels, and all the
                       instruments of the sanctuary, and the fine flour, and the wine, and the
                       oil, and the frankincense, and the spices."
@scripture-web:       Exodus 27:19
@scripture-web-text:  "All the instruments of the tent in all its service, and all the pins of
                       it, and all the pins of the court, shall be of brass."
@scripture-principle: Measured hardware vessels and elastic surfaces scale from rescue silicon up.
@scripture_seal OMNI-SEAL-V2:O:7e7715f6ad914af9c1712249:b25958924545df759e9cfbadb34bdab3fe23cd6e725d489d
-->
<!-- --------------------------------------------------------------------- end::meta-grounding[] -->
<!-- ---[ M.8: TRI-AUDIENCE PURPOSE ]--------------------------------------- tag::meta-purpose[] -->
<!--
@purpose-layman:       Explains how screens, sound, disks & sensors plug into one elastic layer.
@purpose-intermediate: Maps 7 surfaces/, 6 probes/, platform/{arch,host}, and mmio/{serial,vga}.
@purpose-expert:       Pins Option-4 @them/@whose CSR split, Zero-Brick sysfs & MIN/IDEAL/MAX.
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

# Track 0 Rank 2 Plan: Option-4 HAL Bus, Elastic Surfaces, and BodyProbes

> "Some of them also were appointed to oversee the vessels, and all the instruments of the
> sanctuary..."
> -- 1 Chronicles 9:29 (KJV)
> "All the instruments of the tent in all its service, and all the pins of it, and all the pins
> of the court, shall be of brass."
> -- Exodus 27:19 (WEB)
<!-- ------------------------------------------------------------------ end::preamble-epigraph[] -->
<!-- ---[ O.2: LEAD & ORIENTATION ]------------------------------- tag::preamble-lead-abstract[] -->

**Purpose (`Rank 2` HAL Plan):** Defines the clean-room Hardware Abstraction Layer under
`hal/{platform,surfaces,probes,mmio}/` connecting Rank 1 `bedrock/` to seven vertically elastic
device surfaces (`MIN / IDEAL / MAX`), six Zero-Brick read-only `BodyProbe` telemetry sensors,
and raw `mmio/{serial,vga}` consoles for early boot diagnostics.
<!-- ------------------------------------------------------------- end::preamble-lead-abstract[] -->
<!-- ---[ O.3: STRUCTURAL PILLARS ]----------------------------- tag::axioms-structural-pillar[] -->

## Option-4 Hardware Bus Split (`@whose` vs. `@them`) & Vertical Elasticity

Every hardware surface binds through the **Option-4 CSR Split** locked in `TRACK.adoc`:
register `-8` (`whose`/`rights`) carries the immutable `48`-bit capability mask (`bits 48..63 ==
0`), while register `-7` (`them`/`bus`) holds the zero-heap SRAM `HalBusDescriptor` pointer. Each
of the `7` `hal/surfaces/` traits starts at a guaranteed headless/software `TIER_MIN (0)` floor
(`64 MiB` rescue media) and scales cleanly through `TIER_IDEAL (1)` (`Inspiron 16 5640`) up to
`TIER_MAX (2)` without changing caller code in Cornerstone (Track 6) or FaithNet (Track 4).
<!-- ----------------------------------------------------------- end::axioms-structural-pillar[] -->
<!-- ---[ O.4: SCOPE & ADMONITIONS ]---------------------------- tag::axioms-scope-admonitions[] -->

> [!IMPORTANT]
> **Zero-Brick Host Safety Law:** Host-side probes under `hal/probes/` MUST remain strictly
> read-only (`/proc`, `sysfs`, passive PCI state) -- never wake sleeping dGPUs (`RTD3`), never
> mutate `rtw89` Wi-Fi interfaces, and never touch live block partitions without explicit gates.
<!-- ----------------------------------------------------------- end::axioms-scope-admonitions[] -->
<!-- ---[ O.5: VOCABULARY ]-------------------------------------------- tag::axioms-vocabulary[] -->

### Key Rank 2 HAL Terms

* **Seven Elastic Surfaces (`hal/surfaces/`):** `display`, `audio`, `input`, `clock_entropy`,
  `storage`, `comms`, and `power_thermal` -- each implementing `MIN` fallback + `IDEAL/MAX` hooks.
* **Six Read-Only Probes (`hal/probes/`):** `cpu`, `gpu`, `memory`, `io`, `network`, and `power`
  feeding `HardwareProfile` (`hardware_calibration.json` + Track 0 `chassis.toml`).
<!-- ------------------------------------------------------------------ end::axioms-vocabulary[] -->
<!-- ---[ O.6: BOUNDS CHECKLIST ]-------------------------------- tag::axioms-bounds-checklist[] -->

### Current Rank 2 Folder & Hardware Calibration Ground

- [x] Directory tree staged: `hal/{mmio/{serial,vga},platform/{arch,host},probes/*,surfaces/*}`.
- [x] Reference host calibrated (`Inspiron 16 5640`: `3,072 MiB` RAM floor, `350 MiB` VRAM floor).
- [ ] Trait contracts, SRAM `HalBusDescriptor`, `BodyProbe` readers & CMake probes pending.
<!-- ------------------------------------------------------------ end::axioms-bounds-checklist[] -->
<!-- ---[ O.7: TRI-AUDIENCE MODEL & POSTURE ]------------------------ tag::axioms-mental-model[] -->

> **For Everyday Builders, Intermediate Developers & Systems Architects:** Everyday builders learn
> how one OS runs on both tiny rescue sticks and full laptops; intermediate developers map all `7`
> surfaces and `6` probes in Block 3; systems architects verify MMIO & Zero-Brick laws in Block 4.

<!-- :intake-posture: archetype=md_axioms|ceiling_cols=100|open_sides=true|no_leak=true -->
<!-- ---------------------------------------------------------------- end::axioms-mental-model[] -->
<!-- ===================================================================== end::block-2-axioms[] -->

<!-- ===[ BLOCK 3: BODY - THEOREM ]====================================== tag::block-3-theorem[] -->
<!-- ---[ T.0: THEOREM INDEX ]--------------------------------------------- tag::theorem-index[] -->
<!--
T.1 Option-4 HAL Bus & Platform Layer | T.2 Seven Elastic Surfaces (MIN/IDEAL/MAX)
T.3 Six Zero-Brick BodyProbes & Raw MMIO | T.4 Handoff & Body Contract
-->
<!-- ---------------------------------------------------------------------- end::theorem-index[] -->
<!-- ---[ T.1: CORE PILLARS ]----------------------------------------------- tag::theorem-core[] -->

## 1. Phase F.1 -- Option-4 `HalBusDescriptor` & `hal/platform/{arch,host}/`

1. **`HalBusDescriptor` (`#[repr(C)]`, zero-heap SRAM table):** Bound to signed-tribble register
   `-7` (`@them`/`bus`) while `-8` (`@whose`/`rights`) enforces `48`-bit capability gates. Carries
   explicit `tier` (`0=MIN`, `1=IDEAL`, `2=MAX`), surface function pointers / handles, and CRC seal.
2. **`hal/platform/arch/`:** Thin freestanding ISA primitives for `x86_64`, `aarch64`, and
   `riscv64` (barriers, `pause`/`wfi`, TSC/CNTVCT/rdtime reads, port I/O / MMIO volatile helpers)
   strictly guarded by `#[cfg(target_arch = ...)]` and C99/C11 feature guards.
3. **`hal/platform/host/` (`Host-in-Waiting`):** Clean Linux read-only adapter letting Track 0 HAL
   traits run natively during development and CI without requiring root or kernel modules.
<!-- ----------------------------------------------------------------------- end::theorem-core[] -->
<!-- ---[ T.2: WORKING MECHANICS ]------------------------------------- tag::theorem-mechanics[] -->

## 2. Phase F.2 -- Seven Elastic Hardware Surfaces (`hal/surfaces/`)

| Surface | `TIER_MIN (0)` Floor | `TIER_IDEAL (1)` Target | Consumer |
| :--- | :--- | :--- | :--- |
| `display/` | VGA `80x25` / headless | UEFI GOP / Wayland | Boot, Track 6 |
| `audio/` | Null silent PCM sink | `9600 Hz` PCM / AFSK | FaithNet, T6 |
| `input/` | Serial UART queue | PS/2 + HID / stdin | Login, T6 |
| `clock_entropy/` | Monotonic tick + PRNG | TSC/HPET + `RDRAND` | All, ALGO-02 |
| `storage/` | `512 B` RO sector | NVMe / `576 B` slab | Track 3, Boot |
| `comms/` | Loopback / raw UART | IPv4+IPv6 + `FNP/1` | Track 4 |
| `power_thermal/` | Static safe-floor | ACPI thermal / RAM | Guard, Era |

Every surface defines: (a) a `#![no_std]` trait + `#[repr(C)]` descriptor POD, (b) a zero-heap
`TIER_MIN` software/headless implementation that passes tests anywhere, and (c) an opt-in
`TIER_IDEAL` backend respecting `>= 3,072 MiB` RAM and `>= 350 MiB` display VRAM reserves.
<!-- ------------------------------------------------------------------ end::theorem-mechanics[] -->
<!-- ---[ T.3: FIELD LAWS & SEAMS ]---------------------------------------- tag::theorem-seams[] -->

## 3. Phase F.3 -- Six Zero-Brick `hal/probes/` & `hal/mmio/{serial,vga}/`

* **Six Read-Only `BodyProbe` Modules (`hal/probes/{cpu,gpu,memory,io,network,power}/`):**
  * `cpu/`: Reads `/proc/cpuinfo` & topology (`2P+8E` hybrid detection, cacheline `64 B`, AVX2).
  * `gpu/`: Reads PCI `power/runtime_status` ONLY (`RTD3` passive guard -- never wakes `MX570 A`).
  * `memory/`: Reads `/proc/meminfo` + cgroup v2 ceilings to classify `TIER_MIN / IDEAL / MAX`.
  * `io/` & `network/`: Read-only `sysfs` block & `rtw89` link state (`0` PSK reads, `0` mutations).
  * `power/`: Read-only AC/battery & thermal zone telemetry for decode/build throttling.
* **Early Raw MMIO (`hal/mmio/{serial,vga}/`):** Minimal freestanding `COM1` (`0x3F8`) UART writer
  and `0xB8000` VGA text buffer cell writer used by Rank 3 boot stubs before GOP initializes.
<!-- ---------------------------------------------------------------------- end::theorem-seams[] -->
<!-- ---[ T.4: THEOREM HANDOFF & CONTRACT ]----------------------------- tag::theorem-contract[] -->

* **For Everyday Builders:** Every hardware surface works first in simple safe mode (`MIN`) and
  scales smoothly up to full laptop speed (`IDEAL`) without rewriting upper tracks.
* **For Systems Engineers:** Enforce `@whose`/`@them` capability separation, Zero-Brick read-only
  probes, CMake Floor probe wiring, and Block 4 verification gates ahead of Rank 3 Boot.

<!-- :body-contract: archetype=documentation.theorem|rooms=4|ceiling_cols=100|no_leak=true -->
<!-- ------------------------------------------------------------------- end::theorem-contract[] -->
<!-- ==================================================================== end::block-3-theorem[] -->

<!-- ===[ BLOCK 4: AUDIT - PROOFS ]======================================= tag::block-4-proofs[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 4 - AUDIT: PROOFS):
  WHY : Everyday builders confirm hardware probes never risk laptop health; Systems engineers
        verify Option-4 CSR alignment, 7 MIN surfaces, Zero-Brick RTD3/rtw89 safety & MMIO.
-->
<!-- ---[ P.0: PROOFS INDEX ]----------------------------------------------- tag::proofs-index[] -->
<!--
P.1 Validity vs Soundness | P.2 Hazards | P.3 Rank 2 Bench | P.4 Falsify | P.5 T4 | P.6 End
-->
<!-- ----------------------------------------------------------------------- end::proofs-index[] -->
<!-- ---[ P.1: VALIDITY VS SOUNDNESS ]------------------ tag::proofs-bridge-validity-soundness[] -->

## 4. Rank 2 HAL Surfaces & Zero-Brick Probe Verification Bench

Prove both **Structural Validity** (Option A `143+1` Rust/C modules, `#[repr(C)]` descriptors,
`0` external crates, V2 seals) and **Semantic Soundness** (`TIER_MIN` software/headless tests
green everywhere, `Host-in-Waiting` read-only `/proc`/`sysfs` probes safe, `RTD3` untouched).
<!-- --------------------------------------------------- end::proofs-bridge-validity-soundness[] -->
<!-- ---[ P.2: HAZARDS ]-------------------------------- tag::proofs-hazards-warnings-cautions[] -->

### 4.1 Failure Traps: WARNING and CAUTION

> [!WARNING]
> **Never Wake Sleeping dGPUs During Probes:** Read PCI `power/runtime_status` passively first;
> calling invasive `nvidia-smi` or PCI config pokes wakes `MX570 A` and drains battery silently.

> [!CAUTION]
> **Zero-Brick Host Hardware Boundary:** `hal/probes/` MUST stay `100%` read-only (`0` PSK reads,
> `0` Wi-Fi interface resets, `0` raw block writes) until explicit bare-metal or QEMU isolation.
<!-- --------------------------------------------------- end::proofs-hazards-warnings-cautions[] -->
<!-- ---[ P.3: REPRODUCIBLE BENCH ]---------------------------- tag::proofs-reproducible-bench[] -->

### 4.2 Reproducible Rank 2 Verification Commands

```bash
make bare-metal && make ctest
cargo test --manifest-path omnicode/Cargo.toml -p track0 --lib --tests
make playtest && make gate-t0
```
<!-- ---------------------------------------------------------- end::proofs-reproducible-bench[] -->
<!-- ---[ P.4: FALSIFICATION CHECKLIST ]-------------- tag::proofs-falsification-accessibility[] -->

### 4.3 Falsification Criteria

- [x] `hal/{mmio,platform,probes,surfaces}` staged & `hardware_calibration.json` anchored.
- [ ] All `7` `TIER_MIN` surface fallbacks & `HalBusDescriptor` pass headless `no_std` tests.
- [ ] All `6` `hal/probes/` match live Inspiron `5640` telemetry with `0` mutations or GPU wakes.
<!-- ------------------------------------------------- end::proofs-falsification-accessibility[] -->
<!-- ---[ P.5: T4 PROOF MATRIX ]-------------------------------- tag::proofs-t4-verdict-matrix[] -->

### 4.4 Quad-State T4 Rank 2 Proof Matrix

| Signal | Closing | Observable Rank 2 HAL State | Required Action |
| :--- | :---: | :--- | :--- |
| `+1:CLEAR` | `+1:PROCEED` | `7` surfaces + `6` probes + MMIO ok | Unlock Rank 3 Boot |
| `0:CATCH` | `0:AWAIT` | Optional `IDEAL` driver parked on `MIN` floor | Keep `MIN` passing |
| `-1:THROW` | `-1:ROLLBACK` | Probe parse drift or CSR layout mismatch | Repair single block |
| `NULL:TRIPWIRE` | `NULL:HALT` | Host mutation, dGPU wake, or upward import | Halt & isolate |
<!-- ----------------------------------------------------------- end::proofs-t4-verdict-matrix[] -->
<!-- ---[ P.6: PROOFS CONTRACT ]----------------------------------------- tag::proofs-contract[] -->

<!-- :audit-contract: archetype=md_proofs|lenses=3|t4=4|ceiling_cols=100|open_sides=true -->
<!-- -------------------------------------------------------------------- end::proofs-contract[] -->
<!-- ===================================================================== end::block-4-proofs[] -->

<!-- ===[ BLOCK 5: CLOSING - STATEMENT ]=============================== tag::block-5-statement[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 5 - CLOSING: STATEMENT):
  WHY : Closes the Track 0 Rank 2 HAL Surfaces & BodyProbe Blueprint with MIN-first discipline,
        outward Boot/Track seams, 4-state T4 switch, reference links & derived ALGO-02 V2 3rd key.
-->
<!-- ---[ C.0: STATEMENT INDEX ]----------------------------------------- tag::statement-index[] -->
<!--
C.1 Play, Project & Anchors | C.2 Active T4 Closing Switch | C.3 Refs | C.4 3rd Key Seal
-->
<!-- -------------------------------------------------------------------- end::statement-index[] -->
<!-- ---[ C.1: PREMISE VERDICTS ]------------------------------ tag::statement-premise-verdict[] -->

## 5. Operational Reel & Closing Seal

### 5.1 `PLAY` -- Building Elastic Surfaces Without Hardware Risk

1. **Land `TIER_MIN` First on Every Surface:** Give all `7` `hal/surfaces/` traits a zero-heap
   software/headless floor that compiles and passes tests anywhere before adding `IDEAL` drivers.
2. **Keep `BodyProbe` Strictly Read-Only:** Never wake `MX570 A` (`RTD3`) or touch live network
   interfaces; read `/proc` and `sysfs` passively and validate against [host calibration][host-cal].
3. **Wire Raw MMIO Ahead of Boot:** Verify `COM1` (`0x3F8`) and VGA (`0xB8000`) under QEMU so
   Rank 3 boot lanes get immediate diagnostic visibility from instruction one.

### 5.2 `PROJECT` & `RECORD` -- Outward Seams & Linked Anchors

* **Feeds Rank 3 Boot, FaithNet (Track 4) & Cornerstone (Track 6):** Supplies clean `@them` bus
  descriptors and `MIN/IDEAL/MAX` traits into [Boot & Nucleus Plan][p-boot] and sibling tracks.
* **Linked Anchors:** [Track 0 Master Plan][p-master] | [Bedrock Parity Plan][p-bed] |
  [Boot & Nucleus Plan][p-boot] | [plans_registry.json][plan-reg] |
  [hardware_calibration.json][host-cal] | [host_pc_hardware_profile.md][host-prof] |
  [omnicode-workflows][sk-omni] | [cpi-si-testing-and-dar][sk-dar] | [.agents/][bios-root]
<!-- ---------------------------------------------------------- end::statement-premise-verdict[] -->
<!-- ---[ C.2: T4 CLOSING SWITCH ]---------------------------- tag::statement-switch-consumers[] -->

### 5.3 Active Quad-State T4 Closing Switch

* **`+1:PROCEED`:** `HalBusDescriptor`, `7` `MIN` surfaces, `6` read-only probes & raw MMIO green.
* **`0:AWAIT`:** Rank 2 HAL Blueprint V2-sealed and parked cleanly behind Rank 1 Parity closure
  (`TRACK0_RANK2_HAL_SURFACES_READY`).
* **`-1:ROLLBACK`:** Probe drift or CSR alignment mismatch repaired single-block before climb.
* **`NULL:HALT`:** Host device mutation, dGPU wake, or upward Track import halts immediately.

`CPI- : -SI (CLEAR:AWAIT)`
<!-- --------------------------------------------------------- end::statement-switch-consumers[] -->
<!-- ---[ C.3: REFERENCE LINKS ]----------------------------------- tag::statement-back-matter[] -->

[bios-root]: ../../README.md
[plan-reg]: ../plans_registry.json
[p-master]: ./track0_master_post_wave_d_to_boot_plan.md
[p-bed]: ./track0_bedrock_polish_and_rust_parity_plan.md
[p-boot]: ./track0_boot_and_kernel_nucleus_plan.md
[host-cal]: ../../host/hardware_calibration.json
[host-prof]: ../../host/host_pc_hardware_profile.md
[sk-omni]: ../../skills/omnicode-workflows/SKILL.md
[sk-dar]: ../../skills/cpi-si-testing-and-dar/SKILL.md
<!-- -------------------------------------------------------------- end::statement-back-matter[] -->
<!-- ---[ C.4: RECONCILIATION & 3RD KEY SEAL ]------------------ tag::statement-seal-third-key[] -->
<!--
Reconciles Block 5 directly with Block 1 (`1 Chronicles 9:29`, `Exodus 27:19`, `OMNI-SEAL-V2`) in
plain prose for everyday builders while giving systems architects a verified closing witness seal.
@scripture_third_key Zephaniah 3:6 (open:WEB) [C93.234[+++--]]
@scripture-third-key-text: "I have cut off nations. Their battlements are desolate. I have made
  their streets waste, so that no one passes by. Their cities are destroyed..."
-->
<!-- :closing-contract: archetype=md_statement|t4=4|third_key=true|ceiling_cols=100|no_leak=true -->
<!-- ----------------------------------------------------------- end::statement-seal-third-key[] -->
<!-- ================================================================== end::block-5-statement[] -->
