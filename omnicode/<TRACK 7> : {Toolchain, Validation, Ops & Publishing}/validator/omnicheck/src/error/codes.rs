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
// || | @updated       2026-12-25                                                                                       | || [M.3] UPDATED   ||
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
// || | @scale         O(1) stack POD code representation & deterministic ASCII/stack-buffer formatting                 | || [M.5] SCALE     ||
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
// ||   : @scripture_seal OMNI-SEAL-V2:O:f9a299532ace24b6ca9ff68b:9bc0050b05252b013545dd9bbe9894d02afcbb472c2a73e6      : || [Z:-1] CIPHER   ||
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
 * Verified compile-time in Block 4 `A.1` and stamped onto every [`CodesFlightCard`] before
 * Block 5 `C.4` [`can_commit_codes_card`] permits commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CODES_INTERFACE_REV: u32 = 5;                                                                            // ==| || [PIN] REV=5     ||
/**
 * Inclusive ceiling of balanced-ternary Tryte5 data payload octets (`242` / `0xF2`, `3^5 - 1`).
 *
 * Any byte `<= TRYTE5_PAYLOAD_MAX` is data space, never a valid error trunk (`E-CORE-0101`).
 */                                                                                                                  // | || [O.3] DOC_PMAX  ||
pub const TRYTE5_PAYLOAD_MAX: u8 = 242;                                                                              // | || [PIN] PAY=242   ||
/**
 * Inclusive floor of Track 0's 13 out-of-band Tryte5 sentinel error trunks (`243` / `0xF3`).
 *
 * Corresponds directly to [`Tryte5Trunk::Halt`] (`OMNI_SENTINEL_HALT`). Any value below `243`
 * triggers `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`.
 */                                                                                                                  // | || [O.3] DOC_TMIN  ||
pub const TRYTE5_TRUNK_MIN: u8 = 243;                                                                              // ==| || [PIN] MIN=243   ||
/**
 * Inclusive ceiling of Track 0's 13 out-of-band Tryte5 sentinel error trunks (`255` / `0xFF`).
 *
 * Corresponds directly to [`Tryte5Trunk::NullSentinel`] (`OMNI_TRIT_NULL_SENTINEL`), matching
 * FaithNet `TritNullSentinel = 0xFF` 1:1.
 */                                                                                                                  // | || [O.3] DOC_TMAX  ||
pub const TRYTE5_TRUNK_MAX: u8 = 255;                                                                              // ==| || [PIN] MAX=255   ||
/**
 * Total count of disjoint Tryte5 control sentinel slots (`13` = `255 - 243 + 1`).
 *
 * Partitioned into `10` recoverable slots (`TRYTE5_RECOVERABLE_COUNT`) and `3` fatal lockouts
 * (`TRYTE5_FATAL_COUNT`), mirroring Track 0 `data/abi/sentinels/sentinels.toml`.
 */                                                                                                                  // | || [O.3] DOC_TCNT  ||
pub const TRYTE5_TRUNK_COUNT: usize = 13;                                                                            // | || [PIN] CNT=13    ||
/**
 * Count of recoverable Tryte5 sentinel slots (`10`: all slots except `243`, `252`, `255`).
 */                                                                                                                  // | || [O.3] DOC_TREC  ||
pub const TRYTE5_RECOVERABLE_COUNT: usize = 10;                                                                      // | || [PIN] REC=10    ||
/**
 * Count of fatal `NULL:HALT` Tryte5 sentinel slots (`3`: `243 Halt`, `252 Watchdog`, `255 Null`).
 */                                                                                                                  // | || [O.3] DOC_TFAT  ||
pub const TRYTE5_FATAL_COUNT: usize = 3;                                                                             // | || [PIN] FAT=3     ||
/**
 * Minimum valid diagnostic subcode (`1`, formatted as `0001`).
 *
 * Subcode `0` is reserved as an uninitialized sentinel triggering `[E-CORE-0102 | Tryte5 249]`.
 */                                                                                                                  // | || [O.3] DOC_SMIN  ||
pub const DIAG_SUBCODE_MIN: u16 = 1;                                                                                 // | || [PIN] SUB_MIN   ||
/**
 * Maximum valid 4-digit decimal diagnostic subcode (`9999`, formatted as `9999`).
 *
 * Subcodes above `9999` break fixed 4-digit ASCII tags and trigger `[E-CORE-0102 | Tryte5 249]`.
 */                                                                                                                  // | || [O.3] DOC_SMAX  ||
pub const DIAG_SUBCODE_MAX: u16 = 9999;                                                                              // | || [PIN] SUB_MAX   ||
/**
 * Earned child baton bit assigned to `error::codes` inside `src/error/mod.rs` (`0x01`).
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
 */                                                                                                                  // | || [O.4] DOC_T5    ||
#[repr(u8)]                                                                                                          // | || [O.4] T5_REPR   ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]                                                  // | || [O.4] T5_DRV    ||
pub enum Tryte5Trunk {                                                                                               // | || [O.4] T5_DEF    ||
    /**
     * `243` (`0xF3` `OMNI_SENTINEL_HALT`): fatal `NULL:HALT` (`t4_weight = -2`, non-recoverable).
     *
     * Used when self-audit, W^X passive walls, or invariant tripwires lock execution closed
     * (e.g. `E-CORE-0103`, `E-CLI-0006`).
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
 */                                                                                                                  // | || [O.4] DOC_DOM   ||
#[repr(u8)]                                                                                                          // | || [O.4] DOM_REPR  ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]                                                  // | || [O.4] DOM_DRV   ||
pub enum DiagDomain {                                                                                                // | || [O.4] DOM_DEF   ||
    /** Core bedrock hygiene, ASCII, error foundation, and 5-Block spine (`"CORE"`). */                              // | || [O.4] DOM_D0    ||
    Core = 0,                                                                                                        // | || [DOM] CORE      ||
    /** Block 1 Metadata Vault & ALGO-02 tag checks (`"META"`, default `TrapParityCrc`). */                          // | || [O.4] DOM_D1    ||
    Metadata = 1,                                                                                                    // | || [DOM] META      ||
    /** Block 2 Opening Vestibule & `@intake_posture` checks (`"OPEN"`). */                                          // | || [O.4] DOM_D2    ||
    Opening = 2,                                                                                                     // | || [DOM] OPEN      ||
    /** Block 3 Body rooms, org-chart & `@body_contract` checks (`"BODY"`). */                                       // | || [O.4] DOM_D3    ||
    Body = 3,                                                                                                        // | || [DOM] BODY      ||
    /** Block 4 Audit 4x4 proof bench & `@audit_contract` checks (`"AUDT"`). */                                      // | || [O.4] DOM_D4    ||
    Audit = 4,                                                                                                       // | || [DOM] AUDT      ||
    /** Block 5 Closing port, witness & `@closing_contract` checks (`"CLOS"`, `TrapParityCrc`). */                   // | || [O.4] DOM_D5    ||
    Closing = 5,                                                                                                     // | || [DOM] CLOS      ||
    /** Traditional host languages (`c`, `rust`, `go`, `toml`, `cmake`, `mk`, `adoc`, `md`). */                      // | || [O.4] DOM_D6    ||
    TraditionalLang = 6,                                                                                             // | || [DOM] LANG      ||
    /** Native OmniCode format auditors (`omni_tape`, `tablet`, `frame`, `slate`, `"OMNI"`). */                      // | || [O.4] DOM_D7    ||
    OmniCodeLang = 7,                                                                                                // | || [DOM] OMNI      ||
    /** Whole-track discovery, pairing, and sweep checks (`"TRCK"`). */                                              // | || [O.4] DOM_D8    ||
    Track = 8,                                                                                                       // | || [DOM] TRCK      ||
    /** Data-driven `validator/rules/` schema & twin parity (`"RULE"`, `TrapParityCrc`). */                          // | || [O.4] DOM_D9    ||
    Rules = 9,                                                                                                       // | || [DOM] RULE      ||
    /** Option A `fmt` profile & geometry repair engine (`"FMT"`, default `TrapBounds`). */                          // | || [O.4] DOM_D10   ||
    Fmt = 10,                                                                                                        // | || [DOM] FMT       ||
    /** Track 3 Scripture store, cube, study, ledger & ALGO-02 seal (`"SEAL"`, `TrapParityCrc`). */                  // | || [O.4] DOM_D11   ||
    Scripture = 11,                                                                                                  // | || [DOM] SEAL      ||
    /** CLI argument parsing, process I/O & build probes (`"CLI"`, default `TrapBus`). */                            // | || [O.4] DOM_D12   ||
    Cli = 12,                                                                                                        // | || [DOM] CLI       ||
}                                                                                                                    // | || [O.4] DOM_END   ||
/**
 * Severity prefix letter for formatted structured diagnostic codes (`E`, `W`, `I`, `T`).
 */                                                                                                                  // | || [O.4] DOC_LVL   ||
#[repr(u8)]                                                                                                          // | || [O.4] LVL_REPR  ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]                                                  // | || [O.4] LVL_DRV   ||
pub enum DiagLevel {                                                                                                 // | || [O.4] LVL_DEF   ||
    /** Blocking error (`'E'`, bracket label `"ERR "`). */                                                           // | || [O.4] LVL_D0    ||
    Error = 0,                                                                                                       // | || [LVL] ERROR     ||
    /** Non-blocking advisory warning (`'W'`, bracket label `"WARN"`). */                                            // | || [O.4] LVL_D1    ||
    Warn = 1,                                                                                                        // | || [LVL] WARN      ||
    /** Informational status or standby notice (`'I'`, bracket label `"INFO"`). */                                   // | || [O.4] LVL_D2    ||
    Info = 2,                                                                                                        // | || [LVL] INFO      ||
    /** Verbose trace confirmation (`'T'`, bracket label `"TRACE"`). */                                              // | || [O.4] LVL_D3    ||
    Trace = 3,                                                                                                       // | || [LVL] TRACE     ||
}                                                                                                                    // | || [O.4] LVL_END   ||
// || | - - [ Group O.4.1.b: 6B `OmniDiagCode`, `CodesStatus` & 20B `CodesFlightCard` PODs ] - - - - - - - - - - - - -  | || [GRP] O.4.1.b   ||
/**
 * Fixed 6-byte `#[repr(C)]` structured diagnostic code bound to a Track 0 Tryte5 sentinel trunk.
 *
 * Renders deterministically as `<LVL>-<DOM>-<NNNN>` (e.g. `"E-META-0101"`) via stack-only
 * [`OmniDiagCode::write_tag_buf`] or heap [`OmniDiagCode::format_tag`] / `Display`.
 */                                                                                                                  // | || [O.4] DOC_ODC   ||
#[repr(C)]                                                                                                           // | || [O.4] ODC_REPR  ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]                                                  // | || [O.4] ODC_DRV   ||
pub struct OmniDiagCode {                                                                                            // | || [O.4] ODC_DEF   ||
    /** Diagnostic severity level (`E`, `W`, `I`, or `T`). */                                                        // | || [O.4] ODC_F1    ||
    pub level: DiagLevel,                                                                                            // | || [POD] LEVEL     ||
    /** Owning Track 7 validator domain (`CORE..CLI`). */                                                            // | || [O.4] ODC_F2    ||
    pub domain: DiagDomain,                                                                                          // | || [POD] DOMAIN    ||
    /** Four-digit decimal subcode within `domain` (`1..=9999`). */                                                  // | || [O.4] ODC_F3    ||
    pub subcode: u16,                                                                                                // | || [POD] SUBCODE   ||
    /** Out-of-band Track 0 Tryte5 sentinel trunk byte (`243..=255` / `0xF3..=0xFF`). */                             // | || [O.4] ODC_F4    ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRYTE5    ||
}                                                                                                                  // ==| || [POD] END_ODC   ||
/**
 * Quad-state T4 outcome governing `error::codes` validation and Flight Card synthesis.
 */                                                                                                                  // | || [O.4] DOC_CS    ||
#[repr(i8)]                                                                                                          // | || [O.4] CS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] CS_DRV    ||
pub enum CodesStatus {                                                                                               // | || [O.4] CS_DEF    ||
    /** Nominal `+1:PROCEED`: valid Tryte5 trunk (`243..=255`) and subcode (`1..=9999`). */                          // | || [O.4] CS_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Balanced `0:AWAIT`: uncoded optional slot resting cleanly without error. */                                  // | || [O.4] CS_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Recoverable `-1:ROLLBACK`: subcode out of `1..=9999` (`[E-CORE-0102 | Tryte5 249]`). */                      // | || [O.4] CS_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Fail-closed `NULL:HALT` (`-2`): Tryte5 byte `< 243` (`E-CORE-0101`) or self-audit fail. */                   // | || [O.4] CS_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] CS_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Flight Card POD emitted by Block 5 `C.1`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CodesFlightCard {                                                                                         // | || [O.4] FC_DEF    ||
    /** Interface revision stamped by preflight (`CODES_INTERFACE_REV == 5`). */                                     // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /** Earned child baton bit (`0x01` when `>= 0:AWAIT`, `0x00` on fault). */                                       // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /** Validated diagnostic subcode (`0` on `None` or fault). */                                                    // | || [O.4] FC_F3     ||
    pub subcode: u16,                                                                                                // | || [POD] SUBCODE   ||
    /** Validated Tryte5 sentinel trunk byte (`243..=255`). */                                                       // | || [O.4] FC_F4     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRYTE5    ||
    /** ASCII severity prefix byte (`b'E'`, `b'W'`, `b'I'`, or `b'T'`). */                                           // | || [O.4] FC_F5     ||
    pub level_byte: u8,                                                                                              // | || [POD] LEVEL_B   ||
    /** Numeric [`DiagDomain`] discriminant (`0..=12`). */                                                           // | || [O.4] FC_F6     ||
    pub domain_id: u8,                                                                                               // | || [POD] DOM_ID    ||
    /** Macro `CPI-` ground clarity (`+1` self-audit clear, `-2` tripwire). */                                       // | || [O.4] FC_F7     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro `-SI` code validation verdict (`+1`, `0`, `-1`, `-2`). */                                              // | || [O.4] FC_F8     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Recoverability boolean (`1` recoverable, `0` fatal halt). */                                                 // | || [O.4] FC_F9     ||
    pub recoverable: u8,                                                                                             // | || [POD] RECOV     ||
    /** Numeric DAR fault indicator (`0` clean, `101` Tryte5, `102` subcode, `103` audit). */                        // | || [O.4] FC_F10    ||
    pub dar_code: u32,                                                                                               // | || [POD] DAR_CODE  ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Rung-1A Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * Evaluates Block 4 criteria once (`1x`) and locks `earned_baton` non-zero strictly when
 * `validity > 0` and `t4_verdict >= 0`; zeroes `earned_baton` on any invalid Tryte5 (`101`),
 * out-of-range subcode (`102`), or self-audit tripwire (`103`).
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CodesProofSheet {                                                                                         // | || [O.4] PS_DEF    ||
    /** Earned Rung-1A baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                             // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 sections hold). */                                 // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`101` Tryte5, `102` subcode, `103` self-audit). */                        // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 (`A.1` static proof calipers) T4 verdict (`+1` or `-2`). */                                        // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 (`A.2` self-audit parity gate) T4 verdict (`+1` or `-2`). */                                       // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 (`A.3` code evaluation verdict) T4 verdict (`+1`, `0`, `-1`, or `-2`). */                          // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 (`A.4` emergent readiness invariant) T4 verdict (`+1`, `0`, `-1`, or `-2`). */                     // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`). */                                      // | || [O.4] PS_F11    ||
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
 * `[E-CORE-0701 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-6 `framework/` hub halt or zero mask.
 */                                                                                                                  // | || [O.4] DOC_F701  ||
pub const DIAG_FRWK_HUB_HALT: OmniDiagCode = OmniDiagCode::with_trunk(                                               // | || [O.4] F701_1    ||
    DiagLevel::Error, DiagDomain::Core, 701, Tryte5Trunk::Halt,                                                      // | || [O.4] F701_2    ||
);                                                                                                                   // | || [O.4] F701_E    ||
/**
 * `[E-CORE-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero active Block 1..5 capsules.
 */                                                                                                                  // | || [O.4] DOC_F702  ||
pub const DIAG_FRWK_HUB_EMPTY: OmniDiagCode = OmniDiagCode::with_trunk(                                              // | || [O.4] F702_1    ||
    DiagLevel::Error, DiagDomain::Core, 702, Tryte5Trunk::Rollback,                                                  // | || [O.4] F702_2    ||
);                                                                                                                   // | || [O.4] F702_E    ||
/**
 * `[W-CORE-0703 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial Block 1..5 capsule rollup (`<0x1F`).
 */                                                                                                                  // | || [O.4] DOC_F703  ||
pub const DIAG_FRWK_HUB_PARTIAL: OmniDiagCode = OmniDiagCode::with_trunk(                                            // | || [O.4] F703_1    ||
    DiagLevel::Warn, DiagDomain::Core, 703, Tryte5Trunk::Await,                                                      // | || [O.4] F703_2    ||
);                                                                                                                   // | || [O.4] F703_E    ||
/**
 * `[E-CORE-0704 | Tryte5 251/0xFB TrapParityCrc | NULL:HALT]`: Framework capsule registry drift.
 */                                                                                                                  // | || [O.4] DOC_F704  ||
pub const DIAG_FRWK_HUB_REGISTRY: OmniDiagCode = OmniDiagCode::with_trunk(                                           // | || [O.4] F704_1    ||
    DiagLevel::Error, DiagDomain::Core, 704, Tryte5Trunk::TrapParityCrc,                                             // | || [O.4] F704_2    ||
);                                                                                                                   // | || [O.4] F704_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Defines clear error tags (`E-META-0101`) and whether each issue is recoverable.        : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Aligns `Tryte5Trunk` (`243..=255`) 1:1 with Track 0 `sentinels.toml`, separating : || [O.5] INTERMED  ||
// ||   :   orthogonal subsystem `DiagDomain` prefixes from hardware/DAR syndrome octets cleanly before Block 3 logic.  : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `#[repr(C)]` Rung-1A types (`OmniDiagCode` 6B, FlightCard 20B),    : || [O.5] ENGINE    ||
// ||   :   zero upward deps, zero unsafe, and canonical Rung-0/1A/6 `DIAG_*` constants anchored in Static Hemisphere X.: || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=5 | groups=7                               : || [O.6] POSTURE+  ||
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
 * # Diagnostic & DAR Code
 * Values returning `false` map to `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`.
 */                                                                                                                  // | || [B.1] DOC_VT5   ||
#[must_use]                                                                                                          // | || [B.1] MU_VT5    ||
pub const fn is_valid_tryte5_trunk(trunk: u8) -> bool {                                                              // | || [B.1] FN_VT5    ||
    trunk >= TRYTE5_TRUNK_MIN                                                                                      // ==| || [B.1] VT5_RET   ||
}                                                                                                                    // | || [B.1] FN_VT5E   ||
/**
 * Returns `true` when `subcode` lies inside the canonical 4-digit range (`1..=9999`).
 *
 * # Diagnostic & DAR Code
 * Values returning `false` (`0` or `> 9999`) correspond to
 * `[E-CORE-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`.
 */                                                                                                                  // | || [B.1] DOC_VSB   ||
#[must_use]                                                                                                          // | || [B.1] MU_VSB    ||
pub const fn is_valid_subcode(subcode: u16) -> bool {                                                                // | || [B.1] FN_VSB    ||
    subcode >= DIAG_SUBCODE_MIN && subcode <= DIAG_SUBCODE_MAX                                                     // ==| || [B.1] VSB_RET   ||
}                                                                                                                    // | || [B.1] FN_VSBE   ||
impl Tryte5Trunk {                                                                                                   // | || [B.1] IMPL_T5   ||
    /**
     * Returns the raw Track 0 Tryte5 sentinel octet (`243..=255` / `0xF3..=0xFF`).
     */                                                                                                              // | || [B.1] DOC_U8    ||
    #[must_use]                                                                                                      // | || [B.1] MU_U8     ||
    pub const fn as_u8(self) -> u8 {                                                                                 // | || [B.1] FN_U8     ||
        self as u8                                                                                                   // | || [B.1] U8_RET    ||
    }                                                                                                                // | || [B.1] FN_U8E    ||
    /**
     * Decodes a raw octet into its exact Track 0 [`Tryte5Trunk`], returning `None` for `< 243`.
     *
     * # Diagnostic & DAR Code
     * `None` indicates an out-of-band payload byte (`[E-CORE-0101 | Tryte5 255/0xFF | NULL:HALT]`).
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
     */                                                                                                              // | || [B.1] DOC_REC   ||
    #[must_use]                                                                                                      // | || [B.1] MU_REC    ||
    pub const fn is_recoverable(self) -> bool {                                                                      // | || [B.1] FN_REC    ||
        self.t4_weight() >= -1                                                                                     // ==| || [B.1] REC_RET   ||
    }                                                                                                                // | || [B.1] FN_RECE   ||
    /**
     * Returns the canonical Track 0 C macro symbol name from `sentinels.toml`.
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
     * Returns the compact uppercase ASCII domain token (`"CORE"`, `"META"`, `"SEAL"`, `"CLI"`).
     *
     * Every prefix is strictly `3..=4` uppercase ASCII bytes so rendered tags fit in `11` bytes.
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
        }                                                                                                            // | || [B.2] PFX_ME    ||
    }                                                                                                                // | || [B.2] FN_PFXE   ||
    /**
     * Returns the primary Track 0 aligned [`Tryte5Trunk`] fault syndrome for this domain.
     *
     * # Syndrome Routing
     * - `Metadata`, `Closing`, `Rules`, `Scripture` -> `Tryte5Trunk::TrapParityCrc` (`251`/`0xFB`)
     * - `Fmt` -> `Tryte5Trunk::TrapBounds` (`249`/`0xF9`)
     * - `Cli` -> `Tryte5Trunk::TrapBus` (`248`/`0xF8`)
     * - `Core`, `Opening`, `Body`, `Audit`, `TraditionalLang`, `OmniCodeLang`, `Track` ->
     *   `Tryte5Trunk::Rollback` (`244`/`0xF4`)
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
            | Self::Track => Tryte5Trunk::Rollback,                                                                // ==| || [B.2] DT_RB     ||
        }                                                                                                            // | || [B.2] DT_ME     ||
    }                                                                                                                // | || [B.2] FN_DTE    ||
}                                                                                                                    // | || [B.2] IMPL_DOME ||
impl DiagLevel {                                                                                                     // | || [B.2] IMPL_LVL  ||
    /**
     * Returns the single-letter ASCII severity prefix (`'E'`, `'W'`, `'I'`, or `'T'`).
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
     */                                                                                                              // | || [B.2] DOC_ERR   ||
    #[must_use]                                                                                                      // | || [B.2] MU_ERR    ||
    pub const fn error(domain: DiagDomain, subcode: u16) -> Self {                                                   // | || [B.2] FN_ERR    ||
        Self::new(DiagLevel::Error, domain, subcode)                                                                 // | || [B.2] ERR_RET   ||
    }                                                                                                                // | || [B.2] FN_ERRE   ||
    /**
     * Creates an advisory warning code (`DiagLevel::Warn`) bound to `domain.default_trunk()`.
     */                                                                                                              // | || [B.2] DOC_WRN   ||
    #[must_use]                                                                                                      // | || [B.2] MU_WRN    ||
    pub const fn warn(domain: DiagDomain, subcode: u16) -> Self {                                                    // | || [B.2] FN_WRN    ||
        Self::new(DiagLevel::Warn, domain, subcode)                                                                  // | || [B.2] WRN_RET   ||
    }                                                                                                                // | || [B.2] FN_WRNE   ||
    /**
     * Creates an informational code (`DiagLevel::Info`) anchored to `Tryte5Trunk::Await` (`245`).
     */                                                                                                              // | || [B.2] DOC_INF   ||
    #[must_use]                                                                                                      // | || [B.2] MU_INF    ||
    pub const fn info(domain: DiagDomain, subcode: u16) -> Self {                                                    // | || [B.2] FN_INF    ||
        Self::new(DiagLevel::Info, domain, subcode)                                                                  // | || [B.2] INF_RET   ||
    }                                                                                                                // | || [B.2] FN_INFE   ||
    /**
     * Creates a verbose trace code (`DiagLevel::Trace`) anchored to `Tryte5Trunk::Proceed` (`246`).
     */                                                                                                              // | || [B.2] DOC_TRC   ||
    #[must_use]                                                                                                      // | || [B.2] MU_TRC    ||
    pub const fn trace(domain: DiagDomain, subcode: u16) -> Self {                                                   // | || [B.2] FN_TRC    ||
        Self::new(DiagLevel::Trace, domain, subcode)                                                                 // | || [B.2] TRC_RET   ||
    }                                                                                                                // | || [B.2] FN_TRCE   ||
    /**
     * Returns `true` when both `tryte5_trunk` (`243..=255`) and `subcode` (`1..=9999`) are valid.
     *
     * # Diagnostic & DAR Codes
     * Returns `false` on `[E-CORE-0101 | Tryte5 255]` (`< 243`) or `[E-CORE-0102 | Tryte5 249]`.
     */                                                                                                              // | || [B.2] DOC_VLD   ||
    #[must_use]                                                                                                      // | || [B.2] MU_VLD    ||
    pub const fn is_valid(self) -> bool {                                                                            // | || [B.2] FN_VLD    ||
        is_valid_tryte5_trunk(self.tryte5_trunk) && is_valid_subcode(self.subcode)                                 // ==| || [B.2] VLD_RET   ||
    }                                                                                                                // | || [B.2] FN_VLDE   ||
    /**
     * Formats the canonical ASCII tag (`"E-META-0101"`) into a caller-supplied 12-byte stack array.
     *
     * Performs zero heap allocation and returns the written UTF-8/ASCII slice (`10..=11` bytes).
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
 * # Diagnostic & DAR Codes
 * - `None` -> `CodesStatus::Await` (`0:AWAIT`, uncoded compatibility slot)
 * - `tryte5_trunk < 243` -> `CodesStatus::Halt` (`[E-CORE-0101 | Tryte5 255/0xFF NullSentinel]`)
 * - `subcode == 0` or `> 9999` -> `CodesStatus::Rollback` (`[E-CORE-0102 | Tryte5 249/0xF9]`)
 * - Both bounds satisfied -> `CodesStatus::Proceed` (`+1:PROCEED`)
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
 * # Diagnostic & DAR Codes
 * - `trunk < 243` -> `CodesStatus::Halt` (`[E-CORE-0101 | Tryte5 255/0xFF NullSentinel]`)
 * - `subcode == 0` or `> 9999` -> `CodesStatus::Rollback` (`[E-CORE-0102 | Tryte5 249/0xF9]`)
 * - Valid `(243..=255, 1..=9999)` -> `CodesStatus::Proceed`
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
 * Executes non-destructive Rung-1A self-audit across all 13 Track 0 Tryte5 trunks & formatters.
 *
 * Proves all `13` sentinel slots (`243..=255`) decode cleanly (`10` recoverable + `3` fatal),
 * stack `write_tag_buf` matches heap `format_tag`, and hostile bounds (`242`, `0`, `10000`) invert.
 *
 * # Errors
 * Returns `Err("[E-CORE-0103] error::codes self-audit failed: ...")` (`Tryte5 243/0xF3 Halt`)
 * if Tryte5 parity, recoverability counts, or tag formatting drift.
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
        || !DIAG_META_BANNER_MISSING.is_valid()                                                                      // | || [A.2] SA_F1     ||
        || !DIAG_OPEN_POSTURE_DRIFT.is_valid()                                                                       // | || [A.2] SA_F2     ||
        || !DIAG_BODY_TEST_LEAK.is_valid()                                                                           // | || [A.2] SA_F3     ||
        || !DIAG_AUDT_DESTRUCTIVE_LEAK.is_valid()                                                                    // | || [A.2] SA_F4     ||
        || !DIAG_CLOS_CONTRACT_DRIFT.is_valid()                                                                      // | || [A.2] SA_F5     ||
        || !DIAG_FRWK_HUB_HALT.is_valid()                                                                            // | || [A.2] SA_F6     ||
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
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `CodesStatus::Halt` (`[E-CORE-0103 | Tryte5 243/0xF3 Halt]`)
 * - Invalid Tryte5 byte `< 243` -> `CodesStatus::Halt` (`[E-CORE-0101 | Tryte5 255/0xFF]`)
 * - Subcode outside `1..=9999` -> `CodesStatus::Rollback` (`[E-CORE-0102 | Tryte5 249/0xF9]`)
 * - `None` -> `CodesStatus::Await`; valid code -> `CodesStatus::Proceed`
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
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_codes_sec3_invariants_all_domains_in_tryte5_range() {                                                    // | || [A.4] SEC3_INV  ||
        let domains = [                                                                                              // | || [A.4] T3_D0     ||
            DiagDomain::Core, DiagDomain::Metadata, DiagDomain::Opening, DiagDomain::Body,                           // | || [A.4] T3_D1     ||
            DiagDomain::Audit, DiagDomain::Closing, DiagDomain::TraditionalLang,                                     // | || [A.4] T3_D2     ||
            DiagDomain::OmniCodeLang, DiagDomain::Track, DiagDomain::Rules,                                          // | || [A.4] T3_D3     ||
            DiagDomain::Fmt, DiagDomain::Scripture, DiagDomain::Cli,                                                 // | || [A.4] T3_D4     ||
        ];                                                                                                           // | || [A.4] T3_DE     ||
        for dom in domains {                                                                                         // | || [A.4] T3_LP     ||
            let trunk = dom.default_trunk();                                                                         // | || [A.4] T3_TRK    ||
            assert!(is_valid_tryte5_trunk(trunk.as_u8()) && trunk.is_recoverable());                                 // | || [A.4] T3_CHK    ||
            assert!(!dom.prefix().is_empty());                                                                       // | || [A.4] T3_PFX    ||
        }                                                                                                            // | || [A.4] T3_LPE    ||
        assert_eq!(DIAG_BUILD_MODA_PROCEED.format_tag(), "I-SEAL-0001");                                             // | || [A.4] T3_B1     ||
        assert_eq!(DIAG_BUILD_PATH_TRAVERSAL.format_tag(), "E-CLI-0005");                                            // | || [A.4] T3_B5     ||
    }                                                                                                                // | || [A.4] T3_END    ||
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
 * # Diagnostic & DAR Codes
 * - Valid code -> `micro_si = +1`, `dar_code = 0`, `baton_mask = 0x01`
 * - `None` -> `micro_si = 0`, `dar_code = 0`, `tryte5_trunk = 245`, `baton_mask = 0x01`
 * - Bad Tryte5 (`< 243`) -> `micro_si = -2`, `dar_code = 101` (`E-CORE-0101`), `baton_mask = 0`
 * - Bad subcode (`0`/`>9999`) -> `micro_si = -1`, `dar_code = 102` (`E-CORE-0102`), `baton = 0`
 * - Broken self-audit -> `macro_cpi = -2`, `dar_code = 103` (`E-CORE-0103`), `baton_mask = 0`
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
 * # Errors
 * Returns `Err(CodesStatus::Rollback)` (`E-CORE-0102`) for out-of-range subcodes or
 * `Err(CodesStatus::Halt)` (`E-CORE-0101` / `E-CORE-0103`) for bad Tryte5 trunks or tripwires.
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
 * # Diagnostic & DAR Code
 * Returns `false` if `[E-CORE-0103 | Tryte5 243/0xF3 Halt]` fires inside self-audit.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_codes_ready() -> bool {                                                                                    // | || [C.1] FN_RDY    ||
    codes_self_audit().is_ok()                                                                                       // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-1A telemetry probes.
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
 * # Diagnostic & DAR Mapping
 * - `macro_cpi <= 0` or `micro_si <= -2` -> `"TRIP:HALT"` (`E-CORE-0101` / `E-CORE-0103`)
 * - `micro_si == -1` -> `"THROW:ROLLBACK"` (`E-CORE-0102`)
 * - `micro_si == 0` -> `"CLEAR:AWAIT"`
 * - `micro_si > 0` -> `"CLEAR:PROCEED"`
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
 * # Diagnostic & DAR Codes
 * - `dar_code == 103` or `macro_cpi <= 0` -> `"E-CORE-0103"` (`Tryte5 243/0xF3 Halt`)
 * - `dar_code == 102` or `micro_si == -1` -> `"E-CORE-0102"` (`Tryte5 249/0xF9 TrapBounds`)
 * - `dar_code == 101` or `micro_si <= -2` -> `"E-CORE-0101"` (`Tryte5 255/0xFF NullSentinel`)
 * - Clean `Await` -> `"I-CORE-0100"` | Clean `Proceed` -> `"T-CORE-0100"`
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
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CODES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.error.codes";                                 // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `error::codes` (`1`).
 *
 * Consumed by `src/error/mod.rs` in O(1) to certify Leaf 1A (`0x01`) readiness.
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
 * # Errors
 * Returns `Err(project_codes_diag_tag(card))` (`"E-CORE-0101"`, `"E-CORE-0102"`, or
 * `"E-CORE-0103"`) when the Flight Card or diagnostic code fails commit verification.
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
