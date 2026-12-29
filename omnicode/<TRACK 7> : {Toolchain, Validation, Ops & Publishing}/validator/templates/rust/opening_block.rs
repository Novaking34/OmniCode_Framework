// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rust Lib Intake, ABI & Flight Card| [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Crate/Doc | O.2 Firewall | O.3 Pins | O.4 Fallback/PODs | O.5 Model | O.6 Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rust Lib Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Pure core:: `#![no_std]` library module intake (`O.1..O.6` Static Hemisphere X).  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc & No-Std : Closed `/*! ... */` docs + `#![cfg_attr(not(test), no_std)]`.    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Pure Core Firewall      : Zero `std::`/`alloc::`/`unsafe` outside `#[cfg(test)]`.          | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable ABI Pins      : Rev 5, 16..64b <=> 8..32t width ladder & absolute bounds.        | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Fallback, Card & Proof  : MIN/IDEAL/MAX, `TemplateStatus`, 8B/20B/16B ProofSheet PODs.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Posture  : Everyday/Intermediate/Systems model + verified `@intake_posture`.| || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & No-Std Crate Anchor | Z=0 THRESHOLD ]-------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Declares module rustdoc (`/*! ... */`) and switches `#![no_std]` cleanly outside test builds.       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Closing `/*! ... */` before `// | ||` prevents rustdoc from ingesting Option A right rails.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Keeps all crate attributes inside O.1 (`O.1.1`) so zero orphan lines leak ahead of BLOCK 2:.        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc & No-Std Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Bare-Metal Attribute ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Living v0.2.0 Option A Rust `#![no_std]` library template with Proof Sheet, Card & T4 gates.
 *
 * # Diagnostic & DAR Codes
 * - `[T-T0-0000 | Tryte5 246/0xF6 Proceed    | +1:PROCEED]`: Nominal config and proof clear.
 * - `[I-T0-0000 | Tryte5 245/0xF5 Await      | 0:AWAIT   ]`: Clean MIN/IDEAL fallback active.
 * - `[E-T0-0001 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Stale rev or capacity overflow.
 * - `[E-T0-0002 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: Static caliper or self-audit trip.
 *
 * # For Everyday Builders & Non-Programmers
 * Validates, adapts (`MIN`..`MAX`), and self-tests settings on the stack with zero heap.
 *
 * # For Systems Programmers & Engine Architects
 * Pure `core::` `#![no_std]` library template matching C `#[repr(C)]` POD layouts cleanly.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
#![cfg_attr(not(test), no_std)]                                                                                    // ==| || [PIN] NO_STD    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Pure Core & Zero-Unsafe Import Firewall | Z=0 FIREWALL ]-----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Enforces zero hosted `std::`/`alloc::` imports and zero `unsafe` blocks outside `#[cfg(test)]`.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Bare-metal and rescue builds compile identically across host and freestanding targets.              | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Only `core::` symbols and pure downstream crate seams are admitted inside O.2 (`O.2.1`).            | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Freestanding Core-Only Import Boundary ([MIN/REQ]) ]----------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Zero-Heap / Zero-Unsafe Boundary Declaration ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
// Zero hosted std/alloc imports and zero unsafe blocks allowed outside #[cfg(test)].                                // | || [O.2] CORE_ONLY ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable ABI Revision, Width Ladder & Absolute Pins | Z=0 PINS ]--------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks immutable Rev 5 pin, 16..64b <=> 8..32t ladder, and absolute physical MIN/MAX bounds.         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Hard physical axioms stay immutable in O.3 so O.4 config/fallback defaults remain safely clamped.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` const assertions against C header ABI constants 1:1.         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision & Bidirectional Width Ladder ([MIN/REQ]) ]-------------------------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Bit/Trit Symmetry & Absolute Corridor Ceilings ] - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Module interface ABI revision pin (`Rev 5`, matching C `OMNI_TEMPLATE_INTERFACE_REV`).
 *
 * # Value & Invariants
 * Pinned strictly to `5` and verified at compile time by Block 4 `A.1` calipers.
 *
 * # Diagnostic & DAR Codes
 * Any mismatch fails validation under `[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TEMPLATE_INTERFACE_REV: u32 = 5;                                                                         // ==| || [PIN] REV=5     ||
/**
 * Immutable survival minimum binary word width (`16` bits).
 *
 * # Value & Invariants
 * Strictly equals `TEMPLATE_TRIT_MIN_LANES * 2` (`16` bits).
 *
 * # Diagnostic & DAR Codes
 * Ladder drift trips Block 4 `A.1` compile-time calipers (`[E-T0-0002 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [O.3] DOC_WMIN  ||
pub const TEMPLATE_WORD_MIN_BITS: u32 = 16;                                                                          // | || [PIN] W_MIN=16  ||
/**
 * Immutable ceiling binary word width (`64` bits).
 *
 * # Value & Invariants
 * Strictly equals `TEMPLATE_TRIT_MAX_LANES * 2` (`64` bits).
 *
 * # Diagnostic & DAR Codes
 * Ladder drift trips Block 4 `A.1` compile-time calipers (`[E-T0-0002 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [O.3] DOC_WMAX  ||
pub const TEMPLATE_WORD_MAX_BITS: u32 = 64;                                                                          // | || [PIN] W_MAX=64  ||
/**
 * Immutable survival minimum dual-rail trit lanes (`8` trits = `16` bits).
 *
 * # Value & Invariants
 * Strictly equals `TEMPLATE_WORD_MIN_BITS / 2` (`8` trits).
 *
 * # Diagnostic & DAR Codes
 * Ladder drift trips Block 4 `A.1` compile-time calipers (`[E-T0-0002 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [O.3] DOC_TMIN  ||
pub const TEMPLATE_TRIT_MIN_LANES: u32 = 8;                                                                          // | || [PIN] T_MIN=8   ||
/**
 * Immutable ceiling dual-rail trit lanes (`32` trits = `64` bits).
 *
 * # Value & Invariants
 * Strictly equals `TEMPLATE_WORD_MAX_BITS / 2` (`32` trits).
 *
 * # Diagnostic & DAR Codes
 * Ladder drift trips Block 4 `A.1` compile-time calipers (`[E-T0-0002 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [O.3] DOC_TMAX  ||
pub const TEMPLATE_TRIT_MAX_LANES: u32 = 32;                                                                         // | || [PIN] T_MAX=32  ||
/**
 * Absolute immutable floor below which no config override may descend (`8`).
 *
 * # Value & Invariants
 * Satisfies `TEMPLATE_ABS_MIN_CAP <= TEMPLATE_FALLBACK_MIN_CAP` statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Capacity below floor trips `[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.3] DOC_AMIN  ||
pub const TEMPLATE_ABS_MIN_CAP: u32 = 8;                                                                             // | || [PIN] ABS_MIN   ||
/**
 * Absolute immutable ceiling above which no stack buffer may expand (`1024`).
 *
 * # Value & Invariants
 * Satisfies `TEMPLATE_MAX_CAP <= TEMPLATE_ABS_MAX_CAP` statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Capacity above ceiling trips `[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.3] DOC_AMAX  ||
pub const TEMPLATE_ABS_MAX_CAP: u32 = 1024;                                                                          // | || [PIN] ABS_MAX   ||
/**
 * Native target binary pointer bit width (`32` or `64`).
 *
 * # Value & Invariants
 * Selected at compile time via `cfg!(target_pointer_width = "32")` and pinned to `2x` host trits.
 *
 * # Diagnostic & DAR Codes
 * Host bit/trit drift trips Block 4 `A.1` (`[E-T0-0002 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [O.3] DOC_HBIT  ||
pub const TEMPLATE_HOST_BITS: u32 = if cfg!(target_pointer_width = "32") { 32 } else { 64 };                         // | || [HOST] BITS     ||
/**
 * Native target dual-rail trit lane count (`TEMPLATE_HOST_BITS / 2`).
 *
 * # Value & Invariants
 * `16` trits on 32-bit targets and `32` trits on 64-bit targets (`TEMPLATE_HOST_TRITS * 2`).
 *
 * # Diagnostic & DAR Codes
 * Host bit/trit drift trips Block 4 `A.1` (`[E-T0-0002 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [O.3] DOC_HTRT  ||
pub const TEMPLATE_HOST_TRITS: u32 = TEMPLATE_HOST_BITS / 2;                                                         // | || [HOST] TRITS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quarantined Fallback Rungs, Provenance & C-ABI POD Ontology | Z=0 ONTOLOGY ]---------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines fallback MIN/IDEAL/MAX rungs, provenance tags (0..3), `TemplateStatus`, `Cfg` & FlightCard. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps tunable fallback values quarantined in O.4 and locks exact C-ABI layouts before Block 3 runs. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 pins fallback rungs + 2-bit provenance; O.4.2 defines T4 status, 8B Cfg & 20B Flight Card.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quarantined Elastic Fallback Rungs & Provenance Codes ([MIN/REQ]) ]-------------------------------- | || [O.4.1] RUNGS   ||
// || | - - [ Group O.4.1.a: Elastic MIN/IDEAL/MAX Defaults & 2-Bit Provenance ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Bare-minimum survival capacity floor (`16`) enforced when degrading under pressure.
 *
 * # Value & Invariants
 * Bounded inside `[TEMPLATE_ABS_MIN_CAP ..= TEMPLATE_IDEAL_CAP]` statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Values below this floor fail `[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.4] DOC_MINC  ||
pub const TEMPLATE_FALLBACK_MIN_CAP: u32 = 16;                                                                       // | || [PIN] MIN_CAP   ||
/**
 * Default balanced workstation ideal capacity target (`64`).
 *
 * # Value & Invariants
 * Bounded inside `[TEMPLATE_FALLBACK_MIN_CAP ..= TEMPLATE_MAX_CAP]` statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Nominal `[T-T0-0000 | Tryte5 246/0xF6 Proceed]` operating target.
 */                                                                                                                  // | || [O.4] DOC_IDLC  ||
pub const TEMPLATE_IDEAL_CAP: u32 = 64;                                                                              // | || [DFLT] IDEAL=64 ||
/**
 * Hard inclusive upper capacity ceiling (`256`) for O.4 bounds checks.
 *
 * # Value & Invariants
 * Bounded inside `[TEMPLATE_IDEAL_CAP ..= TEMPLATE_ABS_MAX_CAP]` statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Values exceeding this ceiling fail `[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.4] DOC_MAXC  ||
pub const TEMPLATE_MAX_CAP: u32 = 256;                                                                               // | || [PIN] MAX_CAP   ||
/**
 * Active stack buffer capacity default bound to [`TEMPLATE_IDEAL_CAP`].
 *
 * # Value & Invariants
 * Clamped inside `[TEMPLATE_FALLBACK_MIN_CAP ..= TEMPLATE_MAX_CAP]` at compile time.
 *
 * # Diagnostic & DAR Codes
 * Fallback capacity defaults yield `[I-T0-0000 | Tryte5 245/0xF5 Await]` until explicitly set.
 */                                                                                                                  // | || [O.4] DOC_BUFC  ||
pub const TEMPLATE_BUFFER_CAP: u32 = TEMPLATE_IDEAL_CAP;                                                             // | || [DFLT] BUF_CAP  ||
/**
 * Compile-time elastic scaling tier selector (`0` = MIN fallback, `1` = IDEAL default).
 *
 * # Value & Invariants
 * `0` forces degraded survival `Await` mode; `> 0` permits nominal `Proceed` on explicit config.
 *
 * # Diagnostic & DAR Codes
 * Tier `0` rests calmly at `[I-T0-0000 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.4] DOC_TIER  ||
pub const TEMPLATE_ELASTIC_TIER: u8 = 1;                                                                             // | || [DFLT] TIER=1   ||
/**
 * Provenance tag `0`: pure O.4 survival fallback applied.
 *
 * # Value & Invariants
 * Two-bit provenance code `0` (`0b00`) stamped into [`TemplateFlightCard::provenance`].
 *
 * # Diagnostic & DAR Codes
 * Routes protocol readiness to `[I-T0-0000 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.4] DOC_PR0   ||
pub const TEMPLATE_PROV_FALLBACK: u8 = 0;                                                                            // | || [PROV] FALLBACK ||
/**
 * Provenance tag `1`: explicit caller/config override active.
 *
 * # Value & Invariants
 * Two-bit provenance code `1` (`0b01`) stamped when caller supplies non-zero rev and flags.
 *
 * # Diagnostic & DAR Codes
 * Enables `[T-T0-0000 | Tryte5 246/0xF6 Proceed]` when corridor checks pass.
 */                                                                                                                  // | || [O.4] DOC_PR1   ||
pub const TEMPLATE_PROV_CONFIG: u8 = 1;                                                                              // | || [PROV] CONFIG   ||
/**
 * Provenance tag `2`: external data/schema hydration active.
 *
 * # Value & Invariants
 * Two-bit provenance code `2` (`0b10`) reserved for data-layer hydration sources.
 *
 * # Diagnostic & DAR Codes
 * Nominal `[T-T0-0000 | Tryte5 246/0xF6 Proceed]` provenance tag.
 */                                                                                                                  // | || [O.4] DOC_PR2   ||
pub const TEMPLATE_PROV_DATA: u8 = 2;                                                                                // | || [PROV] DATA     ||
/**
 * Provenance tag `3`: combined config and data hydration active.
 *
 * # Value & Invariants
 * Two-bit provenance code `3` (`0b11`) combining explicit caller config and hydrated data.
 *
 * # Diagnostic & DAR Codes
 * Nominal `[T-T0-0000 | Tryte5 246/0xF6 Proceed]` provenance tag.
 */                                                                                                                  // | || [O.4] DOC_PR3   ||
pub const TEMPLATE_PROV_CONFIG_DATA: u8 = 3;                                                                         // | || [PROV] CFG_DATA ||
// || | ---[ O.4.2: Quad-State T4 Status, 8B Config POD & 20B Stack Flight Card ([STD]) ]------------------------------ | || [O.4.2] PODS    ||
// || | - - [ Group O.4.2.a: #[repr(i8)] T4 Enum & #[repr(C)] Config/FlightCard Records ] - - - - - - - - - - - - - -   | || [GRP] O.4.2.a   ||
/**
 * Quad-state T4 outcome matching C `enum omnicode_template_status` (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: caller state and bounds cleared cleanly.
 * - `Await (0)`: safe MIN/IDEAL fallback active at calm rest.
 * - `Rollback (-1)`: out-of-range capacity or stale revision rejected.
 * - `Halt (-2)`: hard invariant or self-audit tripwire triggered.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Invariants
 * Monotone meet ordering `Halt (-2) < Rollback (-1) < Await (0) < Proceed (+1)`.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed` -> `[T-T0-0000 | Tryte5 246/0xF6 Proceed]`.
 * - `Await` -> `[I-T0-0000 | Tryte5 245/0xF5 Await]`.
 * - `Rollback` -> `[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`.
 * - `Halt` -> `[E-T0-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum TemplateStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /**
     * Nominal `+1:PROCEED` verdict: caller state and bounds passed cleanly.
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Balanced `0:AWAIT` verdict: safe fallback or degraded MIN mode is active.
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Reject `-1:ROLLBACK` verdict: out-of-range input or recoverable fault caught.
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Fail-closed `NULL:HALT` verdict (`-2`): hard invariant tripwire tripped.
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 8-byte `#[repr(C)]` POD config record matching C `omnicode_template_cfg_t`.
 *
 * # Fields
 * - `version_tag`: interface revision pin (`TEMPLATE_INTERFACE_REV`, offset `0..=3`).
 * - `flags`: requested or normalized buffer capacity flags (offset `4..=7`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`8` bytes, alignment `4`, zero hidden padding), pinned in Block 4 `A.1`.
 *
 * # Invariants
 * Stack-only `Copy` POD (`ALLOC_ZERO_HEAP`); validated before commitment in Block 3 and Block 5.
 *
 * # Diagnostic & DAR Codes
 * Invalid `version_tag` or out-of-corridor `flags` trip `[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.4] DOC_CF    ||
#[repr(C)]                                                                                                           // | || [O.4] CF_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] CF_DRV    ||
pub struct TemplateCfg {                                                                                             // | || [O.4] CF_DEF    ||
    /**
     * Interface revision tag (`TEMPLATE_INTERFACE_REV`, byte offset `0..=3`).
     */                                                                                                              // | || [O.4] CF_FD1    ||
    pub version_tag: u32,                                                                                            // | || [POD] VERSION   ||
    /**
     * Requested or normalized buffer capacity flags (byte offset `4..=7`).
     */                                                                                                              // | || [O.4] CF_FD2    ||
    pub flags: u32,                                                                                                  // | || [POD] FLAGS     ||
}                                                                                                                  // ==| || [POD] END_CF    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Block 5 Flight Card POD.
 *
 * # Fields
 * - `resolved`: normalized [`TemplateCfg`] snapshot committed on `>= 0:AWAIT`.
 * - `baton_mask`: cumulative earned readiness baton bitmask (`0x01` when ready).
 * - `dar_code`: DAR diagnostic escalation subcode (`0` when clean).
 * - `macro_cpi`: Macro CPI- rail ground clarity (`+1`, `0`, `-1`, `-2`).
 * - `micro_si`: Micro -SI rail execution disposition (`+1`, `0`, `-1`, `-2`).
 * - `provenance`: two-bit configuration provenance (`TEMPLATE_PROV_*`, `0..=3`).
 * - `reserved`: explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`20` bytes, alignment `4`, zero hidden padding), pinned in Block 4 `A.1`.
 *
 * # Invariants
 * Populated in `C.1` [`template_flight_card`] from `A.5` [`template_proof_sheet`] (`1x` eval)
 * with `reserved == 0` guaranteed.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_template_rail_label` and `project_template_tryte5` (`243..=249`).
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TemplateFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /**
     * Resolved configuration snapshot committed atomically on `>= 0:AWAIT`.
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub resolved: TemplateCfg,                                                                                       // | || [POD] RESOLVED  ||
    /**
     * Cumulative earned readiness baton bitmask (`0x01` when ready).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic error code (`0` when clean).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub dar_code: u32,                                                                                               // | || [POD] DAR_CODE  ||
    /**
     * Macro CPI- rail ground clarity (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail execution disposition (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Two-bit configuration provenance (`TEMPLATE_PROV_*`, `0..=3`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub provenance: u8,                                                                                              // | || [POD] PROV      ||
    /**
     * Explicit zero alignment pad byte locking 20-byte ABI size.
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * # Fields
 * - `earned_baton`: earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit pass mask across Sec 1..Sec 4 (`0x000F` full pass).
 * - `escalation_code`: DAR subcode (`0` clean, `1` rollback, `2` halt).
 * - `sec1_verify..sec4_emerge`: individual Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity`: formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
 * - `soundness`: live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND).
 * - `t4_verdict`: monotone meet (`min`) across `sec1_verify..sec4_emerge`.
 * - `reserved`: explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`16` bytes, alignment `4`, zero hidden padding), pinned in Block 4 `A.1`.
 *
 * # Invariants
 * Evaluates Block 4 criteria once (`1x`) and locks `earned_baton` non-zero strictly when
 * `validity > 0` and `t4_verdict >= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `escalation_code == 0` -> `[T-T0-0000 | Tryte5 246/0xF6 Proceed]` or `245/0xF5 Await`.
 * - `escalation_code == 1` -> `[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`.
 * - `escalation_code == 2` -> `[E-T0-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct TemplateProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /**
     * Earned module baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR subcode (`1` bounds/rev rollback, `2` self-audit halt).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static proof calipers T4 verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit fault containment T4 verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 protocol and corridor verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent readiness invariant (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
     */                                                                                                              // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND).
     */                                                                                                              // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /**
     * Monotone meet (`min`) across `sec1_verify..sec4_emerge`.
     */                                                                                                              // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /**
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets safe defaults, clear traffic-light statuses, and stack-only structs upfront.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs immutable ABI axioms with quarantined fallbacks, 2-bit provenance,         : || [O.5] INTERMED  ||
// ||   :   and a 20B #[repr(C)] Flight Card ready for Block 3 pure const logic and Block 5 Sandwich execution.         : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Locks pure core:: `#![no_std]`, zero unsafe, zero heap, and exact       : || [O.5] ENGINE    ||
// ||   :   C-ABI struct layouts inside Static Hemisphere X before Block 3 begins.                                      : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | no_std=true | zero_deps=true | zero_heap=true | repr_c=true          : || [O.6] POSTURE   ||
// ||   : @intake_posture+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=template_schema                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ subsections=5 | groups=5                                                                     : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
