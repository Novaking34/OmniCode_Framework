// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 1A Diagnostic Codes & Tryte5| [Z:+1] META   || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, std-only zero_deps chassis, seams & laws. | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/error/codes.rs                                                           | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.error.codes                                                  | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 1A - Tryte5 Sentinel Trunks (243..=255) & Hierarchical Diagnostic Codes             | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-24                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)                                              | || [M.4] SYSTEM    ||
// || | @role          Define Track-0 Aligned Tryte5 Trunks (`243..=255`), Domains & Hierarchical `OmniDiagCode`        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-1A Diagnostic Leaf)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack POD code representation & deterministic ASCII/stack-buffer formatting (346 presets)   | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=243 (0xF3) | IDEAL=13 Trunks | MAX=255 (0xFF)                               | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: error/mod.rs | mirrors: Track 0 data/abi/sentinels/sentinels.toml & build.rs             | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero upward imports (`std::fmt`-only Rung 1A foundation beneath `core.rs`).                   | || [M.6] INVAR 2   ||
// || |                3. All 13 `Tryte5Trunk` bytes (`243..=255`) match Track 0 `sentinels.toml` (`10` rec, `3` fatal).| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 89:14                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Justice and judgment are the habitation of thy throne: mercy and truth shall go before thy face."          : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 1 John 4:6                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "We are of God. He who knows God listens to us. He who is not of God doesn't listen to us. By this we       : || [Z:-1] WEB_TXT1 ||
// ||   :   know the spirit of truth, and the spirit of error."                                                         : || [Z:-1] WEB_TXT2 ||
// ||   :   Coordinates: [C63.31[-0-00]] (Psalms 89:14) | [C126.3[---0-]] (1 John 4:6) dual-witness coordinates         : || [Z:-1] ANCHOR   ||
// ||   : @principle     True diagnostic codes separate truth from error on one just scale without masking faults       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:5babc09291a674c7508695c9:dd2cc2b267861753dedb557e7ee58c76bedb5d567a4d7666      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Gives every validation finding a clear searchable ID like `E-META-0101` paired with  : || [M.8] HUMAN     ||
// ||   :     a plain recoverability posture so issues are diagnosed calmly without hunting through raw logs.           : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Aligns all 13 `Tryte5Trunk` bytes (`243..=255`) 1:1 with Track 0's             : || [M.8] INTERMED  ||
// ||   :     `sentinels.toml`, pairing orthogonal `DiagDomain` tags (`CORE..CLI`) with live C.2/C.4 DAR gates.         : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Pure `#[repr(C)]` Rung-1A ontology (`OmniDiagCode` 6B, FlightCard 20B): || [M.8] ENGINE    ||
// ||   :     serving zero-dep Track 7 DAR ticketing, Rung-0 `build.rs` parity, and future Track 0/1 convergence.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tryte5 Sentinel & Code Ontology   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tryte5 Diagnostic Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep std-only Rung-1A diagnostic code ontology (`O.1..O.6`).                  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs mapping all 13 Track 0 Tryte5 bytes.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Std-Fmt Firewall     : Strictly `std::fmt` import with zero upward crate dependencies.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Tryte5 Pins: Rev 5, `243..=255` bounds (`10` rec / `3` fatal) & `0x01` baton.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, PODs & Codes  : `Tryte5Trunk`, `DiagDomain`, `DiagLevel`, `OmniDiagCode` & presets. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Track 0 Parity Charter | Z=0 THRESHOLD ]----------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Track 0 Tryte5 sentinel alignment (`243..=255`) and `E-<DOM>-<NNNN>` code syntax.         | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Track 7 diagnostic codes directly compatible with Track 0 `sentinels.toml` and Track 1 logs.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Tryte5 Band Map ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Hierarchical diagnostic codes and Track 0 aligned Tryte5 sentinel trunks (`243..=255`).
 *
 * ### For Everyday Builders & Non-Programmers
 * Assigns every validator check a stable, searchable tag such as `E-META-0101` or `I-SEAL-0001`
 * paired with a clear recovery posture (`+1:PROCEED`, `0:AWAIT`, `-1:ROLLBACK`, `NULL:HALT`).
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands as Rung `1A` (baton `0x01` inside `src/error/`) with zero upward crate imports. Every
 * [`Tryte5Trunk`] octet matches `<TRACK 0>/data/abi/sentinels/sentinels.toml` byte-for-byte
 * (`10` recoverable + `3` fatal slots across `4` contiguous bands) so Track 0 error shards can
 * converge cleanly into `omnicheck` without enum renumbering.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: Out-of-band Tryte5 octet `< 243`.
 * - `[E-CORE-0102 | Tryte5 249/0xF9 TrapBounds   | -1:ROLLBACK]`: Subcode outside `1..=9999`.
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt         | NULL:HALT]`: Block 4 `codes_self_audit` fail.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Minimal Zero-Upward Import Firewall | Z=0 FIREWALL ]---------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std::fmt` with zero external crates and zero upward `crate::` imports.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `error::codes` at the absolute root of the crate DAG so every upper rung may depend on it.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - All imports remain confined to `O.2` (`O.2.1`) with zero leakage into Blocks 3, 4, or 5.            | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Formatting Import Boundary ([MIN/REQ]) ]-------------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Std Display Formatter Binding ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::fmt;                                                                                                      // ==| || [O.2] USE_FMT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Tryte5 Bounds, Subcode Range & Baton Pins | Z=0 PINS ]---------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Tryte5 `243..=255` bounds (`13` slots = `10` rec + `3` fatal), subcodes & `0x01` bit.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic byte numbers across Block 3 validators, Block 4 calipers & Track 0 parity checks.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` const assertions matching Track 0 `sentinels.toml`.          | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Tryte5 Band Bounds & Baton Pin ([MIN/REQ]) ]----------------------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, 3^5 Radix Ceiling, 13-Slot Control Plane & Subcode Limits ] - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Module interface ABI revision pin for `error::codes` (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), checked compile-time in Block 4 `A.1` and stamped onto every
 *   [`CodesFlightCard::rev`] before Block 5 `C.4` [`can_commit_codes_card`] permits commit.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: stamped rev mismatch or self-audit trip.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CODES_INTERFACE_REV: u32 = 5;                                                                            // ==| || [PIN] REV=5     ||
/**
 * Inclusive ceiling of balanced-ternary Tryte5 data payload octets (`242` / `0xF2`, `3^5 - 1`).
 *
 * # Value & Invariants
 * - Fixed at `242` (`0xF2`, `u8`); any byte `<= TRYTE5_PAYLOAD_MAX` is data space, strictly
 *   disjoint from the `243..=255` sentinel control band.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: payload byte passed as trunk.
 */                                                                                                                  // | || [O.3] DOC_PMAX  ||
pub const TRYTE5_PAYLOAD_MAX: u8 = 242;                                                                              // | || [PIN] PAY=242   ||
/**
 * Inclusive floor of Track 0's 13 out-of-band Tryte5 sentinel error trunks (`243` / `0xF3`).
 *
 * # Value & Invariants
 * - Fixed at `243` (`0xF3`, `u8`), matching [`Tryte5Trunk::Halt`] (`OMNI_SENTINEL_HALT`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: raw octet `< 243` rejected.
 */                                                                                                                  // | || [O.3] DOC_TMIN  ||
pub const TRYTE5_TRUNK_MIN: u8 = 243;                                                                              // ==| || [PIN] MIN=243   ||
/**
 * Inclusive ceiling of Track 0's 13 out-of-band Tryte5 sentinel error trunks (`255` / `0xFF`).
 *
 * # Value & Invariants
 * - Fixed at `255` (`0xFF`, `u8`), matching [`Tryte5Trunk::NullSentinel`] and FaithNet
 *   `TritNullSentinel = 0xFF` 1:1.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Tryte5 ceiling parity drift.
 */                                                                                                                  // | || [O.3] DOC_TMAX  ||
pub const TRYTE5_TRUNK_MAX: u8 = 255;                                                                              // ==| || [PIN] MAX=255   ||
/**
 * Total count of disjoint Tryte5 control sentinel slots (`13` = `255 - 243 + 1`).
 *
 * # Value & Invariants
 * - Fixed at `13` (`usize`) = [`TRYTE5_RECOVERABLE_COUNT`] (`10`) + [`TRYTE5_FATAL_COUNT`] (`3`),
 *   mirroring Track 0 `data/abi/sentinels/sentinels.toml`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: sentinel table count drift.
 */                                                                                                                  // | || [O.3] DOC_TCNT  ||
pub const TRYTE5_TRUNK_COUNT: usize = 13;                                                                            // | || [PIN] CNT=13    ||
/**
 * Count of recoverable Tryte5 sentinel slots (`10`: all slots except `243`, `252`, `255`).
 *
 * # Value & Invariants
 * - Fixed at `10` (`usize`), verified in Block 4 `A.2` [`codes_self_audit`] over all 13 slots.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: recoverability classification drift.
 */                                                                                                                  // | || [O.3] DOC_TREC  ||
pub const TRYTE5_RECOVERABLE_COUNT: usize = 10;                                                                      // | || [PIN] REC=10    ||
/**
 * Count of fatal `NULL:HALT` Tryte5 sentinel slots (`3`: `243 Halt`, `252 Watchdog`, `255 Null`).
 *
 * # Value & Invariants
 * - Fixed at `3` (`usize`), verified in Block 4 `A.2` [`codes_self_audit`] (`10 + 3 == 13`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: fatal slot count drift.
 */                                                                                                                  // | || [O.3] DOC_TFAT  ||
pub const TRYTE5_FATAL_COUNT: usize = 3;                                                                             // | || [PIN] FAT=3     ||
/**
 * Minimum valid diagnostic subcode (`1`, formatted as `0001`).
 *
 * # Value & Invariants
 * - Fixed at `1` (`u16`); `0` is strictly reserved as an uninitialized fault sentinel.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: subcode `0` rejected.
 */                                                                                                                  // | || [O.3] DOC_SMIN  ||
pub const DIAG_SUBCODE_MIN: u16 = 1;                                                                                 // | || [PIN] SUB_MIN   ||
/**
 * Maximum valid 4-digit decimal diagnostic subcode (`9999`, formatted as `9999`).
 *
 * # Value & Invariants
 * - Fixed at `9999` (`u16`); values `> 9999` overflow fixed 4-digit ASCII diagnostic tags.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: subcode `> 9999` rejected.
 */                                                                                                                  // | || [O.3] DOC_SMAX  ||
pub const DIAG_SUBCODE_MAX: u16 = 9999;                                                                              // | || [PIN] SUB_MAX   ||
/**
 * Earned child baton bit assigned to `error::codes` inside `src/error/mod.rs` (`0x01`).
 *
 * # Value & Invariants
 * - Fixed at `0x01` (`u32`), bitwise-disjoint from `0x02` (`dar_ticket`) and `0x04` (`log_msg`);
 *   stamped onto [`CodesProofSheet`] strictly when `t4_verdict >= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: self-audit failure holds baton at `0`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const CODES_BATON_BIT: u32 = 0x01;                                                                               // | || [PIN] BATON=01  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Tryte5 Trunks, Domains, Levels, PODs & Canonical Diagnostic Presets | Z=0 ONTOLOGY ]-------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines Track-0 `Tryte5Trunk`, `DiagDomain`, `DiagLevel`, 6B `OmniDiagCode` & 20B `CodesFlightCard`.| || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every error code carries exact byte-level Track 0 parity and C-ABI stack geometry.       | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `O.4.1` defines core enums & PODs; `O.4.2` publishes Rung-0/1A canonical `DIAG_*` code presets.     | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Track-0 Tryte5 Trunks, Validator Domains, Levels & POD Records ([MIN/REQ]) ]----------------------- | || [O.4.1] ENUMS   ||
// || | - - [ Group O.4.1.a: 13 Track-0 Tryte5 Sentinels (`243..=255`), Domains & Levels ] - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Track 0 aligned 13-band Tryte5 sentinel trunk classification (`243..=255` / `0xF3..=0xFF`).
 *
 * Byte values match `<TRACK 0>/data/abi/sentinels/sentinels.toml` 1:1 across all four contiguous
 * sub-bands (`t4_verdicts` `243..=246`, `domain_escape` `247`, `hardware_traps` `248..=254`,
 * and `null_anchor` `255`).
 *
 * # Variants
 * - `Halt (243)`, `Rollback (244)`, `Await (245)`, `Proceed (246)`: quad-state T4 verdicts.
 * - `EscapeDomain (247)`: typed cross-domain wire/ROM escape fence (`VX02` / `ALGO-02`).
 * - `TrapBus (248)` .. `TrapReserved (254)`: 7 hardware/protocol syndrome traps.
 * - `NullSentinel (255)`: void/absent/traversal lockout (`OMNI_TRIT_NULL_SENTINEL`).
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]` single-byte POD (`1` byte, alignment `1`); strictly `Copy` and `ALLOC_ZERO_HEAP`.
 *
 * # Invariants
 * - Disjoint from Tryte5 data payload space (`0..=242`); partitioned into `10` recoverable slots
 *   (`t4_weight >= -1`) and `3` fatal lockouts (`243`, `252`, `255`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: raw octet `< 243`.
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Track 0 parity or count drift.
 */                                                                                                                  // | || [O.4] DOC_T5    ||
#[repr(u8)]                                                                                                          // | || [O.4] T5_REPR   ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]                                                  // | || [O.4] T5_DRV    ||
pub enum Tryte5Trunk {                                                                                               // | || [O.4] T5_DEF    ||
    /**
     * `243` (`0xF3` `OMNI_SENTINEL_HALT`): fatal `NULL:HALT` (`t4_weight = -2`, non-recoverable).
     *
     * Used when self-audit, W^X passive walls, or invariant tripwires lock execution closed
     * (e.g. `[E-CORE-0103 | Tryte5 243/0xF3 Halt]`, `[E-CLI-0006 | Tryte5 243/0xF3 Halt]`).
     */                                                                                                              // | || [O.4] T5_D243   ||
    Halt = 243,                                                                                                      // | || [243] HALT      ||
    /**
     * `244` (`0xF4` `OMNI_SENTINEL_ROLLBACK`): recoverable `-1:ROLLBACK` (`t4_weight = -1`).
     *
     * Default syndrome trunk for recoverable semantic, grammar, or structural validation faults.
     */                                                                                                              // | || [O.4] T5_D244   ||
    Rollback = 244,                                                                                                  // | || [244] ROLLBACK  ||
    /**
     * `245` (`0xF5` `OMNI_SENTINEL_AWAIT`): balanced `0:AWAIT` (`t4_weight = 0`, recoverable).
     *
     * Default trunk for informational standby notices (`DiagLevel::Info`, e.g. `I-SEAL-0002`).
     */                                                                                                              // | || [O.4] T5_D245   ||
    Await = 245,                                                                                                     // | || [245] AWAIT     ||
    /**
     * `246` (`0xF6` `OMNI_SENTINEL_PROCEED`): nominal `+1:PROCEED` (`t4_weight = +1`).
     *
     * Default trunk for verified trace confirmations (`DiagLevel::Trace`, e.g. `I-SEAL-0001`).
     */                                                                                                              // | || [O.4] T5_D246   ||
    Proceed = 246,                                                                                                 // ==| || [246] PROCEED   ||
    /**
     * `247` (`0xF7` `OMNI_SENTINEL_ESCAPE_DOMAIN`): typed stream escape (`t4_weight = 0`).
     *
     * Marks `VX02` scripture ROM, `ALGO-02` wire fences, or cross-domain protocol boundaries.
     */                                                                                                              // | || [O.4] T5_D247   ||
    EscapeDomain = 247,                                                                                              // | || [247] ESCAPE    ||
    /**
     * `248` (`0xF8` `OMNI_SENTINEL_TRAP_BUS`): bus, transport, CLI, or OS I/O fault (`-1`).
     *
     * Default trunk for [`DiagDomain::Cli`] and directory collision faults (`E-SEAL-0004`).
     */                                                                                                              // | || [O.4] T5_D248   ||
    TrapBus = 248,                                                                                                   // | || [248] TRAP_BUS  ||
    /**
     * `249` (`0xF9` `OMNI_SENTINEL_TRAP_BOUNDS`): spatial, width, range, or capacity fault (`-1`).
     *
     * Default trunk for [`DiagDomain::Fmt`], Option A `143`-col geometry, `100`-col active code,
     * subcode range (`E-CORE-0102`), and block-index bounds (`E-CORE-0201`).
     */                                                                                                              // | || [O.4] T5_D249   ||
    TrapBounds = 249,                                                                                                // | || [249] TRAP_BND  ||
    /**
     * `250` (`0xFA` `OMNI_SENTINEL_TRAP_IRQ_PREEMPT`): cooperative interrupt / yield (`0:AWAIT`).
     *
     * Marks deliberate operator or scheduler pause without structural error.
     */                                                                                                              // | || [O.4] T5_D250   ||
    TrapIrqPreempt = 250,                                                                                            // | || [250] TRAP_IRQ  ||
    /**
     * `251` (`0xFB` `OMNI_SENTINEL_TRAP_PARITY_CRC`): truth-parity, contract, or seal fault (`-1`).
     *
     * Default trunk for [`DiagDomain::Metadata`], [`DiagDomain::Closing`], [`DiagDomain::Rules`],
     * and [`DiagDomain::Scripture`] (`.toml != .tablet`, `@*_contract` lies, ALGO-02 V2 drift).
     */                                                                                                              // | || [O.4] T5_D251   ||
    TrapParityCrc = 251,                                                                                             // | || [251] TRAP_CRC  ||
    /**
     * `252` (`0xFC` `OMNI_SENTINEL_TRAP_WATCHDOG`): fatal cycle, stall, or timeout (`-2`).
     *
     * Non-recoverable `NULL:HALT` syndrome for circular DAG dependencies or runaway recursion.
     */                                                                                                              // | || [O.4] T5_D252   ||
    TrapWatchdog = 252,                                                                                              // | || [252] WATCHDOG  ||
    /**
     * `253` (`0xFD` `OMNI_SENTINEL_TRAP_THERMAL_POWER`): chassis RAM/power squeeze (`0:AWAIT`).
     *
     * Signals recoverable elasticity step-down (`MAX -> IDEAL -> MIN`) under host pressure.
     */                                                                                                              // | || [O.4] T5_D253   ||
    TrapThermalPower = 253,                                                                                          // | || [253] THERMAL   ||
    /**
     * `254` (`0xFE` `OMNI_SENTINEL_TRAP_RESERVED`): reserved future hardware/runtime trap (`0`).
     *
     * Kept empty of active error codes in v0.2.0-dev per Track 0 `error_codes.toml` discipline.
     */                                                                                                              // | || [O.4] T5_D254   ||
    TrapReserved = 254,                                                                                              // | || [254] RESERVED  ||
    /**
     * `255` (`0xFF` `OMNI_TRIT_NULL_SENTINEL`): fatal void, absent, or traversal lockout (`-2`).
     *
     * Matches FaithNet `TritNullSentinel = 0xFF` 1:1; used for invalid Tryte5 octets
     * (`E-CORE-0101`) and path traversal lockouts (`E-CLI-0005`).
     */                                                                                                              // | || [O.4] T5_D255   ||
    NullSentinel = 255,                                                                                              // | || [255] NULL_SNT  ||
}                                                                                                                    // | || [O.4] T5_END    ||
/**
 * Diagnostic subsystem domain prefix emitted in structured tags (`<LVL>-<DOM>-<NNNN>`).
 *
 * Orthogonal to [`Tryte5Trunk`]: `DiagDomain` identifies *which validator subsystem* detected a
 * finding while `Tryte5Trunk` identifies *what hardware/DAR syndrome* occurred.
 *
 * # Variants
 * - `Core (0)` (`CORE`): error foundation, common utilities, and Rung-3 core spine.
 * - `Metadata (1)` .. `Closing (5)` (`META`, `OPEN`, `BODY`, `AUDT`, `CLOS`): Blocks 1..5.
 * - `TraditionalLang (6)` (`LANG`), `OmniCodeLang (7)` (`OMNI`), `Track (8)` (`TRCK`): auditors.
 * - `Rules (9)` (`RULE`), `Fmt (10)` (`FMT`), `Scripture (11)` (`SEAL`), `Cli (12)` (`CLI`).
 * - `Framework (13)` (`FRWK`): Rung-6 5-Block framework hub & capsule registry rollup.
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]` single-byte POD (`1` byte, alignment `1`), `0..=13`.
 *
 * # Invariants
 * - Every domain prefix is strictly `3..=4` uppercase ASCII bytes so formatted tags fit in `11B`.
 * - Every domain's [`DiagDomain::default_trunk`] is recoverable (`t4_weight >= -1`).
 *
 * # Diagnostic & DAR Codes
 * - All `166` Rung `0..6` presets in [`ALL_RUNG0_TO_6_DIAG_CODES`] pair `(domain, subcode)`
 *   uniquely (`[E-CORE-0103 | Tryte5 243/0xF3 Halt]` on any collision).
 */                                                                                                                  // | || [O.4] DOC_DOM   ||
#[repr(u8)]                                                                                                          // | || [O.4] DOM_REPR  ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]                                                  // | || [O.4] DOM_DRV   ||
pub enum DiagDomain {                                                                                                // | || [O.4] DOM_DEF   ||
    /**
     * Core bedrock hygiene, ASCII, error foundation, and 5-Block spine (`"CORE"`).
     */                                                                                                              // | || [O.4] DOM_D0    ||
    Core = 0,                                                                                                        // | || [DOM] CORE      ||
    /**
     * Block 1 Metadata Vault & ALGO-02 tag checks (`"META"`, default `TrapParityCrc`).
     */                                                                                                              // | || [O.4] DOM_D1    ||
    Metadata = 1,                                                                                                    // | || [DOM] META      ||
    /**
     * Block 2 Opening Vestibule & `@intake_posture` checks (`"OPEN"`).
     */                                                                                                              // | || [O.4] DOM_D2    ||
    Opening = 2,                                                                                                     // | || [DOM] OPEN      ||
    /**
     * Block 3 Body rooms, org-chart & `@body_contract` checks (`"BODY"`).
     */                                                                                                              // | || [O.4] DOM_D3    ||
    Body = 3,                                                                                                        // | || [DOM] BODY      ||
    /**
     * Block 4 Audit 4x4 proof bench & `@audit_contract` checks (`"AUDT"`).
     */                                                                                                              // | || [O.4] DOM_D4    ||
    Audit = 4,                                                                                                       // | || [DOM] AUDT      ||
    /**
     * Block 5 Closing port, witness & `@closing_contract` checks (`"CLOS"`, `TrapParityCrc`).
     */                                                                                                              // | || [O.4] DOM_D5    ||
    Closing = 5,                                                                                                     // | || [DOM] CLOS      ||
    /**
     * Traditional host languages (`c`, `rust`, `go`, `toml`, `cmake`, `mk`, `adoc`, `md`).
     */                                                                                                              // | || [O.4] DOM_D6    ||
    TraditionalLang = 6,                                                                                             // | || [DOM] LANG      ||
    /**
     * Native OmniCode format auditors (`omni_tape`, `tablet`, `frame`, `slate`, `"OMNI"`).
     */                                                                                                              // | || [O.4] DOM_D7    ||
    OmniCodeLang = 7,                                                                                                // | || [DOM] OMNI      ||
    /**
     * Whole-track discovery, pairing, and sweep checks (`"TRCK"`).
     */                                                                                                              // | || [O.4] DOM_D8    ||
    Track = 8,                                                                                                       // | || [DOM] TRCK      ||
    /**
     * Data-driven `validator/rules/` schema & twin parity (`"RULE"`, `TrapParityCrc`).
     */                                                                                                              // | || [O.4] DOM_D9    ||
    Rules = 9,                                                                                                       // | || [DOM] RULE      ||
    /**
     * Option A `fmt` profile & geometry repair engine (`"FMT"`, default `TrapBounds`).
     */                                                                                                              // | || [O.4] DOM_D10   ||
    Fmt = 10,                                                                                                        // | || [DOM] FMT       ||
    /**
     * Track 3 Scripture store, cube, study, ledger & ALGO-02 seal (`"SEAL"`, `TrapParityCrc`).
     */                                                                                                              // | || [O.4] DOM_D11   ||
    Scripture = 11,                                                                                                  // | || [DOM] SEAL      ||
    /**
     * CLI argument parsing, process I/O & build probes (`"CLI"`, default `TrapBus`).
     */                                                                                                              // | || [O.4] DOM_D12   ||
    Cli = 12,                                                                                                        // | || [DOM] CLI       ||
    /**
     * Rung-6 Framework 5-Block Auditor Hub & capsule registry rollup (`"FRWK"`, `Rollback`).
     */                                                                                                              // | || [O.4] DOM_D13   ||
    Framework = 13,                                                                                                  // | || [DOM] FRWK      ||
}                                                                                                                    // | || [O.4] DOM_END   ||
/**
 * Severity prefix letter for formatted structured diagnostic codes (`E`, `W`, `I`, `T`).
 *
 * # Variants
 * - `Error (0)`: blocking fault (`'E'`, `"ERR "`).
 * - `Warn (1)`: non-blocking advisory (`'W'`, `"WARN"`).
 * - `Info (2)`: informational standby notice (`'I'`, `"INFO"`).
 * - `Trace (3)`: verbose verification confirmation (`'T'`, `"TRACE"`).
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]` single-byte POD (`1` byte, alignment `1`).
 *
 * # Invariants
 * - Ordered strictly from highest severity (`Error = 0`) to lowest (`Trace = 3`).
 *
 * # Diagnostic & DAR Codes
 * - Prefixes every rendered `<LVL>-<DOM>-<NNNN>` tag emitted across Rungs `0..6`.
 */                                                                                                                  // | || [O.4] DOC_LVL   ||
#[repr(u8)]                                                                                                          // | || [O.4] LVL_REPR  ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]                                                  // | || [O.4] LVL_DRV   ||
pub enum DiagLevel {                                                                                                 // | || [O.4] LVL_DEF   ||
    /**
     * Blocking error (`'E'`, bracket label `"ERR "`).
     */                                                                                                              // | || [O.4] LVL_D0    ||
    Error = 0,                                                                                                       // | || [LVL] ERROR     ||
    /**
     * Non-blocking advisory warning (`'W'`, bracket label `"WARN"`).
     */                                                                                                              // | || [O.4] LVL_D1    ||
    Warn = 1,                                                                                                        // | || [LVL] WARN      ||
    /**
     * Informational status or standby notice (`'I'`, bracket label `"INFO"`).
     */                                                                                                              // | || [O.4] LVL_D2    ||
    Info = 2,                                                                                                        // | || [LVL] INFO      ||
    /**
     * Verbose trace confirmation (`'T'`, bracket label `"TRACE"`).
     */                                                                                                              // | || [O.4] LVL_D3    ||
    Trace = 3,                                                                                                       // | || [LVL] TRACE     ||
}                                                                                                                    // | || [O.4] LVL_END   ||
// || | - - [ Group O.4.1.b: 6B `OmniDiagCode`, `CodesStatus` & 20B `CodesFlightCard` PODs ] - - - - - - - - - - - - -  | || [GRP] O.4.1.b   ||
/**
 * Fixed 6-byte `#[repr(C)]` structured diagnostic code bound to a Track 0 Tryte5 sentinel trunk.
 *
 * Renders deterministically as `<LVL>-<DOM>-<NNNN>` (e.g. `"E-META-0101"`) via stack-only
 * [`OmniDiagCode::write_tag_buf`] or heap [`OmniDiagCode::format_tag`] / `Display`.
 *
 * # Fields
 * - `level`: severity prefix ([`DiagLevel`], `1` byte).
 * - `domain`: owning validator subsystem ([`DiagDomain`], `1` byte).
 * - `subcode`: 4-digit decimal subcode (`1..=9999`, `2` bytes).
 * - `tryte5_trunk`: out-of-band Track 0 Tryte5 sentinel byte (`243..=255`, `1` byte).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` POD (`6` bytes, alignment `2`), pinned statically in Block 4 `A.1`.
 *
 * # Invariants
 * - Valid iff `tryte5_trunk >= 243` and `1 <= subcode <= 9999` ([`OmniDiagCode::is_valid`]).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: `tryte5_trunk < 243`.
 * - `[E-CORE-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `subcode == 0` or `> 9999`.
 */                                                                                                                  // | || [O.4] DOC_ODC   ||
#[repr(C)]                                                                                                           // | || [O.4] ODC_REPR  ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]                                                  // | || [O.4] ODC_DRV   ||
pub struct OmniDiagCode {                                                                                            // | || [O.4] ODC_DEF   ||
    /**
     * Diagnostic severity level (`E`, `W`, `I`, or `T`).
     */                                                                                                              // | || [O.4] ODC_F1    ||
    pub level: DiagLevel,                                                                                            // | || [POD] LEVEL     ||
    /**
     * Owning Track 7 validator domain (`Core..=Framework`).
     */                                                                                                              // | || [O.4] ODC_F2    ||
    pub domain: DiagDomain,                                                                                          // | || [POD] DOMAIN    ||
    /**
     * Four-digit decimal subcode within `domain` (`1..=9999`).
     */                                                                                                              // | || [O.4] ODC_F3    ||
    pub subcode: u16,                                                                                                // | || [POD] SUBCODE   ||
    /**
     * Out-of-band Track 0 Tryte5 sentinel trunk byte (`243..=255` / `0xF3..=0xFF`).
     */                                                                                                              // | || [O.4] ODC_F4    ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRYTE5    ||
}                                                                                                                  // ==| || [POD] END_ODC   ||
/**
 * Quad-state T4 outcome governing `error::codes` validation and Flight Card synthesis.
 *
 * # Variants
 * - `Proceed (+1)`: valid Tryte5 trunk (`243..=255`) and subcode (`1..=9999`).
 * - `Await (0)`: optional uncoded slot resting cleanly without error.
 * - `Rollback (-1)`: recoverable out-of-range subcode (`0` or `> 9999`).
 * - `Halt (-2)`: fail-closed invalid Tryte5 byte (`< 243`) or self-audit tripwire.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed byte (`1` byte, alignment `1`), pinned in Block 4 `A.1`.
 *
 * # Invariants
 * - Discriminants match Track 0 quad-state T4 weights (`+1`, `0`, `-1`, `-2`) 1:1.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]` -> `Halt`.
 * - `[E-CORE-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]` -> `Rollback`.
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]` -> `Halt`.
 */                                                                                                                  // | || [O.4] DOC_CS    ||
#[repr(i8)]                                                                                                          // | || [O.4] CS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] CS_DRV    ||
pub enum CodesStatus {                                                                                               // | || [O.4] CS_DEF    ||
    /**
     * Nominal `+1:PROCEED`: valid Tryte5 trunk (`243..=255`) and subcode (`1..=9999`).
     */                                                                                                              // | || [O.4] CS_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Balanced `0:AWAIT`: uncoded optional slot resting cleanly without error.
     */                                                                                                              // | || [O.4] CS_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Recoverable `-1:ROLLBACK`: subcode out of `1..=9999` (`[E-CORE-0102 | Tryte5 249]`).
     */                                                                                                              // | || [O.4] CS_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Fail-closed `NULL:HALT` (`-2`): Tryte5 byte `< 243` (`E-CORE-0101`) or self-audit fail.
     */                                                                                                              // | || [O.4] CS_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] CS_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Flight Card POD emitted by Block 5 `C.1`.
 *
 * # Fields
 * - `rev`, `baton_mask`: interface Rev 5 pin and earned Rung-1A child baton (`0x01` or `0x00`).
 * - `subcode`, `tryte5_trunk`, `level_byte`, `domain_id`: validated code telemetry coordinates.
 * - `macro_cpi`, `micro_si`, `recoverable`, `dar_code`: Double-Rail state and DAR fault ID.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` zero-padding POD (`20` bytes, alignment `4`), pinned in Block 4 `A.1`.
 *
 * # Invariants
 * - `baton_mask == CODES_BATON_BIT` (`0x01`) iff `macro_cpi > 0`, `micro_si >= 0`, `dar_code == 0`.
 *
 * # Diagnostic & DAR Codes
 * - `dar_code = 101` (`[E-CORE-0101 | Tryte5 255]`), `102` (`[E-CORE-0102 | Tryte5 249]`),
 *   `103` (`[E-CORE-0103 | Tryte5 243]`), or `0` (`"I-CORE-0100"` / `"T-CORE-0100"`).
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CodesFlightCard {                                                                                         // | || [O.4] FC_DEF    ||
    /**
     * Interface revision stamped by preflight (`CODES_INTERFACE_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /**
     * Earned child baton bit (`0x01` when `>= 0:AWAIT`, `0x00` on fault).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * Validated diagnostic subcode (`0` on `None` or fault).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub subcode: u16,                                                                                                // | || [POD] SUBCODE   ||
    /**
     * Validated Tryte5 sentinel trunk byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRYTE5    ||
    /**
     * ASCII severity prefix byte (`b'E'`, `b'W'`, `b'I'`, or `b'T'`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub level_byte: u8,                                                                                              // | || [POD] LEVEL_B   ||
    /**
     * Numeric [`DiagDomain`] discriminant (`0..=13`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub domain_id: u8,                                                                                               // | || [POD] DOM_ID    ||
    /**
     * Macro `CPI-` ground clarity (`+1` self-audit clear, `-2` tripwire).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro `-SI` code validation verdict (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Recoverability boolean (`1` recoverable, `0` fatal halt).
     */                                                                                                              // | || [O.4] FC_F9     ||
    pub recoverable: u8,                                                                                             // | || [POD] RECOV     ||
    /**
     * Numeric DAR fault indicator (`0` clean, `101` Tryte5, `102` subcode, `103` audit).
     */                                                                                                              // | || [O.4] FC_F10    ||
    pub dar_code: u32,                                                                                               // | || [POD] DAR_CODE  ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Rung-1A Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * Evaluates Block 4 criteria once (`1x`) and locks `earned_baton` non-zero strictly when
 * `validity > 0` and `t4_verdict >= 0`; zeroes `earned_baton` on any invalid Tryte5 (`101`),
 * out-of-range subcode (`102`), or self-audit tripwire (`103`).
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code`: O(1) baton relay & DAR escalation slot.
 * - `sec1_verify..sec4_emerge`: quad-state T4 verdicts across `A.1..A.4`.
 * - `validity`, `soundness`, `t4_verdict`, `reserved`: proof synthesis & 16B tail pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` zero-padding POD (`16` bytes, alignment `4`), pinned in Block 4 `A.1`.
 *
 * # Invariants
 * - `earned_baton != 0` iff `validity == 1 && t4_verdict >= 0 && escalation_code == 0`.
 *
 * # Diagnostic & DAR Codes
 * - Stamps `escalation_code` matching `[E-CORE-0101..0103 | Tryte5 243/249/255]`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CodesProofSheet {                                                                                         // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-1A baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR subcode (`101` Tryte5, `102` subcode, `103` self-audit).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 (`A.1` static proof calipers) T4 verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 (`A.2` self-audit parity gate) T4 verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 (`A.3` code evaluation verdict) T4 verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 (`A.4` emergent readiness invariant) T4 verdict (`+1`, `0`, `-1`, or `-2`).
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
// || | ---[ O.4.2: Canonical Rung-0 & Rung-1A Diagnostic Code Presets ([STD]) ]--------------------------------------- | || [O.4.2] PRESETS ||
// || | - - [ Group O.4.2.a: Error Foundation & Build-Script Shared Code Constants ] - - - - - - - - - - - - - - - - -  | || [GRP] O.4.2.a   ||
/**
 * `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: Tryte5 trunk byte `< 243`.
 */                                                                                                                  // | || [O.4] DOC_C101  ||
pub const DIAG_CORE_BAD_TRYTE5: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] C101_1    ||
    DiagLevel::Error,                                                                                                // | || [O.4] C101_2    ||
    DiagDomain::Core,                                                                                                // | || [O.4] C101_3    ||
    101,                                                                                                             // | || [O.4] C101_4    ||
    Tryte5Trunk::NullSentinel,                                                                                       // | || [O.4] C101_5    ||
);                                                                                                                   // | || [O.4] C101_E    ||
/**
 * `[E-CORE-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Subcode outside `1..=9999`.
 */                                                                                                                  // | || [O.4] DOC_C102  ||
pub const DIAG_CORE_ZERO_SUBCODE: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] C102_1    ||
    DiagLevel::Error,                                                                                                // | || [O.4] C102_2    ||
    DiagDomain::Core,                                                                                                // | || [O.4] C102_3    ||
    102,                                                                                                             // | || [O.4] C102_4    ||
    Tryte5Trunk::TrapBounds,                                                                                         // | || [O.4] C102_5    ||
);                                                                                                                   // | || [O.4] C102_E    ||
/**
 * `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `error::codes` Block 4 self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_C103  ||
pub const DIAG_CORE_SELF_AUDIT: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] C103_1    ||
    DiagLevel::Error,                                                                                                // | || [O.4] C103_2    ||
    DiagDomain::Core,                                                                                                // | || [O.4] C103_3    ||
    103,                                                                                                             // | || [O.4] C103_4    ||
    Tryte5Trunk::Halt,                                                                                               // | || [O.4] C103_5    ||
);                                                                                                                   // | || [O.4] C103_E    ||
/**
 * `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Rung-0 `build.rs` Mode A cipher active.
 */                                                                                                                  // | || [O.4] DOC_B1    ||
pub const DIAG_BUILD_MODA_PROCEED: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] B1_1      ||
    DiagLevel::Info,                                                                                                 // | || [O.4] B1_2      ||
    DiagDomain::Scripture,                                                                                           // | || [O.4] B1_3      ||
    1,                                                                                                               // | || [O.4] B1_4      ||
    Tryte5Trunk::Proceed,                                                                                            // | || [O.4] B1_5      ||
);                                                                                                                   // | || [O.4] B1_E      ||
/**
 * `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Rung-0 `build.rs` Mode B public standby.
 */                                                                                                                  // | || [O.4] DOC_B2    ||
pub const DIAG_BUILD_MODB_AWAIT: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] B2_1      ||
    DiagLevel::Info,                                                                                                 // | || [O.4] B2_2      ||
    DiagDomain::Scripture,                                                                                           // | || [O.4] B2_3      ||
    2,                                                                                                               // | || [O.4] B2_4      ||
    Tryte5Trunk::Await,                                                                                              // | || [O.4] B2_5      ||
);                                                                                                                   // | || [O.4] B2_E      ||
/**
 * `[E-SEAL-0003 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Rung-0 `build.rs` bad suffix.
 */                                                                                                                  // | || [O.4] DOC_B3    ||
pub const DIAG_BUILD_BAD_SUFFIX: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] B3_1      ||
    DiagLevel::Error,                                                                                                // | || [O.4] B3_2      ||
    DiagDomain::Scripture,                                                                                           // | || [O.4] B3_3      ||
    3,                                                                                                               // | || [O.4] B3_4      ||
    Tryte5Trunk::TrapParityCrc,                                                                                      // | || [O.4] B3_5      ||
);                                                                                                                   // | || [O.4] B3_E      ||
/**
 * `[E-SEAL-0004 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Rung-0 `build.rs` directory collision.
 */                                                                                                                  // | || [O.4] DOC_B4    ||
pub const DIAG_BUILD_DIR_COLLIDE: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] B4_1      ||
    DiagLevel::Error,                                                                                                // | || [O.4] B4_2      ||
    DiagDomain::Scripture,                                                                                           // | || [O.4] B4_3      ||
    4,                                                                                                               // | || [O.4] B4_4      ||
    Tryte5Trunk::TrapBus,                                                                                            // | || [O.4] B4_5      ||
);                                                                                                                   // | || [O.4] B4_E      ||
/**
 * `[E-CLI-0005 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: Rung-0 `build.rs` path traversal.
 */                                                                                                                  // | || [O.4] DOC_B5    ||
pub const DIAG_BUILD_PATH_TRAVERSAL: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] B5_1      ||
    DiagLevel::Error,                                                                                                // | || [O.4] B5_2      ||
    DiagDomain::Cli,                                                                                                 // | || [O.4] B5_3      ||
    5,                                                                                                               // | || [O.4] B5_4      ||
    Tryte5Trunk::NullSentinel,                                                                                       // | || [O.4] B5_5      ||
);                                                                                                                   // | || [O.4] B5_E      ||
/**
 * `[E-CLI-0006 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-0 `build.rs` preflight tripwire.
 */                                                                                                                  // | || [O.4] DOC_B6    ||
pub const DIAG_BUILD_PREFLIGHT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] B6_1      ||
    DiagLevel::Error,                                                                                                // | || [O.4] B6_2      ||
    DiagDomain::Cli,                                                                                                 // | || [O.4] B6_3      ||
    6,                                                                                                               // | || [O.4] B6_4      ||
    Tryte5Trunk::Halt,                                                                                               // | || [O.4] B6_5      ||
);                                                                                                                   // | || [O.4] B6_E      ||
// || | - - [ Group O.4.2.b: Canonical 5-Block Framework & Hub Diagnostic Presets (Rung 6) ] - - - - - - - - - - - - -  | || [GRP] O.4.2.b   ||
/**
 * `[E-META-0101 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Missing Block 1/5 banner or JSON key.
 */                                                                                                                  // | || [O.4] DOC_M101  ||
pub const DIAG_META_BANNER_MISSING: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] M101_1    ||
    DiagLevel::Error, DiagDomain::Metadata, 101, Tryte5Trunk::Rollback,                                              // | || [O.4] M101_2    ||
);                                                                                                                   // | || [O.4] M101_E    ||
/**
 * `[E-META-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Block 1 Option A or 100-col drift.
 */                                                                                                                  // | || [O.4] DOC_M102  ||
pub const DIAG_META_GEOMETRY_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] M102_1    ||
    DiagLevel::Error, DiagDomain::Metadata, 102, Tryte5Trunk::TrapBounds,                                            // | || [O.4] M102_2    ||
);                                                                                                                   // | || [O.4] M102_E    ||
/**
 * `[E-META-0103 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Empty `@tag` or required JSON field.
 */                                                                                                                  // | || [O.4] DOC_M103  ||
pub const DIAG_META_EMPTY_TAG: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] M103_1    ||
    DiagLevel::Error, DiagDomain::Metadata, 103, Tryte5Trunk::Rollback,                                              // | || [O.4] M103_2    ||
);                                                                                                                   // | || [O.4] M103_E    ||
/**
 * `[E-META-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Passive `wx_safe=true` file carries `#!`.
 */                                                                                                                  // | || [O.4] DOC_M104  ||
pub const DIAG_META_WX_VIOLATION: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] M104_1    ||
    DiagLevel::Error, DiagDomain::Metadata, 104, Tryte5Trunk::Halt,                                                  // | || [O.4] M104_2    ||
);                                                                                                                   // | || [O.4] M104_E    ||
/**
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Date, contract, or seal drift.
 */                                                                                                                  // | || [O.4] DOC_M105  ||
pub const DIAG_META_MISALIGNED: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] M105_1    ||
    DiagLevel::Error, DiagDomain::Metadata, 105, Tryte5Trunk::TrapParityCrc,                                         // | || [O.4] M105_2    ||
);                                                                                                                   // | || [O.4] M105_E    ||
/**
 * `[I-META-0106 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Clean `0:MINIMAL` Block 1 baseline notice.
 */                                                                                                                  // | || [O.4] DOC_M106  ||
pub const DIAG_META_MINIMAL_NOTICE: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] M106_1    ||
    DiagLevel::Info, DiagDomain::Metadata, 106, Tryte5Trunk::Await,                                                  // | || [O.4] M106_2    ||
);                                                                                                                   // | || [O.4] M106_E    ||
/**
 * `[W-META-0107 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Prior-generation `-1:OUTDATED` upgrade note.
 */                                                                                                                  // | || [O.4] DOC_M107  ||
pub const DIAG_META_OUTDATED_NOTICE: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] M107_1    ||
    DiagLevel::Warn, DiagDomain::Metadata, 107, Tryte5Trunk::Await,                                                  // | || [O.4] M107_2    ||
);                                                                                                                   // | || [O.4] M107_E    ||
/**
 * `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Block 1 capsule self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_M108  ||
pub const DIAG_META_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] M108_1    ||
    DiagLevel::Error, DiagDomain::Metadata, 108, Tryte5Trunk::Halt,                                                  // | || [O.4] M108_2    ||
);                                                                                                                   // | || [O.4] M108_E    ||
/**
 * `[E-OPEN-0201 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Missing Block 2 Opening banner/key.
 */                                                                                                                  // | || [O.4] DOC_O201  ||
pub const DIAG_OPEN_BANNER_MISSING: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] O201_1    ||
    DiagLevel::Error, DiagDomain::Opening, 201, Tryte5Trunk::Rollback,                                               // | || [O.4] O201_2    ||
);                                                                                                                   // | || [O.4] O201_E    ||
/**
 * `[E-OPEN-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Block 2 vestibule/open-border err.
 */                                                                                                                  // | || [O.4] DOC_O202  ||
pub const DIAG_OPEN_GEOMETRY_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] O202_1    ||
    DiagLevel::Error, DiagDomain::Opening, 202, Tryte5Trunk::TrapBounds,                                             // | || [O.4] O202_2    ||
);                                                                                                                   // | || [O.4] O202_E    ||
/**
 * `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `@intake_posture` contradiction.
 */                                                                                                                  // | || [O.4] DOC_O203  ||
pub const DIAG_OPEN_POSTURE_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] O203_1    ||
    DiagLevel::Error, DiagDomain::Opening, 203, Tryte5Trunk::TrapParityCrc,                                          // | || [O.4] O203_2    ||
);                                                                                                                   // | || [O.4] O203_E    ||
/**
 * `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unknown or conflicting Block 2 class.
 */                                                                                                                  // | || [O.4] DOC_O204  ||
pub const DIAG_OPEN_CLASS_CONFLICT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] O204_1    ||
    DiagLevel::Error, DiagDomain::Opening, 204, Tryte5Trunk::Rollback,                                               // | || [O.4] O204_2    ||
);                                                                                                                   // | || [O.4] O204_E    ||
/**
 * `[E-OPEN-0205 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Incomplete framed Opening hull.
 */                                                                                                                  // | || [O.4] DOC_O205  ||
pub const DIAG_OPEN_INCOMPLETE_HULL: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] O205_1    ||
    DiagLevel::Error, DiagDomain::Opening, 205, Tryte5Trunk::TrapBounds,                                             // | || [O.4] O205_2    ||
);                                                                                                                   // | || [O.4] O205_E    ||
/**
 * `[E-OPEN-0206 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Block 2 capsule self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_O206  ||
pub const DIAG_OPEN_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] O206_1    ||
    DiagLevel::Error, DiagDomain::Opening, 206, Tryte5Trunk::Halt,                                                   // | || [O.4] O206_2    ||
);                                                                                                                   // | || [O.4] O206_E    ||
/**
 * `[E-BODY-0301 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Missing Block 3 Body banner or key.
 */                                                                                                                  // | || [O.4] DOC_B301  ||
pub const DIAG_BODY_BANNER_MISSING: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] B301_1    ||
    DiagLevel::Error, DiagDomain::Body, 301, Tryte5Trunk::Rollback,                                                  // | || [O.4] B301_2    ||
);                                                                                                                   // | || [O.4] B301_E    ||
/**
 * `[E-BODY-0302 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Block 3 framed/open-border drift.
 */                                                                                                                  // | || [O.4] DOC_B302  ||
pub const DIAG_BODY_GEOMETRY_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] B302_1    ||
    DiagLevel::Error, DiagDomain::Body, 302, Tryte5Trunk::TrapBounds,                                                // | || [O.4] B302_2    ||
);                                                                                                                   // | || [O.4] B302_E    ||
/**
 * `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `@body_contract` contradiction.
 */                                                                                                                  // | || [O.4] DOC_B303  ||
pub const DIAG_BODY_CONTRACT_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] B303_1    ||
    DiagLevel::Error, DiagDomain::Body, 303, Tryte5Trunk::TrapParityCrc,                                             // | || [O.4] B303_2    ||
);                                                                                                                   // | || [O.4] B303_E    ||
/**
 * `[E-BODY-0304 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unit-test or audit leakage in Body.
 */                                                                                                                  // | || [O.4] DOC_B304  ||
pub const DIAG_BODY_TEST_LEAK: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] B304_1    ||
    DiagLevel::Error, DiagDomain::Body, 304, Tryte5Trunk::Rollback,                                                  // | || [O.4] B304_2    ||
);                                                                                                                   // | || [O.4] B304_E    ||
/**
 * `[E-BODY-0305 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unknown or conflicting Block 3 class.
 */                                                                                                                  // | || [O.4] DOC_B305  ||
pub const DIAG_BODY_CLASS_CONFLICT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] B305_1    ||
    DiagLevel::Error, DiagDomain::Body, 305, Tryte5Trunk::Rollback,                                                  // | || [O.4] B305_2    ||
);                                                                                                                   // | || [O.4] B305_E    ||
/**
 * `[E-BODY-0306 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Block 3 capsule self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_B306  ||
pub const DIAG_BODY_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] B306_1    ||
    DiagLevel::Error, DiagDomain::Body, 306, Tryte5Trunk::Halt,                                                      // | || [O.4] B306_2    ||
);                                                                                                                   // | || [O.4] B306_E    ||
/**
 * `[E-AUDT-0401 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Missing Block 4 Audit banner or key.
 */                                                                                                                  // | || [O.4] DOC_A401  ||
pub const DIAG_AUDT_BANNER_MISSING: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] A401_1    ||
    DiagLevel::Error, DiagDomain::Audit, 401, Tryte5Trunk::Rollback,                                                 // | || [O.4] A401_2    ||
);                                                                                                                   // | || [O.4] A401_E    ||
/**
 * `[E-AUDT-0402 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Block 4 bench/open-border drift.
 */                                                                                                                  // | || [O.4] DOC_A402  ||
pub const DIAG_AUDT_GEOMETRY_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] A402_1    ||
    DiagLevel::Error, DiagDomain::Audit, 402, Tryte5Trunk::TrapBounds,                                               // | || [O.4] A402_2    ||
);                                                                                                                   // | || [O.4] A402_E    ||
/**
 * `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `@audit_contract` contradiction.
 */                                                                                                                  // | || [O.4] DOC_A403  ||
pub const DIAG_AUDT_CONTRACT_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] A403_1    ||
    DiagLevel::Error, DiagDomain::Audit, 403, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] A403_2    ||
);                                                                                                                   // | || [O.4] A403_E    ||
/**
 * `[E-AUDT-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Destructive mutation or leak in Block 4.
 */                                                                                                                  // | || [O.4] DOC_A404  ||
pub const DIAG_AUDT_DESTRUCTIVE_LEAK: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] A404_1    ||
    DiagLevel::Error, DiagDomain::Audit, 404, Tryte5Trunk::Halt,                                                     // | || [O.4] A404_2    ||
);                                                                                                                   // | || [O.4] A404_E    ||
/**
 * `[E-AUDT-0405 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unknown or conflicting Block 4 class.
 */                                                                                                                  // | || [O.4] DOC_A405  ||
pub const DIAG_AUDT_CLASS_CONFLICT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] A405_1    ||
    DiagLevel::Error, DiagDomain::Audit, 405, Tryte5Trunk::Rollback,                                                 // | || [O.4] A405_2    ||
);                                                                                                                   // | || [O.4] A405_E    ||
/**
 * `[E-AUDT-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Block 4 capsule self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_A406  ||
pub const DIAG_AUDT_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] A406_1    ||
    DiagLevel::Error, DiagDomain::Audit, 406, Tryte5Trunk::Halt,                                                     // | || [O.4] A406_2    ||
);                                                                                                                   // | || [O.4] A406_E    ||
/**
 * `[E-CLOS-0501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Missing Block 5 Closing banner/key.
 */                                                                                                                  // | || [O.4] DOC_L501  ||
pub const DIAG_CLOS_BANNER_MISSING: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] L501_1    ||
    DiagLevel::Error, DiagDomain::Closing, 501, Tryte5Trunk::Rollback,                                               // | || [O.4] L501_2    ||
);                                                                                                                   // | || [O.4] L501_E    ||
/**
 * `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Block 5 port/open-border drift.
 */                                                                                                                  // | || [O.4] DOC_L502  ||
pub const DIAG_CLOS_GEOMETRY_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] L502_1    ||
    DiagLevel::Error, DiagDomain::Closing, 502, Tryte5Trunk::TrapBounds,                                             // | || [O.4] L502_2    ||
);                                                                                                                   // | || [O.4] L502_E    ||
/**
 * `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `@closing_contract` drift.
 */                                                                                                                  // | || [O.4] DOC_L503  ||
pub const DIAG_CLOS_CONTRACT_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] L503_1    ||
    DiagLevel::Error, DiagDomain::Closing, 503, Tryte5Trunk::TrapParityCrc,                                          // | || [O.4] L503_2    ||
);                                                                                                                   // | || [O.4] L503_E    ||
/**
 * `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Block 5 leakage or commit-law breach.
 */                                                                                                                  // | || [O.4] DOC_L504  ||
pub const DIAG_CLOS_LEAK_OR_COMMIT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] L504_1    ||
    DiagLevel::Error, DiagDomain::Closing, 504, Tryte5Trunk::Rollback,                                               // | || [O.4] L504_2    ||
);                                                                                                                   // | || [O.4] L504_E    ||
/**
 * `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unknown or conflicting Block 5 class.
 */                                                                                                                  // | || [O.4] DOC_L505  ||
pub const DIAG_CLOS_CLASS_CONFLICT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] L505_1    ||
    DiagLevel::Error, DiagDomain::Closing, 505, Tryte5Trunk::Rollback,                                               // | || [O.4] L505_2    ||
);                                                                                                                   // | || [O.4] L505_E    ||
/**
 * `[E-CLOS-0506 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Block 5 capsule self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_L506  ||
pub const DIAG_CLOS_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] L506_1    ||
    DiagLevel::Error, DiagDomain::Closing, 506, Tryte5Trunk::Halt,                                                   // | || [O.4] L506_2    ||
);                                                                                                                   // | || [O.4] L506_E    ||
/**
 * `[E-FRWK-0701 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-6 `framework/` hub halt or zero mask.
 */                                                                                                                  // | || [O.4] DOC_F701  ||
pub const DIAG_FRWK_HUB_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                               // | || [O.4] F701_1    ||
    DiagLevel::Error, DiagDomain::Framework, 701, Tryte5Trunk::Halt,                                                 // | || [O.4] F701_2    ||
);                                                                                                                   // | || [O.4] F701_E    ||
/**
 * `[E-FRWK-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero active Block 1..5 capsules.
 */                                                                                                                  // | || [O.4] DOC_F702  ||
pub const DIAG_FRWK_HUB_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] F702_1    ||
    DiagLevel::Error, DiagDomain::Framework, 702, Tryte5Trunk::Rollback,                                             // | || [O.4] F702_2    ||
);                                                                                                                   // | || [O.4] F702_E    ||
/**
 * `[E-FRWK-0703 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial Block 1..5 capsule rollup (`<0x1F`).
 */                                                                                                                  // | || [O.4] DOC_F703  ||
pub const DIAG_FRWK_HUB_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] F703_1    ||
    DiagLevel::Error, DiagDomain::Framework, 703, Tryte5Trunk::Await,                                                // | || [O.4] F703_2    ||
);                                                                                                                   // | || [O.4] F703_E    ||
/**
 * `[E-FRWK-0704 | Tryte5 251/0xFB TrapParityCrc | NULL:HALT]`: Framework capsule registry drift.
 */                                                                                                                  // | || [O.4] DOC_F704  ||
pub const DIAG_FRWK_HUB_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] F704_1    ||
    DiagLevel::Error, DiagDomain::Framework, 704, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] F704_2    ||
);                                                                                                                   // | || [O.4] F704_E    ||
// || | - - [ Group O.4.2.c: Rung-1B..1D Error Hub, DAR Ticket & Structured Log Presets ] - - - - - - - - - - - - - -   | || [GRP] O.4.2.c   ||
/**
 * `[E-CORE-0001 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-1 `error/` hub halt or zero mask.
 */                                                                                                                  // | || [O.4] DOC_E001  ||
pub const DIAG_ERROR_HUB_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] E001_1    ||
    DiagLevel::Error, DiagDomain::Core, 1, Tryte5Trunk::Halt,                                                        // | || [O.4] E001_2    ||
);                                                                                                                   // | || [O.4] E001_E    ||
/**
 * `[E-CORE-0002 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero active Rung-1 error leaves.
 */                                                                                                                  // | || [O.4] DOC_E002  ||
pub const DIAG_ERROR_HUB_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] E002_1    ||
    DiagLevel::Error, DiagDomain::Core, 2, Tryte5Trunk::Rollback,                                                    // | || [O.4] E002_2    ||
);                                                                                                                   // | || [O.4] E002_E    ||
/**
 * `[E-CORE-0003 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial Rung-1 error leaf rollup (`<0x07`).
 */                                                                                                                  // | || [O.4] DOC_E003  ||
pub const DIAG_ERROR_HUB_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] E003_1    ||
    DiagLevel::Error, DiagDomain::Core, 3, Tryte5Trunk::Await,                                                       // | || [O.4] E003_2    ||
);                                                                                                                   // | || [O.4] E003_E    ||
/**
 * `[E-CORE-0004 | Tryte5 251/0xFB TrapParityCrc | NULL:HALT]`: Error hub submodule drift.
 */                                                                                                                  // | || [O.4] DOC_E004  ||
pub const DIAG_ERROR_HUB_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] E004_1    ||
    DiagLevel::Error, DiagDomain::Core, 4, Tryte5Trunk::TrapParityCrc,                                               // | || [O.4] E004_2    ||
);                                                                                                                   // | || [O.4] E004_E    ||
/**
 * `[E-CORE-0201 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Block index outside `0..=5`.
 */                                                                                                                  // | || [O.4] DOC_D201  ||
pub const DIAG_DAR_BAD_BLOCK: OmniDiagCode = OmniDiagCode::with_trunk(                                               // | || [O.4] D201_1    ||
    DiagLevel::Error, DiagDomain::Core, 201, Tryte5Trunk::TrapBounds,                                                // | || [O.4] D201_2    ||
);                                                                                                                   // | || [O.4] D201_E    ||
/**
 * `[E-CORE-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Z-relief zone outside `-1..=+1`.
 */                                                                                                                  // | || [O.4] DOC_D202  ||
pub const DIAG_DAR_BAD_ZZONE: OmniDiagCode = OmniDiagCode::with_trunk(                                               // | || [O.4] D202_1    ||
    DiagLevel::Error, DiagDomain::Core, 202, Tryte5Trunk::TrapBounds,                                                // | || [O.4] D202_2    ||
);                                                                                                                   // | || [O.4] D202_E    ||
/**
 * `[E-CORE-0203 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Empty `action_hint` in DAR ticket.
 */                                                                                                                  // | || [O.4] DOC_D203  ||
pub const DIAG_DAR_EMPTY_HINT: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] D203_1    ||
    DiagLevel::Error, DiagDomain::Core, 203, Tryte5Trunk::Rollback,                                                  // | || [O.4] D203_2    ||
);                                                                                                                   // | || [O.4] D203_E    ||
/**
 * `[E-CORE-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `error::dar_ticket` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_D204  ||
pub const DIAG_DAR_SELF_AUDIT: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] D204_1    ||
    DiagLevel::Error, DiagDomain::Core, 204, Tryte5Trunk::Halt,                                                      // | || [O.4] D204_2    ||
);                                                                                                                   // | || [O.4] D204_E    ||
/**
 * `[E-CORE-0301 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Empty target path in log record.
 */                                                                                                                  // | || [O.4] DOC_L301  ||
pub const DIAG_LOG_EMPTY_TARGET: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] L301_1    ||
    DiagLevel::Error, DiagDomain::Core, 301, Tryte5Trunk::TrapBus,                                                   // | || [O.4] L301_2    ||
);                                                                                                                   // | || [O.4] L301_E    ||
/**
 * `[E-CORE-0302 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Empty message in log record.
 */                                                                                                                  // | || [O.4] DOC_L302  ||
pub const DIAG_LOG_EMPTY_MSG: OmniDiagCode = OmniDiagCode::with_trunk(                                               // | || [O.4] L302_1    ||
    DiagLevel::Error, DiagDomain::Core, 302, Tryte5Trunk::TrapBounds,                                                // | || [O.4] L302_2    ||
);                                                                                                                   // | || [O.4] L302_E    ||
/**
 * `[E-CORE-0303 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Log record/ticket code mismatch.
 */                                                                                                                  // | || [O.4] DOC_L303  ||
pub const DIAG_LOG_CODE_MISMATCH: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] L303_1    ||
    DiagLevel::Error, DiagDomain::Core, 303, Tryte5Trunk::TrapParityCrc,                                             // | || [O.4] L303_2    ||
);                                                                                                                   // | || [O.4] L303_E    ||
/**
 * `[E-CORE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `error::log_msg` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_L304  ||
pub const DIAG_LOG_SELF_AUDIT: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] L304_1    ||
    DiagLevel::Error, DiagDomain::Core, 304, Tryte5Trunk::Halt,                                                      // | || [O.4] L304_2    ||
);                                                                                                                   // | || [O.4] L304_E    ||
// || | - - [ Group O.4.2.d: Rung-2 Common Hub & Utilities + Rung-3 Core Presets ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.2.d   ||
/**
 * `[E-CORE-0401 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-2 `common/` hub halt or zero mask.
 */                                                                                                                  // | || [O.4] DOC_M401  ||
pub const DIAG_COMMON_HUB_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] M401_1    ||
    DiagLevel::Error, DiagDomain::Core, 401, Tryte5Trunk::Halt,                                                      // | || [O.4] M401_2    ||
);                                                                                                                   // | || [O.4] M401_E    ||
/**
 * `[E-CORE-0402 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero active Rung-2 common leaves.
 */                                                                                                                  // | || [O.4] DOC_M402  ||
pub const DIAG_COMMON_HUB_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] M402_1    ||
    DiagLevel::Error, DiagDomain::Core, 402, Tryte5Trunk::Rollback,                                                  // | || [O.4] M402_2    ||
);                                                                                                                   // | || [O.4] M402_E    ||
/**
 * `[E-CORE-0403 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial Rung-2 common rollup (`<0x1F`).
 */                                                                                                                  // | || [O.4] DOC_M403  ||
pub const DIAG_COMMON_HUB_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] M403_1    ||
    DiagLevel::Error, DiagDomain::Core, 403, Tryte5Trunk::Await,                                                     // | || [O.4] M403_2    ||
);                                                                                                                   // | || [O.4] M403_E    ||
/**
 * `[E-CORE-0404 | Tryte5 251/0xFB TrapParityCrc | NULL:HALT]`: Common hub submodule drift.
 */                                                                                                                  // | || [O.4] DOC_M404  ||
pub const DIAG_COMMON_HUB_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] M404_1    ||
    DiagLevel::Error, DiagDomain::Core, 404, Tryte5Trunk::TrapParityCrc,                                             // | || [O.4] M404_2    ||
);                                                                                                                   // | || [O.4] M404_E    ||
/**
 * `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Non-ASCII byte (`> 0x7F`).
 */                                                                                                                  // | || [O.4] DOC_A501  ||
pub const DIAG_ASCII_NON_ASCII: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] A501_1    ||
    DiagLevel::Error, DiagDomain::Core, 501, Tryte5Trunk::TrapParityCrc,                                             // | || [O.4] A501_2    ||
);                                                                                                                   // | || [O.4] A501_E    ||
/**
 * `[E-CORE-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Windows CRLF (`\r\n`) ending.
 */                                                                                                                  // | || [O.4] DOC_A502  ||
pub const DIAG_ASCII_CRLF: OmniDiagCode = OmniDiagCode::with_trunk(                                                  // | || [O.4] A502_1    ||
    DiagLevel::Error, DiagDomain::Core, 502, Tryte5Trunk::TrapBounds,                                                // | || [O.4] A502_2    ||
);                                                                                                                   // | || [O.4] A502_E    ||
/**
 * `[E-CORE-0503 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Banner exceeds Option A width.
 */                                                                                                                  // | || [O.4] DOC_A503  ||
pub const DIAG_ASCII_BANNER_OVER: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] A503_1    ||
    DiagLevel::Error, DiagDomain::Core, 503, Tryte5Trunk::TrapBounds,                                                // | || [O.4] A503_2    ||
);                                                                                                                   // | || [O.4] A503_E    ||
/**
 * `[E-CORE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `common::ascii` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_A504  ||
pub const DIAG_ASCII_SELF_AUDIT: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] A504_1    ||
    DiagLevel::Error, DiagDomain::Core, 504, Tryte5Trunk::Halt,                                                      // | || [O.4] A504_2    ||
);                                                                                                                   // | || [O.4] A504_E    ||
/**
 * `[E-CORE-0601 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: Path traversal (`..`) lockout.
 */                                                                                                                  // | || [O.4] DOC_P601  ||
pub const DIAG_PATHS_TRAVERSAL: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] P601_1    ||
    DiagLevel::Error, DiagDomain::Core, 601, Tryte5Trunk::NullSentinel,                                              // | || [O.4] P601_2    ||
);                                                                                                                   // | || [O.4] P601_E    ||
/**
 * `[E-CORE-0602 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Empty path argument.
 */                                                                                                                  // | || [O.4] DOC_P602  ||
pub const DIAG_PATHS_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                                 // | || [O.4] P602_1    ||
    DiagLevel::Error, DiagDomain::Core, 602, Tryte5Trunk::TrapBus,                                                   // | || [O.4] P602_2    ||
);                                                                                                                   // | || [O.4] P602_E    ||
/**
 * `[E-CORE-0603 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Directory walk depth overflow.
 */                                                                                                                  // | || [O.4] DOC_P603  ||
pub const DIAG_PATHS_DEPTH_OVER: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] P603_1    ||
    DiagLevel::Error, DiagDomain::Core, 603, Tryte5Trunk::TrapBounds,                                                // | || [O.4] P603_2    ||
);                                                                                                                   // | || [O.4] P603_E    ||
/**
 * `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `common::paths` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_P604  ||
pub const DIAG_PATHS_SELF_AUDIT: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] P604_1    ||
    DiagLevel::Error, DiagDomain::Core, 604, Tryte5Trunk::Halt,                                                      // | || [O.4] P604_2    ||
);                                                                                                                   // | || [O.4] P604_E    ||
/**
 * `[E-CORE-0701 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Unclosed multi-line block comment.
 */                                                                                                                  // | || [O.4] DOC_X701  ||
pub const DIAG_LEX_UNCLOSED_BLOCK: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] X701_1    ||
    DiagLevel::Error, DiagDomain::Core, 701, Tryte5Trunk::TrapBounds,                                                // | || [O.4] X701_2    ||
);                                                                                                                   // | || [O.4] X701_E    ||
/**
 * `[E-CORE-0702 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Comment nesting depth overflow.
 */                                                                                                                  // | || [O.4] DOC_X702  ||
pub const DIAG_LEX_DEPTH_OVERFLOW: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] X702_1    ||
    DiagLevel::Error, DiagDomain::Core, 702, Tryte5Trunk::TrapBounds,                                                // | || [O.4] X702_2    ||
);                                                                                                                   // | || [O.4] X702_E    ||
/**
 * `[E-CORE-0703 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Malformed fenced code delimiter.
 */                                                                                                                  // | || [O.4] DOC_X703  ||
pub const DIAG_LEX_MALFORMED_FENCE: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] X703_1    ||
    DiagLevel::Error, DiagDomain::Core, 703, Tryte5Trunk::TrapBus,                                                   // | || [O.4] X703_2    ||
);                                                                                                                   // | || [O.4] X703_E    ||
/**
 * `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `common::lex` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_X704  ||
pub const DIAG_LEX_SELF_AUDIT: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] X704_1    ||
    DiagLevel::Error, DiagDomain::Core, 704, Tryte5Trunk::Halt,                                                      // | || [O.4] X704_2    ||
);                                                                                                                   // | || [O.4] X704_E    ||
/**
 * `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Option A line exceeds hull width.
 */                                                                                                                  // | || [O.4] DOC_V801  ||
pub const DIAG_VAULT_HULL_OVERFLOW: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] V801_1    ||
    DiagLevel::Error, DiagDomain::Core, 801, Tryte5Trunk::TrapBounds,                                                // | || [O.4] V801_2    ||
);                                                                                                                   // | || [O.4] V801_E    ||
/**
 * `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Code cuts into Zone 4 gutter.
 */                                                                                                                  // | || [O.4] DOC_V802  ||
pub const DIAG_VAULT_GUTTER_CUT: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] V802_1    ||
    DiagLevel::Error, DiagDomain::Core, 802, Tryte5Trunk::TrapBounds,                                                // | || [O.4] V802_2    ||
);                                                                                                                   // | || [O.4] V802_E    ||
/**
 * `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Broken closed-wall pillar.
 */                                                                                                                  // | || [O.4] DOC_V803  ||
pub const DIAG_VAULT_BAD_PILLAR: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] V803_1    ||
    DiagLevel::Error, DiagDomain::Core, 803, Tryte5Trunk::TrapParityCrc,                                             // | || [O.4] V803_2    ||
);                                                                                                                   // | || [O.4] V803_E    ||
/**
 * `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `common::vault` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_V804  ||
pub const DIAG_VAULT_SELF_AUDIT: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] V804_1    ||
    DiagLevel::Error, DiagDomain::Core, 804, Tryte5Trunk::Halt,                                                      // | || [O.4] V804_2    ||
);                                                                                                                   // | || [O.4] V804_E    ||
/**
 * `[E-CORE-0901 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Malformed dotted contract class.
 */                                                                                                                  // | || [O.4] DOC_K901  ||
pub const DIAG_CONTRACT_BAD_CLASS: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] K901_1    ||
    DiagLevel::Error, DiagDomain::Core, 901, Tryte5Trunk::TrapBus,                                                   // | || [O.4] K901_2    ||
);                                                                                                                   // | || [O.4] K901_E    ||
/**
 * `[E-CORE-0902 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Malformed `@*_contract` key=value.
 */                                                                                                                  // | || [O.4] DOC_K902  ||
pub const DIAG_CONTRACT_BAD_KV: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] K902_1    ||
    DiagLevel::Error, DiagDomain::Core, 902, Tryte5Trunk::TrapBus,                                                   // | || [O.4] K902_2    ||
);                                                                                                                   // | || [O.4] K902_E    ||
/**
 * `[E-CORE-0903 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Contract subsection/group drift.
 */                                                                                                                  // | || [O.4] DOC_K903  ||
pub const DIAG_CONTRACT_BAD_HIERARCHY: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] K903_1    ||
    DiagLevel::Error, DiagDomain::Core, 903, Tryte5Trunk::TrapBounds,                                                // | || [O.4] K903_2    ||
);                                                                                                                   // | || [O.4] K903_E    ||
/**
 * `[E-CORE-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `common::contracts` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_K904  ||
pub const DIAG_CONTRACT_SELF_AUDIT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] K904_1    ||
    DiagLevel::Error, DiagDomain::Core, 904, Tryte5Trunk::Halt,                                                      // | || [O.4] K904_2    ||
);                                                                                                                   // | || [O.4] K904_E    ||
/**
 * `[E-CORE-1001 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Core non-ASCII byte found.
 */                                                                                                                  // | || [O.4] DOC_C1001 ||
pub const DIAG_CORE_NON_ASCII: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] C1001_1   ||
    DiagLevel::Error, DiagDomain::Core, 1001, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] C1001_2   ||
);                                                                                                                   // | || [O.4] C1001_E   ||
/**
 * `[E-CORE-1002 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Core CRLF line ending detected.
 */                                                                                                                  // | || [O.4] DOC_C1002 ||
pub const DIAG_CORE_CRLF_LINE_ENDING: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] C1002_1   ||
    DiagLevel::Error, DiagDomain::Core, 1002, Tryte5Trunk::TrapBus,                                                  // | || [O.4] C1002_2   ||
);                                                                                                                   // | || [O.4] C1002_E   ||
/**
 * `[E-CORE-1003 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Core UTF-8 / file read failure.
 */                                                                                                                  // | || [O.4] DOC_C1003 ||
pub const DIAG_CORE_INVALID_UTF8: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] C1003_1   ||
    DiagLevel::Error, DiagDomain::Core, 1003, Tryte5Trunk::TrapBus,                                                  // | || [O.4] C1003_2   ||
);                                                                                                                   // | || [O.4] C1003_E   ||
/**
 * `[E-CORE-1004 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: 5-Block order out of sequence.
 */                                                                                                                  // | || [O.4] DOC_C1004 ||
pub const DIAG_CORE_FIVE_BLOCK_ORDER: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] C1004_1   ||
    DiagLevel::Error, DiagDomain::Core, 1004, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] C1004_2   ||
);                                                                                                                   // | || [O.4] C1004_E   ||
/**
 * `[E-CORE-1005 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Core banner exceeds width ceiling.
 */                                                                                                                  // | || [O.4] DOC_C1005 ||
pub const DIAG_CORE_BANNER_OVERFLOW: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] C1005_1   ||
    DiagLevel::Error, DiagDomain::Core, 1005, Tryte5Trunk::TrapBounds,                                               // | || [O.4] C1005_2   ||
);                                                                                                                   // | || [O.4] C1005_E   ||
/**
 * `[W-CORE-1006 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Active code enters Zone 3 (`101..=116`).
 */                                                                                                                  // | || [O.4] DOC_C1006 ||
pub const DIAG_CORE_ZONE3_REFACTOR: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] C1006_1   ||
    DiagLevel::Warn, DiagDomain::Core, 1006, Tryte5Trunk::Await,                                                     // | || [O.4] C1006_2   ||
);                                                                                                                   // | || [O.4] C1006_E   ||
/**
 * `[E-CORE-1007 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Active code cuts Zone 4 gutter.
 */                                                                                                                  // | || [O.4] DOC_C1007 ||
pub const DIAG_CORE_ZONE4_GUTTER_CUT: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] C1007_1   ||
    DiagLevel::Error, DiagDomain::Core, 1007, Tryte5Trunk::TrapBounds,                                               // | || [O.4] C1007_2   ||
);                                                                                                                   // | || [O.4] C1007_E   ||
/**
 * `[E-CORE-1008 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Line exceeds max allowed width.
 */                                                                                                                  // | || [O.4] DOC_C1008 ||
pub const DIAG_CORE_LINE_OVER_MAX: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] C1008_1   ||
    DiagLevel::Error, DiagDomain::Core, 1008, Tryte5Trunk::TrapBounds,                                               // | || [O.4] C1008_2   ||
);                                                                                                                   // | || [O.4] C1008_E   ||
/**
 * `[E-CORE-1009 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-3 `core.rs` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_C1009 ||
pub const DIAG_CORE_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] C1009_1   ||
    DiagLevel::Error, DiagDomain::Core, 1009, Tryte5Trunk::Halt,                                                     // | || [O.4] C1009_2   ||
);                                                                                                                   // | || [O.4] C1009_E   ||
/**
 * `[E-CORE-1010 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Invalid `--scope` mode string.
 */                                                                                                                  // | || [O.4] DOC_C1010 ||
pub const DIAG_CORE_BAD_SCOPE: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] C1010_1   ||
    DiagLevel::Error, DiagDomain::Core, 1010, Tryte5Trunk::Rollback,                                                 // | || [O.4] C1010_2   ||
);                                                                                                                   // | || [O.4] C1010_E   ||
// || | - - [ Group O.4.2.e: Rung-4 Rules Engine Presets (`E-RULE-0001..0604`) ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.2.e   ||
/**
 * `[E-RULE-0001 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-4 `rules/` hub halt or zero mask.
 */                                                                                                                  // | || [O.4] DOC_R001  ||
pub const DIAG_RULES_HUB_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] R001_1    ||
    DiagLevel::Error, DiagDomain::Rules, 1, Tryte5Trunk::Halt,                                                       // | || [O.4] R001_2    ||
);                                                                                                                   // | || [O.4] R001_E    ||
/**
 * `[E-RULE-0002 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero active Rung-4 rules leaves.
 */                                                                                                                  // | || [O.4] DOC_R002  ||
pub const DIAG_RULES_HUB_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] R002_1    ||
    DiagLevel::Error, DiagDomain::Rules, 2, Tryte5Trunk::Rollback,                                                   // | || [O.4] R002_2    ||
);                                                                                                                   // | || [O.4] R002_E    ||
/**
 * `[W-RULE-0003 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial Rung-4 rules rollup (`<0x3F`).
 */                                                                                                                  // | || [O.4] DOC_R003  ||
pub const DIAG_RULES_HUB_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] R003_1    ||
    DiagLevel::Warn, DiagDomain::Rules, 3, Tryte5Trunk::Await,                                                       // | || [O.4] R003_2    ||
);                                                                                                                   // | || [O.4] R003_E    ||
/**
 * `[E-RULE-0004 | Tryte5 251/0xFB TrapParityCrc | NULL:HALT]`: Rules hub submodule drift.
 */                                                                                                                  // | || [O.4] DOC_R004  ||
pub const DIAG_RULES_HUB_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] R004_1    ||
    DiagLevel::Error, DiagDomain::Rules, 4, Tryte5Trunk::TrapParityCrc,                                              // | || [O.4] R004_2    ||
);                                                                                                                   // | || [O.4] R004_E    ||
/**
 * `[E-RULE-0101 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Rule schema ruler bounds error.
 */                                                                                                                  // | || [O.4] DOC_R101  ||
pub const DIAG_RULE_SCHEMA_BAD_RULER: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] R101_1    ||
    DiagLevel::Error, DiagDomain::Rules, 101, Tryte5Trunk::TrapBounds,                                               // | || [O.4] R101_2    ||
);                                                                                                                   // | || [O.4] R101_E    ||
/**
 * `[E-RULE-0102 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: Rule schema empty verdict label.
 */                                                                                                                  // | || [O.4] DOC_R102  ||
pub const DIAG_RULE_SCHEMA_EMPTY_VERDICT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] R102_1    ||
    DiagLevel::Error, DiagDomain::Rules, 102, Tryte5Trunk::NullSentinel,                                             // | || [O.4] R102_2    ||
);                                                                                                                   // | || [O.4] R102_E    ||
/**
 * `[E-RULE-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Rule schema tag parity drift.
 */                                                                                                                  // | || [O.4] DOC_R103  ||
pub const DIAG_RULE_SCHEMA_TAG_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] R103_1    ||
    DiagLevel::Error, DiagDomain::Rules, 103, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] R103_2    ||
);                                                                                                                   // | || [O.4] R103_E    ||
/**
 * `[E-RULE-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `rules::schema` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_R104  ||
pub const DIAG_RULE_SCHEMA_SELF_AUDIT: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] R104_1    ||
    DiagLevel::Error, DiagDomain::Rules, 104, Tryte5Trunk::Halt,                                                     // | || [O.4] R104_2    ||
);                                                                                                                   // | || [O.4] R104_E    ||
/**
 * `[E-RULE-0201 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Builtin ruler defaults drifted.
 */                                                                                                                  // | || [O.4] DOC_R201  ||
pub const DIAG_RULE_BUILTIN_RULER_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] R201_1    ||
    DiagLevel::Error, DiagDomain::Rules, 201, Tryte5Trunk::TrapBounds,                                               // | || [O.4] R201_2    ||
);                                                                                                                   // | || [O.4] R201_E    ||
/**
 * `[E-RULE-0202 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Builtin taxonomy drifted.
 */                                                                                                                  // | || [O.4] DOC_R202  ||
pub const DIAG_RULE_BUILTIN_TAXONOMY_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] R202_1    ||
    DiagLevel::Error, DiagDomain::Rules, 202, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] R202_2    ||
);                                                                                                                   // | || [O.4] R202_E    ||
/**
 * `[E-RULE-0203 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: Builtin rule list is empty.
 */                                                                                                                  // | || [O.4] DOC_R203  ||
pub const DIAG_RULE_BUILTIN_EMPTY_LIST: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] R203_1    ||
    DiagLevel::Error, DiagDomain::Rules, 203, Tryte5Trunk::NullSentinel,                                             // | || [O.4] R203_2    ||
);                                                                                                                   // | || [O.4] R203_E    ||
/**
 * `[E-RULE-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `rules::builtin` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_R204  ||
pub const DIAG_RULE_BUILTIN_SELF_AUDIT: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] R204_1    ||
    DiagLevel::Error, DiagDomain::Rules, 204, Tryte5Trunk::Halt,                                                     // | || [O.4] R204_2    ||
);                                                                                                                   // | || [O.4] R204_E    ||
/**
 * `[E-RULE-0301 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Rule TOML non-UTF8 input.
 */                                                                                                                  // | || [O.4] DOC_R301  ||
pub const DIAG_RULE_TOML_INVALID_UTF8: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] R301_1    ||
    DiagLevel::Error, DiagDomain::Rules, 301, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] R301_2    ||
);                                                                                                                   // | || [O.4] R301_E    ||
/**
 * `[E-RULE-0302 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Rule TOML malformed array.
 */                                                                                                                  // | || [O.4] DOC_R302  ||
pub const DIAG_RULE_TOML_MALFORMED_ARRAY: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] R302_1    ||
    DiagLevel::Error, DiagDomain::Rules, 302, Tryte5Trunk::TrapBounds,                                               // | || [O.4] R302_2    ||
);                                                                                                                   // | || [O.4] R302_E    ||
/**
 * `[E-RULE-0303 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Rule TOML invalid scalar value.
 */                                                                                                                  // | || [O.4] DOC_R303  ||
pub const DIAG_RULE_TOML_BAD_SCALAR: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] R303_1    ||
    DiagLevel::Error, DiagDomain::Rules, 303, Tryte5Trunk::Rollback,                                                 // | || [O.4] R303_2    ||
);                                                                                                                   // | || [O.4] R303_E    ||
/**
 * `[E-RULE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rule TOML unknown key or self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_R304  ||
pub const DIAG_RULE_TOML_UNKNOWN_KEY: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] R304_1    ||
    DiagLevel::Error, DiagDomain::Rules, 304, Tryte5Trunk::Halt,                                                     // | || [O.4] R304_2    ||
);                                                                                                                   // | || [O.4] R304_E    ||
/**
 * `[E-RULE-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Rule `.tablet` non-UTF8 input.
 */                                                                                                                  // | || [O.4] DOC_R401  ||
pub const DIAG_RULE_TABLET_INVALID_UTF8: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] R401_1    ||
    DiagLevel::Error, DiagDomain::Rules, 401, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] R401_2    ||
);                                                                                                                   // | || [O.4] R401_E    ||
/**
 * `[E-RULE-0402 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Rule `.tablet` broken pillar.
 */                                                                                                                  // | || [O.4] DOC_R402  ||
pub const DIAG_RULE_TABLET_BAD_PILLAR: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] R402_1    ||
    DiagLevel::Error, DiagDomain::Rules, 402, Tryte5Trunk::TrapBounds,                                               // | || [O.4] R402_2    ||
);                                                                                                                   // | || [O.4] R402_E    ||
/**
 * `[E-RULE-0403 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Rule `.tablet` invalid scalar.
 */                                                                                                                  // | || [O.4] DOC_R403  ||
pub const DIAG_RULE_TABLET_BAD_SCALAR: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] R403_1    ||
    DiagLevel::Error, DiagDomain::Rules, 403, Tryte5Trunk::Rollback,                                                 // | || [O.4] R403_2    ||
);                                                                                                                   // | || [O.4] R403_E    ||
/**
 * `[E-RULE-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `rules::tablet_loader` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_R404  ||
pub const DIAG_RULE_TABLET_SELF_AUDIT: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] R404_1    ||
    DiagLevel::Error, DiagDomain::Rules, 404, Tryte5Trunk::Halt,                                                     // | || [O.4] R404_2    ||
);                                                                                                                   // | || [O.4] R404_E    ||
/**
 * `[E-RULE-0501 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Track number outside `0..=7`.
 */                                                                                                                  // | || [O.4] DOC_R501  ||
pub const DIAG_RULE_TRACK_INVALID_NUM: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] R501_1    ||
    DiagLevel::Error, DiagDomain::Rules, 501, Tryte5Trunk::TrapBounds,                                               // | || [O.4] R501_2    ||
);                                                                                                                   // | || [O.4] R501_E    ||
/**
 * `[E-RULE-0502 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Track policy non-UTF8 text.
 */                                                                                                                  // | || [O.4] DOC_R502  ||
pub const DIAG_RULE_TRACK_INVALID_UTF8: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] R502_1    ||
    DiagLevel::Error, DiagDomain::Rules, 502, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] R502_2    ||
);                                                                                                                   // | || [O.4] R502_E    ||
/**
 * `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Malformed track policy layer line.
 */                                                                                                                  // | || [O.4] DOC_R503  ||
pub const DIAG_RULE_TRACK_MALFORMED_LAYER: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] R503_1    ||
    DiagLevel::Error, DiagDomain::Rules, 503, Tryte5Trunk::Rollback,                                                 // | || [O.4] R503_2    ||
);                                                                                                                   // | || [O.4] R503_E    ||
/**
 * `[E-RULE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `rules::track_policy` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_R504  ||
pub const DIAG_RULE_TRACK_POLICY_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] R504_1    ||
    DiagLevel::Error, DiagDomain::Rules, 504, Tryte5Trunk::Halt,                                                     // | || [O.4] R504_2    ||
);                                                                                                                   // | || [O.4] R504_E    ||
/**
 * `[E-RULE-0601 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing `.toml` or `.tablet` twin.
 */                                                                                                                  // | || [O.4] DOC_R601  ||
pub const DIAG_RULE_PARITY_IO_MISSING: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] R601_1    ||
    DiagLevel::Error, DiagDomain::Rules, 601, Tryte5Trunk::TrapBus,                                                  // | || [O.4] R601_2    ||
);                                                                                                                   // | || [O.4] R601_E    ||
/**
 * `[E-RULE-0602 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Rule twin parse failure.
 */                                                                                                                  // | || [O.4] DOC_R602  ||
pub const DIAG_RULE_PARITY_PARSE_FAIL: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] R602_1    ||
    DiagLevel::Error, DiagDomain::Rules, 602, Tryte5Trunk::Rollback,                                                 // | || [O.4] R602_2    ||
);                                                                                                                   // | || [O.4] R602_E    ||
/**
 * `[E-RULE-0603 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `.toml != .tablet` value drift.
 */                                                                                                                  // | || [O.4] DOC_R603  ||
pub const DIAG_RULE_PARITY_MISMATCH: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] R603_1    ||
    DiagLevel::Error, DiagDomain::Rules, 603, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] R603_2    ||
);                                                                                                                   // | || [O.4] R603_E    ||
/**
 * `[E-RULE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `rules::parity` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_R604  ||
pub const DIAG_RULE_PARITY_SELF_AUDIT: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] R604_1    ||
    DiagLevel::Error, DiagDomain::Rules, 604, Tryte5Trunk::Halt,                                                     // | || [O.4] R604_2    ||
);                                                                                                                   // | || [O.4] R604_E    ||
// || | - - [ Group O.4.2.f: Rung-5 Scripture & ALGO-02 Seal Presets (`E-SEAL-0101..0804`) ] - - - - - - - - - - - - -  | || [GRP] O.4.2.f   ||
/**
 * `[E-SEAL-0101 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Odd-length hex input string.
 */                                                                                                                  // | || [O.4] DOC_S101  ||
pub const DIAG_SEAL_CRYPTO_ODD_HEX: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] S101_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 101, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] S101_2    ||
);                                                                                                                   // | || [O.4] S101_E    ||
/**
 * `[E-SEAL-0102 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Invalid hex nibble character.
 */                                                                                                                  // | || [O.4] DOC_S102  ||
pub const DIAG_SEAL_CRYPTO_BAD_HEX: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] S102_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 102, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] S102_2    ||
);                                                                                                                   // | || [O.4] S102_E    ||
/**
 * `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Invalid V2 seal mode flag.
 */                                                                                                                  // | || [O.4] DOC_S103  ||
pub const DIAG_SEAL_CRYPTO_BAD_MODE: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] S103_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 103, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] S103_2    ||
);                                                                                                                   // | || [O.4] S103_E    ||
/**
 * `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed seal token grammar.
 */                                                                                                                  // | || [O.4] DOC_S104  ||
pub const DIAG_SEAL_CRYPTO_BAD_TOKEN: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] S104_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 104, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] S104_2    ||
);                                                                                                                   // | || [O.4] S104_E    ||
/**
 * `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `scripture::crypto` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_S105  ||
pub const DIAG_SEAL_CRYPTO_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] S105_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 105, Tryte5Trunk::Halt,                                                 // | || [O.4] S105_2    ||
);                                                                                                                   // | || [O.4] S105_E    ||
/**
 * `[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unrecognized Bible book name.
 */                                                                                                                  // | || [O.4] DOC_S201  ||
pub const DIAG_SEAL_CANON_UNKNOWN_BOOK: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] S201_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 201, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] S201_2    ||
);                                                                                                                   // | || [O.4] S201_E    ||
/**
 * `[E-SEAL-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Chapter index out of book range.
 */                                                                                                                  // | || [O.4] DOC_S202  ||
pub const DIAG_SEAL_CANON_BAD_CHAPTER: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] S202_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 202, Tryte5Trunk::TrapBounds,                                           // | || [O.4] S202_2    ||
);                                                                                                                   // | || [O.4] S202_E    ||
/**
 * `[E-SEAL-0203 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Zero verse index rejected.
 */                                                                                                                  // | || [O.4] DOC_S203  ||
pub const DIAG_SEAL_CANON_ZERO_VERSE: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] S203_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 203, Tryte5Trunk::TrapBounds,                                           // | || [O.4] S203_2    ||
);                                                                                                                   // | || [O.4] S203_E    ||
/**
 * `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `scripture::canon` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_S204  ||
pub const DIAG_SEAL_CANON_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] S204_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 204, Tryte5Trunk::Halt,                                                 // | || [O.4] S204_2    ||
);                                                                                                                   // | || [O.4] S204_E    ||
/**
 * `[E-SEAL-0301 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Tryte5 cube slot out of bounds.
 */                                                                                                                  // | || [O.4] DOC_S301  ||
pub const DIAG_SEAL_CUBE_SLOT_BOUNDS: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] S301_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 301, Tryte5Trunk::TrapBounds,                                           // | || [O.4] S301_2    ||
);                                                                                                                   // | || [O.4] S301_E    ||
/**
 * `[E-SEAL-0302 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Invalid Tryte5 cube label.
 */                                                                                                                  // | || [O.4] DOC_S302  ||
pub const DIAG_SEAL_CUBE_BAD_LABEL: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] S302_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 302, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] S302_2    ||
);                                                                                                                   // | || [O.4] S302_E    ||
/**
 * `[E-SEAL-0303 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing/invalid cube JSON key.
 */                                                                                                                  // | || [O.4] DOC_S303  ||
pub const DIAG_SEAL_CUBE_JSON_KEY: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] S303_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 303, Tryte5Trunk::TrapBus,                                              // | || [O.4] S303_2    ||
);                                                                                                                   // | || [O.4] S303_E    ||
/**
 * `[E-SEAL-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `scripture::cube` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_S304  ||
pub const DIAG_SEAL_CUBE_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] S304_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 304, Tryte5Trunk::Halt,                                                 // | || [O.4] S304_2    ||
);                                                                                                                   // | || [O.4] S304_E    ||
/**
 * `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Invalid verse reference string.
 */                                                                                                                  // | || [O.4] DOC_S401  ||
pub const DIAG_SEAL_STORE_BAD_REF: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] S401_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 401, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] S401_2    ||
);                                                                                                                   // | || [O.4] S401_E    ||
/**
 * `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Track 3 verse file missing on disk.
 */                                                                                                                  // | || [O.4] DOC_S402  ||
pub const DIAG_SEAL_STORE_MISSING_VERSE: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] S402_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 402, Tryte5Trunk::TrapBus,                                              // | || [O.4] S402_2    ||
);                                                                                                                   // | || [O.4] S402_E    ||
/**
 * `[E-SEAL-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: KJV/WEB same-verse clash.
 */                                                                                                                  // | || [O.4] DOC_S403  ||
pub const DIAG_SEAL_STORE_SAME_WITNESS: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] S403_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 403, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] S403_2    ||
);                                                                                                                   // | || [O.4] S403_E    ||
/**
 * `[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Invalid Scripture plane label.
 */                                                                                                                  // | || [O.4] DOC_S404  ||
pub const DIAG_SEAL_STORE_BAD_PLANE: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] S404_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 404, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] S404_2    ||
);                                                                                                                   // | || [O.4] S404_E    ||
/**
 * `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Verse ordinal outside canon range.
 */                                                                                                                  // | || [O.4] DOC_S405  ||
pub const DIAG_SEAL_STORE_OUT_OF_CANON: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] S405_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 405, Tryte5Trunk::TrapBounds,                                           // | || [O.4] S405_2    ||
);                                                                                                                   // | || [O.4] S405_E    ||
/**
 * `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `scripture::store` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_S406  ||
pub const DIAG_SEAL_STORE_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] S406_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 406, Tryte5Trunk::Halt,                                                 // | || [O.4] S406_2    ||
);                                                                                                                   // | || [O.4] S406_E    ||
/**
 * `[E-SEAL-0501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Ledger TOML non-UTF8 input.
 */                                                                                                                  // | || [O.4] DOC_S501  ||
pub const DIAG_SEAL_LTOML_UTF8: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] S501_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 501, Tryte5Trunk::Rollback,                                             // | || [O.4] S501_2    ||
);                                                                                                                   // | || [O.4] S501_E    ||
/**
 * `[E-SEAL-0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Ledger TOML syntax drift.
 */                                                                                                                  // | || [O.4] DOC_S502  ||
pub const DIAG_SEAL_LTOML_SYNTAX: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] S502_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 502, Tryte5Trunk::Rollback,                                             // | || [O.4] S502_2    ||
);                                                                                                                   // | || [O.4] S502_E    ||
/**
 * `[W-SEAL-0503 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Ledger TOML contains zero seal rows.
 */                                                                                                                  // | || [O.4] DOC_S503  ||
pub const DIAG_SEAL_LTOML_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] S503_1    ||
    DiagLevel::Warn, DiagDomain::Scripture, 503, Tryte5Trunk::Await,                                                 // | || [O.4] S503_2    ||
);                                                                                                                   // | || [O.4] S503_E    ||
/**
 * `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `scripture::ledger_toml` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_S504  ||
pub const DIAG_SEAL_LTOML_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] S504_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 504, Tryte5Trunk::Halt,                                                 // | || [O.4] S504_2    ||
);                                                                                                                   // | || [O.4] S504_E    ||
/**
 * `[E-SEAL-0511 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Ledger duplicate witness verse.
 */                                                                                                                  // | || [O.4] DOC_S511  ||
pub const DIAG_SEAL_LEDGER_SAME_WITNESS: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] S511_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 511, Tryte5Trunk::Rollback,                                             // | || [O.4] S511_2    ||
);                                                                                                                   // | || [O.4] S511_E    ||
/**
 * `[E-SEAL-0512 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Ledger barred Tryte5 slot claim.
 */                                                                                                                  // | || [O.4] DOC_S512  ||
pub const DIAG_SEAL_LEDGER_BARRED_SLOT: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] S512_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 512, Tryte5Trunk::Rollback,                                             // | || [O.4] S512_2    ||
);                                                                                                                   // | || [O.4] S512_E    ||
/**
 * `[E-SEAL-0513 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Ledger witness role collision.
 */                                                                                                                  // | || [O.4] DOC_S513  ||
pub const DIAG_SEAL_LEDGER_ROLE_CLASH: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] S513_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 513, Tryte5Trunk::Rollback,                                             // | || [O.4] S513_2    ||
);                                                                                                                   // | || [O.4] S513_E    ||
/**
 * `[E-SEAL-0514 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Ledger duplicate witness triad.
 */                                                                                                                  // | || [O.4] DOC_S514  ||
pub const DIAG_SEAL_LEDGER_DUP_TRIAD: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] S514_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 514, Tryte5Trunk::Rollback,                                             // | || [O.4] S514_2    ||
);                                                                                                                   // | || [O.4] S514_E    ||
/**
 * `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Ledger SHA-256 chain link drift.
 */                                                                                                                  // | || [O.4] DOC_S515  ||
pub const DIAG_SEAL_LEDGER_CHAIN_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] S515_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 515, Tryte5Trunk::Rollback,                                             // | || [O.4] S515_2    ||
);                                                                                                                   // | || [O.4] S515_E    ||
/**
 * `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `scripture::ledger` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_S516  ||
pub const DIAG_SEAL_LEDGER_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] S516_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 516, Tryte5Trunk::Halt,                                                 // | || [O.4] S516_2    ||
);                                                                                                                   // | || [O.4] S516_E    ||
/**
 * `[E-SEAL-0601 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Empty Scripture study query string.
 */                                                                                                                  // | || [O.4] DOC_S601  ||
pub const DIAG_SEAL_STUDY_EMPTY_QUERY: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] S601_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 601, Tryte5Trunk::Rollback,                                             // | || [O.4] S601_2    ||
);                                                                                                                   // | || [O.4] S601_E    ||
/**
 * `[E-SEAL-0602 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Invalid study testament/book filter.
 */                                                                                                                  // | || [O.4] DOC_S602  ||
pub const DIAG_SEAL_STUDY_BAD_FILTER: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] S602_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 602, Tryte5Trunk::Rollback,                                             // | || [O.4] S602_2    ||
);                                                                                                                   // | || [O.4] S602_E    ||
/**
 * `[W-SEAL-0603 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Track 3 Scripture store absent on host.
 */                                                                                                                  // | || [O.4] DOC_S603  ||
pub const DIAG_SEAL_STUDY_MISSING_STORE: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] S603_1    ||
    DiagLevel::Warn, DiagDomain::Scripture, 603, Tryte5Trunk::Await,                                                 // | || [O.4] S603_2    ||
);                                                                                                                   // | || [O.4] S603_E    ||
/**
 * `[E-SEAL-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `scripture::study` self-audit tripwire.
 */                                                                                                                  // | || [O.4] DOC_S604  ||
pub const DIAG_SEAL_STUDY_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] S604_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 604, Tryte5Trunk::Halt,                                                 // | || [O.4] S604_2    ||
);                                                                                                                   // | || [O.4] S604_E    ||
/**
 * `[I-SEAL-0605 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Word-First `SELAH_DEFER` humility pause.
 */                                                                                                                  // | || [O.4] DOC_S605  ||
pub const DIAG_SEAL_STUDY_SELAH_DEFER: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] S605_1    ||
    DiagLevel::Info, DiagDomain::Scripture, 605, Tryte5Trunk::Await,                                                 // | || [O.4] S605_2    ||
);                                                                                                                   // | || [O.4] S605_E    ||
/**
 * `[I-SEAL-0606 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Word-First Scripture study grounded.
 */                                                                                                                  // | || [O.4] DOC_S606  ||
pub const DIAG_SEAL_STUDY_GROUNDED: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] S606_1    ||
    DiagLevel::Info, DiagDomain::Scripture, 606, Tryte5Trunk::Proceed,                                               // | || [O.4] S606_2    ||
);                                                                                                                   // | || [O.4] S606_E    ||
/**
 * `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Alias of [`DIAG_BUILD_MODA_PROCEED`].
 */                                                                                                                  // | || [O.4] DOC_SM_A  ||
pub const DIAG_SEAL_SEAM_MODE_A: OmniDiagCode = DIAG_BUILD_MODA_PROCEED;                                             // | || [O.4] SM_A_DEF  ||
/**
 * `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Alias of [`DIAG_BUILD_MODB_AWAIT`].
 */                                                                                                                  // | || [O.4] DOC_SM_B  ||
pub const DIAG_SEAL_SEAM_MODE_B: OmniDiagCode = DIAG_BUILD_MODB_AWAIT;                                               // | || [O.4] SM_B_DEF  ||
/**
 * `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B build: local cipher unavailable.
 */                                                                                                                  // | || [O.4] DOC_S701  ||
pub const DIAG_SEAL_SEAM_UNAVAILABLE: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] S701_1    ||
    DiagLevel::Warn, DiagDomain::Scripture, 701, Tryte5Trunk::Await,                                                 // | || [O.4] S701_2    ||
);                                                                                                                   // | || [O.4] S701_E    ||
/**
 * `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Mode A/B cipher seam token drift.
 */                                                                                                                  // | || [O.4] DOC_S702  ||
pub const DIAG_SEAL_SEAM_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] S702_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 702, Tryte5Trunk::Rollback,                                             // | || [O.4] S702_2    ||
);                                                                                                                   // | || [O.4] S702_E    ||
/**
 * `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `scripture::cipher_seam` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_S703  ||
pub const DIAG_SEAL_SEAM_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] S703_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 703, Tryte5Trunk::Halt,                                                 // | || [O.4] S703_2    ||
);                                                                                                                   // | || [O.4] S703_E    ||
/**
 * `[E-SEAL-0751 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Cipher verse ordinal out of range.
 */                                                                                                                  // | || [O.4] DOC_S751  ||
pub const DIAG_SEAL_CIPHER_BAD_ORDINAL: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] S751_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 751, Tryte5Trunk::TrapBounds,                                           // | || [O.4] S751_2    ||
);                                                                                                                   // | || [O.4] S751_E    ||
/**
 * `[E-SEAL-0752 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Cipher barred Tryte5 slot.
 */                                                                                                                  // | || [O.4] DOC_S752  ||
pub const DIAG_SEAL_CIPHER_BARRED_SLOT: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] S752_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 752, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] S752_2    ||
);                                                                                                                   // | || [O.4] S752_E    ||
/**
 * `[E-SEAL-0753 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Cipher HMAC-96 tag mismatch.
 */                                                                                                                  // | || [O.4] DOC_S753  ||
pub const DIAG_SEAL_CIPHER_MAC_FAIL: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] S753_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 753, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] S753_2    ||
);                                                                                                                   // | || [O.4] S753_E    ||
/**
 * `[E-SEAL-0754 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Cipher capsule decode drift.
 */                                                                                                                  // | || [O.4] DOC_S754  ||
pub const DIAG_SEAL_CIPHER_CAPSULE_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] S754_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 754, Tryte5Trunk::Rollback,                                             // | || [O.4] S754_2    ||
);                                                                                                                   // | || [O.4] S754_E    ||
/**
 * `[E-SEAL-0755 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Local `scripture::cipher` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_S755  ||
pub const DIAG_SEAL_CIPHER_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] S755_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 755, Tryte5Trunk::Halt,                                                 // | || [O.4] S755_2    ||
);                                                                                                                   // | || [O.4] S755_E    ||
/**
 * `[E-SEAL-0801 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-5 `scripture/` hub halt or zero mask.
 */                                                                                                                  // | || [O.4] DOC_S801  ||
pub const DIAG_SCRIPTURE_HUB_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] S801_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 801, Tryte5Trunk::Halt,                                                 // | || [O.4] S801_2    ||
);                                                                                                                   // | || [O.4] S801_E    ||
/**
 * `[E-SEAL-0802 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero active Rung-5 scripture leaves.
 */                                                                                                                  // | || [O.4] DOC_S802  ||
pub const DIAG_SCRIPTURE_HUB_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] S802_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 802, Tryte5Trunk::Rollback,                                             // | || [O.4] S802_2    ||
);                                                                                                                   // | || [O.4] S802_E    ||
/**
 * `[W-SEAL-0803 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial Rung-5 scripture rollup (`<0xFF`).
 */                                                                                                                  // | || [O.4] DOC_S803  ||
pub const DIAG_SCRIPTURE_HUB_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] S803_1    ||
    DiagLevel::Warn, DiagDomain::Scripture, 803, Tryte5Trunk::Await,                                                 // | || [O.4] S803_2    ||
);                                                                                                                   // | || [O.4] S803_E    ||
/**
 * `[E-SEAL-0804 | Tryte5 251/0xFB TrapParityCrc | NULL:HALT]`: Scripture hub submodule drift.
 */                                                                                                                  // | || [O.4] DOC_S804  ||
pub const DIAG_SCRIPTURE_HUB_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] S804_1    ||
    DiagLevel::Error, DiagDomain::Scripture, 804, Tryte5Trunk::TrapParityCrc,                                        // | || [O.4] S804_2    ||
);                                                                                                                   // | || [O.4] S804_E    ||
// || | - - [ Group O.4.2.g: Authoritative 166-Entry Rung 0..6 Distinct Diagnostic Registry ] - - - - - - - - - - - -   | || [GRP] O.4.2.g   ||
/**
 * Authoritative table of all `166` distinct `(DiagDomain, subcode)` presets across Rungs `0..6`.
 *
 * Covers `build.rs`, `error/`, `common/`, `core.rs`, `rules/`, `scripture/`, and
 * `auditors/framework/`, excluding Mode A/B aliases [`DIAG_SEAL_SEAM_MODE_A`] and
 * [`DIAG_SEAL_SEAM_MODE_B`].
 *
 * # Value & Invariants
 * - Exact length `166` (`[OmniDiagCode; 166]`); every element is verified valid (`is_valid()`),
 *   non-`TrapReserved` (`!= 254`), and pairwise unique on `(domain, subcode)` inside Block 4
 *   [`codes_self_audit`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: invalid entry or `(domain, subcode)`
 *   collision detected by [`codes_self_audit`].
 */                                                                                                                  // | || [O.4] DOC_ALL   ||
pub const ALL_RUNG0_TO_6_DIAG_CODES: [OmniDiagCode; 166] = [                                                         // | || [O.4] ALL_00    ||
    DIAG_BUILD_MODA_PROCEED, DIAG_BUILD_MODB_AWAIT, DIAG_BUILD_BAD_SUFFIX, DIAG_BUILD_DIR_COLLIDE,                   // | || [O.4] ALL_01    ||
    DIAG_BUILD_PATH_TRAVERSAL, DIAG_BUILD_PREFLIGHT_HALT, DIAG_ERROR_HUB_HALT,                                       // | || [O.4] ALL_02    ||
    DIAG_ERROR_HUB_EMPTY, DIAG_ERROR_HUB_PARTIAL, DIAG_ERROR_HUB_REGISTRY, DIAG_CORE_BAD_TRYTE5,                     // | || [O.4] ALL_03    ||
    DIAG_CORE_ZERO_SUBCODE, DIAG_CORE_SELF_AUDIT, DIAG_DAR_BAD_BLOCK, DIAG_DAR_BAD_ZZONE,                            // | || [O.4] ALL_04    ||
    DIAG_DAR_EMPTY_HINT, DIAG_DAR_SELF_AUDIT, DIAG_LOG_EMPTY_TARGET, DIAG_LOG_EMPTY_MSG,                             // | || [O.4] ALL_05    ||
    DIAG_LOG_CODE_MISMATCH, DIAG_LOG_SELF_AUDIT, DIAG_COMMON_HUB_HALT, DIAG_COMMON_HUB_EMPTY,                        // | || [O.4] ALL_06    ||
    DIAG_COMMON_HUB_PARTIAL, DIAG_COMMON_HUB_REGISTRY, DIAG_ASCII_NON_ASCII, DIAG_ASCII_CRLF,                        // | || [O.4] ALL_07    ||
    DIAG_ASCII_BANNER_OVER, DIAG_ASCII_SELF_AUDIT, DIAG_PATHS_TRAVERSAL, DIAG_PATHS_EMPTY,                           // | || [O.4] ALL_08    ||
    DIAG_PATHS_DEPTH_OVER, DIAG_PATHS_SELF_AUDIT, DIAG_LEX_UNCLOSED_BLOCK, DIAG_LEX_DEPTH_OVERFLOW,                  // | || [O.4] ALL_09    ||
    DIAG_LEX_MALFORMED_FENCE, DIAG_LEX_SELF_AUDIT, DIAG_VAULT_HULL_OVERFLOW, DIAG_VAULT_GUTTER_CUT,                  // | || [O.4] ALL_10    ||
    DIAG_VAULT_BAD_PILLAR, DIAG_VAULT_SELF_AUDIT, DIAG_CONTRACT_BAD_CLASS, DIAG_CONTRACT_BAD_KV,                     // | || [O.4] ALL_11    ||
    DIAG_CONTRACT_BAD_HIERARCHY, DIAG_CONTRACT_SELF_AUDIT, DIAG_CORE_NON_ASCII,                                      // | || [O.4] ALL_12    ||
    DIAG_CORE_CRLF_LINE_ENDING, DIAG_CORE_INVALID_UTF8, DIAG_CORE_FIVE_BLOCK_ORDER,                                  // | || [O.4] ALL_13    ||
    DIAG_CORE_BANNER_OVERFLOW, DIAG_CORE_ZONE3_REFACTOR, DIAG_CORE_ZONE4_GUTTER_CUT,                                 // | || [O.4] ALL_14    ||
    DIAG_CORE_LINE_OVER_MAX, DIAG_CORE_SELF_AUDIT_HALT, DIAG_CORE_BAD_SCOPE, DIAG_RULES_HUB_HALT,                    // | || [O.4] ALL_15    ||
    DIAG_RULES_HUB_EMPTY, DIAG_RULES_HUB_PARTIAL, DIAG_RULES_HUB_REGISTRY,                                           // | || [O.4] ALL_16    ||
    DIAG_RULE_SCHEMA_BAD_RULER, DIAG_RULE_SCHEMA_EMPTY_VERDICT, DIAG_RULE_SCHEMA_TAG_DRIFT,                          // | || [O.4] ALL_17    ||
    DIAG_RULE_SCHEMA_SELF_AUDIT, DIAG_RULE_BUILTIN_RULER_DRIFT, DIAG_RULE_BUILTIN_TAXONOMY_DRIFT,                    // | || [O.4] ALL_18    ||
    DIAG_RULE_BUILTIN_EMPTY_LIST, DIAG_RULE_BUILTIN_SELF_AUDIT, DIAG_RULE_TOML_INVALID_UTF8,                         // | || [O.4] ALL_19    ||
    DIAG_RULE_TOML_MALFORMED_ARRAY, DIAG_RULE_TOML_BAD_SCALAR, DIAG_RULE_TOML_UNKNOWN_KEY,                           // | || [O.4] ALL_20    ||
    DIAG_RULE_TABLET_INVALID_UTF8, DIAG_RULE_TABLET_BAD_PILLAR, DIAG_RULE_TABLET_BAD_SCALAR,                         // | || [O.4] ALL_21    ||
    DIAG_RULE_TABLET_SELF_AUDIT, DIAG_RULE_TRACK_INVALID_NUM, DIAG_RULE_TRACK_INVALID_UTF8,                          // | || [O.4] ALL_22    ||
    DIAG_RULE_TRACK_MALFORMED_LAYER, DIAG_RULE_TRACK_POLICY_HALT, DIAG_RULE_PARITY_IO_MISSING,                       // | || [O.4] ALL_23    ||
    DIAG_RULE_PARITY_PARSE_FAIL, DIAG_RULE_PARITY_MISMATCH, DIAG_RULE_PARITY_SELF_AUDIT,                             // | || [O.4] ALL_24    ||
    DIAG_SEAL_CRYPTO_ODD_HEX, DIAG_SEAL_CRYPTO_BAD_HEX, DIAG_SEAL_CRYPTO_BAD_MODE,                                   // | || [O.4] ALL_25    ||
    DIAG_SEAL_CRYPTO_BAD_TOKEN, DIAG_SEAL_CRYPTO_HALT, DIAG_SEAL_CANON_UNKNOWN_BOOK,                                 // | || [O.4] ALL_26    ||
    DIAG_SEAL_CANON_BAD_CHAPTER, DIAG_SEAL_CANON_ZERO_VERSE, DIAG_SEAL_CANON_HALT,                                   // | || [O.4] ALL_27    ||
    DIAG_SEAL_CUBE_SLOT_BOUNDS, DIAG_SEAL_CUBE_BAD_LABEL, DIAG_SEAL_CUBE_JSON_KEY,                                   // | || [O.4] ALL_28    ||
    DIAG_SEAL_CUBE_HALT, DIAG_SEAL_STORE_BAD_REF, DIAG_SEAL_STORE_MISSING_VERSE,                                     // | || [O.4] ALL_29    ||
    DIAG_SEAL_STORE_SAME_WITNESS, DIAG_SEAL_STORE_BAD_PLANE, DIAG_SEAL_STORE_OUT_OF_CANON,                           // | || [O.4] ALL_30    ||
    DIAG_SEAL_STORE_HALT, DIAG_SEAL_LTOML_UTF8, DIAG_SEAL_LTOML_SYNTAX, DIAG_SEAL_LTOML_EMPTY,                       // | || [O.4] ALL_31    ||
    DIAG_SEAL_LTOML_HALT, DIAG_SEAL_LEDGER_SAME_WITNESS, DIAG_SEAL_LEDGER_BARRED_SLOT,                               // | || [O.4] ALL_32    ||
    DIAG_SEAL_LEDGER_ROLE_CLASH, DIAG_SEAL_LEDGER_DUP_TRIAD, DIAG_SEAL_LEDGER_CHAIN_DRIFT,                           // | || [O.4] ALL_33    ||
    DIAG_SEAL_LEDGER_HALT, DIAG_SEAL_STUDY_EMPTY_QUERY, DIAG_SEAL_STUDY_BAD_FILTER,                                  // | || [O.4] ALL_34    ||
    DIAG_SEAL_STUDY_MISSING_STORE, DIAG_SEAL_STUDY_HALT, DIAG_SEAL_STUDY_SELAH_DEFER,                                // | || [O.4] ALL_35    ||
    DIAG_SEAL_STUDY_GROUNDED, DIAG_SEAL_SEAM_UNAVAILABLE, DIAG_SEAL_SEAM_DRIFT, DIAG_SEAL_SEAM_HALT,                 // | || [O.4] ALL_36    ||
    DIAG_SEAL_CIPHER_BAD_ORDINAL, DIAG_SEAL_CIPHER_BARRED_SLOT, DIAG_SEAL_CIPHER_MAC_FAIL,                           // | || [O.4] ALL_37    ||
    DIAG_SEAL_CIPHER_CAPSULE_DRIFT, DIAG_SEAL_CIPHER_HALT, DIAG_SCRIPTURE_HUB_HALT,                                  // | || [O.4] ALL_38    ||
    DIAG_SCRIPTURE_HUB_EMPTY, DIAG_SCRIPTURE_HUB_PARTIAL, DIAG_SCRIPTURE_HUB_REGISTRY,                               // | || [O.4] ALL_39    ||
    DIAG_META_BANNER_MISSING, DIAG_META_GEOMETRY_DRIFT, DIAG_META_EMPTY_TAG,                                         // | || [O.4] ALL_40    ||
    DIAG_META_WX_VIOLATION, DIAG_META_MISALIGNED, DIAG_META_MINIMAL_NOTICE,                                          // | || [O.4] ALL_41    ||
    DIAG_META_OUTDATED_NOTICE, DIAG_META_SELF_AUDIT_HALT, DIAG_OPEN_BANNER_MISSING,                                  // | || [O.4] ALL_42    ||
    DIAG_OPEN_GEOMETRY_DRIFT, DIAG_OPEN_POSTURE_DRIFT, DIAG_OPEN_CLASS_CONFLICT,                                     // | || [O.4] ALL_43    ||
    DIAG_OPEN_INCOMPLETE_HULL, DIAG_OPEN_SELF_AUDIT_HALT, DIAG_BODY_BANNER_MISSING,                                  // | || [O.4] ALL_44    ||
    DIAG_BODY_GEOMETRY_DRIFT, DIAG_BODY_CONTRACT_DRIFT, DIAG_BODY_TEST_LEAK,                                         // | || [O.4] ALL_45    ||
    DIAG_BODY_CLASS_CONFLICT, DIAG_BODY_SELF_AUDIT_HALT, DIAG_AUDT_BANNER_MISSING,                                   // | || [O.4] ALL_46    ||
    DIAG_AUDT_GEOMETRY_DRIFT, DIAG_AUDT_CONTRACT_DRIFT, DIAG_AUDT_DESTRUCTIVE_LEAK,                                  // | || [O.4] ALL_47    ||
    DIAG_AUDT_CLASS_CONFLICT, DIAG_AUDT_SELF_AUDIT_HALT, DIAG_CLOS_BANNER_MISSING,                                   // | || [O.4] ALL_48    ||
    DIAG_CLOS_GEOMETRY_DRIFT, DIAG_CLOS_CONTRACT_DRIFT, DIAG_CLOS_LEAK_OR_COMMIT,                                    // | || [O.4] ALL_49    ||
    DIAG_CLOS_CLASS_CONFLICT, DIAG_CLOS_SELF_AUDIT_HALT, DIAG_FRWK_HUB_HALT, DIAG_FRWK_HUB_EMPTY,                    // | || [O.4] ALL_50    ||
    DIAG_FRWK_HUB_PARTIAL, DIAG_FRWK_HUB_REGISTRY,                                                                   // | || [O.4] ALL_51    ||
];                                                                                                                 // ==| || [O.4] ALL_END   ||
// || | - - [ Group O.4.2.h: Wing-7B Traditional Language Presets (`E/W-LANG-0101..1204`) ] - - - - - - - - - - - - -   | || [GRP] O.4.2.h   ||
/**
 * `[E-LANG-0101 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: C/C++ missing header guard or extern.
 */                                                                                                                  // | || [O.4] DOC_L0101 ||
pub const DIAG_LANG_C_HEADER_GUARD: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] L0101_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 101, Tryte5Trunk::Rollback,                                       // | || [O.4] L0101_2   ||
);                                                                                                                   // | || [O.4] L0101_E   ||
/**
 * `[E-LANG-0102 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: C/C++ forbidden construct/heap.
 */                                                                                                                  // | || [O.4] DOC_L0102 ||
pub const DIAG_LANG_C_FORBIDDEN_CONSTRUCT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] L0102_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 102, Tryte5Trunk::TrapParityCrc,                                  // | || [O.4] L0102_2   ||
);                                                                                                                   // | || [O.4] L0102_E   ||
/**
 * `[W-LANG-0103 | Tryte5 245/0xF5 Await | 0:AWAIT]`: C/C++ missing or drifted Doxygen block.
 */                                                                                                                  // | || [O.4] DOC_L0103 ||
pub const DIAG_LANG_C_DOCSTRING_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] L0103_1   ||
    DiagLevel::Warn, DiagDomain::TraditionalLang, 103, Tryte5Trunk::Await,                                           // | || [O.4] L0103_2   ||
);                                                                                                                   // | || [O.4] L0103_E   ||
/**
 * `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::c` capsule self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L0104 ||
pub const DIAG_LANG_C_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] L0104_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 104, Tryte5Trunk::Halt,                                           // | || [O.4] L0104_2   ||
);                                                                                                                   // | || [O.4] L0104_E   ||
/**
 * `[E-LANG-0201 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Rust unsafe, std, or heap fault.
 */                                                                                                                  // | || [O.4] DOC_L0201 ||
pub const DIAG_LANG_RUST_UNSAFE_OR_DEP: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] L0201_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 201, Tryte5Trunk::TrapParityCrc,                                  // | || [O.4] L0201_2   ||
);                                                                                                                   // | || [O.4] L0201_E   ||
/**
 * `[E-LANG-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Rust geometry, class, or leak err.
 */                                                                                                                  // | || [O.4] DOC_L0202 ||
pub const DIAG_LANG_RUST_GEOMETRY_OR_LEAK: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] L0202_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 202, Tryte5Trunk::TrapBounds,                                     // | || [O.4] L0202_2   ||
);                                                                                                                   // | || [O.4] L0202_E   ||
/**
 * `[W-LANG-0203 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Rust module missing baseline docstrings.
 */                                                                                                                  // | || [O.4] DOC_L0203 ||
pub const DIAG_LANG_RUST_DOCSTRING_WARN: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] L0203_1   ||
    DiagLevel::Warn, DiagDomain::TraditionalLang, 203, Tryte5Trunk::Await,                                           // | || [O.4] L0203_2   ||
);                                                                                                                   // | || [O.4] L0203_E   ||
/**
 * `[E-LANG-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::rust` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L0204 ||
pub const DIAG_LANG_RUST_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] L0204_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 204, Tryte5Trunk::Halt,                                           // | || [O.4] L0204_2   ||
);                                                                                                                   // | || [O.4] L0204_E   ||
/**
 * `[E-LANG-0301 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Go CGO or external dep fault.
 */                                                                                                                  // | || [O.4] DOC_L0301 ||
pub const DIAG_LANG_GO_CGO_OR_EXT_DEP: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] L0301_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 301, Tryte5Trunk::TrapParityCrc,                                  // | || [O.4] L0301_2   ||
);                                                                                                                   // | || [O.4] L0301_E   ||
/**
 * `[E-LANG-0302 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Go package, go.mod, or block leak.
 */                                                                                                                  // | || [O.4] DOC_L0302 ||
pub const DIAG_LANG_GO_PACKAGE_OR_LEAK: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] L0302_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 302, Tryte5Trunk::Rollback,                                       // | || [O.4] L0302_2   ||
);                                                                                                                   // | || [O.4] L0302_E   ||
/**
 * `[W-LANG-0303 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Go package missing baseline GoDoc comments.
 */                                                                                                                  // | || [O.4] DOC_L0303 ||
pub const DIAG_LANG_GO_DOCSTRING_WARN: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] L0303_1   ||
    DiagLevel::Warn, DiagDomain::TraditionalLang, 303, Tryte5Trunk::Await,                                           // | || [O.4] L0303_2   ||
);                                                                                                                   // | || [O.4] L0303_E   ||
/**
 * `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::go` capsule self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L0304 ||
pub const DIAG_LANG_GO_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] L0304_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 304, Tryte5Trunk::Halt,                                           // | || [O.4] L0304_2   ||
);                                                                                                                   // | || [O.4] L0304_E   ||
/**
 * `[E-LANG-0401 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: TOML syntax, header, or key error.
 */                                                                                                                  // | || [O.4] DOC_L0401 ||
pub const DIAG_LANG_TOML_SYNTAX_OR_KEY: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] L0401_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 401, Tryte5Trunk::Rollback,                                       // | || [O.4] L0401_2   ||
);                                                                                                                   // | || [O.4] L0401_E   ||
/**
 * `[E-LANG-0402 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Cargo.toml or policy violation.
 */                                                                                                                  // | || [O.4] DOC_L0402 ||
pub const DIAG_LANG_TOML_CARGO_POLICY: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] L0402_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 402, Tryte5Trunk::TrapParityCrc,                                  // | || [O.4] L0402_2   ||
);                                                                                                                   // | || [O.4] L0402_E   ||
/**
 * `[E-LANG-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: TOML dotted subclass mismatch.
 */                                                                                                                  // | || [O.4] DOC_L0403 ||
pub const DIAG_LANG_TOML_CLASS_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] L0403_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 403, Tryte5Trunk::TrapParityCrc,                                  // | || [O.4] L0403_2   ||
);                                                                                                                   // | || [O.4] L0403_E   ||
/**
 * `[E-LANG-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::toml` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L0404 ||
pub const DIAG_LANG_TOML_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] L0404_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 404, Tryte5Trunk::Halt,                                           // | || [O.4] L0404_2   ||
);                                                                                                                   // | || [O.4] L0404_E   ||
/**
 * `[E-LANG-0501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: CMake floor, guard, or class fault.
 */                                                                                                                  // | || [O.4] DOC_L0501 ||
pub const DIAG_LANG_CMAKE_FLOOR_OR_GUARD: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] L0501_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 501, Tryte5Trunk::Rollback,                                       // | || [O.4] L0501_2   ||
);                                                                                                                   // | || [O.4] L0501_E   ||
/**
 * `[E-LANG-0502 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: CMake registry parity drift.
 */                                                                                                                  // | || [O.4] DOC_L0502 ||
pub const DIAG_LANG_CMAKE_REGISTRY_PARITY: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] L0502_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 502, Tryte5Trunk::TrapParityCrc,                                  // | || [O.4] L0502_2   ||
);                                                                                                                   // | || [O.4] L0502_E   ||
/**
 * `[E-LANG-0503 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: CMake forbidden command/glob.
 */                                                                                                                  // | || [O.4] DOC_L0503 ||
pub const DIAG_LANG_CMAKE_FORBIDDEN_CALL: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] L0503_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 503, Tryte5Trunk::TrapParityCrc,                                  // | || [O.4] L0503_2   ||
);                                                                                                                   // | || [O.4] L0503_E   ||
/**
 * `[E-LANG-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::cmake` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L0504 ||
pub const DIAG_LANG_CMAKE_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] L0504_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 504, Tryte5Trunk::Halt,                                           // | || [O.4] L0504_2   ||
);                                                                                                                   // | || [O.4] L0504_E   ||
/**
 * `[E-LANG-0601 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Makefile recipe prefix or tab err.
 */                                                                                                                  // | || [O.4] DOC_L0601 ||
pub const DIAG_LANG_MAKE_RECIPE_OR_TAB: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] L0601_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 601, Tryte5Trunk::Rollback,                                       // | || [O.4] L0601_2   ||
);                                                                                                                   // | || [O.4] L0601_E   ||
/**
 * `[E-LANG-0602 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Makefile hub/forwarder drift.
 */                                                                                                                  // | || [O.4] DOC_L0602 ||
pub const DIAG_LANG_MAKE_CLASS_OR_FORWARD: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] L0602_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 602, Tryte5Trunk::TrapParityCrc,                                  // | || [O.4] L0602_2   ||
);                                                                                                                   // | || [O.4] L0602_E   ||
/**
 * `[E-LANG-0603 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Makefile `.PHONY`/`.ONESHELL` err.
 */                                                                                                                  // | || [O.4] DOC_L0603 ||
pub const DIAG_LANG_MAKE_PHONY_OR_SHELL: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] L0603_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 603, Tryte5Trunk::Rollback,                                       // | || [O.4] L0603_2   ||
);                                                                                                                   // | || [O.4] L0603_E   ||
/**
 * `[E-LANG-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::makefile` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L0604 ||
pub const DIAG_LANG_MAKE_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] L0604_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 604, Tryte5Trunk::Halt,                                           // | || [O.4] L0604_2   ||
);                                                                                                                   // | || [O.4] L0604_E   ||
/**
 * `[E-LANG-0701 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: AsciiDoc header or tag seam error.
 */                                                                                                                  // | || [O.4] DOC_L0701 ||
pub const DIAG_LANG_ADOC_HEADER_OR_SEAM: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] L0701_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 701, Tryte5Trunk::Rollback,                                       // | || [O.4] L0701_2   ||
);                                                                                                                   // | || [O.4] L0701_E   ||
/**
 * `[E-LANG-0702 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: AsciiDoc border, width, or link.
 */                                                                                                                  // | || [O.4] DOC_L0702 ||
pub const DIAG_LANG_ADOC_BORDER_OR_LINK: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] L0702_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 702, Tryte5Trunk::TrapBounds,                                     // | || [O.4] L0702_2   ||
);                                                                                                                   // | || [O.4] L0702_E   ||
/**
 * `[E-LANG-0703 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: External `asciidoctor` render fault.
 */                                                                                                                  // | || [O.4] DOC_L0703 ||
pub const DIAG_LANG_ADOC_TOOL_RENDER: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] L0703_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 703, Tryte5Trunk::TrapBus,                                        // | || [O.4] L0703_2   ||
);                                                                                                                   // | || [O.4] L0703_E   ||
/**
 * `[E-LANG-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::adoc` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L0704 ||
pub const DIAG_LANG_ADOC_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] L0704_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 704, Tryte5Trunk::Halt,                                           // | || [O.4] L0704_2   ||
);                                                                                                                   // | || [O.4] L0704_E   ||
/**
 * `[E-LANG-0801 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Markdown YAML frontmatter or seam.
 */                                                                                                                  // | || [O.4] DOC_L0801 ||
pub const DIAG_LANG_MD_FRONTMATTER_OR_SEAM: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] L0801_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 801, Tryte5Trunk::Rollback,                                       // | || [O.4] L0801_2   ||
);                                                                                                                   // | || [O.4] L0801_E   ||
/**
 * `[E-LANG-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Markdown open-border or fence err.
 */                                                                                                                  // | || [O.4] DOC_L0802 ||
pub const DIAG_LANG_MD_BORDER_OR_FENCE: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] L0802_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 802, Tryte5Trunk::TrapBounds,                                     // | || [O.4] L0802_2   ||
);                                                                                                                   // | || [O.4] L0802_E   ||
/**
 * `[E-LANG-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Markdown broken link or leak.
 */                                                                                                                  // | || [O.4] DOC_L0803 ||
pub const DIAG_LANG_MD_LINK_OR_LEAK: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] L0803_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 803, Tryte5Trunk::TrapParityCrc,                                  // | || [O.4] L0803_2   ||
);                                                                                                                   // | || [O.4] L0803_E   ||
/**
 * `[E-LANG-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::md` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L0804 ||
pub const DIAG_LANG_MD_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] L0804_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 804, Tryte5Trunk::Halt,                                           // | || [O.4] L0804_2   ||
);                                                                                                                   // | || [O.4] L0804_E   ||
/**
 * `[E-LANG-0901 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Shell shebang or strict-mode fault.
 */                                                                                                                  // | || [O.4] DOC_L0901 ||
pub const DIAG_LANG_SHELL_SHEBANG_OR_STRICT: OmniDiagCode = OmniDiagCode::with_trunk(                                // | || [O.4] L0901_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 901, Tryte5Trunk::Rollback,                                       // | || [O.4] L0901_2   ||
);                                                                                                                   // | || [O.4] L0901_E   ||
/**
 * `[E-LANG-0902 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Shell durable Python violation.
 */                                                                                                                  // | || [O.4] DOC_L0902 ||
pub const DIAG_LANG_SHELL_PYTHON_FORBIDDEN: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] L0902_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 902, Tryte5Trunk::TrapParityCrc,                                  // | || [O.4] L0902_2   ||
);                                                                                                                   // | || [O.4] L0902_E   ||
/**
 * `[W-LANG-0903 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Shell function missing `#` docblock.
 */                                                                                                                  // | || [O.4] DOC_L0903 ||
pub const DIAG_LANG_SHELL_DOCBLOCK_WARN: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] L0903_1   ||
    DiagLevel::Warn, DiagDomain::TraditionalLang, 903, Tryte5Trunk::Await,                                           // | || [O.4] L0903_2   ||
);                                                                                                                   // | || [O.4] L0903_E   ||
/**
 * `[E-LANG-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::shell` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L0904 ||
pub const DIAG_LANG_SHELL_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] L0904_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 904, Tryte5Trunk::Halt,                                           // | || [O.4] L0904_2   ||
);                                                                                                                   // | || [O.4] L0904_E   ||
/**
 * `[E-LANG-1001 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: RFC-8259 JSON syntax or comment err.
 */                                                                                                                  // | || [O.4] DOC_L1001 ||
pub const DIAG_LANG_JSON_SYNTAX_OR_COMMENT: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] L1001_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1001, Tryte5Trunk::Rollback,                                      // | || [O.4] L1001_2   ||
);                                                                                                                   // | || [O.4] L1001_E   ||
/**
 * `[E-LANG-1002 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: JSON 5-Block spine order err.
 */                                                                                                                  // | || [O.4] DOC_L1002 ||
pub const DIAG_LANG_JSON_BLOCK_SPINE: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] L1002_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1002, Tryte5Trunk::TrapParityCrc,                                 // | || [O.4] L1002_2   ||
);                                                                                                                   // | || [O.4] L1002_E   ||
/**
 * `[E-LANG-1003 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: JSON width >100 or secret pattern.
 */                                                                                                                  // | || [O.4] DOC_L1003 ||
pub const DIAG_LANG_JSON_SECRET_OR_WIDTH: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] L1003_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1003, Tryte5Trunk::TrapBounds,                                    // | || [O.4] L1003_2   ||
);                                                                                                                   // | || [O.4] L1003_E   ||
/**
 * `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::json` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L1004 ||
pub const DIAG_LANG_JSON_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] L1004_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1004, Tryte5Trunk::Halt,                                          // | || [O.4] L1004_2   ||
);                                                                                                                   // | || [O.4] L1004_E   ||
/**
 * `[E-LANG-1101 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: JSONC pre-root trivia or block cmt.
 */                                                                                                                  // | || [O.4] DOC_L1101 ||
pub const DIAG_LANG_JSONC_ROOT_OR_BLOCK_CMT: OmniDiagCode = OmniDiagCode::with_trunk(                                // | || [O.4] L1101_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1101, Tryte5Trunk::Rollback,                                      // | || [O.4] L1101_2   ||
);                                                                                                                   // | || [O.4] L1101_E   ||
/**
 * `[E-LANG-1102 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: JSONC stripped JSON parse err.
 */                                                                                                                  // | || [O.4] DOC_L1102 ||
pub const DIAG_LANG_JSONC_STRIPPED_SYNTAX: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] L1102_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1102, Tryte5Trunk::TrapParityCrc,                                 // | || [O.4] L1102_2   ||
);                                                                                                                   // | || [O.4] L1102_E   ||
/**
 * `[E-LANG-1103 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: JSONC side wall or key injection.
 */                                                                                                                  // | || [O.4] DOC_L1103 ||
pub const DIAG_LANG_JSONC_WALL_OR_KEY_LEAK: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] L1103_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1103, Tryte5Trunk::TrapBounds,                                    // | || [O.4] L1103_2   ||
);                                                                                                                   // | || [O.4] L1103_E   ||
/**
 * `[E-LANG-1104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::jsonc` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L1104 ||
pub const DIAG_LANG_JSONC_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] L1104_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1104, Tryte5Trunk::Halt,                                          // | || [O.4] L1104_2   ||
);                                                                                                                   // | || [O.4] L1104_E   ||
/**
 * `[E-LANG-1201 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Wing-7B `traditional/` hub audit halt.
 */                                                                                                                  // | || [O.4] DOC_L1201 ||
pub const DIAG_LANG_TRAD_HUB_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] L1201_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1201, Tryte5Trunk::Halt,                                          // | || [O.4] L1201_2   ||
);                                                                                                                   // | || [O.4] L1201_E   ||
/**
 * `[E-LANG-1202 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero ready Wing-7B language leaves.
 */                                                                                                                  // | || [O.4] DOC_L1202 ||
pub const DIAG_LANG_TRAD_HUB_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] L1202_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1202, Tryte5Trunk::Rollback,                                      // | || [O.4] L1202_2   ||
);                                                                                                                   // | || [O.4] L1202_E   ||
/**
 * `[W-LANG-1203 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial Wing-7B mask (`0 < active < 0x7FF`).
 */                                                                                                                  // | || [O.4] DOC_L1203 ||
pub const DIAG_LANG_TRAD_HUB_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] L1203_1   ||
    DiagLevel::Warn, DiagDomain::TraditionalLang, 1203, Tryte5Trunk::Await,                                          // | || [O.4] L1203_2   ||
);                                                                                                                   // | || [O.4] L1203_E   ||
/**
 * `[E-LANG-1204 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Wing-7B roster drift.
 */                                                                                                                  // | || [O.4] DOC_L1204 ||
pub const DIAG_LANG_TRAD_HUB_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] L1204_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1204, Tryte5Trunk::TrapParityCrc,                                 // | || [O.4] L1204_2   ||
);                                                                                                                   // | || [O.4] L1204_E   ||
/**
 * `[E-LANG-1301 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: ASM missing mode/section/directive.
 */                                                                                                                  // | || [O.4] DOC_L1301 ||
pub const DIAG_LANG_ASM_DIRECTIVE_OR_BITS: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] L1301_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1301, Tryte5Trunk::Rollback,                                      // | || [O.4] L1301_2   ||
);                                                                                                                   // | || [O.4] L1301_E   ||
/**
 * `[E-LANG-1302 | Tryte5 247/0xF7 EscapeDomain | -1:ROLLBACK]`: ASM W^X stack or heap call.
 */                                                                                                                  // | || [O.4] DOC_L1302 ||
pub const DIAG_LANG_ASM_WX_STACK_OR_ALLOC: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] L1302_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1302, Tryte5Trunk::EscapeDomain,                                  // | || [O.4] L1302_2   ||
);                                                                                                                   // | || [O.4] L1302_E   ||
/**
 * `[W-LANG-1303 | Tryte5 245/0xF5 Await | 0:AWAIT]`: ASM subroutine missing docblock header.
 */                                                                                                                  // | || [O.4] DOC_L1303 ||
pub const DIAG_LANG_ASM_DOCBLOCK_WARN: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] L1303_1   ||
    DiagLevel::Warn, DiagDomain::TraditionalLang, 1303, Tryte5Trunk::Await,                                          // | || [O.4] L1303_2   ||
);                                                                                                                   // | || [O.4] L1303_E   ||
/**
 * `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::asm` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L1304 ||
pub const DIAG_LANG_ASM_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] L1304_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1304, Tryte5Trunk::Halt,                                          // | || [O.4] L1304_2   ||
);                                                                                                                   // | || [O.4] L1304_E   ||
/**
 * `[E-LANG-1401 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: LD missing ENTRY/SECTIONS or `//`.
 */                                                                                                                  // | || [O.4] DOC_L1401 ||
pub const DIAG_LANG_LD_ENTRY_OR_SECTIONS: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] L1401_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1401, Tryte5Trunk::Rollback,                                      // | || [O.4] L1401_2   ||
);                                                                                                                   // | || [O.4] L1401_E   ||
/**
 * `[E-LANG-1402 | Tryte5 247/0xF7 EscapeDomain | -1:ROLLBACK]`: LD RWE PHDR or overlap fault.
 */                                                                                                                  // | || [O.4] DOC_L1402 ||
pub const DIAG_LANG_LD_WX_OR_OVERLAP: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] L1402_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1402, Tryte5Trunk::EscapeDomain,                                  // | || [O.4] L1402_2   ||
);                                                                                                                   // | || [O.4] L1402_E   ||
/**
 * `[W-LANG-1403 | Tryte5 245/0xF5 Await | 0:AWAIT]`: LD missing link-time ASSERT or docblock.
 */                                                                                                                  // | || [O.4] DOC_L1403 ||
pub const DIAG_LANG_LD_ASSERT_OR_DOC_WARN: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] L1403_1   ||
    DiagLevel::Warn, DiagDomain::TraditionalLang, 1403, Tryte5Trunk::Await,                                          // | || [O.4] L1403_2   ||
);                                                                                                                   // | || [O.4] L1403_E   ||
/**
 * `[E-LANG-1404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::ld` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L1404 ||
pub const DIAG_LANG_LD_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] L1404_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1404, Tryte5Trunk::Halt,                                          // | || [O.4] L1404_2   ||
);                                                                                                                   // | || [O.4] L1404_E   ||
/**
 * `[E-LANG-1501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Systemd unit/section or INI err.
 */                                                                                                                  // | || [O.4] DOC_L1501 ||
pub const DIAG_LANG_SYSTEMD_UNIT_OR_SECTION: OmniDiagCode = OmniDiagCode::with_trunk(                                // | || [O.4] L1501_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1501, Tryte5Trunk::Rollback,                                      // | || [O.4] L1501_2   ||
);                                                                                                                   // | || [O.4] L1501_E   ||
/**
 * `[E-LANG-1502 | Tryte5 247/0xF7 EscapeDomain | -1:ROLLBACK]`: Systemd inline `#` or raw secret.
 */                                                                                                                  // | || [O.4] DOC_L1502 ||
pub const DIAG_LANG_SYSTEMD_INLINE_HASH_OR_SECRET: OmniDiagCode = OmniDiagCode::with_trunk(                          // | || [O.4] L1502_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1502, Tryte5Trunk::EscapeDomain,                                  // | || [O.4] L1502_2   ||
);                                                                                                                   // | || [O.4] L1502_E   ||
/**
 * `[W-LANG-1503 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Systemd missing hardening or docblock warning.
 */                                                                                                                  // | || [O.4] DOC_L1503 ||
pub const DIAG_LANG_SYSTEMD_HARDENING_OR_DOC_WARN: OmniDiagCode = OmniDiagCode::with_trunk(                          // | || [O.4] L1503_1   ||
    DiagLevel::Warn, DiagDomain::TraditionalLang, 1503, Tryte5Trunk::Await,                                          // | || [O.4] L1503_2   ||
);                                                                                                                   // | || [O.4] L1503_E   ||
/**
 * `[E-LANG-1504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::systemd` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L1504 ||
pub const DIAG_LANG_SYSTEMD_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                // | || [O.4] L1504_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1504, Tryte5Trunk::Halt,                                          // | || [O.4] L1504_2   ||
);                                                                                                                   // | || [O.4] L1504_E   ||
/**
 * `[E-LANG-1601 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: YAML literal TAB or mapping syntax err.
 */                                                                                                                  // | || [O.4] DOC_L1601 ||
pub const DIAG_LANG_YAML_SYNTAX_OR_TAB: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] L1601_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1601, Tryte5Trunk::Rollback,                                      // | || [O.4] L1601_2   ||
);                                                                                                                   // | || [O.4] L1601_E   ||
/**
 * `[E-LANG-1602 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: YAML right wall or >100-col drift.
 */                                                                                                                  // | || [O.4] DOC_L1602 ||
pub const DIAG_LANG_YAML_BORDER_OR_WIDTH: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] L1602_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1602, Tryte5Trunk::TrapBounds,                                    // | || [O.4] L1602_2   ||
);                                                                                                                   // | || [O.4] L1602_E   ||
/**
 * `[E-LANG-1603 | Tryte5 247/0xF7 EscapeDomain | -1:ROLLBACK]`: YAML raw secret or missing docs.
 */                                                                                                                  // | || [O.4] DOC_L1603 ||
pub const DIAG_LANG_YAML_SECRET_OR_DOC_WARN: OmniDiagCode = OmniDiagCode::with_trunk(                                // | || [O.4] L1603_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1603, Tryte5Trunk::EscapeDomain,                                  // | || [O.4] L1603_2   ||
);                                                                                                                   // | || [O.4] L1603_E   ||
/**
 * `[E-LANG-1604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::yaml` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L1604 ||
pub const DIAG_LANG_YAML_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] L1604_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1604, Tryte5Trunk::Halt,                                          // | || [O.4] L1604_2   ||
);                                                                                                                   // | || [O.4] L1604_E   ||
/**
 * `[E-LANG-1701 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Modelfile missing FROM or `"""`.
 */                                                                                                                  // | || [O.4] DOC_L1701 ||
pub const DIAG_LANG_MODELFILE_FROM_OR_SYNTAX: OmniDiagCode = OmniDiagCode::with_trunk(                               // | || [O.4] L1701_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1701, Tryte5Trunk::Rollback,                                      // | || [O.4] L1701_2   ||
);                                                                                                                   // | || [O.4] L1701_E   ||
/**
 * `[E-LANG-1702 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Modelfile wall or >100-col err.
 */                                                                                                                  // | || [O.4] DOC_L1702 ||
pub const DIAG_LANG_MODELFILE_BORDER_OR_WIDTH: OmniDiagCode = OmniDiagCode::with_trunk(                              // | || [O.4] L1702_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1702, Tryte5Trunk::TrapBounds,                                    // | || [O.4] L1702_2   ||
);                                                                                                                   // | || [O.4] L1702_E   ||
/**
 * `[W-LANG-1703 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Modelfile missing PARAMETER chassis floor.
 */                                                                                                                  // | || [O.4] DOC_L1703 ||
pub const DIAG_LANG_MODELFILE_CHASSIS_OR_DOC_WARN: OmniDiagCode = OmniDiagCode::with_trunk(                          // | || [O.4] L1703_1   ||
    DiagLevel::Warn, DiagDomain::TraditionalLang, 1703, Tryte5Trunk::Await,                                          // | || [O.4] L1703_2   ||
);                                                                                                                   // | || [O.4] L1703_E   ||
/**
 * `[E-LANG-1704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `traditional::modelfile` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_L1704 ||
pub const DIAG_LANG_MODELFILE_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                              // | || [O.4] L1704_1   ||
    DiagLevel::Error, DiagDomain::TraditionalLang, 1704, Tryte5Trunk::Halt,                                          // | || [O.4] L1704_2   ||
);                                                                                                                   // | || [O.4] L1704_E   ||
// || | - - [ Group O.4.2.i: Wing-7C OmniCode Native Language Presets (`E/W-OMNI-0101..0804`) ] - - - - - - - - - - -   | || [GRP] O.4.2.i   ||
/**
 * `[E-OMNI-0101 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `.omni` transition or lane syntax.
 */                                                                                                                  // | || [O.4] DOC_N0101 ||
pub const DIAG_OMNI_ASM_TRANSITION_OR_LANE: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] N0101_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 101, Tryte5Trunk::Rollback,                                          // | || [O.4] N0101_2   ||
);                                                                                                                   // | || [O.4] N0101_E   ||
/**
 * `[E-OMNI-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `.omni` modal guard or balance.
 */                                                                                                                  // | || [O.4] DOC_N0102 ||
pub const DIAG_OMNI_ASM_MODAL_OR_CONTAINER: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] N0102_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 102, Tryte5Trunk::TrapBounds,                                        // | || [O.4] N0102_2   ||
);                                                                                                                   // | || [O.4] N0102_E   ||
/**
 * `[E-OMNI-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `.omni` W^X `#!` violation or bad class.
 */                                                                                                                  // | || [O.4] DOC_N0103 ||
pub const DIAG_OMNI_ASM_WX_OR_CLASS: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] N0103_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 103, Tryte5Trunk::Halt,                                              // | || [O.4] N0103_2   ||
);                                                                                                                   // | || [O.4] N0103_E   ||
/**
 * `[E-OMNI-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `omnicode::omni` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_N0104 ||
pub const DIAG_OMNI_ASM_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] N0104_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 104, Tryte5Trunk::Halt,                                              // | || [O.4] N0104_2   ||
);                                                                                                                   // | || [O.4] N0104_E   ||
/**
 * `[E-OMNI-0201 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `.tape` 5-section spine order err.
 */                                                                                                                  // | || [O.4] DOC_N0201 ||
pub const DIAG_OMNI_TAPE_SPINE_ORDER: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] N0201_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 201, Tryte5Trunk::Rollback,                                          // | || [O.4] N0201_2   ||
);                                                                                                                   // | || [O.4] N0201_E   ||
/**
 * `[E-OMNI-0202 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `.tape` clause or lowering err.
 */                                                                                                                  // | || [O.4] DOC_N0202 ||
pub const DIAG_OMNI_TAPE_CLAUSE_OR_LOWER: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] N0202_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 202, Tryte5Trunk::TrapParityCrc,                                     // | || [O.4] N0202_2   ||
);                                                                                                                   // | || [O.4] N0202_E   ||
/**
 * `[E-OMNI-0203 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `.tape` W^X `#!` violation or bad class.
 */                                                                                                                  // | || [O.4] DOC_N0203 ||
pub const DIAG_OMNI_TAPE_WX_OR_CLASS: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] N0203_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 203, Tryte5Trunk::Halt,                                              // | || [O.4] N0203_2   ||
);                                                                                                                   // | || [O.4] N0203_E   ||
/**
 * `[E-OMNI-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `omnicode::tape` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_N0204 ||
pub const DIAG_OMNI_TAPE_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] N0204_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 204, Tryte5Trunk::Halt,                                              // | || [O.4] N0204_2   ||
);                                                                                                                   // | || [O.4] N0204_E   ||
/**
 * `[E-OMNI-0301 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `omni_tape` unknown extension route.
 */                                                                                                                  // | || [O.4] DOC_N0301 ||
pub const DIAG_OMNI_BRIDGE_EXT_UNKNOWN: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] N0301_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 301, Tryte5Trunk::Rollback,                                          // | || [O.4] N0301_2   ||
);                                                                                                                   // | || [O.4] N0301_E   ||
/**
 * `[E-OMNI-0302 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `omni_tape` delegation fault.
 */                                                                                                                  // | || [O.4] DOC_N0302 ||
pub const DIAG_OMNI_BRIDGE_DELEGATE_FAIL: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] N0302_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 302, Tryte5Trunk::TrapParityCrc,                                     // | || [O.4] N0302_2   ||
);                                                                                                                   // | || [O.4] N0302_E   ||
/**
 * `[E-OMNI-0303 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `.omni`/`.tape` pair mismatch.
 */                                                                                                                  // | || [O.4] DOC_N0303 ||
pub const DIAG_OMNI_BRIDGE_PAIR_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] N0303_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 303, Tryte5Trunk::TrapParityCrc,                                     // | || [O.4] N0303_2   ||
);                                                                                                                   // | || [O.4] N0303_E   ||
/**
 * `[E-OMNI-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `omnicode::omni_tape` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_N0304 ||
pub const DIAG_OMNI_BRIDGE_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] N0304_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 304, Tryte5Trunk::Halt,                                              // | || [O.4] N0304_2   ||
);                                                                                                                   // | || [O.4] N0304_E   ||
/**
 * `[E-OMNI-0401 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `.tablet` wall, pillar, or blank.
 */                                                                                                                  // | || [O.4] DOC_N0401 ||
pub const DIAG_OMNI_TABLET_WALL_OR_BLANK: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] N0401_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 401, Tryte5Trunk::TrapBounds,                                        // | || [O.4] N0401_2   ||
);                                                                                                                   // | || [O.4] N0401_E   ||
/**
 * `[E-OMNI-0402 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `.tablet`/`.toml` pair drift.
 */                                                                                                                  // | || [O.4] DOC_N0402 ||
pub const DIAG_OMNI_TABLET_PAIR_PARITY: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] N0402_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 402, Tryte5Trunk::TrapParityCrc,                                     // | || [O.4] N0402_2   ||
);                                                                                                                   // | || [O.4] N0402_E   ||
/**
 * `[E-OMNI-0403 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `.tablet` stele grid or class err.
 */                                                                                                                  // | || [O.4] DOC_N0403 ||
pub const DIAG_OMNI_TABLET_STELE_OR_CLASS: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] N0403_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 403, Tryte5Trunk::Rollback,                                          // | || [O.4] N0403_2   ||
);                                                                                                                   // | || [O.4] N0403_E   ||
/**
 * `[E-OMNI-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `omnicode::tablet` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_N0404 ||
pub const DIAG_OMNI_TABLET_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] N0404_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 404, Tryte5Trunk::Halt,                                              // | || [O.4] N0404_2   ||
);                                                                                                                   // | || [O.4] N0404_E   ||
/**
 * `[E-OMNI-0501 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `.frame` hull cap or beam drift.
 */                                                                                                                  // | || [O.4] DOC_N0501 ||
pub const DIAG_OMNI_FRAME_HULL_OR_BEAM: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] N0501_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 501, Tryte5Trunk::TrapBounds,                                        // | || [O.4] N0501_2   ||
);                                                                                                                   // | || [O.4] N0501_E   ||
/**
 * `[E-OMNI-0502 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `.frame` pyramid or pair err.
 */                                                                                                                  // | || [O.4] DOC_N0502 ||
pub const DIAG_OMNI_FRAME_PYRAMID_OR_PAIR: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] N0502_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 502, Tryte5Trunk::TrapParityCrc,                                     // | || [O.4] N0502_2   ||
);                                                                                                                   // | || [O.4] N0502_E   ||
/**
 * `[E-OMNI-0503 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `.frame` W^X `#!` violation or bad class.
 */                                                                                                                  // | || [O.4] DOC_N0503 ||
pub const DIAG_OMNI_FRAME_WX_OR_CLASS: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] N0503_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 503, Tryte5Trunk::Halt,                                              // | || [O.4] N0503_2   ||
);                                                                                                                   // | || [O.4] N0503_E   ||
/**
 * `[E-OMNI-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `omnicode::frame` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_N0504 ||
pub const DIAG_OMNI_FRAME_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] N0504_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 504, Tryte5Trunk::Halt,                                              // | || [O.4] N0504_2   ||
);                                                                                                                   // | || [O.4] N0504_E   ||
/**
 * `[E-OMNI-0601 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `.slate` bracket header or `=` err.
 */                                                                                                                  // | || [O.4] DOC_N0601 ||
pub const DIAG_OMNI_SLATE_BRACKET_OR_ASSIGN: OmniDiagCode = OmniDiagCode::with_trunk(                                // | || [O.4] N0601_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 601, Tryte5Trunk::Rollback,                                          // | || [O.4] N0601_2   ||
);                                                                                                                   // | || [O.4] N0601_E   ||
/**
 * `[E-OMNI-0602 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `.slate` sibling pair parity.
 */                                                                                                                  // | || [O.4] DOC_N0602 ||
pub const DIAG_OMNI_SLATE_PAIR_PARITY: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] N0602_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 602, Tryte5Trunk::TrapParityCrc,                                     // | || [O.4] N0602_2   ||
);                                                                                                                   // | || [O.4] N0602_E   ||
/**
 * `[E-OMNI-0603 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `.slate` W^X `#!` violation or bad class.
 */                                                                                                                  // | || [O.4] DOC_N0603 ||
pub const DIAG_OMNI_SLATE_WX_OR_CLASS: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] N0603_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 603, Tryte5Trunk::Halt,                                              // | || [O.4] N0603_2   ||
);                                                                                                                   // | || [O.4] N0603_E   ||
/**
 * `[E-OMNI-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `omnicode::slate` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_N0604 ||
pub const DIAG_OMNI_SLATE_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] N0604_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 604, Tryte5Trunk::Halt,                                              // | || [O.4] N0604_2   ||
);                                                                                                                   // | || [O.4] N0604_E   ||
/**
 * `[E-OMNI-0701 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Wing-7C `omnicode/` hub self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_N0701 ||
pub const DIAG_OMNI_HUB_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                               // | || [O.4] N0701_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 701, Tryte5Trunk::Halt,                                              // | || [O.4] N0701_2   ||
);                                                                                                                   // | || [O.4] N0701_E   ||
/**
 * `[E-OMNI-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero ready Wing-7C OmniCode leaves.
 */                                                                                                                  // | || [O.4] DOC_N0702 ||
pub const DIAG_OMNI_HUB_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] N0702_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 702, Tryte5Trunk::Rollback,                                          // | || [O.4] N0702_2   ||
);                                                                                                                   // | || [O.4] N0702_E   ||
/**
 * `[W-OMNI-0703 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial Wing-7C mask (`0 < active < 0x3F`).
 */                                                                                                                  // | || [O.4] DOC_N0703 ||
pub const DIAG_OMNI_HUB_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] N0703_1   ||
    DiagLevel::Warn, DiagDomain::OmniCodeLang, 703, Tryte5Trunk::Await,                                              // | || [O.4] N0703_2   ||
);                                                                                                                   // | || [O.4] N0703_E   ||
/**
 * `[E-OMNI-0704 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Wing-7C roster drift.
 */                                                                                                                  // | || [O.4] DOC_N0704 ||
pub const DIAG_OMNI_HUB_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] N0704_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 704, Tryte5Trunk::TrapParityCrc,                                     // | || [O.4] N0704_2   ||
);                                                                                                                   // | || [O.4] N0704_E   ||
/**
 * `[E-OMNI-0801 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `languages/` umbrella hub self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_N0801 ||
pub const DIAG_OMNI_LANGS_HUB_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] N0801_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 801, Tryte5Trunk::Halt,                                              // | || [O.4] N0801_2   ||
);                                                                                                                   // | || [O.4] N0801_E   ||
/**
 * `[E-OMNI-0802 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero ready language wing hubs.
 */                                                                                                                  // | || [O.4] DOC_N0802 ||
pub const DIAG_OMNI_LANGS_HUB_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] N0802_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 802, Tryte5Trunk::Rollback,                                          // | || [O.4] N0802_2   ||
);                                                                                                                   // | || [O.4] N0802_E   ||
/**
 * `[W-OMNI-0803 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial language wings (`0 < active < 3`).
 */                                                                                                                  // | || [O.4] DOC_N0803 ||
pub const DIAG_OMNI_LANGS_HUB_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] N0803_1   ||
    DiagLevel::Warn, DiagDomain::OmniCodeLang, 803, Tryte5Trunk::Await,                                              // | || [O.4] N0803_2   ||
);                                                                                                                   // | || [O.4] N0803_E   ||
/**
 * `[E-OMNI-0804 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `languages/` roster drift.
 */                                                                                                                  // | || [O.4] DOC_N0804 ||
pub const DIAG_OMNI_LANGS_HUB_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] N0804_1   ||
    DiagLevel::Error, DiagDomain::OmniCodeLang, 804, Tryte5Trunk::TrapParityCrc,                                     // | || [O.4] N0804_2   ||
);                                                                                                                   // | || [O.4] N0804_E   ||
// || | - - [ Group O.4.2.j: Authoritative 100-Entry Rung-7 Language Wings Distinct Registry ] - - - - - - - - - - - -  | || [GRP] O.4.2.j   ||
/**
 * Authoritative table of all `100` distinct `(DiagDomain, subcode)` presets across Wings `7B`/`7C`.
 *
 * Covers all `16` traditional capsules + `traditional/mod.rs` (`68` `LANG` codes) and all `6`
 * OmniCode capsules + `omnicode/mod.rs` + `languages/mod.rs` (`32` `OMNI` codes).
 *
 * # Value & Invariants
 * - Exact length `100` (`[OmniDiagCode; 100]`); verified valid, non-`TrapReserved` (`!= 254`), and
 *   pairwise disjoint both internally and against [`ALL_RUNG0_TO_6_DIAG_CODES`] in Block 4.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: invalid entry or `(domain, subcode)`
 *   collision detected by [`codes_self_audit`].
 */                                                                                                                  // | || [O.4] DOC_AL7   ||
pub const ALL_RUNG7_LANG_DIAG_CODES: [OmniDiagCode; 100] = [                                                         // | || [O.4] AL7_00    ||
    DIAG_LANG_C_HEADER_GUARD, DIAG_LANG_C_FORBIDDEN_CONSTRUCT, DIAG_LANG_C_DOCSTRING_DRIFT,                          // | || [O.4] AL7_01    ||
    DIAG_LANG_C_SELF_AUDIT_HALT, DIAG_LANG_RUST_UNSAFE_OR_DEP, DIAG_LANG_RUST_GEOMETRY_OR_LEAK,                      // | || [O.4] AL7_02    ||
    DIAG_LANG_RUST_DOCSTRING_WARN, DIAG_LANG_RUST_SELF_AUDIT_HALT, DIAG_LANG_GO_CGO_OR_EXT_DEP,                      // | || [O.4] AL7_03    ||
    DIAG_LANG_GO_PACKAGE_OR_LEAK, DIAG_LANG_GO_DOCSTRING_WARN, DIAG_LANG_GO_SELF_AUDIT_HALT,                         // | || [O.4] AL7_04    ||
    DIAG_LANG_TOML_SYNTAX_OR_KEY, DIAG_LANG_TOML_CARGO_POLICY, DIAG_LANG_TOML_CLASS_DRIFT,                           // | || [O.4] AL7_05    ||
    DIAG_LANG_TOML_SELF_AUDIT_HALT, DIAG_LANG_CMAKE_FLOOR_OR_GUARD, DIAG_LANG_CMAKE_REGISTRY_PARITY,                 // | || [O.4] AL7_06    ||
    DIAG_LANG_CMAKE_FORBIDDEN_CALL, DIAG_LANG_CMAKE_SELF_AUDIT_HALT, DIAG_LANG_MAKE_RECIPE_OR_TAB,                   // | || [O.4] AL7_07    ||
    DIAG_LANG_MAKE_CLASS_OR_FORWARD, DIAG_LANG_MAKE_PHONY_OR_SHELL, DIAG_LANG_MAKE_SELF_AUDIT_HALT,                  // | || [O.4] AL7_08    ||
    DIAG_LANG_ADOC_HEADER_OR_SEAM, DIAG_LANG_ADOC_BORDER_OR_LINK, DIAG_LANG_ADOC_TOOL_RENDER,                        // | || [O.4] AL7_09    ||
    DIAG_LANG_ADOC_SELF_AUDIT_HALT, DIAG_LANG_MD_FRONTMATTER_OR_SEAM, DIAG_LANG_MD_BORDER_OR_FENCE,                  // | || [O.4] AL7_10    ||
    DIAG_LANG_MD_LINK_OR_LEAK, DIAG_LANG_MD_SELF_AUDIT_HALT, DIAG_LANG_SHELL_SHEBANG_OR_STRICT,                      // | || [O.4] AL7_11    ||
    DIAG_LANG_SHELL_PYTHON_FORBIDDEN, DIAG_LANG_SHELL_DOCBLOCK_WARN,                                                 // | || [O.4] AL7_12    ||
    DIAG_LANG_SHELL_SELF_AUDIT_HALT, DIAG_LANG_JSON_SYNTAX_OR_COMMENT, DIAG_LANG_JSON_BLOCK_SPINE,                   // | || [O.4] AL7_13    ||
    DIAG_LANG_JSON_SECRET_OR_WIDTH, DIAG_LANG_JSON_SELF_AUDIT_HALT,                                                  // | || [O.4] AL7_14    ||
    DIAG_LANG_JSONC_ROOT_OR_BLOCK_CMT, DIAG_LANG_JSONC_STRIPPED_SYNTAX,                                              // | || [O.4] AL7_15    ||
    DIAG_LANG_JSONC_WALL_OR_KEY_LEAK, DIAG_LANG_JSONC_SELF_AUDIT_HALT, DIAG_LANG_TRAD_HUB_HALT,                      // | || [O.4] AL7_16    ||
    DIAG_LANG_TRAD_HUB_EMPTY, DIAG_LANG_TRAD_HUB_PARTIAL, DIAG_LANG_TRAD_HUB_REGISTRY,                               // | || [O.4] AL7_17    ||
    DIAG_LANG_ASM_DIRECTIVE_OR_BITS, DIAG_LANG_ASM_WX_STACK_OR_ALLOC, DIAG_LANG_ASM_DOCBLOCK_WARN,                   // | || [O.4] AL7_17A   ||
    DIAG_LANG_ASM_SELF_AUDIT_HALT, DIAG_LANG_LD_ENTRY_OR_SECTIONS, DIAG_LANG_LD_WX_OR_OVERLAP,                       // | || [O.4] AL7_17B   ||
    DIAG_LANG_LD_ASSERT_OR_DOC_WARN, DIAG_LANG_LD_SELF_AUDIT_HALT,                                                   // | || [O.4] AL7_17C   ||
    DIAG_LANG_SYSTEMD_UNIT_OR_SECTION, DIAG_LANG_SYSTEMD_INLINE_HASH_OR_SECRET,                                      // | || [O.4] AL7_17D   ||
    DIAG_LANG_SYSTEMD_HARDENING_OR_DOC_WARN, DIAG_LANG_SYSTEMD_SELF_AUDIT_HALT,                                      // | || [O.4] AL7_17E   ||
    DIAG_LANG_YAML_SYNTAX_OR_TAB, DIAG_LANG_YAML_BORDER_OR_WIDTH,                                                    // | || [O.4] AL7_17F   ||
    DIAG_LANG_YAML_SECRET_OR_DOC_WARN, DIAG_LANG_YAML_SELF_AUDIT_HALT,                                               // | || [O.4] AL7_17G   ||
    DIAG_LANG_MODELFILE_FROM_OR_SYNTAX, DIAG_LANG_MODELFILE_BORDER_OR_WIDTH,                                         // | || [O.4] AL7_17H   ||
    DIAG_LANG_MODELFILE_CHASSIS_OR_DOC_WARN, DIAG_LANG_MODELFILE_SELF_AUDIT_HALT,                                    // | || [O.4] AL7_17I   ||
    DIAG_OMNI_ASM_TRANSITION_OR_LANE, DIAG_OMNI_ASM_MODAL_OR_CONTAINER, DIAG_OMNI_ASM_WX_OR_CLASS,                   // | || [O.4] AL7_18    ||
    DIAG_OMNI_ASM_SELF_AUDIT_HALT, DIAG_OMNI_TAPE_SPINE_ORDER, DIAG_OMNI_TAPE_CLAUSE_OR_LOWER,                       // | || [O.4] AL7_19    ||
    DIAG_OMNI_TAPE_WX_OR_CLASS, DIAG_OMNI_TAPE_SELF_AUDIT_HALT, DIAG_OMNI_BRIDGE_EXT_UNKNOWN,                        // | || [O.4] AL7_20    ||
    DIAG_OMNI_BRIDGE_DELEGATE_FAIL, DIAG_OMNI_BRIDGE_PAIR_DRIFT, DIAG_OMNI_BRIDGE_SELF_AUDIT_HALT,                   // | || [O.4] AL7_21    ||
    DIAG_OMNI_TABLET_WALL_OR_BLANK, DIAG_OMNI_TABLET_PAIR_PARITY, DIAG_OMNI_TABLET_STELE_OR_CLASS,                   // | || [O.4] AL7_22    ||
    DIAG_OMNI_TABLET_SELF_AUDIT_HALT, DIAG_OMNI_FRAME_HULL_OR_BEAM, DIAG_OMNI_FRAME_PYRAMID_OR_PAIR,                 // | || [O.4] AL7_23    ||
    DIAG_OMNI_FRAME_WX_OR_CLASS, DIAG_OMNI_FRAME_SELF_AUDIT_HALT, DIAG_OMNI_SLATE_BRACKET_OR_ASSIGN,                 // | || [O.4] AL7_24    ||
    DIAG_OMNI_SLATE_PAIR_PARITY, DIAG_OMNI_SLATE_WX_OR_CLASS, DIAG_OMNI_SLATE_SELF_AUDIT_HALT,                       // | || [O.4] AL7_25    ||
    DIAG_OMNI_HUB_HALT, DIAG_OMNI_HUB_EMPTY, DIAG_OMNI_HUB_PARTIAL, DIAG_OMNI_HUB_REGISTRY,                          // | || [O.4] AL7_26    ||
    DIAG_OMNI_LANGS_HUB_HALT, DIAG_OMNI_LANGS_HUB_EMPTY, DIAG_OMNI_LANGS_HUB_PARTIAL,                                // | || [O.4] AL7_27    ||
    DIAG_OMNI_LANGS_HUB_REGISTRY,                                                                                    // | || [O.4] AL7_28    ||
];                                                                                                                 // ==| || [O.4] AL7_END   ||
// || | - - [ Group O.4.2.k: Rung-8 Track & Auditors Suite Capstone Presets (`E/W/I-TRCK-0101..0704`) ] - - - - - - -   | || [GRP] O.4.2.k   ||
/**
 * `[E-TRCK-0101 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Track policy bounds or surface pin.
 */                                                                                                                  // | || [O.4] DOC_T0101 ||
pub const DIAG_TRCK_TYPES_POLICY_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] T0101_1   ||
    DiagLevel::Error, DiagDomain::Track, 101, Tryte5Trunk::Rollback,                                                 // | || [O.4] T0101_2   ||
);                                                                                                                   // | || [O.4] T0101_E   ||
/**
 * `[E-TRCK-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Expected Track count mismatch.
 */                                                                                                                  // | || [O.4] DOC_T0102 ||
pub const DIAG_TRCK_TYPES_COUNT_MISMATCH: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] T0102_1   ||
    DiagLevel::Error, DiagDomain::Track, 102, Tryte5Trunk::TrapBounds,                                               // | || [O.4] T0102_2   ||
);                                                                                                                   // | || [O.4] T0102_E   ||
/**
 * `[I-TRCK-0103 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Staged `0`-byte Track placeholder skipped.
 */                                                                                                                  // | || [O.4] DOC_T0103 ||
pub const DIAG_TRCK_TYPES_STUB_AWAIT: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] T0103_1   ||
    DiagLevel::Info, DiagDomain::Track, 103, Tryte5Trunk::Await,                                                     // | || [O.4] T0103_2   ||
);                                                                                                                   // | || [O.4] T0103_E   ||
/**
 * `[E-TRCK-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `track::types` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_T0104 ||
pub const DIAG_TRCK_TYPES_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] T0104_1   ||
    DiagLevel::Error, DiagDomain::Track, 104, Tryte5Trunk::Halt,                                                     // | || [O.4] T0104_2   ||
);                                                                                                                   // | || [O.4] T0104_E   ||
/**
 * `[E-TRCK-0201 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Track file or manifest read failed.
 */                                                                                                                  // | || [O.4] DOC_T0201 ||
pub const DIAG_TRCK_DISC_IO_READ_FAIL: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] T0201_1   ||
    DiagLevel::Error, DiagDomain::Track, 201, Tryte5Trunk::TrapBus,                                                  // | || [O.4] T0201_2   ||
);                                                                                                                   // | || [O.4] T0201_E   ||
/**
 * `[E-TRCK-0202 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: Traversal or disallowed scan dir.
 */                                                                                                                  // | || [O.4] DOC_T0202 ||
pub const DIAG_TRCK_DISC_TRAVERSAL_OR_SKIP: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] T0202_1   ||
    DiagLevel::Error, DiagDomain::Track, 202, Tryte5Trunk::NullSentinel,                                             // | || [O.4] T0202_2   ||
);                                                                                                                   // | || [O.4] T0202_E   ||
/**
 * `[E-TRCK-0203 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Discovery sort or dedup drift.
 */                                                                                                                  // | || [O.4] DOC_T0203 ||
pub const DIAG_TRCK_DISC_ORDER_OR_DEDUP: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] T0203_1   ||
    DiagLevel::Error, DiagDomain::Track, 203, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] T0203_2   ||
);                                                                                                                   // | || [O.4] T0203_E   ||
/**
 * `[E-TRCK-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `track::discovery` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_T0204 ||
pub const DIAG_TRCK_DISC_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] T0204_1   ||
    DiagLevel::Error, DiagDomain::Track, 204, Tryte5Trunk::Halt,                                                     // | || [O.4] T0204_2   ||
);                                                                                                                   // | || [O.4] T0204_E   ||
/**
 * `[E-TRCK-0301 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unpaired data or `.omni`/`.tape`.
 */                                                                                                                  // | || [O.4] DOC_T0301 ||
pub const DIAG_TRCK_PAIR_ORPHAN_STEM: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] T0301_1   ||
    DiagLevel::Error, DiagDomain::Track, 301, Tryte5Trunk::Rollback,                                                 // | || [O.4] T0301_2   ||
);                                                                                                                   // | || [O.4] T0301_E   ||
/**
 * `[E-TRCK-0302 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `.toml`/`.tablet` id drift.
 */                                                                                                                  // | || [O.4] DOC_T0302 ||
pub const DIAG_TRCK_PAIR_IDENTITY_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] T0302_1   ||
    DiagLevel::Error, DiagDomain::Track, 302, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] T0302_2   ||
);                                                                                                                   // | || [O.4] T0302_E   ||
/**
 * `[E-TRCK-0303 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Duplicate Scripture pair.
 */                                                                                                                  // | || [O.4] DOC_T0303 ||
pub const DIAG_TRCK_PAIR_DUP_SCRIPTURE: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] T0303_1   ||
    DiagLevel::Error, DiagDomain::Track, 303, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] T0303_2   ||
);                                                                                                                   // | || [O.4] T0303_E   ||
/**
 * `[E-TRCK-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `track::pairing` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_T0304 ||
pub const DIAG_TRCK_PAIR_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] T0304_1   ||
    DiagLevel::Error, DiagDomain::Track, 304, Tryte5Trunk::Halt,                                                     // | || [O.4] T0304_2   ||
);                                                                                                                   // | || [O.4] T0304_E   ||
/**
 * `[E-TRCK-0401 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Polyglot `gcc`/`g++` probe fail.
 */                                                                                                                  // | || [O.4] DOC_T0401 ||
pub const DIAG_TRCK_POLY_COMPILER_FAIL: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] T0401_1   ||
    DiagLevel::Error, DiagDomain::Track, 401, Tryte5Trunk::Rollback,                                                 // | || [O.4] T0401_2   ||
);                                                                                                                   // | || [O.4] T0401_E   ||
/**
 * `[E-TRCK-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Polyglot compiler spawn/pipe fail.
 */                                                                                                                  // | || [O.4] DOC_T0402 ||
pub const DIAG_TRCK_POLY_PIPE_OR_SPAWN: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] T0402_1   ||
    DiagLevel::Error, DiagDomain::Track, 402, Tryte5Trunk::TrapBus,                                                  // | || [O.4] T0402_2   ||
);                                                                                                                   // | || [O.4] T0402_E   ||
/**
 * `[E-TRCK-0403 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: C/C++ std flag pin drifted.
 */                                                                                                                  // | || [O.4] DOC_T0403 ||
pub const DIAG_TRCK_POLY_STD_PIN_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] T0403_1   ||
    DiagLevel::Error, DiagDomain::Track, 403, Tryte5Trunk::TrapBounds,                                               // | || [O.4] T0403_2   ||
);                                                                                                                   // | || [O.4] T0403_E   ||
/**
 * `[E-TRCK-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `track::polyglot` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_T0404 ||
pub const DIAG_TRCK_POLY_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] T0404_1   ||
    DiagLevel::Error, DiagDomain::Track, 404, Tryte5Trunk::Halt,                                                     // | || [O.4] T0404_2   ||
);                                                                                                                   // | || [O.4] T0404_E   ||
/**
 * `[E-TRCK-0501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Required Track manifest missing.
 */                                                                                                                  // | || [O.4] DOC_T0501 ||
pub const DIAG_TRCK_SWEEP_MANIFEST_MISSING: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] T0501_1   ||
    DiagLevel::Error, DiagDomain::Track, 501, Tryte5Trunk::Rollback,                                                 // | || [O.4] T0501_2   ||
);                                                                                                                   // | || [O.4] T0501_E   ||
/**
 * `[E-TRCK-0502 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Policy or CMake parity drift.
 */                                                                                                                  // | || [O.4] DOC_T0502 ||
pub const DIAG_TRCK_SWEEP_POLICY_PARITY: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] T0502_1   ||
    DiagLevel::Error, DiagDomain::Track, 502, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] T0502_2   ||
);                                                                                                                   // | || [O.4] T0502_E   ||
/**
 * `[E-TRCK-0503 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Track layer count or audit err.
 */                                                                                                                  // | || [O.4] DOC_T0503 ||
pub const DIAG_TRCK_SWEEP_LAYER_FAULT: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] T0503_1   ||
    DiagLevel::Error, DiagDomain::Track, 503, Tryte5Trunk::TrapBounds,                                               // | || [O.4] T0503_2   ||
);                                                                                                                   // | || [O.4] T0503_E   ||
/**
 * `[E-TRCK-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `track::sweep` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_T0504 ||
pub const DIAG_TRCK_SWEEP_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] T0504_1   ||
    DiagLevel::Error, DiagDomain::Track, 504, Tryte5Trunk::Halt,                                                     // | || [O.4] T0504_2   ||
);                                                                                                                   // | || [O.4] T0504_E   ||
/**
 * `[E-TRCK-0601 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `auditors::track` hub self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_T0601 ||
pub const DIAG_TRCK_HUB_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                               // | || [O.4] T0601_1   ||
    DiagLevel::Error, DiagDomain::Track, 601, Tryte5Trunk::Halt,                                                     // | || [O.4] T0601_2   ||
);                                                                                                                   // | || [O.4] T0601_E   ||
/**
 * `[E-TRCK-0602 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero ready `track/` child leaves.
 */                                                                                                                  // | || [O.4] DOC_T0602 ||
pub const DIAG_TRCK_HUB_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] T0602_1   ||
    DiagLevel::Error, DiagDomain::Track, 602, Tryte5Trunk::Rollback,                                                 // | || [O.4] T0602_2   ||
);                                                                                                                   // | || [O.4] T0602_E   ||
/**
 * `[W-TRCK-0603 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial `track/` mask (`0 < act < 0x1F`).
 */                                                                                                                  // | || [O.4] DOC_T0603 ||
pub const DIAG_TRCK_HUB_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] T0603_1   ||
    DiagLevel::Warn, DiagDomain::Track, 603, Tryte5Trunk::Await,                                                     // | || [O.4] T0603_2   ||
);                                                                                                                   // | || [O.4] T0603_E   ||
/**
 * `[E-TRCK-0604 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `track/` 5-leaf roster drift.
 */                                                                                                                  // | || [O.4] DOC_T0604 ||
pub const DIAG_TRCK_HUB_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] T0604_1   ||
    DiagLevel::Error, DiagDomain::Track, 604, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] T0604_2   ||
);                                                                                                                   // | || [O.4] T0604_E   ||
/**
 * `[E-TRCK-0701 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `auditors/` 3-wing hub self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_T0701 ||
pub const DIAG_TRCK_SUITE_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] T0701_1   ||
    DiagLevel::Error, DiagDomain::Track, 701, Tryte5Trunk::Halt,                                                     // | || [O.4] T0701_2   ||
);                                                                                                                   // | || [O.4] T0701_E   ||
/**
 * `[E-TRCK-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero ready `auditors/` wing hubs.
 */                                                                                                                  // | || [O.4] DOC_T0702 ||
pub const DIAG_TRCK_SUITE_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] T0702_1   ||
    DiagLevel::Error, DiagDomain::Track, 702, Tryte5Trunk::Rollback,                                                 // | || [O.4] T0702_2   ||
);                                                                                                                   // | || [O.4] T0702_E   ||
/**
 * `[W-TRCK-0703 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial `auditors/` wing mask (`< 0x07`).
 */                                                                                                                  // | || [O.4] DOC_T0703 ||
pub const DIAG_TRCK_SUITE_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] T0703_1   ||
    DiagLevel::Warn, DiagDomain::Track, 703, Tryte5Trunk::Await,                                                     // | || [O.4] T0703_2   ||
);                                                                                                                   // | || [O.4] T0703_E   ||
/**
 * `[E-TRCK-0704 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: 23-capsule roster drift.
 */                                                                                                                  // | || [O.4] DOC_T0704 ||
pub const DIAG_TRCK_SUITE_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] T0704_1   ||
    DiagLevel::Error, DiagDomain::Track, 704, Tryte5Trunk::TrapParityCrc,                                            // | || [O.4] T0704_2   ||
);                                                                                                                   // | || [O.4] T0704_E   ||
/**
 * Authoritative table of all `28` distinct `(DiagDomain, subcode)` presets across Rung `8`.
 *
 * Covers `track/{types,discovery,pairing,polyglot,sweep,mod}.rs` (`0101..0604`) and the
 * `23`-capsule `auditors/mod.rs` capstone portal (`0701..0704`).
 *
 * # Value & Invariants
 * - Exact length `28` (`[OmniDiagCode; 28]`); verified valid, non-`TrapReserved` (`!= 254`), and
 *   pairwise disjoint internally and against all sibling rung tables in Block 4.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: invalid entry or `(domain, subcode)`
 *   collision detected by [`codes_self_audit`].
 */                                                                                                                  // | || [O.4] DOC_AL8   ||
pub const ALL_RUNG8_TRACK_DIAG_CODES: [OmniDiagCode; 28] = [                                                         // | || [O.4] AL8_00    ||
    DIAG_TRCK_TYPES_POLICY_DRIFT, DIAG_TRCK_TYPES_COUNT_MISMATCH, DIAG_TRCK_TYPES_STUB_AWAIT,                        // | || [O.4] AL8_01    ||
    DIAG_TRCK_TYPES_SELF_AUDIT_HALT, DIAG_TRCK_DISC_IO_READ_FAIL, DIAG_TRCK_DISC_TRAVERSAL_OR_SKIP,                  // | || [O.4] AL8_02    ||
    DIAG_TRCK_DISC_ORDER_OR_DEDUP, DIAG_TRCK_DISC_SELF_AUDIT_HALT, DIAG_TRCK_PAIR_ORPHAN_STEM,                       // | || [O.4] AL8_03    ||
    DIAG_TRCK_PAIR_IDENTITY_DRIFT, DIAG_TRCK_PAIR_DUP_SCRIPTURE, DIAG_TRCK_PAIR_SELF_AUDIT_HALT,                     // | || [O.4] AL8_04    ||
    DIAG_TRCK_POLY_COMPILER_FAIL, DIAG_TRCK_POLY_PIPE_OR_SPAWN, DIAG_TRCK_POLY_STD_PIN_DRIFT,                        // | || [O.4] AL8_05    ||
    DIAG_TRCK_POLY_SELF_AUDIT_HALT, DIAG_TRCK_SWEEP_MANIFEST_MISSING,                                                // | || [O.4] AL8_06    ||
    DIAG_TRCK_SWEEP_POLICY_PARITY, DIAG_TRCK_SWEEP_LAYER_FAULT, DIAG_TRCK_SWEEP_SELF_AUDIT_HALT,                     // | || [O.4] AL8_07    ||
    DIAG_TRCK_HUB_HALT, DIAG_TRCK_HUB_EMPTY, DIAG_TRCK_HUB_PARTIAL, DIAG_TRCK_HUB_REGISTRY,                          // | || [O.4] AL8_08    ||
    DIAG_TRCK_SUITE_HALT, DIAG_TRCK_SUITE_EMPTY, DIAG_TRCK_SUITE_PARTIAL, DIAG_TRCK_SUITE_REGISTRY,                  // | || [O.4] AL8_09    ||
];                                                                                                                 // ==| || [O.4] AL8_END   ||
// || | - - [ Group O.4.2.l: Wing-7A Option A Formatter Presets (`E/W/I-FMT-0101..0704`) ] - - - - - - - - - - - - - -  | || [GRP] O.4.2.l   ||
/**
 * `[E-FMT-0101 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Profile count or route drift.
 */                                                                                                                  // | || [O.4] DOC_M0101 ||
pub const DIAG_FMT_TYPES_COUNT_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] M0101_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 101, Tryte5Trunk::TrapParityCrc,                                              // | || [O.4] M0101_2   ||
);                                                                                                                   // | || [O.4] M0101_E   ||
/**
 * `[E-FMT-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Alignment pct or posture fault.
 */                                                                                                                  // | || [O.4] DOC_M0102 ||
pub const DIAG_FMT_TYPES_POSTURE_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] M0102_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 102, Tryte5Trunk::TrapBounds,                                                 // | || [O.4] M0102_2   ||
);                                                                                                                   // | || [O.4] M0102_E   ||
/**
 * `[I-FMT-0103 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Untemplated legacy buffer skipped cleanly.
 */                                                                                                                  // | || [O.4] DOC_M0103 ||
pub const DIAG_FMT_TYPES_LEGACY_AWAIT: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] M0103_1   ||
    DiagLevel::Info, DiagDomain::Fmt, 103, Tryte5Trunk::Await,                                                       // | || [O.4] M0103_2   ||
);                                                                                                                   // | || [O.4] M0103_E   ||
/**
 * `[E-FMT-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `fmt::types` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_M0104 ||
pub const DIAG_FMT_TYPES_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] M0104_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 104, Tryte5Trunk::Halt,                                                       // | || [O.4] M0104_2   ||
);                                                                                                                   // | || [O.4] M0104_E   ||
/**
 * `[E-FMT-0201 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `--tolerance` outside `1..=24`.
 */                                                                                                                  // | || [O.4] DOC_M0201 ||
pub const DIAG_FMT_ZONES_BAD_TOLERANCE: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] M0201_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 201, Tryte5Trunk::TrapBounds,                                                 // | || [O.4] M0201_2   ||
);                                                                                                                   // | || [O.4] M0201_E   ||
/**
 * `[E-FMT-0202 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Pillar or room wall coord err.
 */                                                                                                                  // | || [O.4] DOC_M0202 ||
pub const DIAG_FMT_ZONES_PILLAR_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] M0202_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 202, Tryte5Trunk::TrapParityCrc,                                              // | || [O.4] M0202_2   ||
);                                                                                                                   // | || [O.4] M0202_E   ||
/**
 * `[E-FMT-0203 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Landmark or Z-relief scanner err.
 */                                                                                                                  // | || [O.4] DOC_M0203 ||
pub const DIAG_FMT_ZONES_LANDMARK_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] M0203_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 203, Tryte5Trunk::Rollback,                                                   // | || [O.4] M0203_2   ||
);                                                                                                                   // | || [O.4] M0203_E   ||
/**
 * `[E-FMT-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `fmt::zones` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_M0204 ||
pub const DIAG_FMT_ZONES_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] M0204_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 204, Tryte5Trunk::Halt,                                                       // | || [O.4] M0204_2   ||
);                                                                                                                   // | || [O.4] M0204_E   ||
/**
 * `[E-FMT-0301 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Template missing cap or BLOCK N.
 */                                                                                                                  // | || [O.4] DOC_M0301 ||
pub const DIAG_FMT_PROF_MISSING_CAP_OR_BLK: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] M0301_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 301, Tryte5Trunk::TrapBounds,                                                 // | || [O.4] M0301_2   ||
);                                                                                                                   // | || [O.4] M0301_E   ||
/**
 * `[E-FMT-0302 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Template width or doc fault.
 */                                                                                                                  // | || [O.4] DOC_M0302 ||
pub const DIAG_FMT_PROF_GEOM_OR_DOC_ERR: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] M0302_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 302, Tryte5Trunk::TrapParityCrc,                                              // | || [O.4] M0302_2   ||
);                                                                                                                   // | || [O.4] M0302_E   ||
/**
 * `[E-FMT-0303 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Disk template file read failed.
 */                                                                                                                  // | || [O.4] DOC_M0303 ||
pub const DIAG_FMT_PROF_DISK_READ_FAIL: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] M0303_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 303, Tryte5Trunk::TrapBus,                                                    // | || [O.4] M0303_2   ||
);                                                                                                                   // | || [O.4] M0303_E   ||
/**
 * `[E-FMT-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `fmt::profiles` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_M0304 ||
pub const DIAG_FMT_PROF_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] M0304_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 304, Tryte5Trunk::Halt,                                                       // | || [O.4] M0304_2   ||
);                                                                                                                   // | || [O.4] M0304_E   ||
/**
 * `[E-FMT-0401 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Zone3/Zone4 or box overflow.
 */                                                                                                                  // | || [O.4] DOC_M0401 ||
pub const DIAG_FMT_REPAIR_ZONE3_OR_4_OVER: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] M0401_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 401, Tryte5Trunk::TrapBounds,                                                 // | || [O.4] M0401_2   ||
);                                                                                                                   // | || [O.4] M0401_E   ||
/**
 * `[E-FMT-0402 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unrecognized or over-tol drift row.
 */                                                                                                                  // | || [O.4] DOC_M0402 ||
pub const DIAG_FMT_REPAIR_UNRECOGNIZED_ROW: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] M0402_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 402, Tryte5Trunk::Rollback,                                                   // | || [O.4] M0402_2   ||
);                                                                                                                   // | || [O.4] M0402_E   ||
/**
 * `[E-FMT-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: C `\` or Makefile TAB error.
 */                                                                                                                  // | || [O.4] DOC_M0403 ||
pub const DIAG_FMT_REPAIR_FORBIDDEN_TOKEN: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] M0403_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 403, Tryte5Trunk::TrapParityCrc,                                              // | || [O.4] M0403_2   ||
);                                                                                                                   // | || [O.4] M0403_E   ||
/**
 * `[E-FMT-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `fmt::repair` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_M0404 ||
pub const DIAG_FMT_REPAIR_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] M0404_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 404, Tryte5Trunk::Halt,                                                       // | || [O.4] M0404_2   ||
);                                                                                                                   // | || [O.4] M0404_E   ||
/**
 * `[W-FMT-0501 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Missing Bedrock template landmark(s).
 */                                                                                                                  // | || [O.4] DOC_M0501 ||
pub const DIAG_FMT_ASSESS_LANDMARK_MISSING: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] M0501_1   ||
    DiagLevel::Warn, DiagDomain::Fmt, 501, Tryte5Trunk::Await,                                                       // | || [O.4] M0501_2   ||
);                                                                                                                   // | || [O.4] M0501_E   ||
/**
 * `[E-FMT-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: DriftedTemplate blocking fault.
 */                                                                                                                  // | || [O.4] DOC_M0502 ||
pub const DIAG_FMT_ASSESS_DRIFTED_POSTURE: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] M0502_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 502, Tryte5Trunk::TrapBounds,                                                 // | || [O.4] M0502_2   ||
);                                                                                                                   // | || [O.4] M0502_E   ||
/**
 * `[I-FMT-0503 | Tryte5 245/0xF5 Await | 0:AWAIT]`: `1..4`-block `OnTemplateFragment` scored.
 */                                                                                                                  // | || [O.4] DOC_M0503 ||
pub const DIAG_FMT_ASSESS_FRAGMENT_NOTICE: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] M0503_1   ||
    DiagLevel::Info, DiagDomain::Fmt, 503, Tryte5Trunk::Await,                                                       // | || [O.4] M0503_2   ||
);                                                                                                                   // | || [O.4] M0503_E   ||
/**
 * `[E-FMT-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `fmt::assess` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_M0504 ||
pub const DIAG_FMT_ASSESS_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] M0504_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 504, Tryte5Trunk::Halt,                                                       // | || [O.4] M0504_2   ||
);                                                                                                                   // | || [O.4] M0504_E   ||
/**
 * `[E-FMT-0601 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Tier-3 locked witness or non-ASCII byte.
 */                                                                                                                  // | || [O.4] DOC_M0601 ||
pub const DIAG_FMT_ENGINE_TIER3_LOCKED: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] M0601_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 601, Tryte5Trunk::Halt,                                                       // | || [O.4] M0601_2   ||
);                                                                                                                   // | || [O.4] M0601_E   ||
/**
 * `[E-FMT-0602 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Tier-1 spacing or CRLF diff.
 */                                                                                                                  // | || [O.4] DOC_M0602 ||
pub const DIAG_FMT_ENGINE_DRIFT_PENDING: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] M0602_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 602, Tryte5Trunk::TrapBounds,                                                 // | || [O.4] M0602_2   ||
);                                                                                                                   // | || [O.4] M0602_E   ||
/**
 * `[E-FMT-0603 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Formatter file read/write I/O fail.
 */                                                                                                                  // | || [O.4] DOC_M0603 ||
pub const DIAG_FMT_ENGINE_IO_READ_WRITE: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] M0603_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 603, Tryte5Trunk::TrapBus,                                                    // | || [O.4] M0603_2   ||
);                                                                                                                   // | || [O.4] M0603_E   ||
/**
 * `[E-FMT-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `fmt::engine` self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_M0604 ||
pub const DIAG_FMT_ENGINE_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] M0604_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 604, Tryte5Trunk::Halt,                                                       // | || [O.4] M0604_2   ||
);                                                                                                                   // | || [O.4] M0604_E   ||
/**
 * `[E-FMT-0701 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `omnicheck::fmt` hub self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_M0701 ||
pub const DIAG_FMT_HUB_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                                // | || [O.4] M0701_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 701, Tryte5Trunk::Halt,                                                       // | || [O.4] M0701_2   ||
);                                                                                                                   // | || [O.4] M0701_E   ||
/**
 * `[E-FMT-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero ready `fmt/` child leaves.
 */                                                                                                                  // | || [O.4] DOC_M0702 ||
pub const DIAG_FMT_HUB_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                               // | || [O.4] M0702_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 702, Tryte5Trunk::Rollback,                                                   // | || [O.4] M0702_2   ||
);                                                                                                                   // | || [O.4] M0702_E   ||
/**
 * `[W-FMT-0703 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial `fmt/` mask (`0 < active < 0x3F`).
 */                                                                                                                  // | || [O.4] DOC_M0703 ||
pub const DIAG_FMT_HUB_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] M0703_1   ||
    DiagLevel::Warn, DiagDomain::Fmt, 703, Tryte5Trunk::Await,                                                       // | || [O.4] M0703_2   ||
);                                                                                                                   // | || [O.4] M0703_E   ||
/**
 * `[E-FMT-0704 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `fmt/` roster or profile drift.
 */                                                                                                                  // | || [O.4] DOC_M0704 ||
pub const DIAG_FMT_HUB_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] M0704_1   ||
    DiagLevel::Error, DiagDomain::Fmt, 704, Tryte5Trunk::TrapParityCrc,                                              // | || [O.4] M0704_2   ||
);                                                                                                                   // | || [O.4] M0704_E   ||
/**
 * Authoritative table of all `28` distinct `(DiagDomain, subcode)` presets across Wing `7A`.
 *
 * Covers `fmt/{types,zones,profiles,repair,assess,engine,mod}.rs` (`0101..0704`).
 *
 * # Value & Invariants
 * - Exact length `28` (`[OmniDiagCode; 28]`); verified valid, non-`TrapReserved` (`!= 254`), and
 *   pairwise disjoint internally and against all sibling rung tables in Block 4.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: invalid entry or `(domain, subcode)`
 *   collision detected by [`codes_self_audit`].
 */                                                                                                                  // | || [O.4] DOC_AL7A  ||
pub const ALL_RUNG7A_FMT_DIAG_CODES: [OmniDiagCode; 28] = [                                                          // | || [O.4] AL7A_00   ||
    DIAG_FMT_TYPES_COUNT_DRIFT, DIAG_FMT_TYPES_POSTURE_DRIFT, DIAG_FMT_TYPES_LEGACY_AWAIT,                           // | || [O.4] AL7A_01   ||
    DIAG_FMT_TYPES_SELF_AUDIT_HALT, DIAG_FMT_ZONES_BAD_TOLERANCE, DIAG_FMT_ZONES_PILLAR_DRIFT,                       // | || [O.4] AL7A_02   ||
    DIAG_FMT_ZONES_LANDMARK_DRIFT, DIAG_FMT_ZONES_SELF_AUDIT_HALT,                                                   // | || [O.4] AL7A_03   ||
    DIAG_FMT_PROF_MISSING_CAP_OR_BLK, DIAG_FMT_PROF_GEOM_OR_DOC_ERR, DIAG_FMT_PROF_DISK_READ_FAIL,                   // | || [O.4] AL7A_04   ||
    DIAG_FMT_PROF_SELF_AUDIT_HALT, DIAG_FMT_REPAIR_ZONE3_OR_4_OVER,                                                  // | || [O.4] AL7A_05   ||
    DIAG_FMT_REPAIR_UNRECOGNIZED_ROW, DIAG_FMT_REPAIR_FORBIDDEN_TOKEN,                                               // | || [O.4] AL7A_06   ||
    DIAG_FMT_REPAIR_SELF_AUDIT_HALT, DIAG_FMT_ASSESS_LANDMARK_MISSING,                                               // | || [O.4] AL7A_07   ||
    DIAG_FMT_ASSESS_DRIFTED_POSTURE, DIAG_FMT_ASSESS_FRAGMENT_NOTICE,                                                // | || [O.4] AL7A_08   ||
    DIAG_FMT_ASSESS_SELF_AUDIT_HALT, DIAG_FMT_ENGINE_TIER3_LOCKED, DIAG_FMT_ENGINE_DRIFT_PENDING,                    // | || [O.4] AL7A_09   ||
    DIAG_FMT_ENGINE_IO_READ_WRITE, DIAG_FMT_ENGINE_SELF_AUDIT_HALT, DIAG_FMT_HUB_HALT,                               // | || [O.4] AL7A_10   ||
    DIAG_FMT_HUB_EMPTY, DIAG_FMT_HUB_PARTIAL, DIAG_FMT_HUB_REGISTRY,                                                 // | || [O.4] AL7A_11   ||
];                                                                                                                 // ==| || [O.4] AL7A_END  ||
// || | - - [ Group O.4.2.m: Rungs 9..11 CLI, Lib & Bin Presets (`E/W/I/T-CLI-0101..1104`) ] - - - - - - - - - - - - -  | || [GRP] O.4.2.m   ||
/** `[E-CLI-0101 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Unknown CLI option or bad cluster. */                    // | || [O.4] DOC_C0101 ||
pub const DIAG_CLI_ARGS_UNKNOWN_FLAG: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] C0101_1   ||
    DiagLevel::Error, DiagDomain::Cli, 101, Tryte5Trunk::TrapBus,                                                    // | || [O.4] C0101_2   ||
);                                                                                                                   // | || [O.4] C0101_E   ||
/** `[E-CLI-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Missing/excess CLI operands. */                       // | || [O.4] DOC_C0102 ||
pub const DIAG_CLI_ARGS_BAD_ARITY: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] C0102_1   ||
    DiagLevel::Error, DiagDomain::Cli, 102, Tryte5Trunk::TrapBounds,                                                 // | || [O.4] C0102_2   ||
);                                                                                                                   // | || [O.4] C0102_E   ||
/** `[E-CLI-0103 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Invalid flag value or clash. */                         // | || [O.4] DOC_C0103 ||
pub const DIAG_CLI_ARGS_BAD_VALUE: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] C0103_1   ||
    DiagLevel::Error, DiagDomain::Cli, 103, Tryte5Trunk::Rollback,                                                   // | || [O.4] C0103_2   ||
);                                                                                                                   // | || [O.4] C0103_E   ||
/** `[E-CLI-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `cli::args` self-audit tripwire. */                           // | || [O.4] DOC_C0104 ||
pub const DIAG_CLI_ARGS_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] C0104_1   ||
    DiagLevel::Error, DiagDomain::Cli, 104, Tryte5Trunk::Halt,                                                       // | || [O.4] C0104_2   ||
);                                                                                                                   // | || [O.4] C0104_E   ||
/** `[E-CLI-0201 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Directory bundle read failure. */                        // | || [O.4] DOC_C0201 ||
pub const DIAG_CLI_BUNDLE_READ_FAIL: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] C0201_1   ||
    DiagLevel::Error, DiagDomain::Cli, 201, Tryte5Trunk::TrapBus,                                                    // | || [O.4] C0201_2   ||
);                                                                                                                   // | || [O.4] C0201_E   ||
/** `[E-CLI-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Directory bundle has 0 matches. */                    // | || [O.4] DOC_C0202 ||
pub const DIAG_CLI_BUNDLE_EMPTY_DIR: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] C0202_1   ||
    DiagLevel::Error, DiagDomain::Cli, 202, Tryte5Trunk::TrapBounds,                                                 // | || [O.4] C0202_2   ||
);                                                                                                                   // | || [O.4] C0202_E   ||
/** `[I-CLI-0203 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Non-matching bundle entries skipped. */                        // | || [O.4] DOC_C0203 ||
pub const DIAG_CLI_BUNDLE_SKIP_NOTICE: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] C0203_1   ||
    DiagLevel::Info, DiagDomain::Cli, 203, Tryte5Trunk::Await,                                                       // | || [O.4] C0203_2   ||
);                                                                                                                   // | || [O.4] C0203_E   ||
/** `[E-CLI-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `cli::bundles` self-audit tripwire. */                        // | || [O.4] DOC_C0204 ||
pub const DIAG_CLI_BUNDLE_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] C0204_1   ||
    DiagLevel::Error, DiagDomain::Cli, 204, Tryte5Trunk::Halt,                                                       // | || [O.4] C0204_2   ||
);                                                                                                                   // | || [O.4] C0204_E   ||
/** `[E-CLI-0301 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `--strict` promoted warnings. */                        // | || [O.4] DOC_C0301 ||
pub const DIAG_CLI_RENDER_STRICT_PROMOTE: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] C0301_1   ||
    DiagLevel::Error, DiagDomain::Cli, 301, Tryte5Trunk::Rollback,                                                   // | || [O.4] C0301_2   ||
);                                                                                                                   // | || [O.4] C0301_E   ||
/** `[E-CLI-0302 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: CLI output sink write error. */                          // | || [O.4] DOC_C0302 ||
pub const DIAG_CLI_RENDER_WRITE_FAIL: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] C0302_1   ||
    DiagLevel::Error, DiagDomain::Cli, 302, Tryte5Trunk::TrapBus,                                                    // | || [O.4] C0302_2   ||
);                                                                                                                   // | || [O.4] C0302_E   ||
/** `[I-CLI-0303 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Help or version topic rendered cleanly. */                     // | || [O.4] DOC_C0303 ||
pub const DIAG_CLI_RENDER_HELP_AWAIT: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] C0303_1   ||
    DiagLevel::Info, DiagDomain::Cli, 303, Tryte5Trunk::Await,                                                       // | || [O.4] C0303_2   ||
);                                                                                                                   // | || [O.4] C0303_E   ||
/** `[E-CLI-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `cli::render` self-audit tripwire. */                         // | || [O.4] DOC_C0304 ||
pub const DIAG_CLI_RENDER_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] C0304_1   ||
    DiagLevel::Error, DiagDomain::Cli, 304, Tryte5Trunk::Halt,                                                       // | || [O.4] C0304_2   ||
);                                                                                                                   // | || [O.4] C0304_E   ||
/** `[E-CLI-0401 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Track 3 store or file absent. */                         // | || [O.4] DOC_C0401 ||
pub const DIAG_CLI_SEAL_MISSING_STORE: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] C0401_1   ||
    DiagLevel::Error, DiagDomain::Cli, 401, Tryte5Trunk::TrapBus,                                                    // | || [O.4] C0401_2   ||
);                                                                                                                   // | || [O.4] C0401_E   ||
/** `[E-CLI-0402 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Pre-mint Rev 5 gate rejected. */                        // | || [O.4] DOC_C0402 ||
pub const DIAG_CLI_SEAL_PREMINT_REJECT: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] C0402_1   ||
    DiagLevel::Error, DiagDomain::Cli, 402, Tryte5Trunk::Rollback,                                                   // | || [O.4] C0402_2   ||
);                                                                                                                   // | || [O.4] C0402_E   ||
/** `[E-CLI-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Ledger or seal token fault. */                     // | || [O.4] DOC_C0403 ||
pub const DIAG_CLI_SEAL_LEDGER_OR_TOKEN: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] C0403_1   ||
    DiagLevel::Error, DiagDomain::Cli, 403, Tryte5Trunk::TrapParityCrc,                                              // | || [O.4] C0403_2   ||
);                                                                                                                   // | || [O.4] C0403_E   ||
/** `[E-CLI-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `cli::seal_cmd` Mode A/B audit halt. */                       // | || [O.4] DOC_C0404 ||
pub const DIAG_CLI_SEAL_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] C0404_1   ||
    DiagLevel::Error, DiagDomain::Cli, 404, Tryte5Trunk::Halt,                                                       // | || [O.4] C0404_2   ||
);                                                                                                                   // | || [O.4] C0404_E   ||
/** `[E-CLI-0501 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Unrecognized CLI command verb. */                        // | || [O.4] DOC_C0501 ||
pub const DIAG_CLI_CATALOG_UNKNOWN_CMD: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] C0501_1   ||
    DiagLevel::Error, DiagDomain::Cli, 501, Tryte5Trunk::TrapBus,                                                    // | || [O.4] C0501_2   ||
);                                                                                                                   // | || [O.4] C0501_E   ||
/** `[E-CLI-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Subcommand arity mismatch. */                         // | || [O.4] DOC_C0502 ||
pub const DIAG_CLI_CATALOG_ARITY_MISMATCH: OmniDiagCode = OmniDiagCode::with_trunk(                                  // | || [O.4] C0502_1   ||
    DiagLevel::Error, DiagDomain::Cli, 502, Tryte5Trunk::TrapBounds,                                                 // | || [O.4] C0502_2   ||
);                                                                                                                   // | || [O.4] C0502_E   ||
/** `[I-CLI-0503 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Catalog topic help or list resolved. */                        // | || [O.4] DOC_C0503 ||
pub const DIAG_CLI_CATALOG_HELP_TOPIC: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] C0503_1   ||
    DiagLevel::Info, DiagDomain::Cli, 503, Tryte5Trunk::Await,                                                       // | || [O.4] C0503_2   ||
);                                                                                                                   // | || [O.4] C0503_E   ||
/** `[E-CLI-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `cli::catalog` 23-auditor audit halt. */                      // | || [O.4] DOC_C0504 ||
pub const DIAG_CLI_CATALOG_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] C0504_1   ||
    DiagLevel::Error, DiagDomain::Cli, 504, Tryte5Trunk::Halt,                                                       // | || [O.4] C0504_2   ||
);                                                                                                                   // | || [O.4] C0504_E   ||
/** `[E-CLI-0601 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Target file read fail in dispatch. */                    // | || [O.4] DOC_C0601 ||
pub const DIAG_CLI_DISPATCH_FILE_READ: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] C0601_1   ||
    DiagLevel::Error, DiagDomain::Cli, 601, Tryte5Trunk::TrapBus,                                                    // | || [O.4] C0601_2   ||
);                                                                                                                   // | || [O.4] C0601_E   ||
/** `[E-CLI-0602 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Fmt template dir load error. */                         // | || [O.4] DOC_C0602 ||
pub const DIAG_CLI_DISPATCH_TEMPLATE_ERR: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] C0602_1   ||
    DiagLevel::Error, DiagDomain::Cli, 602, Tryte5Trunk::Rollback,                                                   // | || [O.4] C0602_2   ||
);                                                                                                                   // | || [O.4] C0602_E   ||
/** `[E-CLI-0603 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Dispatched check failed. */                             // | || [O.4] DOC_C0603 ||
pub const DIAG_CLI_DISPATCH_VERDICT_FAIL: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] C0603_1   ||
    DiagLevel::Error, DiagDomain::Cli, 603, Tryte5Trunk::Rollback,                                                   // | || [O.4] C0603_2   ||
);                                                                                                                   // | || [O.4] C0603_E   ||
/** `[E-CLI-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `cli::dispatch` self-audit tripwire. */                       // | || [O.4] DOC_C0604 ||
pub const DIAG_CLI_DISPATCH_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                // | || [O.4] C0604_1   ||
    DiagLevel::Error, DiagDomain::Cli, 604, Tryte5Trunk::Halt,                                                       // | || [O.4] C0604_2   ||
);                                                                                                                   // | || [O.4] C0604_E   ||
/** `[E-CLI-0701 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Unknown `omnitool` stage token. */                       // | || [O.4] DOC_C0701 ||
pub const DIAG_CLI_CHAIN_UNKNOWN_STAGE: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] C0701_1   ||
    DiagLevel::Error, DiagDomain::Cli, 701, Tryte5Trunk::TrapBus,                                                    // | || [O.4] C0701_2   ||
);                                                                                                                   // | || [O.4] C0701_E   ||
/** `[E-CLI-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `omnitool` chain stage failed. */                       // | || [O.4] DOC_C0702 ||
pub const DIAG_CLI_CHAIN_STAGE_ROLLBACK: OmniDiagCode = OmniDiagCode::with_trunk(                                    // | || [O.4] C0702_1   ||
    DiagLevel::Error, DiagDomain::Cli, 702, Tryte5Trunk::Rollback,                                                   // | || [O.4] C0702_2   ||
);                                                                                                                   // | || [O.4] C0702_E   ||
/** `[I-CLI-0703 | Tryte5 245/0xF5 Await | 0:AWAIT]`: `omnitool` stages/help inquiry clean. */                       // | || [O.4] DOC_C0703 ||
pub const DIAG_CLI_CHAIN_LIST_AWAIT: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] C0703_1   ||
    DiagLevel::Info, DiagDomain::Cli, 703, Tryte5Trunk::Await,                                                       // | || [O.4] C0703_2   ||
);                                                                                                                   // | || [O.4] C0703_E   ||
/** `[E-CLI-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `cli::toolchain` self-audit halt. */                          // | || [O.4] DOC_C0704 ||
pub const DIAG_CLI_CHAIN_SELF_AUDIT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                   // | || [O.4] C0704_1   ||
    DiagLevel::Error, DiagDomain::Cli, 704, Tryte5Trunk::Halt,                                                       // | || [O.4] C0704_2   ||
);                                                                                                                   // | || [O.4] C0704_E   ||
/** `[E-CLI-0801 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-9 `cli/` hub self-audit halt. */                         // | || [O.4] DOC_C0801 ||
pub const DIAG_CLI_HUB_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                                // | || [O.4] C0801_1   ||
    DiagLevel::Error, DiagDomain::Cli, 801, Tryte5Trunk::Halt,                                                       // | || [O.4] C0801_2   ||
);                                                                                                                   // | || [O.4] C0801_E   ||
/** `[E-CLI-0802 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero ready Rung-9 CLI leaves. */                        // | || [O.4] DOC_C0802 ||
pub const DIAG_CLI_HUB_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                               // | || [O.4] C0802_1   ||
    DiagLevel::Error, DiagDomain::Cli, 802, Tryte5Trunk::Rollback,                                                   // | || [O.4] C0802_2   ||
);                                                                                                                   // | || [O.4] C0802_E   ||
/** `[W-CLI-0803 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial Rung-9 CLI leaf mask (`<0x7F`). */                     // | || [O.4] DOC_C0803 ||
pub const DIAG_CLI_HUB_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                             // | || [O.4] C0803_1   ||
    DiagLevel::Warn, DiagDomain::Cli, 803, Tryte5Trunk::Await,                                                       // | || [O.4] C0803_2   ||
);                                                                                                                   // | || [O.4] C0803_E   ||
/** `[E-CLI-0804 | Tryte5 251/0xFB TrapParityCrc | NULL:HALT]`: `CLI_SUBMODULES` drift. */                           // | || [O.4] DOC_C0804 ||
pub const DIAG_CLI_HUB_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] C0804_1   ||
    DiagLevel::Error, DiagDomain::Cli, 804, Tryte5Trunk::TrapParityCrc,                                              // | || [O.4] C0804_2   ||
);                                                                                                                   // | || [O.4] C0804_E   ||
/** `[E-CLI-0901 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Crate self-read failed in `lib`. */                      // | || [O.4] DOC_C0901 ||
pub const DIAG_LIB_SELF_READ_FAIL: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] C0901_1   ||
    DiagLevel::Error, DiagDomain::Cli, 901, Tryte5Trunk::TrapBus,                                                    // | || [O.4] C0901_2   ||
);                                                                                                                   // | || [O.4] C0901_E   ||
/** `[E-CLI-0902 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Disk rules != builtin. */                          // | || [O.4] DOC_C0902 ||
pub const DIAG_LIB_RULE_PARITY_DRIFT: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] C0902_1   ||
    DiagLevel::Error, DiagDomain::Cli, 902, Tryte5Trunk::TrapParityCrc,                                              // | || [O.4] C0902_2   ||
);                                                                                                                   // | || [O.4] C0902_E   ||
/** `[E-CLI-0903 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Crate preflight section failed. */                      // | || [O.4] DOC_C0903 ||
pub const DIAG_LIB_PREFLIGHT_ROLLBACK: OmniDiagCode = OmniDiagCode::with_trunk(                                      // | || [O.4] C0903_1   ||
    DiagLevel::Error, DiagDomain::Cli, 903, Tryte5Trunk::Rollback,                                                   // | || [O.4] C0903_2   ||
);                                                                                                                   // | || [O.4] C0903_E   ||
/** `[E-CLI-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `lib::audit_library_invariants` halt. */                      // | || [O.4] DOC_C0904 ||
pub const DIAG_LIB_INVARIANTS_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                         // | || [O.4] C0904_1   ||
    DiagLevel::Error, DiagDomain::Cli, 904, Tryte5Trunk::Halt,                                                       // | || [O.4] C0904_2   ||
);                                                                                                                   // | || [O.4] C0904_E   ||
/** `[T-CLI-1001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: `omnicheck` bin exited clean (`0`). */                    // | || [O.4] DOC_C1001 ||
pub const DIAG_MAIN_BIN_PROCEED: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] C1001_1   ||
    DiagLevel::Trace, DiagDomain::Cli, 1001, Tryte5Trunk::Proceed,                                                   // | || [O.4] C1001_2   ||
);                                                                                                                   // | || [O.4] C1001_E   ||
/** `[E-CLI-1002 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: `omnicheck` CLI usage (`exit 2`). */                     // | || [O.4] DOC_C1002 ||
pub const DIAG_MAIN_BIN_USAGE: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] C1002_1   ||
    DiagLevel::Error, DiagDomain::Cli, 1002, Tryte5Trunk::TrapBus,                                                   // | || [O.4] C1002_2   ||
);                                                                                                                   // | || [O.4] C1002_E   ||
/** `[E-CLI-1003 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `omnicheck` check fault (`1`). */                       // | || [O.4] DOC_C1003 ||
pub const DIAG_MAIN_BIN_ROLLBACK: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] C1003_1   ||
    DiagLevel::Error, DiagDomain::Cli, 1003, Tryte5Trunk::Rollback,                                                  // | || [O.4] C1003_2   ||
);                                                                                                                   // | || [O.4] C1003_E   ||
/** `[E-CLI-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `omnicheck` bin preflight lockout. */                         // | || [O.4] DOC_C1004 ||
pub const DIAG_MAIN_BIN_PREFLIGHT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                     // | || [O.4] C1004_1   ||
    DiagLevel::Error, DiagDomain::Cli, 1004, Tryte5Trunk::Halt,                                                      // | || [O.4] C1004_2   ||
);                                                                                                                   // | || [O.4] C1004_E   ||
/** `[T-CLI-1101 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: `omnitool` bin exited clean (`0`). */                     // | || [O.4] DOC_C1101 ||
pub const DIAG_OMNITOOL_BIN_PROCEED: OmniDiagCode = OmniDiagCode::with_trunk(                                        // | || [O.4] C1101_1   ||
    DiagLevel::Trace, DiagDomain::Cli, 1101, Tryte5Trunk::Proceed,                                                   // | || [O.4] C1101_2   ||
);                                                                                                                   // | || [O.4] C1101_E   ||
/** `[E-CLI-1102 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: `omnitool` CLI usage (`exit 2`). */                      // | || [O.4] DOC_C1102 ||
pub const DIAG_OMNITOOL_BIN_USAGE: OmniDiagCode = OmniDiagCode::with_trunk(                                          // | || [O.4] C1102_1   ||
    DiagLevel::Error, DiagDomain::Cli, 1102, Tryte5Trunk::TrapBus,                                                   // | || [O.4] C1102_2   ||
);                                                                                                                   // | || [O.4] C1102_E   ||
/** `[E-CLI-1103 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `omnitool` chain fault (`1`). */                        // | || [O.4] DOC_C1103 ||
pub const DIAG_OMNITOOL_BIN_ROLLBACK: OmniDiagCode = OmniDiagCode::with_trunk(                                       // | || [O.4] C1103_1   ||
    DiagLevel::Error, DiagDomain::Cli, 1103, Tryte5Trunk::Rollback,                                                  // | || [O.4] C1103_2   ||
);                                                                                                                   // | || [O.4] C1103_E   ||
/** `[E-CLI-1104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `omnitool` bin preflight lockout. */                          // | || [O.4] DOC_C1104 ||
pub const DIAG_OMNITOOL_BIN_PREFLIGHT_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                 // | || [O.4] C1104_1   ||
    DiagLevel::Error, DiagDomain::Cli, 1104, Tryte5Trunk::Halt,                                                      // | || [O.4] C1104_2   ||
);                                                                                                                   // | || [O.4] C1104_E   ||
/**
 * Authoritative table of all `44` Rung `9..11` CLI, library, and binary diagnostic presets.
 *
 * Covers `cli/` (`0101..0804`), `lib.rs` (`0901..0904`), `main.rs` (`1001..1004`), and
 * `bin/omnitool/` (`1101..1104`), verified valid, non-`TrapReserved`, and pairwise disjoint
 * internally and against all sibling tables (`346` total presets) inside [`codes_self_audit`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Invalid entry or `(domain, subcode)`
 *   collision detected by [`codes_self_audit`].
 */                                                                                                                  // | || [O.4] DOC_AL9   ||
pub const ALL_RUNG9_TO_11_CLI_DIAG_CODES: [OmniDiagCode; 44] = [                                                     // | || [O.4] AL9_00    ||
    DIAG_CLI_ARGS_UNKNOWN_FLAG, DIAG_CLI_ARGS_BAD_ARITY, DIAG_CLI_ARGS_BAD_VALUE,                                    // | || [O.4] AL9_01    ||
    DIAG_CLI_ARGS_SELF_AUDIT_HALT, DIAG_CLI_BUNDLE_READ_FAIL, DIAG_CLI_BUNDLE_EMPTY_DIR,                             // | || [O.4] AL9_02    ||
    DIAG_CLI_BUNDLE_SKIP_NOTICE, DIAG_CLI_BUNDLE_SELF_AUDIT_HALT, DIAG_CLI_RENDER_STRICT_PROMOTE,                    // | || [O.4] AL9_03    ||
    DIAG_CLI_RENDER_WRITE_FAIL, DIAG_CLI_RENDER_HELP_AWAIT, DIAG_CLI_RENDER_SELF_AUDIT_HALT,                         // | || [O.4] AL9_04    ||
    DIAG_CLI_SEAL_MISSING_STORE, DIAG_CLI_SEAL_PREMINT_REJECT, DIAG_CLI_SEAL_LEDGER_OR_TOKEN,                        // | || [O.4] AL9_05    ||
    DIAG_CLI_SEAL_SELF_AUDIT_HALT, DIAG_CLI_CATALOG_UNKNOWN_CMD, DIAG_CLI_CATALOG_ARITY_MISMATCH,                    // | || [O.4] AL9_06    ||
    DIAG_CLI_CATALOG_HELP_TOPIC, DIAG_CLI_CATALOG_SELF_AUDIT_HALT, DIAG_CLI_DISPATCH_FILE_READ,                      // | || [O.4] AL9_07    ||
    DIAG_CLI_DISPATCH_TEMPLATE_ERR, DIAG_CLI_DISPATCH_VERDICT_FAIL,                                                  // | || [O.4] AL9_08A   ||
    DIAG_CLI_DISPATCH_SELF_AUDIT_HALT, DIAG_CLI_CHAIN_UNKNOWN_STAGE, DIAG_CLI_CHAIN_STAGE_ROLLBACK,                  // | || [O.4] AL9_08B   ||
    DIAG_CLI_CHAIN_LIST_AWAIT, DIAG_CLI_CHAIN_SELF_AUDIT_HALT, DIAG_CLI_HUB_HALT,                                    // | || [O.4] AL9_09    ||
    DIAG_CLI_HUB_EMPTY, DIAG_CLI_HUB_PARTIAL,                                                                        // | || [O.4] AL9_10    ||
    DIAG_CLI_HUB_REGISTRY, DIAG_LIB_SELF_READ_FAIL, DIAG_LIB_RULE_PARITY_DRIFT,                                      // | || [O.4] AL9_11    ||
    DIAG_LIB_PREFLIGHT_ROLLBACK, DIAG_LIB_INVARIANTS_HALT, DIAG_MAIN_BIN_PROCEED,                                    // | || [O.4] AL9_12    ||
    DIAG_MAIN_BIN_USAGE, DIAG_MAIN_BIN_ROLLBACK, DIAG_MAIN_BIN_PREFLIGHT_HALT,                                       // | || [O.4] AL9_13    ||
    DIAG_OMNITOOL_BIN_PROCEED, DIAG_OMNITOOL_BIN_USAGE, DIAG_OMNITOOL_BIN_ROLLBACK,                                  // | || [O.4] AL9_14    ||
    DIAG_OMNITOOL_BIN_PREFLIGHT_HALT,                                                                                // | || [O.4] AL9_15    ||
];                                                                                                                 // ==| || [O.4] AL9_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Defines clear error tags (`E-META-0101`) and whether each issue is recoverable.        : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Aligns `Tryte5Trunk` (`243..=255`) 1:1 with Track 0 `sentinels.toml`, separating : || [O.5] INTERMED  ||
// ||   :   orthogonal subsystem `DiagDomain` prefixes from hardware/DAR syndrome octets cleanly before Block 3 logic.  : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `#[repr(C)]` Rung-1A types (`OmniDiagCode` 6B, FlightCard 20B),    : || [O.5] ENGINE    ||
// ||   :   zero upward deps, zero unsafe, and canonical Rung-0..11 `DIAG_*` presets anchored in Static Hemisphere X.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=5 | groups=18                              : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Tryte5 Predicates & Code Formatters       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Tryte5 API | [B.2] Domain & Code | [B.3] Status Eval | [B.4] WHY & Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Tryte5 Predicates: `is_valid_tryte5_trunk`, `is_valid_subcode` & `Tryte5Trunk`.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Domain & Code    : `DiagDomain`, `DiagLevel`, `OmniDiagCode` & stack/heap format.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Evaluator : `eval_diag_code_status` mapping codes onto `CodesStatus`.       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure Y-Space protocol boundary free of tests or CLI I/O.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Tryte5 Trunk Bounds & Track 0 Sentinel Methods | Z=0 INVARIANT GUARD ]------------------------+ || [B.1] TRYTE5    ||
// || | DOC: WHAT - Validates Tryte5 (`243..=255`) and subcode (`1..=9999`) bounds and exposes `Tryte5Trunk` metadata.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives bare-metal and Track 7 callers O(1) `const fn` syndrome weight and recoverability queries.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - All predicates and `Tryte5Trunk` methods are pure `const fn` with zero allocation or panics.        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Bounds Predicates & Tryte5Trunk Const Methods ([MIN/REQ]) ]---------------------------------------- | || [B.1.1] T5_FNS  ||
// || | - - [ Group B.1.1.a: Range Predicates & Track-0 Sentinel Weight/Symbol Queries ] - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `trunk` falls inside Track 0's canonical Tryte5 range (`243..=255`).
 *
 * Because `trunk` is a `u8`, `trunk >= TRYTE5_TRUNK_MIN` (`243`) is both necessary and
 * sufficient to exclude balanced-ternary payload bytes (`0..=242`).
 *
 * # Arguments
 * - `trunk`: Raw `u8` candidate sentinel octet (`0..=255`).
 *
 * # Returns
 * - `true` if `243 <= trunk <= 255`; `false` for payload octets `0..=242`.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)` time, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: raw byte `< 243` (`false`).
 */                                                                                                                  // | || [B.1] DOC_VT5   ||
#[must_use]                                                                                                          // | || [B.1] MU_VT5    ||
pub const fn is_valid_tryte5_trunk(trunk: u8) -> bool {                                                              // | || [B.1] FN_VT5    ||
    trunk >= TRYTE5_TRUNK_MIN                                                                                      // ==| || [B.1] VT5_RET   ||
}                                                                                                                    // | || [B.1] FN_VT5E   ||
/**
 * Returns `true` when `subcode` lies inside the canonical 4-digit range (`1..=9999`).
 *
 * # Arguments
 * - `subcode`: Candidate 16-bit decimal diagnostic subcode (`0..=65535`).
 *
 * # Returns
 * - `true` when `1 <= subcode <= 9999`; `false` for `0` or `> 9999`.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)` time, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: subcode outside `1..=9999`.
 */                                                                                                                  // | || [B.1] DOC_VSB   ||
#[must_use]                                                                                                          // | || [B.1] MU_VSB    ||
pub const fn is_valid_subcode(subcode: u16) -> bool {                                                                // | || [B.1] FN_VSB    ||
    subcode >= DIAG_SUBCODE_MIN && subcode <= DIAG_SUBCODE_MAX                                                     // ==| || [B.1] VSB_RET   ||
}                                                                                                                    // | || [B.1] FN_VSBE   ||
impl Tryte5Trunk {                                                                                                   // | || [B.1] IMPL_T5   ||
    /**
     * Returns the raw Track 0 Tryte5 sentinel octet (`243..=255` / `0xF3..=0xFF`).
     *
     * # Arguments
     * - `self`: Valid [`Tryte5Trunk`] enum variant.
     *
     * # Returns
     * - Raw `u8` sentinel byte in `243..=255`.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
     *
     * # Diagnostic & DAR Codes
     * - Guarantees output satisfies [`is_valid_tryte5_trunk`] (`[E-CORE-0101 | Tryte5 255]` never
     *   triggered by any enum variant).
     */                                                                                                              // | || [B.1] DOC_U8    ||
    #[must_use]                                                                                                      // | || [B.1] MU_U8     ||
    pub const fn as_u8(self) -> u8 {                                                                                 // | || [B.1] FN_U8     ||
        self as u8                                                                                                   // | || [B.1] U8_RET    ||
    }                                                                                                                // | || [B.1] FN_U8E    ||
    /**
     * Decodes a raw octet into its exact Track 0 [`Tryte5Trunk`], returning `None` for `< 243`.
     *
     * # Arguments
     * - `raw`: Candidate sentinel octet (`0..=255`).
     *
     * # Returns
     * - `Some(Tryte5Trunk)` for `243..=255`; `None` for balanced-ternary payloads `0..=242`.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)` exact 13-slot bijection with `sentinels.toml`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: returned `None` (`raw < 243`).
     */                                                                                                              // | || [B.1] DOC_FRU8  ||
    #[must_use]                                                                                                      // | || [B.1] MU_FRU8   ||
    pub const fn from_u8(raw: u8) -> Option<Self> {                                                                  // | || [B.1] FN_FRU8   ||
        match raw {                                                                                                  // | || [B.1] FR_M      ||
            243 => Some(Self::Halt),                                                                                 // | || [B.1] FR_243    ||
            244 => Some(Self::Rollback),                                                                             // | || [B.1] FR_244    ||
            245 => Some(Self::Await),                                                                                // | || [B.1] FR_245    ||
            246 => Some(Self::Proceed),                                                                              // | || [B.1] FR_246    ||
            247 => Some(Self::EscapeDomain),                                                                         // | || [B.1] FR_247    ||
            248 => Some(Self::TrapBus),                                                                              // | || [B.1] FR_248    ||
            249 => Some(Self::TrapBounds),                                                                           // | || [B.1] FR_249    ||
            250 => Some(Self::TrapIrqPreempt),                                                                       // | || [B.1] FR_250    ||
            251 => Some(Self::TrapParityCrc),                                                                        // | || [B.1] FR_251    ||
            252 => Some(Self::TrapWatchdog),                                                                         // | || [B.1] FR_252    ||
            253 => Some(Self::TrapThermalPower),                                                                     // | || [B.1] FR_253    ||
            254 => Some(Self::TrapReserved),                                                                         // | || [B.1] FR_254    ||
            255 => Some(Self::NullSentinel),                                                                         // | || [B.1] FR_255    ||
            _ => None,                                                                                               // | || [B.1] FR_NONE   ||
        }                                                                                                            // | || [B.1] FR_ME     ||
    }                                                                                                                // | || [B.1] FN_FRU8E  ||
    /**
     * Returns the signed Track 0 `T4` weight (`+1`, `0`, `-1`, or `-2`) for this sentinel trunk.
     *
     * Matches `<TRACK 0>/data/abi/sentinels/sentinels.toml` and `include/error_codes.toml` 1:1.
     *
     * # Arguments
     * - `self`: [`Tryte5Trunk`] sentinel variant.
     *
     * # Returns
     * - `1` (`Proceed`), `0` (`Await`/`EscapeDomain`/`Irq`/`Thermal`/`Reserved`), `-1`
     *   (`Rollback`/`Bus`/`Bounds`/`ParityCrc`), or `-2` (`Halt`/`Watchdog`/`NullSentinel`).
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, verified in Block 4 [`codes_self_audit`].
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: tripped if `10` recoverable + `3`
     *   fatal count parity drifts.
     */                                                                                                              // | || [B.1] DOC_WT    ||
    #[must_use]                                                                                                      // | || [B.1] MU_WT     ||
    pub const fn t4_weight(self) -> i8 {                                                                             // | || [B.1] FN_WT     ||
        match self {                                                                                                 // | || [B.1] WT_M      ||
            Self::Proceed => 1,                                                                                    // ==| || [B.1] WT_P1     ||
            Self::Await                                                                                              // | || [B.1] WT_0A     ||
            | Self::EscapeDomain                                                                                     // | || [B.1] WT_0B     ||
            | Self::TrapIrqPreempt                                                                                   // | || [B.1] WT_0C     ||
            | Self::TrapThermalPower                                                                                 // | || [B.1] WT_0D     ||
            | Self::TrapReserved => 0,                                                                               // | || [B.1] WT_0      ||
            Self::Rollback | Self::TrapBus | Self::TrapBounds | Self::TrapParityCrc => -1,                           // | || [B.1] WT_N1     ||
            Self::Halt | Self::TrapWatchdog | Self::NullSentinel => -2,                                              // | || [B.1] WT_N2     ||
        }                                                                                                            // | || [B.1] WT_ME     ||
    }                                                                                                                // | || [B.1] FN_WTE    ||
    /**
     * Returns `true` when this sentinel is recoverable (`t4_weight >= -1`, `10` of `13` slots).
     *
     * Fatal `NULL:HALT` slots (`Halt=243`, `TrapWatchdog=252`, `NullSentinel=255`) return `false`.
     *
     * # Arguments
     * - `self`: [`Tryte5Trunk`] sentinel variant.
     *
     * # Returns
     * - `true` for the `10` recoverable trunks; `false` for the `3` fatal lockout trunks.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: parity checked across all `13` slots.
     */                                                                                                              // | || [B.1] DOC_REC   ||
    #[must_use]                                                                                                      // | || [B.1] MU_REC    ||
    pub const fn is_recoverable(self) -> bool {                                                                      // | || [B.1] FN_REC    ||
        self.t4_weight() >= -1                                                                                     // ==| || [B.1] REC_RET   ||
    }                                                                                                                // | || [B.1] FN_RECE   ||
    /**
     * Returns the canonical Track 0 C macro symbol name from `sentinels.toml`.
     *
     * # Arguments
     * - `self`: [`Tryte5Trunk`] sentinel variant.
     *
     * # Returns
     * - Non-empty static ASCII symbol (`"OMNI_SENTINEL_HALT"` .. `"OMNI_TRIT_NULL_SENTINEL"`).
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, `100%` 7-bit ASCII.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: non-empty invariant checked in audit.
     */                                                                                                              // | || [B.1] DOC_SYM   ||
    #[must_use]                                                                                                      // | || [B.1] MU_SYM    ||
    pub const fn canonical_symbol(self) -> &'static str {                                                            // | || [B.1] FN_SYM    ||
        match self {                                                                                                 // | || [B.1] SYM_M     ||
            Self::Halt => "OMNI_SENTINEL_HALT",                                                                      // | || [B.1] SYM_243   ||
            Self::Rollback => "OMNI_SENTINEL_ROLLBACK",                                                              // | || [B.1] SYM_244   ||
            Self::Await => "OMNI_SENTINEL_AWAIT",                                                                    // | || [B.1] SYM_245   ||
            Self::Proceed => "OMNI_SENTINEL_PROCEED",                                                                // | || [B.1] SYM_246   ||
            Self::EscapeDomain => "OMNI_SENTINEL_ESCAPE_DOMAIN",                                                     // | || [B.1] SYM_247   ||
            Self::TrapBus => "OMNI_SENTINEL_TRAP_BUS",                                                               // | || [B.1] SYM_248   ||
            Self::TrapBounds => "OMNI_SENTINEL_TRAP_BOUNDS",                                                         // | || [B.1] SYM_249   ||
            Self::TrapIrqPreempt => "OMNI_SENTINEL_TRAP_IRQ_PREEMPT",                                                // | || [B.1] SYM_250   ||
            Self::TrapParityCrc => "OMNI_SENTINEL_TRAP_PARITY_CRC",                                                  // | || [B.1] SYM_251   ||
            Self::TrapWatchdog => "OMNI_SENTINEL_TRAP_WATCHDOG",                                                     // | || [B.1] SYM_252   ||
            Self::TrapThermalPower => "OMNI_SENTINEL_TRAP_THERMAL_POWER",                                            // | || [B.1] SYM_253   ||
            Self::TrapReserved => "OMNI_SENTINEL_TRAP_RESERVED",                                                     // | || [B.1] SYM_254   ||
            Self::NullSentinel => "OMNI_TRIT_NULL_SENTINEL",                                                         // | || [B.1] SYM_255   ||
        }                                                                                                            // | || [B.1] SYM_ME    ||
    }                                                                                                                // | || [B.1] FN_SYME   ||
    /**
     * Returns the canonical quad-state T4 ASCII token matching Track 0 `sentinels.toml`.
     *
     * # Arguments
     * - `self`: [`Tryte5Trunk`] sentinel variant.
     *
     * # Returns
     * - One of `"+1:PROCEED"`, `"0:AWAIT"`, `"-1:ROLLBACK"`, or `"NULL:HALT"`.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, derived directly from [`Self::t4_weight`].
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: verified non-empty in self-audit.
     */                                                                                                              // | || [B.1] DOC_T4T   ||
    #[must_use]                                                                                                      // | || [B.1] MU_T4T    ||
    pub const fn t4_state_token(self) -> &'static str {                                                              // | || [B.1] FN_T4T    ||
        match self.t4_weight() {                                                                                     // | || [B.1] T4T_M     ||
            1 => "+1:PROCEED",                                                                                       // | || [B.1] T4T_P1    ||
            0 => "0:AWAIT",                                                                                          // | || [B.1] T4T_0     ||
            -1 => "-1:ROLLBACK",                                                                                     // | || [B.1] T4T_N1    ||
            _ => "NULL:HALT",                                                                                        // | || [B.1] T4T_N2    ||
        }                                                                                                            // | || [B.1] T4T_ME    ||
    }                                                                                                                // | || [B.1] FN_T4TE   ||
    /**
     * Returns the Track 0 contiguous sentinel band identifier (`t4_verdicts`..`null_anchor`).
     *
     * # Arguments
     * - `self`: [`Tryte5Trunk`] sentinel variant.
     *
     * # Returns
     * - `"t4_verdicts"` (`243..=246`), `"domain_escape"` (`247`), `"hardware_traps"`
     *   (`248..=254`), or `"null_anchor"` (`255`).
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: band parity audited in Block 4.
     */                                                                                                              // | || [B.1] DOC_BND   ||
    #[must_use]                                                                                                      // | || [B.1] MU_BND    ||
    pub const fn band_id(self) -> &'static str {                                                                     // | || [B.1] FN_BND    ||
        match self {                                                                                                 // | || [B.1] BND_M     ||
            Self::Halt | Self::Rollback | Self::Await | Self::Proceed => "t4_verdicts",                              // | || [B.1] BND_T4    ||
            Self::EscapeDomain => "domain_escape",                                                                   // | || [B.1] BND_ESC   ||
            Self::NullSentinel => "null_anchor",                                                                     // | || [B.1] BND_NUL   ||
            _ => "hardware_traps",                                                                                   // | || [B.1] BND_TRP   ||
        }                                                                                                            // | || [B.1] BND_ME    ||
    }                                                                                                                // | || [B.1] FN_BNDE   ||
    /**
     * Returns the unprefixed Track 0 sentinel symbol (`SENTINEL_HALT`..`TRIT_NULL_SENTINEL`).
     *
     * # Arguments
     * - `self`: [`Tryte5Trunk`] sentinel variant.
     *
     * # Returns
     * - Static uppercase ASCII symbol without the `"OMNI_"` prefix.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: verified non-empty in self-audit.
     */                                                                                                              // | || [B.1] DOC_SSH   ||
    #[must_use]                                                                                                      // | || [B.1] MU_SSH    ||
    pub const fn short_symbol(self) -> &'static str {                                                                // | || [B.1] FN_SSH    ||
        match self {                                                                                                 // | || [B.1] SSH_M     ||
            Self::Halt => "SENTINEL_HALT",                                                                           // | || [B.1] SSH_243   ||
            Self::Rollback => "SENTINEL_ROLLBACK",                                                                   // | || [B.1] SSH_244   ||
            Self::Await => "SENTINEL_AWAIT",                                                                         // | || [B.1] SSH_245   ||
            Self::Proceed => "SENTINEL_PROCEED",                                                                     // | || [B.1] SSH_246   ||
            Self::EscapeDomain => "ESCAPE_DOMAIN",                                                                   // | || [B.1] SSH_247   ||
            Self::TrapBus => "TRAP_BUS",                                                                             // | || [B.1] SSH_248   ||
            Self::TrapBounds => "TRAP_BOUNDS",                                                                       // | || [B.1] SSH_249   ||
            Self::TrapIrqPreempt => "TRAP_IRQ_PREEMPT",                                                              // | || [B.1] SSH_250   ||
            Self::TrapParityCrc => "TRAP_PARITY_CRC",                                                                // | || [B.1] SSH_251   ||
            Self::TrapWatchdog => "TRAP_WATCHDOG",                                                                   // | || [B.1] SSH_252   ||
            Self::TrapThermalPower => "TRAP_THERMAL_POWER",                                                          // | || [B.1] SSH_253   ||
            Self::TrapReserved => "TRAP_RESERVED",                                                                   // | || [B.1] SSH_254   ||
            Self::NullSentinel => "TRIT_NULL_SENTINEL",                                                              // | || [B.1] SSH_255   ||
        }                                                                                                            // | || [B.1] SSH_ME    ||
    }                                                                                                                // | || [B.1] FN_SSHE   ||
}                                                                                                                    // | || [B.1] IMPL_T5E  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Domain, Level & Hierarchical OmniDiagCode Constructors | Z=0 FORMATTER ]--------------------+ || [B.2] CODEC     ||
// || | DOC: WHAT - Implements `DiagDomain`, `DiagLevel`, and `OmniDiagCode` constructors plus stack/heap ASCII tags.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures deterministic `<LVL>-<DOM>-<NNNN>` rendering paired with authentic Track 0 syndrome trunks. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `write_tag_buf` formats into a 12B stack buffer; `format_tag` & `Display` reuse the same grammar.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Domain/Level Accessors & OmniDiagCode Construction/Rendering ([MIN/REQ]) ]------------------------- | || [B.2.1] DOM_FNS ||
// || | - - [ Group B.2.1.a: DiagDomain & DiagLevel Const Tag Accessors ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
impl DiagDomain {                                                                                                    // | || [B.2] IMPL_DOM  ||
    /**
     * Returns the compact uppercase ASCII domain token (`"CORE"`, `"META"`, `"FRWK"`, `"CLI"`).
     *
     * Every prefix is strictly `3..=4` uppercase ASCII bytes so rendered tags fit in `11` bytes.
     *
     * # Arguments
     * - `self`: [`DiagDomain`] subsystem variant (`0..=13`).
     *
     * # Returns
     * - Static 3-to-4 byte uppercase ASCII domain prefix (`"CORE"` .. `"FRWK"`).
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, length always `<= 4` for `12B` stack formatting.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: non-empty & width invariants audited.
     */                                                                                                              // | || [B.2] DOC_PFX   ||
    #[must_use]                                                                                                      // | || [B.2] MU_PFX    ||
    pub const fn prefix(self) -> &'static str {                                                                      // | || [B.2] FN_PFX    ||
        match self {                                                                                                 // | || [B.2] PFX_M     ||
            Self::Core => "CORE",                                                                                    // | || [B.2] PFX_0     ||
            Self::Metadata => "META",                                                                                // | || [B.2] PFX_1     ||
            Self::Opening => "OPEN",                                                                                 // | || [B.2] PFX_2     ||
            Self::Body => "BODY",                                                                                    // | || [B.2] PFX_3     ||
            Self::Audit => "AUDT",                                                                                   // | || [B.2] PFX_4     ||
            Self::Closing => "CLOS",                                                                                 // | || [B.2] PFX_5     ||
            Self::TraditionalLang => "LANG",                                                                         // | || [B.2] PFX_6     ||
            Self::OmniCodeLang => "OMNI",                                                                            // | || [B.2] PFX_7     ||
            Self::Track => "TRCK",                                                                                   // | || [B.2] PFX_8     ||
            Self::Rules => "RULE",                                                                                   // | || [B.2] PFX_9     ||
            Self::Fmt => "FMT",                                                                                      // | || [B.2] PFX_10    ||
            Self::Scripture => "SEAL",                                                                               // | || [B.2] PFX_11    ||
            Self::Cli => "CLI",                                                                                      // | || [B.2] PFX_12    ||
            Self::Framework => "FRWK",                                                                               // | || [B.2] PFX_13    ||
        }                                                                                                            // | || [B.2] PFX_ME    ||
    }                                                                                                                // | || [B.2] FN_PFXE   ||
    /**
     * Returns the primary Track 0 aligned [`Tryte5Trunk`] fault syndrome for this domain.
     *
     * # Arguments
     * - `self`: [`DiagDomain`] subsystem variant (`0..=13`).
     *
     * # Returns
     * - `TrapParityCrc` (`Metadata`/`Closing`/`Rules`/`Scripture`), `TrapBounds` (`Fmt`),
     *   `TrapBus` (`Cli`), or `Rollback` (`Core`/`Opening`/`Body`/`Audit`/`Lang`/`Omni`/
     *   `Track`/`Framework`).
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, always returns a recoverable `Tryte5Trunk`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: recoverability tested for all `14`.
     */                                                                                                              // | || [B.2] DOC_DT    ||
    #[must_use]                                                                                                      // | || [B.2] MU_DT     ||
    pub const fn default_trunk(self) -> Tryte5Trunk {                                                                // | || [B.2] FN_DT     ||
        match self {                                                                                                 // | || [B.2] DT_M      ||
            Self::Metadata | Self::Closing | Self::Rules | Self::Scripture => {                                      // | || [B.2] DT_CRC1   ||
                Tryte5Trunk::TrapParityCrc                                                                           // | || [B.2] DT_CRC2   ||
            }                                                                                                        // | || [B.2] DT_CRCE   ||
            Self::Fmt => Tryte5Trunk::TrapBounds,                                                                    // | || [B.2] DT_BND    ||
            Self::Cli => Tryte5Trunk::TrapBus,                                                                       // | || [B.2] DT_BUS    ||
            Self::Core                                                                                               // | || [B.2] DT_R0     ||
            | Self::Opening                                                                                          // | || [B.2] DT_R1     ||
            | Self::Body                                                                                             // | || [B.2] DT_R2     ||
            | Self::Audit                                                                                            // | || [B.2] DT_R3     ||
            | Self::TraditionalLang                                                                                  // | || [B.2] DT_R4     ||
            | Self::OmniCodeLang                                                                                     // | || [B.2] DT_R5     ||
            | Self::Track                                                                                            // | || [B.2] DT_R6     ||
            | Self::Framework => Tryte5Trunk::Rollback,                                                            // ==| || [B.2] DT_RB     ||
        }                                                                                                            // | || [B.2] DT_ME     ||
    }                                                                                                                // | || [B.2] FN_DTE    ||
}                                                                                                                    // | || [B.2] IMPL_DOME ||
impl DiagLevel {                                                                                                     // | || [B.2] IMPL_LVL  ||
    /**
     * Returns the single-letter ASCII severity prefix (`'E'`, `'W'`, `'I'`, or `'T'`).
     *
     * # Arguments
     * - `self`: [`DiagLevel`] severity variant.
     *
     * # Returns
     * - `'E'` (`Error`), `'W'` (`Warn`), `'I'` (`Info`), or `'T'` (`Trace`).
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, 7-bit ASCII byte guaranteed.
     *
     * # Diagnostic & DAR Codes
     * - Stamps byte `0` of every `<LVL>-<DOM>-<NNNN>` tag emitted via [`OmniDiagCode`].
     */                                                                                                              // | || [B.2] DOC_TC    ||
    #[must_use]                                                                                                      // | || [B.2] MU_TC     ||
    pub const fn tag_char(self) -> char {                                                                            // | || [B.2] FN_TC     ||
        match self {                                                                                                 // | || [B.2] TC_M      ||
            Self::Error => 'E',                                                                                      // | || [B.2] TC_E      ||
            Self::Warn => 'W',                                                                                       // | || [B.2] TC_W      ||
            Self::Info => 'I',                                                                                       // | || [B.2] TC_I      ||
            Self::Trace => 'T',                                                                                      // | || [B.2] TC_T      ||
        }                                                                                                            // | || [B.2] TC_ME     ||
    }                                                                                                                // | || [B.2] FN_TCE    ||
    /**
     * Returns the canonical bracket token (`"ERR "`, `"WARN"`, `"INFO"`, or `"TRACE"`).
     *
     * # Arguments
     * - `self`: [`DiagLevel`] severity variant.
     *
     * # Returns
     * - Static uppercase ASCII bracket header string for CLI/log emitters.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
     *
     * # Diagnostic & DAR Codes
     * - Consumed by Rung-1C `StructuredLogRecord::format_ascii` (`[E-CORE-0303]` alignment).
     */                                                                                                              // | || [B.2] DOC_BL    ||
    #[must_use]                                                                                                      // | || [B.2] MU_BL     ||
    pub const fn bracket_label(self) -> &'static str {                                                               // | || [B.2] FN_BL     ||
        match self {                                                                                                 // | || [B.2] BL_M      ||
            Self::Error => "ERR ",                                                                                   // | || [B.2] BL_E      ||
            Self::Warn => "WARN",                                                                                    // | || [B.2] BL_W      ||
            Self::Info => "INFO",                                                                                    // | || [B.2] BL_I      ||
            Self::Trace => "TRACE",                                                                                  // | || [B.2] BL_T      ||
        }                                                                                                            // | || [B.2] BL_ME     ||
    }                                                                                                                // | || [B.2] FN_BLE    ||
}                                                                                                                    // | || [B.2] IMPL_LVLE ||
// || | - - [ Group B.2.1.b: OmniDiagCode Constructors, Stack-Buffer & Heap Renderers ] - - - - - - - - - - - - - - -   | || [GRP] B.2.1.b   ||
impl OmniDiagCode {                                                                                                  // | || [B.2] IMPL_ODC  ||
    /**
     * Creates a diagnostic code with level-aware Track 0 [`Tryte5Trunk`] assignment.
     *
     * Maps `DiagLevel::Trace` to `Tryte5Trunk::Proceed` (`246`), `DiagLevel::Info` to
     * `Tryte5Trunk::Await` (`245`), and `Error`/`Warn` to `domain.default_trunk()`.
     *
     * # Arguments
     * - `level`: Diagnostic severity ([`DiagLevel`]).
     * - `domain`: Owning validator subsystem ([`DiagDomain`]).
     * - `subcode`: 4-digit decimal code (`1..=9999` for validity).
     *
     * # Returns
     * - Newly constructed 6-byte [`OmniDiagCode`] POD.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`. Always stamps an in-band Tryte5 octet.
     *
     * # Diagnostic & DAR Codes
     * - Out-of-range `subcode` (`0` / `>9999`) is rejected later with `[E-CORE-0102 | Tryte5 249]`.
     */                                                                                                              // | || [B.2] DOC_NEW   ||
    #[must_use]                                                                                                      // | || [B.2] MU_NEW    ||
    pub const fn new(level: DiagLevel, domain: DiagDomain, subcode: u16) -> Self {                                   // | || [B.2] FN_NEW    ||
        let trunk = match level {                                                                                    // | || [B.2] NEW_M     ||
            DiagLevel::Trace => Tryte5Trunk::Proceed,                                                                // | || [B.2] NEW_T     ||
            DiagLevel::Info => Tryte5Trunk::Await,                                                                   // | || [B.2] NEW_I     ||
            DiagLevel::Error | DiagLevel::Warn => domain.default_trunk(),                                            // | || [B.2] NEW_EW    ||
        };                                                                                                           // | || [B.2] NEW_ME    ||
        Self::with_trunk(level, domain, subcode, trunk)                                                              // | || [B.2] NEW_RET   ||
    }                                                                                                                // | || [B.2] FN_NEWE   ||
    /**
     * Creates a diagnostic code bound explicitly to a specific Track 0 [`Tryte5Trunk`].
     *
     * Use when a fault demands a sharper syndrome than `domain.default_trunk()` (for example,
     * `Tryte5Trunk::NullSentinel` `255` on traversal or `Tryte5Trunk::TrapBounds` `249`).
     *
     * # Arguments
     * - `level`: Diagnostic severity ([`DiagLevel`]).
     * - `domain`: Owning validator subsystem ([`DiagDomain`]).
     * - `subcode`: 4-digit decimal code (`1..=9999`).
     * - `trunk`: Explicit Track 0 [`Tryte5Trunk`] syndrome variant.
     *
     * # Returns
     * - Newly constructed 6-byte [`OmniDiagCode`] POD.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
     *
     * # Diagnostic & DAR Codes
     * - Used by all `166` presets in [`ALL_RUNG0_TO_6_DIAG_CODES`]; invalid `subcode` triggers
     *   `[E-CORE-0102 | Tryte5 249/0xF9 TrapBounds]`.
     */                                                                                                              // | || [B.2] DOC_WT    ||
    #[must_use]                                                                                                      // | || [B.2] MU_WT     ||
    pub const fn with_trunk(                                                                                         // | || [B.2] FN_WT1    ||
        level: DiagLevel,                                                                                            // | || [B.2] FN_WT2    ||
        domain: DiagDomain,                                                                                          // | || [B.2] FN_WT3    ||
        subcode: u16,                                                                                                // | || [B.2] FN_WT4    ||
        trunk: Tryte5Trunk,                                                                                          // | || [B.2] FN_WT5    ||
    ) -> Self {                                                                                                      // | || [B.2] FN_WT6    ||
        Self {                                                                                                       // | || [B.2] WT_LIT    ||
            level,                                                                                                   // | || [B.2] WT_L      ||
            domain,                                                                                                  // | || [B.2] WT_D      ||
            subcode,                                                                                                 // | || [B.2] WT_S      ||
            tryte5_trunk: trunk.as_u8(),                                                                             // | || [B.2] WT_T      ||
        }                                                                                                            // | || [B.2] WT_END    ||
    }                                                                                                                // | || [B.2] FN_WTE    ||
    /**
     * Creates a blocking error code (`DiagLevel::Error`) bound to `domain.default_trunk()`.
     *
     * # Arguments
     * - `domain`: Owning validator subsystem ([`DiagDomain`]).
     * - `subcode`: 4-digit decimal subcode (`1..=9999`).
     *
     * # Returns
     * - [`OmniDiagCode`] with `level == DiagLevel::Error`.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, delegates to [`Self::new`].
     *
     * # Diagnostic & DAR Codes
     * - Subcode bounds validated by [`Self::is_valid`] (`[E-CORE-0102 | Tryte5 249]`).
     */                                                                                                              // | || [B.2] DOC_ERR   ||
    #[must_use]                                                                                                      // | || [B.2] MU_ERR    ||
    pub const fn error(domain: DiagDomain, subcode: u16) -> Self {                                                   // | || [B.2] FN_ERR    ||
        Self::new(DiagLevel::Error, domain, subcode)                                                                 // | || [B.2] ERR_RET   ||
    }                                                                                                                // | || [B.2] FN_ERRE   ||
    /**
     * Creates an advisory warning code (`DiagLevel::Warn`) bound to `domain.default_trunk()`.
     *
     * # Arguments
     * - `domain`: Owning validator subsystem ([`DiagDomain`]).
     * - `subcode`: 4-digit decimal subcode (`1..=9999`).
     *
     * # Returns
     * - [`OmniDiagCode`] with `level == DiagLevel::Warn`.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, delegates to [`Self::new`].
     *
     * # Diagnostic & DAR Codes
     * - Subcode bounds validated by [`Self::is_valid`] (`[E-CORE-0102 | Tryte5 249]`).
     */                                                                                                              // | || [B.2] DOC_WRN   ||
    #[must_use]                                                                                                      // | || [B.2] MU_WRN    ||
    pub const fn warn(domain: DiagDomain, subcode: u16) -> Self {                                                    // | || [B.2] FN_WRN    ||
        Self::new(DiagLevel::Warn, domain, subcode)                                                                  // | || [B.2] WRN_RET   ||
    }                                                                                                                // | || [B.2] FN_WRNE   ||
    /**
     * Creates an informational code (`DiagLevel::Info`) anchored to `Tryte5Trunk::Await` (`245`).
     *
     * # Arguments
     * - `domain`: Owning validator subsystem ([`DiagDomain`]).
     * - `subcode`: 4-digit decimal subcode (`1..=9999`).
     *
     * # Returns
     * - [`OmniDiagCode`] with `level == DiagLevel::Info` and `tryte5_trunk == 245`.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, delegates to [`Self::new`].
     *
     * # Diagnostic & DAR Codes
     * - Subcode bounds validated by [`Self::is_valid`] (`[E-CORE-0102 | Tryte5 249]`).
     */                                                                                                              // | || [B.2] DOC_INF   ||
    #[must_use]                                                                                                      // | || [B.2] MU_INF    ||
    pub const fn info(domain: DiagDomain, subcode: u16) -> Self {                                                    // | || [B.2] FN_INF    ||
        Self::new(DiagLevel::Info, domain, subcode)                                                                  // | || [B.2] INF_RET   ||
    }                                                                                                                // | || [B.2] FN_INFE   ||
    /**
     * Creates a verbose trace code (`DiagLevel::Trace`) anchored to `Tryte5Trunk::Proceed` (`246`).
     *
     * # Arguments
     * - `domain`: Owning validator subsystem ([`DiagDomain`]).
     * - `subcode`: 4-digit decimal subcode (`1..=9999`).
     *
     * # Returns
     * - [`OmniDiagCode`] with `level == DiagLevel::Trace` and `tryte5_trunk == 246`.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, delegates to [`Self::new`].
     *
     * # Diagnostic & DAR Codes
     * - Subcode bounds validated by [`Self::is_valid`] (`[E-CORE-0102 | Tryte5 249]`).
     */                                                                                                              // | || [B.2] DOC_TRC   ||
    #[must_use]                                                                                                      // | || [B.2] MU_TRC    ||
    pub const fn trace(domain: DiagDomain, subcode: u16) -> Self {                                                   // | || [B.2] FN_TRC    ||
        Self::new(DiagLevel::Trace, domain, subcode)                                                                 // | || [B.2] TRC_RET   ||
    }                                                                                                                // | || [B.2] FN_TRCE   ||
    /**
     * Returns `true` when both `tryte5_trunk` (`243..=255`) and `subcode` (`1..=9999`) are valid.
     *
     * # Arguments
     * - `self`: [`OmniDiagCode`] instance to verify.
     *
     * # Returns
     * - `true` iff both trunk and subcode lie within canonical Track 0/7 bounds.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: `tryte5_trunk < 243`.
     * - `[E-CORE-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `subcode == 0` or `> 9999`.
     */                                                                                                              // | || [B.2] DOC_VLD   ||
    #[must_use]                                                                                                      // | || [B.2] MU_VLD    ||
    pub const fn is_valid(self) -> bool {                                                                            // | || [B.2] FN_VLD    ||
        is_valid_tryte5_trunk(self.tryte5_trunk) && is_valid_subcode(self.subcode)                                 // ==| || [B.2] VLD_RET   ||
    }                                                                                                                // | || [B.2] FN_VLDE   ||
    /**
     * Formats the canonical ASCII tag (`"E-META-0101"`) into a caller-supplied 12-byte stack array.
     *
     * Performs zero heap allocation and returns the written UTF-8/ASCII slice (`10..=11` bytes).
     *
     * # Arguments
     * - `self`: [`OmniDiagCode`] to render.
     * - `buf`: Caller-owned `&mut [u8; 12]` scratch buffer overwritten from byte `0`.
     *
     * # Returns
     * - Borrowed `&str` slice inside `buf` containing `<LVL>-<DOM>-<NNNN>` (`10..=11` bytes), or
     *   `"E-CORE-0103"` if UTF-8 decoding ever failed (unreachable for pure ASCII bytes).
     *
     * # Panics & Invariants
     * - Never panics; `O(1)` (`<= 11` bytes written), `ALLOC_ZERO_HEAP`, `100%` 7-bit ASCII.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: defensive UTF-8 fallback sentinel.
     */                                                                                                              // | || [B.2] DOC_BUF   ||
    #[must_use]                                                                                                      // | || [B.2] MU_BUF    ||
    pub fn write_tag_buf(self, buf: &mut [u8; 12]) -> &str {                                                         // | || [B.2] FN_BUF    ||
        let pfx = self.domain.prefix().as_bytes();                                                                   // | || [B.2] BUF_PFX   ||
        let mut idx = 0usize;                                                                                        // | || [B.2] BUF_IDX   ||
        buf[idx] = self.level.tag_char() as u8;                                                                      // | || [B.2] BUF_LVL   ||
        idx += 1;                                                                                                    // | || [B.2] BUF_I1    ||
        buf[idx] = b'-';                                                                                             // | || [B.2] BUF_D1    ||
        idx += 1;                                                                                                    // | || [B.2] BUF_I2    ||
        let mut p = 0usize;                                                                                          // | || [B.2] BUF_P0    ||
        while p < pfx.len() && idx < 7 {                                                                             // | || [B.2] BUF_LP    ||
            buf[idx] = pfx[p];                                                                                       // | || [B.2] BUF_CP    ||
            idx += 1;                                                                                                // | || [B.2] BUF_PI    ||
            p += 1;                                                                                                  // | || [B.2] BUF_PP    ||
        }                                                                                                            // | || [B.2] BUF_LPE   ||
        buf[idx] = b'-';                                                                                             // | || [B.2] BUF_D2    ||
        idx += 1;                                                                                                    // | || [B.2] BUF_I3    ||
        let n = self.subcode % 10_000;                                                                               // | || [B.2] BUF_N     ||
        buf[idx] = b'0' + ((n / 1000) as u8);                                                                        // | || [B.2] BUF_N1    ||
        buf[idx + 1] = b'0' + (((n / 100) % 10) as u8);                                                              // | || [B.2] BUF_N2    ||
        buf[idx + 2] = b'0' + (((n / 10) % 10) as u8);                                                               // | || [B.2] BUF_N3    ||
        buf[idx + 3] = b'0' + ((n % 10) as u8);                                                                      // | || [B.2] BUF_N4    ||
        idx += 4;                                                                                                    // | || [B.2] BUF_I4    ||
        std::str::from_utf8(&buf[..idx]).unwrap_or("E-CORE-0103")                                                  // ==| || [B.2] BUF_RET   ||
    }                                                                                                                // | || [B.2] FN_BUFE   ||
    /**
     * Formats the canonical ASCII code tag as an owned `String` (e.g. `"E-META-0101"`).
     *
     * Delegates formatting to [`Self::write_tag_buf`] so stack and heap outputs stay identical.
     *
     * # Arguments
     * - `self`: [`OmniDiagCode`] to render.
     *
     * # Returns
     * - Owned `String` containing `<LVL>-<DOM>-<NNNN>` (`10..=11` ASCII bytes).
     *
     * # Panics & Invariants
     * - Never panics; allocates one small `String` (`<= 11` bytes); exact parity with stack buffer.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: stack/heap parity verified in audit.
     */                                                                                                              // | || [B.2] DOC_TAG   ||
    #[must_use]                                                                                                      // | || [B.2] MU_TAG    ||
    pub fn format_tag(self) -> String {                                                                              // | || [B.2] FN_TAG    ||
        let mut buf = [0u8; 12];                                                                                     // | || [B.2] TAG_BUF   ||
        self.write_tag_buf(&mut buf).to_string()                                                                     // | || [B.2] TAG_RET   ||
    }                                                                                                                // | || [B.2] FN_TAGE   ||
}                                                                                                                    // | || [B.2] IMPL_ODCE ||
impl fmt::Display for OmniDiagCode {                                                                                 // | || [B.2] IMPL_DSP  ||
    /**
     * Writes `<LVL>-<DOM>-<NNNN>` into formatter `f` using the stack buffer formatter.
     *
     * # Arguments
     * - `&self`: Reference to [`OmniDiagCode`] to format.
     * - `f`: Mutable [`fmt::Formatter`] sink receiving the `10..=11`-byte ASCII tag.
     *
     * # Returns
     * - `Ok(())` when the formatted slice writes cleanly; `Err(fmt::Error)` on sink error.
     *
     * # Errors
     * - Propagates `fmt::Error` if the underlying formatter rejects output bytes.
     *
     * # Panics & Invariants
     * - Never panics; stack-only `12B` scratch buffer, zero heap allocation.
     *
     * # Diagnostic & DAR Codes
     * - Mirrors [`OmniDiagCode::write_tag_buf`] (`[E-CORE-0103 | Tryte5 243]` fallback).
     */                                                                                                              // | || [B.2] DOC_DSP   ||
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {                                                       // | || [B.2] FN_DSP    ||
        let mut buf = [0u8; 12];                                                                                     // | || [B.2] DSP_BUF   ||
        f.write_str(self.write_tag_buf(&mut buf))                                                                    // | || [B.2] DSP_RET   ||
    }                                                                                                                // | || [B.2] FN_DSPE   ||
}                                                                                                                    // | || [B.2] IMPL_DSPE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Diagnostic Code Evaluator | Z=0 PROTOCOL SURFACE ]----------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Classifies `Option<&OmniDiagCode>` cleanly into `Proceed`, `Await`, `Rollback`, or `Halt`.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates pure Y-Space code soundness from Block 4 self-audit and Block 5 commit gates.             | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `None` yields `Await`; trunk `< 243` yields `Halt`; bad subcode yields `Rollback`; clean `Proceed`. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Code Validator ([STD]) ]---------------------------------------------------------------- | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Tryte5-First Fail-Closed Code Classification ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates an optional [`OmniDiagCode`] into its quad-state [`CodesStatus`] without allocation.
 *
 * # Arguments
 * - `code`: Optional reference to an [`OmniDiagCode`] (`None` models an uncoded standby slot).
 *
 * # Returns
 * - `CodesStatus::Await` (`None`), `CodesStatus::Halt` (`tryte5_trunk < 243`),
 *   `CodesStatus::Rollback` (`subcode == 0` or `> 9999`), or `CodesStatus::Proceed` (valid).
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`, checks Tryte5 before subcode.
 *
 * # Diagnostic & DAR Codes
 * - `None` -> `CodesStatus::Await` (`0:AWAIT`, uncoded compatibility slot).
 * - `tryte5_trunk < 243` -> `CodesStatus::Halt` (`[E-CORE-0101 | Tryte5 255/0xFF NullSentinel]`).
 * - `subcode == 0` or `> 9999` -> `CodesStatus::Rollback` (`[E-CORE-0102 | Tryte5 249/0xF9]`).
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_diag_code_status(code: Option<&OmniDiagCode>) -> CodesStatus {                                     // | || [B.3] FN_EV     ||
    match code {                                                                                                     // | || [B.3] EV_M      ||
        None => CodesStatus::Await,                                                                                  // | || [B.3] EV_NONE   ||
        Some(c) if !is_valid_tryte5_trunk(c.tryte5_trunk) => CodesStatus::Halt,                                      // | || [B.3] EV_HALT   ||
        Some(c) if !is_valid_subcode(c.subcode) => CodesStatus::Rollback,                                            // | || [B.3] EV_RB     ||
        Some(_) => CodesStatus::Proceed,                                                                           // ==| || [B.3] EV_OK     ||
    }                                                                                                                // | || [B.3] EV_ME     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps number checks and text formatting clean and predictable in one place.            : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `Tryte5Trunk` weight/symbol methods, `DiagDomain` syndrome mapping,      : || [B.4] INTERMED  ||
// ||   :   12-byte stack `write_tag_buf` formatting, and pure `eval_diag_code_status` without touching disk or CLI.    : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe `rust_body.lib` preserving Track 0 `sentinels`    : || [B.4] ENGINE    ||
// ||   :   1:1 parity across `243..=255` with strict `no_leak=true` separation ahead of Block 4 calipers.              : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=4                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Tryte5 4x4 DAR Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Tryte5 Codes 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-1A Tryte5 & OmniDiagCode 4x4 proof bench, Signal Triad, DAR map & Proof Sheet.  | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 9 compile-time assertions pinning Rev 5, 13 Trunks, 6B/20B/16B PODs.         | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `codes_bounds_probe` & `codes_self_audit` proving 10 rec + 3 fatal == 13.    | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `codes_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.        | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite covering Track 0 parity & C.2/C.4 gates.      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `codes_proof_sheet` (16B POD, 1x eval, earned baton `0x01`).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=toolchain`, `AUDIT-->CLOSING`).| || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (valid) | 0:AWAIT (None) | -1:ROLLBACK (E-CORE-0102) | NULL:HALT (E-CORE-0101/0103).   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (8 Compile-Time ABI & Tryte5 Calipers) | Z=0 CALIBERS ]---------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 8 compile-time `const _: () = assert!` calipers across Tryte5 bounds, PODs & Track 0 parity.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if Tryte5 sentinel octets or C-ABI struct layouts ever drift.         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero runtime cost; evaluated by `rustc` prior to Block 5 `codes_flight_card` compilation.           | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Tryte5 Range, Recoverability & Layout Calipers ([MIN/REQ]) ]-------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Eight Compile-Time Track-0 Parity Calipers ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(CODES_INTERFACE_REV == 5 && CODES_BATON_BIT == 0x01);                                        // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] T5_OPEN   ||
    TRYTE5_PAYLOAD_MAX == 242 && TRYTE5_TRUNK_MIN == 243 && TRYTE5_TRUNK_MAX == 255                                  // | || [A.1] T5_RNG    ||
);                                                                                                                 // ==| || [A.1] T5_PIN    ||
const _: () = assert!(                                                                                               // | || [A.1] CNT_OPEN  ||
    TRYTE5_TRUNK_COUNT == 13 && TRYTE5_RECOVERABLE_COUNT + TRYTE5_FATAL_COUNT == TRYTE5_TRUNK_COUNT                  // | || [A.1] CNT_EQ    ||
);                                                                                                                 // ==| || [A.1] CNT_PIN   ||
const _: () = assert!(DIAG_SUBCODE_MIN == 1 && DIAG_SUBCODE_MAX == 9999);                                          // ==| || [A.1] SUB_PIN   ||
const _: () = assert!(core::mem::size_of::<OmniDiagCode>() == 6);                                                  // ==| || [A.1] ODC_SIZE  ||
const _: () = assert!(core::mem::size_of::<CodesFlightCard>() == 20);                                              // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CodesProofSheet>() == 16);                                              // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] BLD_OPEN  ||
    DIAG_BUILD_MODA_PROCEED.tryte5_trunk == 246 && DIAG_BUILD_MODB_AWAIT.tryte5_trunk == 245                         // | || [A.1] BLD_OK    ||
        && DIAG_BUILD_BAD_SUFFIX.tryte5_trunk == 251 && DIAG_BUILD_DIR_COLLIDE.tryte5_trunk == 248                   // | || [A.1] BLD_RB    ||
        && DIAG_BUILD_PATH_TRAVERSAL.tryte5_trunk == 255                                                             // | || [A.1] BLD_H1    ||
        && DIAG_BUILD_PREFLIGHT_HALT.tryte5_trunk == 243                                                             // | || [A.1] BLD_H2    ||
);                                                                                                                 // ==| || [A.1] BLD_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (CodesStatus::Proceed as i8) == 1 && (CodesStatus::Await as i8) == 0                                             // | || [A.1] T4_POS    ||
        && (CodesStatus::Rollback as i8) == -1 && (CodesStatus::Halt as i8) == -2                                    // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Bounds & Self-Audit) | Z=0 RUNTIME PROBE ]----------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `codes_bounds_probe` & `codes_self_audit` proving Track 0 parity and fault inversion.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees out-of-band Tryte5 bytes (`< 243`) and bad subcodes (`0` / `> 9999`) never slip through. | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive pure checks invoked by `codes_triad_gate` and `error::mod::error_self_audit()`.     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Stack Bounds Probe & Tryte5 Parity Self-Audit ([MIN/REQ]) ]---------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Subcode/Trunk Probe & 13-Slot Recoverability Verification ] - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Verifies `(trunk, subcode)` bounds without allocation, returning [`CodesStatus`].
 *
 * # Arguments
 * - `trunk`: Candidate raw Tryte5 sentinel byte (`0..=255`).
 * - `subcode`: Candidate 4-digit decimal subcode (`0..=65535`).
 *
 * # Returns
 * - `CodesStatus::Halt` (`trunk < 243`), `CodesStatus::Rollback` (`subcode == 0` or `> 9999`),
 *   or `CodesStatus::Proceed` (both bounds satisfied).
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - `trunk < 243` -> `CodesStatus::Halt` (`[E-CORE-0101 | Tryte5 255/0xFF NullSentinel]`).
 * - `subcode == 0` or `> 9999` -> `CodesStatus::Rollback` (`[E-CORE-0102 | Tryte5 249/0xF9]`).
 */                                                                                                                  // | || [A.2] DOC_BP    ||
#[must_use]                                                                                                          // | || [A.2] MU_BP     ||
pub const fn codes_bounds_probe(trunk: u8, subcode: u16) -> CodesStatus {                                            // | || [A.2] FN_BP     ||
    if !is_valid_tryte5_trunk(trunk) {                                                                               // | || [A.2] BP_T5     ||
        return CodesStatus::Halt;                                                                                    // | || [A.2] BP_HALT   ||
    }                                                                                                                // | || [A.2] BP_T5E    ||
    if !is_valid_subcode(subcode) {                                                                                  // | || [A.2] BP_SUB    ||
        return CodesStatus::Rollback;                                                                                // | || [A.2] BP_RB     ||
    }                                                                                                                // | || [A.2] BP_SUBE   ||
    CodesStatus::Proceed                                                                                           // ==| || [A.2] BP_OK     ||
}                                                                                                                    // | || [A.2] FN_BPE    ||
/**
 * Executes non-destructive Rung-1A self-audit across all 13 Track 0 Tryte5 trunks, formatters,
 * the 166-entry Rung `0..6` registry, the 80-entry Wing `7B`/`7C` language registry, the 28-entry
 * Rung `8` track registry, the 28-entry Wing `7A` fmt registry, and the 44-entry Rung `9..11` CLI
 * registry (`346` total presets).
 *
 * Proves all `13` sentinel slots (`243..=255`) decode cleanly (`10` recoverable + `3` fatal),
 * stack `write_tag_buf` matches heap `format_tag`, hostile bounds (`242`, `0`, `10000`) invert,
 * and every preset across all five registries is valid, non-`TrapReserved` (`!= 254`), and
 * pairwise unique on `(domain, subcode)` across all `346` entries.
 *
 * # Arguments
 * - *None* (zero-argument pure Rung-1A self-audit).
 *
 * # Returns
 * - `Ok(())` when every Tryte5 parity, formatting, and uniqueness invariant holds.
 *
 * # Errors
 * - Returns `Err("[E-CORE-0103] error::codes self-audit failed: ...")` (`Tryte5 243/0xF3 Halt`)
 *   if Tryte5 parity, recoverability counts, tag formatting, or `(domain, subcode)` uniqueness
 *   drifts.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive; checks all `346` presets (`~60k` register comparisons).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243/0xF3 Halt | NULL:HALT]`: self-audit parity or collision tripwire.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn codes_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] SELF      ||
    let mut rec_cnt = 0usize;                                                                                        // | || [A.2] SA_REC    ||
    let mut fat_cnt = 0usize;                                                                                        // | || [A.2] SA_FAT    ||
    let mut b = TRYTE5_TRUNK_MIN;                                                                                    // | || [A.2] SA_B0     ||
    loop {                                                                                                           // | || [A.2] SA_LP     ||
        let Some(t) = Tryte5Trunk::from_u8(b) else {                                                                 // | || [A.2] SA_DEC    ||
            return Err("[E-CORE-0103] error::codes self-audit failed: Tryte5 slot missing");                         // | || [A.2] SA_MERR   ||
        };                                                                                                           // | || [A.2] SA_DECE   ||
        if t.as_u8() != b                                                                                            // | || [A.2] SA_SYM0   ||
            || t.canonical_symbol().is_empty()                                                                       // | || [A.2] SA_SYM1   ||
            || t.t4_state_token().is_empty()                                                                         // | || [A.2] SA_SYM2   ||
            || t.band_id().is_empty()                                                                                // | || [A.2] SA_SYM3   ||
            || t.short_symbol().is_empty()                                                                           // | || [A.2] SA_SYM4   ||
        {                                                                                                            // | || [A.2] SA_SYM    ||
            return Err("[E-CORE-0103] error::codes self-audit failed: Tryte5 symbol drifted");                       // | || [A.2] SA_SERR   ||
        }                                                                                                            // | || [A.2] SA_SYME   ||
        if t.is_recoverable() { rec_cnt += 1; } else { fat_cnt += 1; }                                               // | || [A.2] SA_CNT    ||
        if b == TRYTE5_TRUNK_MAX { break; }                                                                          // | || [A.2] SA_BRK    ||
        b += 1;                                                                                                      // | || [A.2] SA_INC    ||
    }                                                                                                                // | || [A.2] SA_LPE    ||
    let mut i = 0usize;                                                                                              // | || [A.2] SA_U0     ||
    while i < ALL_RUNG0_TO_6_DIAG_CODES.len() {                                                                      // | || [A.2] SA_ULP1   ||
        let ci = ALL_RUNG0_TO_6_DIAG_CODES[i];                                                                       // | || [A.2] SA_UCI    ||
        if !ci.is_valid() || ci.tryte5_trunk == Tryte5Trunk::TrapReserved.as_u8() {                                  // | || [A.2] SA_UVLD   ||
            return Err("[E-CORE-0103] error::codes self-audit failed: invalid registry code");                       // | || [A.2] SA_UVERR  ||
        }                                                                                                            // | || [A.2] SA_UVE    ||
        let mut j = i + 1;                                                                                           // | || [A.2] SA_UJ0    ||
        while j < ALL_RUNG0_TO_6_DIAG_CODES.len() {                                                                  // | || [A.2] SA_ULP2   ||
            let cj = ALL_RUNG0_TO_6_DIAG_CODES[j];                                                                   // | || [A.2] SA_UCJ    ||
            if (ci.domain as u8) == (cj.domain as u8) && ci.subcode == cj.subcode {                                  // | || [A.2] SA_UCOL   ||
                return Err("[E-CORE-0103] error::codes self-audit failed: code collision");                          // | || [A.2] SA_UCERR  ||
            }                                                                                                        // | || [A.2] SA_UCE    ||
            j += 1;                                                                                                  // | || [A.2] SA_UJ1    ||
        }                                                                                                            // | || [A.2] SA_UL2E   ||
        i += 1;                                                                                                      // | || [A.2] SA_UI1    ||
    }                                                                                                                // | || [A.2] SA_UL1E   ||
    let mut k = 0usize;                                                                                              // | || [A.2] SA_L0     ||
    while k < ALL_RUNG7_LANG_DIAG_CODES.len() {                                                                      // | || [A.2] SA_LLP1   ||
        let ck = ALL_RUNG7_LANG_DIAG_CODES[k];                                                                       // | || [A.2] SA_LCK    ||
        if !ck.is_valid() || ck.tryte5_trunk == Tryte5Trunk::TrapReserved.as_u8() {                                  // | || [A.2] SA_LVLD   ||
            return Err("[E-CORE-0103] error::codes self-audit failed: invalid lang code");                           // | || [A.2] SA_LVERR  ||
        }                                                                                                            // | || [A.2] SA_LVE    ||
        let mut m = k + 1;                                                                                           // | || [A.2] SA_LM0    ||
        while m < ALL_RUNG7_LANG_DIAG_CODES.len() {                                                                  // | || [A.2] SA_LLP2   ||
            let cm = ALL_RUNG7_LANG_DIAG_CODES[m];                                                                   // | || [A.2] SA_LCM    ||
            if (ck.domain as u8) == (cm.domain as u8) && ck.subcode == cm.subcode {                                  // | || [A.2] SA_LCOL   ||
                return Err("[E-CORE-0103] error::codes self-audit failed: lang code collision");                     // | || [A.2] SA_LCERR  ||
            }                                                                                                        // | || [A.2] SA_LCE    ||
            m += 1;                                                                                                  // | || [A.2] SA_LM1    ||
        }                                                                                                            // | || [A.2] SA_LL2E   ||
        let mut r = 0usize;                                                                                          // | || [A.2] SA_LR0    ||
        while r < ALL_RUNG0_TO_6_DIAG_CODES.len() {                                                                  // | || [A.2] SA_LLP3   ||
            let cr = ALL_RUNG0_TO_6_DIAG_CODES[r];                                                                   // | || [A.2] SA_LCR    ||
            if (ck.domain as u8) == (cr.domain as u8) && ck.subcode == cr.subcode {                                  // | || [A.2] SA_LXCL   ||
                return Err("[E-CORE-0103] error::codes self-audit failed: cross-rung clash");                        // | || [A.2] SA_LXERR  ||
            }                                                                                                        // | || [A.2] SA_LXE    ||
            r += 1;                                                                                                  // | || [A.2] SA_LR1    ||
        }                                                                                                            // | || [A.2] SA_LL3E   ||
        k += 1;                                                                                                      // | || [A.2] SA_LK1    ||
    }                                                                                                                // | || [A.2] SA_LL1E   ||
    let extra_tables: [&[OmniDiagCode]; 3] = [                                                                       // | || [A.2] SA_ET0    ||
        &ALL_RUNG8_TRACK_DIAG_CODES,                                                                                 // | || [A.2] SA_ET1    ||
        &ALL_RUNG7A_FMT_DIAG_CODES,                                                                                  // | || [A.2] SA_ET2    ||
        &ALL_RUNG9_TO_11_CLI_DIAG_CODES,                                                                             // | || [A.2] SA_ET3    ||
    ];                                                                                                               // | || [A.2] SA_ETE    ||
    let mut t_idx = 0usize;                                                                                          // | || [A.2] SA_TI0    ||
    while t_idx < extra_tables.len() {                                                                               // | || [A.2] SA_TLP    ||
        let tbl = extra_tables[t_idx];                                                                               // | || [A.2] SA_TBL    ||
        let mut a = 0usize;                                                                                          // | || [A.2] SA_EA0    ||
        while a < tbl.len() {                                                                                        // | || [A.2] SA_ELP1   ||
            let ca = tbl[a];                                                                                         // | || [A.2] SA_ECA    ||
            if !ca.is_valid() || ca.tryte5_trunk == Tryte5Trunk::TrapReserved.as_u8() {                              // | || [A.2] SA_EVLD   ||
                return Err("[E-CORE-0103] error::codes self-audit failed: invalid R7A..11 code");                    // | || [A.2] SA_EVERR  ||
            }                                                                                                        // | || [A.2] SA_EVE    ||
            let mut b2 = a + 1;                                                                                      // | || [A.2] SA_EB0    ||
            while b2 < tbl.len() {                                                                                   // | || [A.2] SA_ELP2   ||
                let cb = tbl[b2];                                                                                    // | || [A.2] SA_ECB    ||
                if (ca.domain as u8) == (cb.domain as u8) && ca.subcode == cb.subcode {                              // | || [A.2] SA_ECOL   ||
                    return Err("[E-CORE-0103] error::codes self-audit failed: R7A..11 clash");                       // | || [A.2] SA_ECERR  ||
                }                                                                                                    // | || [A.2] SA_ECE    ||
                b2 += 1;                                                                                             // | || [A.2] SA_EB1    ||
            }                                                                                                        // | || [A.2] SA_EL2E   ||
            let mut r = 0usize;                                                                                      // | || [A.2] SA_ER0    ||
            while r < ALL_RUNG0_TO_6_DIAG_CODES.len() {                                                              // | || [A.2] SA_ELP3   ||
                let cr = ALL_RUNG0_TO_6_DIAG_CODES[r];                                                               // | || [A.2] SA_ECR    ||
                if (ca.domain as u8) == (cr.domain as u8) && ca.subcode == cr.subcode {                              // | || [A.2] SA_EXCL   ||
                    return Err("[E-CORE-0103] error::codes self-audit failed: R0..6 clash");                         // | || [A.2] SA_EXERR  ||
                }                                                                                                    // | || [A.2] SA_EXE    ||
                r += 1;                                                                                              // | || [A.2] SA_ER1    ||
            }                                                                                                        // | || [A.2] SA_EL3E   ||
            let mut l = 0usize;                                                                                      // | || [A.2] SA_EL0    ||
            while l < ALL_RUNG7_LANG_DIAG_CODES.len() {                                                              // | || [A.2] SA_ELP4   ||
                let cl = ALL_RUNG7_LANG_DIAG_CODES[l];                                                               // | || [A.2] SA_ECL    ||
                if (ca.domain as u8) == (cl.domain as u8) && ca.subcode == cl.subcode {                              // | || [A.2] SA_EXL    ||
                    return Err("[E-CORE-0103] error::codes self-audit failed: R7B/C clash");                         // | || [A.2] SA_EXLE   ||
                }                                                                                                    // | || [A.2] SA_EXL2   ||
                l += 1;                                                                                              // | || [A.2] SA_EL1    ||
            }                                                                                                        // | || [A.2] SA_EL4E   ||
            let mut p_idx = 0usize;                                                                                  // | || [A.2] SA_EP0    ||
            while p_idx < t_idx {                                                                                    // | || [A.2] SA_ELP5   ||
                let prev = extra_tables[p_idx];                                                                      // | || [A.2] SA_EPV    ||
                let mut q = 0usize;                                                                                  // | || [A.2] SA_EQ0    ||
                while q < prev.len() {                                                                               // | || [A.2] SA_ELP6   ||
                    let cp = prev[q];                                                                                // | || [A.2] SA_ECP    ||
                    if (ca.domain as u8) == (cp.domain as u8) && ca.subcode == cp.subcode {                          // | || [A.2] SA_EXP    ||
                        return Err("[E-CORE-0103] error::codes self-audit: cross-tbl clash");                        // | || [A.2] SA_EXPE   ||
                    }                                                                                                // | || [A.2] SA_EXP2   ||
                    q += 1;                                                                                          // | || [A.2] SA_EQ1    ||
                }                                                                                                    // | || [A.2] SA_EL6E   ||
                p_idx += 1;                                                                                          // | || [A.2] SA_EP1    ||
            }                                                                                                        // | || [A.2] SA_EL5E   ||
            a += 1;                                                                                                  // | || [A.2] SA_EA1    ||
        }                                                                                                            // | || [A.2] SA_EL1E   ||
        t_idx += 1;                                                                                                  // | || [A.2] SA_TI1    ||
    }                                                                                                                // | || [A.2] SA_TLPE   ||
    let sample = OmniDiagCode::error(DiagDomain::Metadata, 101);                                                     // | || [A.2] SA_SMP    ||
    let mut buf = [0u8; 12];                                                                                         // | || [A.2] SA_BUF    ||
    if rec_cnt != TRYTE5_RECOVERABLE_COUNT                                                                           // | || [A.2] SA_C1     ||
        || fat_cnt != TRYTE5_FATAL_COUNT                                                                             // | || [A.2] SA_C2     ||
        || Tryte5Trunk::from_u8(TRYTE5_PAYLOAD_MAX).is_some()                                                        // | || [A.2] SA_C3     ||
        || sample.tryte5_trunk != Tryte5Trunk::TrapParityCrc.as_u8()                                                 // | || [A.2] SA_C4     ||
        || sample.write_tag_buf(&mut buf) != "E-META-0101"                                                           // | || [A.2] SA_C5     ||
        || sample.format_tag() != "E-META-0101"                                                                      // | || [A.2] SA_C6     ||
        || codes_bounds_probe(242, 1) != CodesStatus::Halt                                                           // | || [A.2] SA_C7     ||
        || codes_bounds_probe(244, 0) != CodesStatus::Rollback                                                       // | || [A.2] SA_C8     ||
        || codes_bounds_probe(244, 10_000) != CodesStatus::Rollback                                                  // | || [A.2] SA_C9     ||
        || DIAG_FRWK_HUB_HALT.format_tag() != "E-FRWK-0701"                                                          // | || [A.2] SA_F1     ||
        || DIAG_FRWK_HUB_PARTIAL.format_tag() != "E-FRWK-0703"                                                       // | || [A.2] SA_F2     ||
        || DIAG_LEX_UNCLOSED_BLOCK.format_tag() != "E-CORE-0701"                                                     // | || [A.2] SA_F3     ||
        || DIAG_CORE_BAD_SCOPE.format_tag() != "E-CORE-1010"                                                         // | || [A.2] SA_F4     ||
        || DIAG_LANG_C_HEADER_GUARD.format_tag() != "E-LANG-0101"                                                    // | || [A.2] SA_L1     ||
        || DIAG_LANG_TRAD_HUB_HALT.format_tag() != "E-LANG-1201"                                                     // | || [A.2] SA_L2     ||
        || DIAG_LANG_ASM_DIRECTIVE_OR_BITS.format_tag() != "E-LANG-1301"                                             // | || [A.2] SA_L2A    ||
        || DIAG_LANG_LD_ENTRY_OR_SECTIONS.format_tag() != "E-LANG-1401"                                              // | || [A.2] SA_L2B    ||
        || DIAG_LANG_SYSTEMD_UNIT_OR_SECTION.format_tag() != "E-LANG-1501"                                           // | || [A.2] SA_L2C    ||
        || DIAG_LANG_YAML_SYNTAX_OR_TAB.format_tag() != "E-LANG-1601"                                                // | || [A.2] SA_L2D    ||
        || DIAG_LANG_MODELFILE_FROM_OR_SYNTAX.format_tag() != "E-LANG-1701"                                          // | || [A.2] SA_L2E    ||
        || DIAG_OMNI_ASM_TRANSITION_OR_LANE.format_tag() != "E-OMNI-0101"                                            // | || [A.2] SA_L3     ||
        || DIAG_OMNI_LANGS_HUB_HALT.format_tag() != "E-OMNI-0801"                                                    // | || [A.2] SA_L4     ||
        || DIAG_TRCK_TYPES_POLICY_DRIFT.format_tag() != "E-TRCK-0101"                                                // | || [A.2] SA_T1     ||
        || DIAG_TRCK_SUITE_HALT.format_tag() != "E-TRCK-0701"                                                        // | || [A.2] SA_T2     ||
        || DIAG_FMT_TYPES_COUNT_DRIFT.format_tag() != "E-FMT-0101"                                                   // | || [A.2] SA_M1     ||
        || DIAG_FMT_ENGINE_TIER3_LOCKED.format_tag() != "E-FMT-0601"                                                 // | || [A.2] SA_M2     ||
        || DIAG_CLI_ARGS_UNKNOWN_FLAG.format_tag() != "E-CLI-0101"                                                   // | || [A.2] SA_K1     ||
        || DIAG_OMNITOOL_BIN_PREFLIGHT_HALT.format_tag() != "E-CLI-1104"                                             // | || [A.2] SA_K2     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-CORE-0103] error::codes self-audit failed: parity or format drifted");                        // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `codes_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if self-audit breaks before Block 5 emits Flight Cards or committed tags.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `codes_self_audit` + `eval_diag_code_status` cleanly for Block 5 Sandwich execution.       | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate over `Option<&OmniDiagCode>`, returning [`CodesStatus`].
 *
 * # Arguments
 * - `code`: Optional [`OmniDiagCode`] to validate (`None` represents an uncoded standby slot).
 *
 * # Returns
 * - `CodesStatus::Halt` (self-audit or Tryte5 `< 243`), `CodesStatus::Rollback` (bad subcode),
 *   `CodesStatus::Await` (`None`), or `CodesStatus::Proceed` (valid).
 *
 * # Panics & Invariants
 * - Never panics; runs [`codes_self_audit`] fail-closed prior to [`eval_diag_code_status`].
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `CodesStatus::Halt` (`[E-CORE-0103 | Tryte5 243/0xF3 Halt]`).
 * - Invalid Tryte5 byte `< 243` -> `CodesStatus::Halt` (`[E-CORE-0101 | Tryte5 255/0xFF]`).
 * - Subcode outside `1..=9999` -> `CodesStatus::Rollback` (`[E-CORE-0102 | Tryte5 249/0xF9]`).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn codes_triad_gate(code: Option<&OmniDiagCode>) -> CodesStatus {                                                // | || [A.3] TRIAD_FN  ||
    if codes_self_audit().is_err() {                                                                                 // | || [A.3] GATE_WIRE ||
        return CodesStatus::Halt;                                                                                    // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_diag_code_status(code)                                                                                    // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_tryte5_pins@R20 | A.2=codes_self_audit@R10 | A.3=codes_triad_gate@R15 | A.4=unit_suite@R5    | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves Track 0 Tryte5 1:1 parity, stack/heap formatting, C.2 projectors & C.4 commit gates.         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Diagnostic Code Tests ([STD]) ]------------------------------------------------ | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (Always Pass): verifies nominal `OmniDiagCode` formatting, Tryte5 symbol helpers,
     * `codes_flight_card` projection (`C.1`/`C.2`), and `C.4` `commit_diag_tag` acceptance.
     *
     * # Arguments
     * - *None* (inline `#[test]` harness).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!`/`assert!` if nominal tag formatting or Tryte5 tokens regress.
     *
     * # Diagnostic & DAR Codes
     * - Exercises `[E-META-0101 | Tryte5 251/0xFB TrapParityCrc]` and Tryte5 `248`/`252`/`254`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_codes_sec1_always_pass_format_and_trunk() {                                                              // | || [A.4] SEC1_PASS ||
        let c = OmniDiagCode::error(DiagDomain::Metadata, 101);                                                      // | || [A.4] T1_C      ||
        assert_eq!(c.format_tag(), "E-META-0101");                                                                   // | || [A.4] T1_TAG    ||
        assert_eq!(c.tryte5_trunk, Tryte5Trunk::TrapParityCrc.as_u8());                                              // | || [A.4] T1_T5     ||
        let card = codes_flight_card(Some(&c));                                                                      // | || [A.4] T1_CARD   ||
        assert_eq!(project_codes_rail_label(&card), "CLEAR:PROCEED");                                                // | || [A.4] T1_RAIL   ||
        assert_eq!(project_codes_tryte5(&card), 251);                                                                // | || [A.4] T1_PT5    ||
        assert!(can_commit_codes_card(&card));                                                                       // | || [A.4] T1_CMT    ||
        assert_eq!(commit_diag_tag(&card, &c).as_deref(), Ok("E-META-0101"));                                        // | || [A.4] T1_OUT    ||
        assert_eq!(Tryte5Trunk::TrapBus.t4_state_token(), "-1:ROLLBACK");                                            // | || [A.4] T1_TB1    ||
        assert_eq!(Tryte5Trunk::TrapBus.band_id(), "hardware_traps");                                                // | || [A.4] T1_TB2    ||
        assert_eq!(Tryte5Trunk::TrapBus.short_symbol(), "TRAP_BUS");                                                 // | || [A.4] T1_TB3    ||
        assert_eq!(Tryte5Trunk::TrapWatchdog.t4_state_token(), "NULL:HALT");                                         // | || [A.4] T1_WD1    ||
        assert_eq!(Tryte5Trunk::TrapReserved.t4_state_token(), "0:AWAIT");                                           // | || [A.4] T1_RS1    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (Never Fail): verifies out-of-band Tryte5 octets (`0`/`242`) and subcode `0` fail
     * closed across `B.1`/`B.3`/`C.2` and are refused by `C.4` `commit_diag_tag`.
     *
     * # Arguments
     * - *None* (inline `#[test]` harness).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!`/`assert!` if invalid trunks or subcode `0` pass commit gates.
     *
     * # Diagnostic & DAR Codes
     * - Exercises `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel]` and `[E-CORE-0102 | Tryte5 249]`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_codes_sec2_never_fail_rejects_out_of_band_trunk() {                                                      // | || [A.4] SEC2_FAIL ||
        assert!(!is_valid_tryte5_trunk(0));                                                                          // | || [A.4] T2_Z      ||
        assert!(!is_valid_tryte5_trunk(242));                                                                        // | || [A.4] T2_242    ||
        let bad_t5 = OmniDiagCode {                                                                                  // | || [A.4] T2_BT1    ||
            level: DiagLevel::Error,                                                                                 // | || [A.4] T2_BT2    ||
            domain: DiagDomain::Core,                                                                                // | || [A.4] T2_BT3    ||
            subcode: 101,                                                                                            // | || [A.4] T2_BT4    ||
            tryte5_trunk: 242,                                                                                       // | || [A.4] T2_BT5    ||
        };                                                                                                           // | || [A.4] T2_BTE    ||
        let bad_sub = OmniDiagCode::error(DiagDomain::Core, 0);                                                      // | || [A.4] T2_BS     ||
        let card_h = codes_flight_card(Some(&bad_t5));                                                               // | || [A.4] T2_CH     ||
        let card_r = codes_flight_card(Some(&bad_sub));                                                              // | || [A.4] T2_CR     ||
        assert_eq!(project_codes_diag_tag(&card_h), "E-CORE-0101");                                                  // | || [A.4] T2_DH     ||
        assert_eq!(project_codes_diag_tag(&card_r), "E-CORE-0102");                                                  // | || [A.4] T2_DR     ||
        assert!(!can_commit_codes_card(&card_h) && commit_diag_tag(&card_h, &bad_t5).is_err());                      // | || [A.4] T2_NH     ||
        assert!(!can_commit_codes_card(&card_r) && commit_diag_tag(&card_r, &bad_sub).is_err());                     // | || [A.4] T2_NR     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (Invariants & Limits): verifies all 14 `DiagDomain`s map to recoverable in-band
     * Tryte5 trunks and checks `ALL_RUNG0_TO_6_DIAG_CODES` (`166`) plus `FRWK`/Rung-0 tags.
     *
     * # Arguments
     * - *None* (inline `#[test]` harness).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!`/`assert!` if any domain trunk, prefix, or registry count drifts.
     *
     * # Diagnostic & DAR Codes
     * - Exercises `[E-FRWK-0703 | 245]`, `[I-SEAL-0001 | 246]`, and `[E-CLI-0005 | 255]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_codes_sec3_invariants_all_domains_in_tryte5_range() {                                                    // | || [A.4] SEC3_INV  ||
        let domains = [                                                                                              // | || [A.4] T3_D0     ||
            DiagDomain::Core, DiagDomain::Metadata, DiagDomain::Opening, DiagDomain::Body,                           // | || [A.4] T3_D1     ||
            DiagDomain::Audit, DiagDomain::Closing, DiagDomain::TraditionalLang,                                     // | || [A.4] T3_D2     ||
            DiagDomain::OmniCodeLang, DiagDomain::Track, DiagDomain::Rules,                                          // | || [A.4] T3_D3     ||
            DiagDomain::Fmt, DiagDomain::Scripture, DiagDomain::Cli, DiagDomain::Framework,                          // | || [A.4] T3_D4     ||
        ];                                                                                                           // | || [A.4] T3_DE     ||
        for dom in domains {                                                                                         // | || [A.4] T3_LP     ||
            let trunk = dom.default_trunk();                                                                         // | || [A.4] T3_TRK    ||
            assert!(is_valid_tryte5_trunk(trunk.as_u8()) && trunk.is_recoverable());                                 // | || [A.4] T3_CHK    ||
            assert!(!dom.prefix().is_empty());                                                                       // | || [A.4] T3_PFX    ||
        }                                                                                                            // | || [A.4] T3_LPE    ||
        assert_eq!(ALL_RUNG0_TO_6_DIAG_CODES.len(), 166);                                                            // | || [A.4] T3_ALL    ||
        assert_eq!(ALL_RUNG7_LANG_DIAG_CODES.len(), 100);                                                            // | || [A.4] T3_AL7    ||
        assert_eq!(DIAG_LANG_ASM_DIRECTIVE_OR_BITS.format_tag(), "E-LANG-1301");                                     // | || [A.4] T3_ASM    ||
        assert_eq!(DIAG_LANG_LD_ENTRY_OR_SECTIONS.format_tag(), "E-LANG-1401");                                      // | || [A.4] T3_LD     ||
        assert_eq!(DIAG_LANG_SYSTEMD_UNIT_OR_SECTION.format_tag(), "E-LANG-1501");                                   // | || [A.4] T3_SYSD   ||
        assert_eq!(DIAG_LANG_YAML_SYNTAX_OR_TAB.format_tag(), "E-LANG-1601");                                        // | || [A.4] T3_YAML   ||
        assert_eq!(DIAG_LANG_MODELFILE_FROM_OR_SYNTAX.format_tag(), "E-LANG-1701");                                  // | || [A.4] T3_MDLF   ||
        assert_eq!(ALL_RUNG8_TRACK_DIAG_CODES.len(), 28);                                                            // | || [A.4] T3_AL8    ||
        assert_eq!(ALL_RUNG7A_FMT_DIAG_CODES.len(), 28);                                                             // | || [A.4] T3_AL7A   ||
        assert_eq!(ALL_RUNG9_TO_11_CLI_DIAG_CODES.len(), 44);                                                        // | || [A.4] T3_AL9    ||
        assert_eq!(DIAG_TRCK_TYPES_POLICY_DRIFT.format_tag(), "E-TRCK-0101");                                        // | || [A.4] T3_TR1    ||
        assert_eq!(DIAG_FMT_ENGINE_TIER3_LOCKED.format_tag(), "E-FMT-0601");                                         // | || [A.4] T3_FM6    ||
        assert_eq!(DIAG_CLI_ARGS_UNKNOWN_FLAG.format_tag(), "E-CLI-0101");                                           // | || [A.4] T3_CL1    ||
        assert_eq!(DIAG_OMNITOOL_BIN_PREFLIGHT_HALT.format_tag(), "E-CLI-1104");                                     // | || [A.4] T3_CL2    ||
        assert_eq!(DIAG_FRWK_HUB_PARTIAL.format_tag(), "E-FRWK-0703");                                               // | || [A.4] T3_FW     ||
        assert_eq!(DIAG_BUILD_MODA_PROCEED.format_tag(), "I-SEAL-0001");                                             // | || [A.4] T3_B1     ||
        assert_eq!(DIAG_BUILD_PATH_TRAVERSAL.format_tag(), "E-CLI-0005");                                            // | || [A.4] T3_B5     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (Emergence): verifies full Rung-1A readiness across `codes_static_proof`,
     * `codes_self_audit`, `codes_proof_sheet` (`A.5`), and Block 5 `C.1`/`C.3` seals.
     *
     * # Arguments
     * - *None* (inline `#[test]` harness).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!`/`assert!` if Proof Sheet baton gating or `CODES_MODULE_ID` drifts.
     *
     * # Diagnostic & DAR Codes
     * - Exercises clean `0x01` baton, `CLEAR:AWAIT`, and escalation `102` (`[E-CORE-0102]`).
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_codes_sec4_emergence_self_audit() {                                                                      // | || [A.4] SEC4_EMER ||
        let await_card = codes_flight_card(None);                                                                    // | || [A.4] T4_AW     ||
        let ok_code = OmniDiagCode::error(DiagDomain::Metadata, 101);                                                // | || [A.4] T4_OKC    ||
        let ps_ok = codes_proof_sheet(Some(&ok_code));                                                               // | || [A.4] T4_PSOK   ||
        let bad_sub = OmniDiagCode::error(DiagDomain::Core, 0);                                                      // | || [A.4] T4_BS     ||
        let ps_bad = codes_proof_sheet(Some(&bad_sub));                                                              // | || [A.4] T4_PSB    ||
        assert!(codes_static_proof());                                                                               // | || [A.4] T4_SP     ||
        assert!(codes_self_audit().is_ok());                                                                         // | || [A.4] T4_SA     ||
        assert!(is_codes_ready() && codes_status() == "READY");                                                      // | || [A.4] T4_RDY    ||
        assert_eq!(project_codes_rail_label(&await_card), "CLEAR:AWAIT");                                            // | || [A.4] T4_RAIL   ||
        assert!(can_commit_codes_card(&await_card));                                                                 // | || [A.4] T4_CMT    ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PSV    ||
        assert_eq!(ps_ok.soundness, 1);                                                                              // | || [A.4] T4_PSS    ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PSM    ||
        assert_eq!(ps_ok.escalation_code, 0);                                                                        // | || [A.4] T4_PSE    ||
        assert_ne!(ps_ok.earned_baton, 0);                                                                           // | || [A.4] T4_PSBN   ||
        assert_eq!(ps_bad.validity, -1);                                                                             // | || [A.4] T4_BV     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BB     ||
        assert_eq!(ps_bad.escalation_code, 102);                                                                     // | || [A.4] T4_BE     ||
        assert_eq!(CODES_MODULE_ID, "omnicode.track7.validator.omnicheck.error.codes");                              // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]-------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CodesProofSheet` evaluating A.1..A.4 once (`1x`) and releasing `earned_baton`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `codes_self_audit()` re-runs in Block 5 and feeds O(1) baton to Rung 1B/1C/1D. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `codes_static_proof` certifies A.1 at compile time; `codes_proof_sheet` drives `C.1` in `1x`.       | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, `codes_static_proof` & `codes_proof_sheet` ] - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-1A Tryte5 bounds, slot counts & POD sizes (`true`).
 *
 * Evaluated at zero runtime cost by [`codes_proof_sheet`] and downstream Rung-1B/1C proof sheets.
 *
 * # Arguments
 * - *None* (zero-argument compile-time axiom predicate).
 *
 * # Returns
 * - `true` when Rev 5, baton bit `0x01`, Tryte5 range `243..=255`, `10+3 == 13`, and 6B/20B/16B
 *   C-ABI sizes all hold simultaneously.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - Returning `false` triggers `[E-CORE-0103 | Tryte5 243/0xF3 Halt]` inside [`codes_proof_sheet`].
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn codes_static_proof() -> bool {                                                                          // | || [A.5] FN_SP     ||
    CODES_INTERFACE_REV == 5                                                                                         // | || [A.5] SP_1      ||
        && CODES_BATON_BIT == 0x01                                                                                   // | || [A.5] SP_2      ||
        && TRYTE5_PAYLOAD_MAX == 242                                                                                 // | || [A.5] SP_3      ||
        && TRYTE5_TRUNK_MIN == 243                                                                                   // | || [A.5] SP_4      ||
        && TRYTE5_TRUNK_MAX == 255                                                                                   // | || [A.5] SP_5      ||
        && TRYTE5_RECOVERABLE_COUNT + TRYTE5_FATAL_COUNT == TRYTE5_TRUNK_COUNT                                       // | || [A.5] SP_6      ||
        && core::mem::size_of::<OmniDiagCode>() == 6                                                                 // | || [A.5] SP_7      ||
        && core::mem::size_of::<CodesFlightCard>() == 20                                                             // | || [A.5] SP_8      ||
        && core::mem::size_of::<CodesProofSheet>() == 16                                                           // ==| || [A.5] SP_9      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`CodesProofSheet`].
 *
 * Releases a non-zero `earned_baton` strictly when `validity > 0` and `t4_verdict >= 0`. Withholds
 * `0` and stamps exact `escalation_code` (`101`, `102`, or `103`) on any fault.
 *
 * # Arguments
 * - `code`: Optional [`OmniDiagCode`] to evaluate (`None` synthesizes an `0:AWAIT` proof sheet).
 *
 * # Returns
 * - 16-byte [`CodesProofSheet`] POD carrying `earned_baton`, `criteria_mask`, `escalation_code`,
 *   per-section T4 scores, `validity`, `soundness`, and monotone meet `t4_verdict`.
 *
 * # Panics & Invariants
 * - Never panics; single-pass `1x` evaluation (`O(1)` stack POD, zero duplicate self-audits).
 *
 * # Diagnostic & DAR Codes
 * - `escalation_code == 101` (`[E-CORE-0101 | Tryte5 255]`), `102` (`[E-CORE-0102 | 249]`), or
 *   `103` (`[E-CORE-0103 | 243]`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn codes_proof_sheet(code: Option<&OmniDiagCode>) -> CodesProofSheet {                                           // | || [A.5] FN_PS     ||
    let sec1: i8 = if codes_static_proof() { 1 } else { -2 };                                                        // | || [A.5] PS_S1     ||
    let sec2: i8 = if codes_self_audit().is_ok() { 1 } else { -2 };                                                  // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec2 > 0 {                                                                                     // | || [A.5] PS_S3A    ||
        eval_diag_code_status(code) as i8                                                                            // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        CodesStatus::Halt as i8                                                                                      // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 { 1 } else { sec3 };                                         // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let mut t4 = sec1;                                                                                               // | || [A.5] PS_T0     ||
    if sec2 < t4 { t4 = sec2; }                                                                                      // | || [A.5] PS_T1     ||
    if sec3 < t4 { t4 = sec3; }                                                                                      // | || [A.5] PS_T2     ||
    if sec4 < t4 { t4 = sec4; }                                                                                      // | || [A.5] PS_T3     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 {                                                                // | || [A.5] PS_V1     ||
        1                                                                                                            // | || [A.5] PS_V2     ||
    } else if mask == 0x000F {                                                                                       // | || [A.5] PS_V3     ||
        -2                                                                                                           // | || [A.5] PS_V4     ||
    } else {                                                                                                         // | || [A.5] PS_V5     ||
        -1                                                                                                           // | || [A.5] PS_V6     ||
    };                                                                                                               // | || [A.5] PS_VE     ||
    let soundness: i8 = if validity == 1 && t4 == 1 {                                                                // | || [A.5] PS_N1     ||
        1                                                                                                            // | || [A.5] PS_N2     ||
    } else if validity == 1 && t4 == 0 {                                                                             // | || [A.5] PS_N3     ||
        0                                                                                                            // | || [A.5] PS_N4     ||
    } else {                                                                                                         // | || [A.5] PS_N5     ||
        -1                                                                                                           // | || [A.5] PS_N6     ||
    };                                                                                                               // | || [A.5] PS_NE     ||
    let escalation_code: u16 = if validity > 0 {                                                                     // | || [A.5] PS_E0     ||
        0                                                                                                            // | || [A.5] PS_E1     ||
    } else if sec1 <= 0 || sec2 <= 0 {                                                                               // | || [A.5] PS_E2     ||
        103                                                                                                          // | || [A.5] PS_E3     ||
    } else if sec3 == (CodesStatus::Rollback as i8) {                                                                // | || [A.5] PS_E4     ||
        102                                                                                                          // | || [A.5] PS_E5     ||
    } else {                                                                                                         // | || [A.5] PS_E6     ||
        101                                                                                                          // | || [A.5] PS_E7     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CODES_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                      // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    CodesProofSheet {                                                                                                // | || [A.5] PS_LIT    ||
        earned_baton,                                                                                                // | || [A.5] PS_LB     ||
        criteria_mask: mask,                                                                                         // | || [A.5] PS_LM     ||
        escalation_code,                                                                                             // | || [A.5] PS_LE     ||
        sec1_verify: sec1,                                                                                           // | || [A.5] PS_L1     ||
        sec2_validate: sec2,                                                                                         // | || [A.5] PS_L2     ||
        sec3_triad: sec3,                                                                                            // | || [A.5] PS_L3     ||
        sec4_emerge: sec4,                                                                                           // | || [A.5] PS_L4     ||
        validity,                                                                                                    // | || [A.5] PS_LV     ||
        soundness,                                                                                                   // | || [A.5] PS_LS     ||
        t4_verdict: t4,                                                                                              // | || [A.5] PS_LT     ||
        reserved: 0,                                                                                                 // | || [A.5] PS_LP     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms every error code number and text tag formats cleanly before use.              : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 8 const Track-0 parity assertions, `codes_self_audit`, Signal Triad,       : || [A.6] INTERMED  ||
// ||   :   DAR_MAP, and 4-section #[cfg(test)] coverage across `C.2` projection and `C.4` commit gates.                : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-1A DAR airlock proving exact `10 rec + 3 fatal == 13`     : || [A.6] ENGINE    ||
// ||   :   parity with Track 0 `sentinels.toml`, 6B/20B C-ABI PODs & Rung-0 `build.rs` preset parity.                  : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=toolchain | subsystems=3                : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=9 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true                  : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `codes_flight_card`, `execute_diag_code`, `is_codes_ready`.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 / DiagTag projectors + 4 T4 positions. | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CODES_MODULE_ID`, `CODES_SEALED` baton & Block 4 A.5 proof ref. | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_codes_card`, `commit_diag_tag` & `@closing_contract`.| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `codes_triad_gate` first, populates 20B `CodesFlightCard` & exposes readiness probes.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no diagnostic tag commits until Block 4 validates Tryte5 & subcode pins. | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `codes_flight_card`, `execute_diag_code`, `is_codes_ready` & `codes_status` gate Rung-1A outputs.   | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Code Execution Port ([MIN/REQ]) ]----------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`CodesFlightCard`] from Block 4 `A.5` [`codes_proof_sheet`] (`1x`).
 *
 * # Arguments
 * - `code`: Optional reference to an [`OmniDiagCode`] (`None` yields an `0:AWAIT` card).
 *
 * # Returns
 * - 20-byte [`CodesFlightCard`] POD stamped with Rev 5, `baton_mask` (`0x01` or `0x00`),
 *   validated coordinates, Double-Rail state (`macro_cpi`, `micro_si`), and `dar_code`.
 *
 * # Panics & Invariants
 * - Never panics; evaluates Block 4 once (`1x`), `ALLOC_ZERO_HEAP`, zero duplicate self-audits.
 *
 * # Diagnostic & DAR Codes
 * - Valid code -> `micro_si = +1`, `dar_code = 0`, `baton_mask = 0x01` (`"T-CORE-0100"`).
 * - `None` -> `micro_si = 0`, `dar_code = 0`, `tryte5_trunk = 245`, `baton_mask = 0x01`.
 * - Bad Tryte5 (`< 243`) -> `dar_code = 101` (`[E-CORE-0101 | Tryte5 255/0xFF NullSentinel]`).
 * - Bad subcode (`0`/`>9999`) -> `dar_code = 102` (`[E-CORE-0102 | Tryte5 249/0xF9]`).
 * - Broken self-audit -> `dar_code = 103` (`[E-CORE-0103 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn codes_flight_card(code: Option<&OmniDiagCode>) -> CodesFlightCard {                                           // | || [C.1] FN_FC     ||
    let ps = codes_proof_sheet(code);                                                                                // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    let (subcode, trunk, lvl, dom, rec) = match code {                                                               // | || [C.1] FC_UNP    ||
        Some(c) if ready => (                                                                                        // | || [C.1] FC_SOME   ||
            c.subcode,                                                                                               // | || [C.1] FC_S1     ||
            c.tryte5_trunk,                                                                                          // | || [C.1] FC_S2     ||
            c.level.tag_char() as u8,                                                                                // | || [C.1] FC_S3     ||
            c.domain as u8,                                                                                          // | || [C.1] FC_S4     ||
            u8::from(Tryte5Trunk::from_u8(c.tryte5_trunk).is_some_and(Tryte5Trunk::is_recoverable)),                 // | || [C.1] FC_S5     ||
        ),                                                                                                           // | || [C.1] FC_SE     ||
        None if ready => (0, Tryte5Trunk::Await.as_u8(), b'I', DiagDomain::Core as u8, 1),                           // | || [C.1] FC_NONE   ||
        _ => (                                                                                                       // | || [C.1] FC_BAD    ||
            0,                                                                                                       // | || [C.1] FC_B1     ||
            match ps.escalation_code {                                                                               // | || [C.1] FC_B2     ||
                102 => Tryte5Trunk::TrapBounds.as_u8(),                                                              // | || [C.1] FC_B3     ||
                103 => Tryte5Trunk::Halt.as_u8(),                                                                    // | || [C.1] FC_B4     ||
                _ => Tryte5Trunk::NullSentinel.as_u8(),                                                              // | || [C.1] FC_B5     ||
            },                                                                                                       // | || [C.1] FC_B6     ||
            b'E',                                                                                                    // | || [C.1] FC_B7     ||
            DiagDomain::Core as u8,                                                                                  // | || [C.1] FC_B8     ||
            u8::from(ps.escalation_code == 102),                                                                     // | || [C.1] FC_B9     ||
        ),                                                                                                           // | || [C.1] FC_BE     ||
    };                                                                                                               // | || [C.1] FC_UNPE   ||
    CodesFlightCard {                                                                                                // | || [C.1] FC_LIT    ||
        rev: CODES_INTERFACE_REV,                                                                                    // | || [C.1] FC_REV    ||
        baton_mask: if ready { CODES_BATON_BIT } else { 0x00 },                                                      // | || [C.1] FC_BTN    ||
        subcode,                                                                                                     // | || [C.1] FC_SUB    ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        level_byte: lvl,                                                                                             // | || [C.1] FC_LVL    ||
        domain_id: dom,                                                                                              // | || [C.1] FC_DOM    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        recoverable: rec,                                                                                            // | || [C.1] FC_RCV    ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_DAR    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Runs Block 4 [`codes_triad_gate`] and returns a validated [`OmniDiagCode`] or fault status.
 *
 * # Arguments
 * - `code`: Owned 6-byte [`OmniDiagCode`] candidate to validate and pass onward.
 *
 * # Returns
 * - `Ok(code)` when [`codes_triad_gate`] yields `Proceed` or `Await`; `Err(fault)` otherwise.
 *
 * # Errors
 * - Returns `Err(CodesStatus::Rollback)` (`[E-CORE-0102 | Tryte5 249]`) for out-of-range
 *   subcodes or `Err(CodesStatus::Halt)` (`[E-CORE-0101]` / `[E-CORE-0103]`) for bad Tryte5
 *   trunks or self-audit tripwires.
 *
 * # Panics & Invariants
 * - Never panics; enforces Sandwich preflight before handing back validated `code`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255]`, `[E-CORE-0102 | Tryte5 249]`, `[E-CORE-0103 | Tryte5 243]`.
 */                                                                                                                  // | || [C.1] DOC_EX    ||
pub fn execute_diag_code(code: OmniDiagCode) -> Result<OmniDiagCode, CodesStatus> {                                  // | || [C.1] FN_EX     ||
    match codes_triad_gate(Some(&code)) {                                                                            // | || [C.1] EX_M      ||
        CodesStatus::Proceed | CodesStatus::Await => Ok(code),                                                     // ==| || [C.1] EX_OK     ||
        fault => Err(fault),                                                                                         // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_ME     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
/**
 * Returns `true` when `error::codes` passes [`codes_self_audit`] cleanly without panicking.
 *
 * # Arguments
 * - *None* (zero-argument Rung-1A readiness probe).
 *
 * # Returns
 * - `true` when [`codes_self_audit`] returns `Ok(())`; `false` on any parity or collision drift.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive, consumed by `error::mod::error_active_mask`.
 *
 * # Diagnostic & DAR Codes
 * - Returns `false` if `[E-CORE-0103 | Tryte5 243/0xF3 Halt]` fires inside self-audit.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_codes_ready() -> bool {                                                                                    // | || [C.1] FN_RDY    ||
    codes_self_audit().is_ok()                                                                                       // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-1A telemetry probes.
 *
 * # Arguments
 * - *None* (zero-argument static health string accessor).
 *
 * # Returns
 * - `"READY"` when [`is_codes_ready`] holds; `"UNAVAILABLE"` otherwise.
 *
 * # Panics & Invariants
 * - Never panics; `ALLOC_ZERO_HEAP`, static ASCII literal output.
 *
 * # Diagnostic & DAR Codes
 * - Emits `"UNAVAILABLE"` whenever `[E-CORE-0103 | Tryte5 243/0xF3 Halt]` trips.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn codes_status() -> &'static str {                                                                              // | || [C.1] FN_STS    ||
    if is_codes_ready() { "READY" } else { "UNAVAILABLE" }                                                           // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CodesFlightCard` onto 4 safe-stop exits, Double-Rail posture, Tryte5 & DAR fault tags.    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping ensures out-of-band Tryte5 octets and zero subcodes project exact DAR fault IDs.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto `CLEAR/THROW/TRIP`, `243..255` & tags.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Valid Tryte5 243..=255 + subcode 1..=9999 -> baton 0x01 & FlightCard clear )        | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Optional uncoded diagnostic slot resting calmly at Tryte5 245 Await )               | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Subcode 0 or >9999 caught -> E-CORE-0102 / Tryte5 249 Closing <-- Audit )           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Tryte5 <243 E-CORE-0101 or self-audit E-CORE-0103 locks code emission closed )      | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`CodesFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CodesFlightCard`] synthesized in Block 5 `C.1`.
 *
 * # Returns
 * - Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 *   `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - `macro_cpi <= 0` or `micro_si <= -2` -> `"TRIP:HALT"` (`[E-CORE-0101]` / `[E-CORE-0103]`).
 * - `micro_si == -1` -> `"THROW:ROLLBACK"` (`[E-CORE-0102 | Tryte5 249/0xF9 TrapBounds]`).
 * - `micro_si == 0` -> `"CLEAR:AWAIT"` | `micro_si > 0` -> `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_codes_rail_label(card: &CodesFlightCard) -> &'static str {                                      // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CodesStatus::Halt as i8) {                                           // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (CodesStatus::Rollback as i8) {                                                       // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (CodesStatus::Await as i8) {                                                          // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`CodesFlightCard`] onto its guaranteed in-band Tryte5 sentinel byte (`243..=255`).
 *
 * Clamps any `< 243` field safely onto `255` (`Tryte5Trunk::NullSentinel`, `E-CORE-0101`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CodesFlightCard`].
 *
 * # Returns
 * - Guaranteed in-band Tryte5 octet in `243..=255` (`243` on `macro_cpi <= 0`, `card.tryte5_trunk`
 *   when valid, else `255`).
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, output always satisfies [`is_valid_tryte5_trunk`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0103 | Tryte5 243]` on `macro_cpi <= 0`; `[E-CORE-0101 | Tryte5 255]` on clamp.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_codes_tryte5(card: &CodesFlightCard) -> u8 {                                                    // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PT5_MC    ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_MCR   ||
    } else if is_valid_tryte5_trunk(card.tryte5_trunk) {                                                             // | || [C.2] PT5_OK    ||
        card.tryte5_trunk                                                                                          // ==| || [C.2] PT5_OKR   ||
    } else {                                                                                                         // | || [C.2] PT5_FB    ||
        Tryte5Trunk::NullSentinel.as_u8()                                                                            // | || [C.2] PT5_FBR   ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`CodesFlightCard`] onto its canonical module-level DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CodesFlightCard`].
 *
 * # Returns
 * - Static ASCII tag: `"E-CORE-0103"`, `"E-CORE-0102"`, `"E-CORE-0101"`, `"I-CORE-0100"`,
 *   or `"T-CORE-0100"`.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - `dar_code == 103` or `macro_cpi <= 0` -> `"[E-CORE-0103 | Tryte5 243/0xF3 Halt]"`.
 * - `dar_code == 102` or `micro_si == -1` -> `"[E-CORE-0102 | Tryte5 249/0xF9 TrapBounds]"`.
 * - `dar_code == 101` or `micro_si <= -2` -> `"[E-CORE-0101 | Tryte5 255/0xFF NullSentinel]"`.
 * - Clean `Await` -> `"I-CORE-0100"` | Clean `Proceed` -> `"T-CORE-0100"`.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_codes_diag_tag(card: &CodesFlightCard) -> &'static str {                                        // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.dar_code == 103 {                                                                 // | || [C.2] PDT_103   ||
        "E-CORE-0103"                                                                                                // | || [C.2] PDT_R3    ||
    } else if card.dar_code == 102 || card.micro_si == (CodesStatus::Rollback as i8) {                               // | || [C.2] PDT_102   ||
        "E-CORE-0102"                                                                                                // | || [C.2] PDT_R2    ||
    } else if card.dar_code == 101 || card.micro_si <= (CodesStatus::Halt as i8) {                                   // | || [C.2] PDT_101   ||
        "E-CORE-0101"                                                                                                // | || [C.2] PDT_R1    ||
    } else if card.micro_si == (CodesStatus::Await as i8) {                                                          // | || [C.2] PDT_AW    ||
        "I-CORE-0100"                                                                                                // | || [C.2] PDT_RA    ||
    } else {                                                                                                         // | || [C.2] PDT_PR    ||
        "T-CORE-0100"                                                                                              // ==| || [C.2] PDT_RP    ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Earned Rung-1A Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CODES_MODULE_ID` matching Block 1 `@id` and `CODES_SEALED` earned Rung-1A baton.         | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `src/error/mod.rs` an O(1) compile-time baton (`CODES_SEALED == 1`) without re-climbing.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant for `error::codes` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * - Pinned to `"omnicode.track7.validator.omnicheck.error.codes"`; verified non-empty in
 *   [`can_commit_codes_card`] and `error::mod::ERROR_SUBMODULES`.
 *
 * # Diagnostic & DAR Codes
 * - Emptiness or mismatch fails `[E-CORE-0103 | Tryte5 243/0xF3 Halt]` / `[E-CORE-0004]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CODES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.error.codes";                                 // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `error::codes` (`1`).
 *
 * Consumed by `src/error/mod.rs` in O(1) to certify Leaf 1A (`0x01`) readiness.
 *
 * # Value & Invariants
 * - Strictly `1` once Rung-1A closes cleanly; asserted statically by `dar_ticket`, `log_msg`,
 *   and `error/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - Non-`1` value blocks commit with `[E-CORE-0103 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CODES_SEALED: u32 = 1;                                                                                   // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law in live code (`can_commit_codes_card` & `commit_diag_tag`) + contract.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents malformed or unverified diagnostic codes from entering structured logs or CLI reports.     | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_codes_card` verifies POD pins in `const fn`; `commit_diag_tag` gates tag materialization| || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Tag Gate ([STD]) ]--------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Commit Predicate & Atomic Code Tag Emitter ] - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may commit a diagnostic code tag.
 *
 * Returns `true` strictly when `CODES_SEALED == 1`, `card.rev == CODES_INTERFACE_REV`,
 * `card.baton_mask == CODES_BATON_BIT`, `card.macro_cpi > 0`, `card.micro_si >= 0`, and
 * `card.dar_code == 0` with an in-band `tryte5_trunk` (`243..=255`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CodesFlightCard`] from Block 5 `C.1`.
 *
 * # Returns
 * - `true` strictly on verified `+1:PROCEED` or `0:AWAIT`; `false` on any fault or drift.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - Refuses `-1:ROLLBACK` (`[E-CORE-0102 | Tryte5 249]`) and `NULL:HALT` (`[E-CORE-0101]` /
 *   `[E-CORE-0103]`).
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_codes_card(card: &CodesFlightCard) -> bool {                                                 // | || [C.4] FN_CAN    ||
    CODES_SEALED == 1                                                                                                // | || [C.4] CAN_SLD   ||
        && codes_static_proof()                                                                                      // | || [C.4] CAN_SP    ||
        && !CODES_MODULE_ID.is_empty()                                                                               // | || [C.4] CAN_ID    ||
        && card.rev == CODES_INTERFACE_REV                                                                           // | || [C.4] CAN_REV   ||
        && card.baton_mask == CODES_BATON_BIT                                                                        // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (CodesStatus::Await as i8)                                                               // | || [C.4] CAN_MS    ||
        && card.dar_code == 0                                                                                        // | || [C.4] CAN_DAR   ||
        && is_valid_tryte5_trunk(card.tryte5_trunk)                                                                // ==| || [C.4] CAN_T5    ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_codes_card`] + `code.is_valid()` before emitting its tag string.
 *
 * # Arguments
 * - `card`: Reference to a verified [`CodesFlightCard`].
 * - `code`: Reference to the [`OmniDiagCode`] whose ASCII tag is to be materialized.
 *
 * # Returns
 * - `Ok(String)` containing `<LVL>-<DOM>-<NNNN>` when both `card` and `code` clear commit rules.
 *
 * # Errors
 * - Returns `Err(project_codes_diag_tag(card))` (`"E-CORE-0101"`, `"E-CORE-0102"`, or
 *   `"E-CORE-0103"`) when the Flight Card or diagnostic code fails commit verification.
 *
 * # Panics & Invariants
 * - Never panics; refuses commit atomically before allocating the tag `String`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255]`, `[E-CORE-0102 | Tryte5 249]`, `[E-CORE-0103 | Tryte5 243]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub fn commit_diag_tag(                                                                                              // | || [C.4] FN_CMT1   ||
    card: &CodesFlightCard,                                                                                          // | || [C.4] FN_CMT2   ||
    code: &OmniDiagCode,                                                                                             // | || [C.4] FN_CMT3   ||
) -> Result<String, &'static str> {                                                                                  // | || [C.4] FN_CMT4   ||
    if !can_commit_codes_card(card) || !code.is_valid() {                                                            // | || [C.4] CMT_CHK   ||
        return Err(project_codes_diag_tag(card));                                                                    // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(code.format_tag())                                                                                          // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with E-CORE-0101..0103.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Proves every error code number is valid and renders clear readable tags every time.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 13 Track-0 Tryte5 sentinels, 13 validator domains, 20B `CodesFlightCard`,  : || [C.5] INTERMED  ||
// ||   :   live `C.2` DAR projectors, and `C.4` atomic commit gates under `class=rust_closing.lib`.                    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe Rung-1A root publishing `CODES_MODULE_ID`,        : || [C.5] ENGINE    ||
// ||   :   `CODES_SEALED`, 6B `OmniDiagCode` & ALGO-02 V2 3rd key aligned 1:1 with Track 0 `sentinels.toml`.           : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Valid Tryte5 (243..=255) & subcode (1..=9999) commit cleanly (`0x01`).     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Uncoded optional slot rests calmly at Tryte5 245 without allocation.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Subcode 0 or >9999 emits `E-CORE-0102` (Tryte5 249) back into DAR map.     : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Tryte5 <243 (`E-CORE-0101`) or self-audit (`E-CORE-0103`) locks closed.    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key John 15:9 (open:WEB) [C109.229[++000]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "Even as the Father has loved me, I also have loved you. Remain in my love."                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
