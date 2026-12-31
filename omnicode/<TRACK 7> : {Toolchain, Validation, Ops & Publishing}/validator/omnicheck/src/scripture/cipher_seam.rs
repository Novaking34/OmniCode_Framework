// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 5H Mode A/B Cipher Seam    | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/scripture/cipher_seam.rs                                                 | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.scripture.cipher_seam                                        | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 5H - Compile-Time Mode A (Local Cipher) vs Mode B (Public Cloud) Dispatch Seam      | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck::scripture`)                                   | || [M.4] SYSTEM    ||
// || | @role          Isolate Local-Only `cipher.rs` Behind Warning-Free Mode A/B Dispatch & Proof-Sheet Telemetry     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-5H Mode A/B Cipher Seam Leaf)                | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) compile-time `cfg(omni_has_local_cipher)` dispatch across 18 ALGO-02 entrypoints            | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=Mode B (0:AWAIT) | IDEAL=Mode A (+1:PROCEED) | MAX=16B ProofSheet           | || [EXT] ENVELOPE  ||
// || | @tags          domain:ledger class:rust_metadata.lib schema_tier:standard                                       | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         below: error, crypto, canon, cube, store, ledger, study | gate: cipher.rs | parent: mod.rs       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero private ALGO-02 keys, salts, or derivation secrets live in this tracked public file.     | || [M.6] INVAR 2   ||
// || |                3. Compiles warning-free and earns non-zero baton in BOTH Mode A (`+1`) and Mode B (`0:AWAIT`).  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Revelation 5:2                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "And I saw a strong angel proclaiming with a loud voice, Who is worthy to open the book, and to loose the   : || [Z:-1] KJV_TXT  ||
// ||   :    seals thereof?"                                                                                            : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Isaiah 29:11                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "All vision has become to you like the words of a book that is sealed, which men deliver to one who is      : || [Z:-1] WEB_TXT  ||
// ||   :    educated, saying, \"Read this, please;\" and he says, \"I can't, for it is sealed:\""                      : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C126.163[+---0]] (Revelation 5:2) | [C74.222[++-+-]] (Isaiah 29:11) dual-witness coordinates  : || [Z:-1] ANCHOR   ||
// ||   : @principle     A clean airlock separates open public study from sovereign local sealing without code drift    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:ce6617de08e03164fae3a3ea:b7c43cee7ee3437d844179e159b9a8051472270146a0ba7b      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Keeps Bible study and seal format checks open on every computer while cleanly        : || [M.8] HUMAN     ||
// ||   :     parking cryptographic seal minting whenever the workstation's private cipher file is absent.              : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Exposes all 18 ALGO-02 sealing/unsealing/derivation signatures identically     : || [M.8] INTERMED  ||
// ||   :     under `#[cfg(omni_has_local_cipher)]` with `CipherAvailability` and zero dead-code warnings.              : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-5H (`0x80`) Mode A/B airlock carrying `I-SEAL-0001..0002`,       : || [M.8] ENGINE    ||
// ||   :     `E-SEAL-0701..0703`, 16B `CipherSeamProofSheet` & 20B `CipherSeamFlightCard` releasing baton in both.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Mode A/B Cipher Seam Axioms       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins & Codes | O.4 PODs | O.5 Model | O.6 Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Mode A/B Cipher Seam Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-5H (`0x80`) compile-time Mode A (local cipher) vs Mode B (public) airlock.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Multi-line `/*! ... */` docs pinning `I-SEAL-0001..2`, `E-SEAL-070*`.| || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Import Firewall     : `std::path::Path` + downward Rung-5A..5G seals, records & `error`.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Mode Pins & Codes   : Rev 5, baton `0x80`, Mode B notice & `DIAG_SEAL_SEAM_*`.             | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Mode & ABI PODs     : `CipherAvailability`, `CipherSeamStatus`, 20B Card & 16B ProofSheet. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Mental model + verified `@intake_posture` (`OPENING --> BODY`).      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Rung-5H Mode A/B airlock boundary across all 18 ALGO-02 wrappers & `I-SEAL-0001..0002`.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps public cloud/GitHub checkouts warning-free and baton-earning while guarding local cipher keys.| || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` header (`<= 96` cols, zero rail pollution in `cargo doc`).    | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Seam Overview & Rung-5H Diagnostic Codes ] - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung 5H (`0x80`) compile-time Mode A (local cipher) vs Mode B (public cloud) dispatch airlock.
 *
 * # Rung-5H Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed  | +1:PROCEED]`: Mode A local cipher active.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await    | 0:AWAIT]`: Mode B public build (`cipher.rs` absent).
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await    | 0:AWAIT]`: Mint/unseal deferred in Mode B.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Mode/GCD self-check drift.
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt     | NULL:HALT]`: Seam self-audit invariant halt.
 *
 * # For Everyday Builders & Non-Programmers
 * Lets every machine run offline Bible study, canon checks, and ledger verification while
 * cleanly parking private cryptographic seal minting whenever the local cipher file is absent.
 *
 * # For Systems Programmers & Crate Architects
 * Exposes identical public signatures for all 18 ALGO-02 wrappers under
 * `cfg(omni_has_local_cipher)` with zero warnings and non-zero Proof-Sheet baton in BOTH modes.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dependency Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std::path::Path`, downward Rung-5A..5G seals/records & Rung-1 `error`.                      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero secrets, zero external crates, and zero upward imports into `rules/`, `auditors/`, or `cli/`.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named downward imports; `super::cipher::*` referenced ONLY inside `#[cfg(omni_has_local_cipher)]`.  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard-Library & Downward Scripture Imports ([MIN/REQ]) ]---------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Path, Downward Rung-5A..5G Pins/Types & Error Codes ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
#[cfg(omni_has_local_cipher)]                                                                                        // | || [O.2] CFG_MAP   ||
use std::collections::BTreeMap;                                                                                      // | || [O.2] USE_MAP   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
#[cfg(omni_has_local_cipher)]                                                                                        // | || [O.2] CFG_PBF   ||
use std::path::PathBuf;                                                                                              // | || [O.2] USE_PBF   ||
#[cfg(omni_has_local_cipher)]                                                                                        // | || [O.2] CFG_SNC   ||
use std::sync::{Mutex, OnceLock};                                                                                    // | || [O.2] USE_SYNC  ||
use super::canon::CANON_SEALED;                                                                                      // | || [O.2] USE_CAN   ||
use super::crypto::{CRYPTO_SEALED, SealMode, SealedToken};                                                           // | || [O.2] USE_CRY   ||
use super::cube::{CUBE_SEALED, ThirdKeyWitness};                                                                     // | || [O.2] USE_CUB   ||
use super::ledger::{LEDGER_SEALED, ScriptureLedger};                                                                 // | || [O.2] USE_LED   ||
use super::ledger_toml::LEDGER_TOML_SEALED;                                                                          // | || [O.2] USE_LTM   ||
use super::store::{LoadedWitness, STORE_SEALED};                                                                     // | || [O.2] USE_STR   ||
use super::study::STUDY_SEALED;                                                                                      // | || [O.2] USE_STD   ||
use crate::error::Tryte5Trunk;                                                                                     // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Seam Revision, Wrapper Count & Diagnostic Pins | Z=0 PINS ]----------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x80`, wrapper count `18`, Mode B error notice & `DIAG_SEAL_SEAM_*`.            | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Mode A (`+1:PROCEED`) and Mode B (`0:AWAIT`) first-class structured diagnostic codes.         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static pins verified in Block 4 `A.1`; `MODE_B_ERR` compiled cleanly only when local cipher absent. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI Pins, Mode B Notice & Diagnostic Codes ([MIN/REQ]) ]------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rung-5H Constants, Mode B Notice & I-SEAL-0001..2 / E-SEAL-0701..3 ] - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Mode A/B cipher seam interface ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified compile-time in Block 4 `[A.1]`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt]`: Revision mismatch fails Rung-5H commit gates closed.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CIPHER_SEAM_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/**
 * Intra-folder baton bit assigned to Rung-5H `cipher_seam` (`0x80`).
 *
 * # Value & Invariants
 * Disjoint bit `0x80u32` inside Rung-5 `SCRIPTURE_FULL_MASK` (`0x00FF`).
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed]`: Earned in Mode A with local cipher active.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await]`: Also earned cleanly in Mode B public builds.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const CIPHER_SEAM_BATON_BIT: u32 = 0x80;                                                                       // ==| || [PIN] BIT=0x80  ||
/**
 * Total count of ALGO-02 Mode A/B dispatch wrappers surfaced by this seam (`18`).
 *
 * # Value & Invariants
 * Fixed to `18u8`; stamped into [`CipherSeamFlightCard`] and verified by self-audit.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt]`: Wrapper pin drift trips self-audit closed.
 */                                                                                                                  // | || [O.3] DOC_CNT   ||
pub const CIPHER_SEAM_WRAPPER_COUNT: u8 = 18;                                                                        // | || [PIN] WRP=18    ||
/**
 * Diagnostic notice returned by Mode B ALGO-02 stubs when local `cipher.rs` is absent.
 *
 * # Value & Invariants
 * Compiled strictly under `#[cfg(not(omni_has_local_cipher))]`; pure 7-bit ASCII message.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await]`: Returned by mint/unseal wrappers in Mode B builds.
 */                                                                                                                  // | || [O.3] DOC_MB    ||
#[cfg(not(omni_has_local_cipher))]                                                                                   // | || [O.3] CFG_MB    ||
const MODE_B_ERR: &str =                                                                                             // | || [O.3] MB_DEF    ||
    "ALGO-02 local cipher (src/scripture/cipher.rs) is absent in Mode B public build";                               // | || [PIN] MB_TXT    ||
pub use crate::error::{                                                                                              // | || [O.3] REX_D0    ||
    DIAG_SEAL_SEAM_DRIFT, DIAG_SEAL_SEAM_HALT, DIAG_SEAL_SEAM_MODE_A, DIAG_SEAL_SEAM_MODE_B,                         // | || [O.3] REX_D1    ||
    DIAG_SEAL_SEAM_UNAVAILABLE,                                                                                      // | || [O.3] REX_D2    ||
};                                                                                                                 // ==| || [PIN] E_0703    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Cipher Availability, Quad-State Status & 20B/16B ABI PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CipherAvailability`, `CipherSeamStatus`, 20B `CipherSeamFlightCard` & 16B ProofSheet.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Lets callers inspect Mode A vs Mode B cleanly with zero heap allocation and exact ABI layouts.      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` FlightCard (`20B`) & ProofSheet (`16B`) locked statically in Block 4 `A.1`.            | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Mode Enum, Seam Status & Proof PODs ([STD]) ]------------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: CipherAvailability, CipherSeamStatus & 20B/16B C-ABI Records ] - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Runtime availability mode of the local-only ALGO-02 cryptographic sealing engine.
 *
 * # Variants
 * - `ModeALocalCipher`: Local workstation build with `src/scripture/cipher.rs` compiled in.
 * - `ModeBPublicOnly`: Public/cloud build with study/cube/ledger active and minting deferred.
 *
 * # Invariants
 * Selected deterministically at compile time by `build.rs` via `cfg(omni_has_local_cipher)`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed]`: Mapped to `ModeALocalCipher`.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await]`: Mapped to `ModeBPublicOnly`.
 */                                                                                                                  // | || [O.4] DOC_AV    ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] AV_DRV    ||
pub enum CipherAvailability {                                                                                        // | || [O.4] AV_DEF    ||
    /**
     * Mode A workstation build: local-only `src/scripture/cipher.rs` is compiled in.
     */                                                                                                              // | || [O.4] AV_D1     ||
    ModeALocalCipher,                                                                                                // | || [O.4] AV_V1     ||
    /**
     * Mode B public/cloud build: study/cube/ledger active; minting deferred to workstation.
     */                                                                                                              // | || [O.4] AV_D2     ||
    ModeBPublicOnly,                                                                                                 // | || [O.4] AV_V2     ||
}                                                                                                                    // | || [O.4] AV_END    ||
/**
 * Quad-state T4 outcome for `scripture::cipher_seam` availability and gate checks (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (1)`: Mode A local cipher active and verified (`I-SEAL-0001`).
 * - `Await (0)`: Mode B public-only airlock parked cleanly (`I-SEAL-0002`, earns baton).
 * - `Rollback (-1)`: Mode classification or GCD helper drifted (`E-SEAL-0702`).
 * - `Halt (-2)`: Seam self-audit or lower scripture seal failed closed (`E-SEAL-0703`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte discriminant (`size = 1`, `align = 1`).
 *
 * # Invariants
 * Both `Proceed` (Mode A) and `Await` (clean Mode B) are valid non-failing operational states.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed]`: Mode A active.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await]`: Clean Mode B standby.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback]`: Mode/GCD drift.
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt]`: Seam self-audit trip.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum CipherSeamStatus {                                                                                          // | || [O.4] ST_DEF    ||
    /**
     * Mode A local cipher active and verified (`I-SEAL-0001 | +1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Mode B public-only airlock parked cleanly (`I-SEAL-0002 | 0:AWAIT`, earns baton).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Mode classification or GCD helper drifted (`E-SEAL-0702 | -1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Seam self-audit or lower scripture seal failed closed (`E-SEAL-0703 | NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Mode A/B Cipher Seam Flight Card POD.
 *
 * # Fields
 * Captures `local_cipher_present`, `mode_code`, `wrapper_count`, `tryte5_code`, `gcd_probe`,
 * `expected_wrappers`, Double-Rail polarity (`macro_cpi`, `micro_si`, `t4_verdict`), zero
 * `reserved` byte, and earned `baton_bit` (`0x80`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes (`4 * 1 + 4 + 4 + 4 * 1 + 4`), alignment `4`, zero padding.
 *
 * # Invariants
 * Size pinned by Block 4 `[A.1]` compile-time assert; `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed]`: `mode_code == 1`, `baton_bit == 0x80`.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await]`: `mode_code == 2`, `baton_bit == 0x80`.
 * - `[E-SEAL-0702..0703 | Tryte5 243/244]`: `baton_bit == 0` on fault.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CipherSeamFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /**
     * `1` when local-only `cipher.rs` is compiled in (Mode A), else `0` (Mode B).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub local_cipher_present: u8,                                                                                    // | || [POD] PRESENT   ||
    /**
     * Mode discriminant (`1` = Mode A local cipher, `2` = Mode B public-only).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub mode_code: u8,                                                                                               // | || [POD] MODE      ||
    /**
     * Count of ALGO-02 wrappers bridged by this seam (`18`).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub wrapper_count: u8,                                                                                           // | || [POD] WRAPPERS  ||
    /**
     * Mapped Track 0 Tryte5 sentinel byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub tryte5_code: u8,                                                                                             // | || [POD] TRYTE5    ||
    /**
     * Deterministic `gcd_usize(31_102, 7)` verification witness (`1`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub gcd_probe: u32,                                                                                              // | || [POD] GCD       ||
    /**
     * Expected wrapper count pin (`18`) checked against `wrapper_count`.
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub expected_wrappers: u32,                                                                                      // | || [POD] EXP_WRP   ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip on self-audit failure).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail verdict (`+1` Mode A, `0` Mode B, `-1/-2` fault).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Combined Quad-State T4 verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_F9     ||
    pub t4_verdict: i8,                                                                                              // | || [POD] T4        ||
    /**
     * Explicit zero alignment pad byte locking exact 20-byte ABI size.
     */                                                                                                              // | || [O.4] FC_F10    ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
    /**
     * Earned Rung-5H baton bit (`0x80` in both Mode A and clean Mode B, `0` on fault).
     */                                                                                                              // | || [O.4] FC_F11    ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Cipher Seam Proof Sheet POD synthesized in Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned Rung-5H baton word (non-zero in BOTH Mode A and clean Mode B).
 * - `criteria_mask`: Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 hold).
 * - `escalation_code`: Zero in Mode A, `2` (`I-SEAL-0002`) in Mode B, else `701..=703`.
 * - `sec1_verify`, `sec2_validate`, `sec3_triad`, `sec4_emerge`: Per-section T4 verdicts.
 * - `validity`, `soundness`, `t4_verdict`: Formal validity, live soundness, monotone meet.
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes (`4 + 2 + 2 + 8 * 1`), alignment `4`, zero hidden padding.
 *
 * # Invariants
 * Size pinned by Block 4 `[A.1]` compile-time assert; `earned_baton == 0` on any fault.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001..0002 | Tryte5 245/246]`: Clean Mode A/B Proof Sheets earn baton `0x80`.
 * - `[E-SEAL-0702..0703 | Tryte5 243/244]`: Encoded in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CipherSeamProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-5H baton word (non-zero in BOTH Mode A `+1` and clean Mode B `0:AWAIT`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero in Mode A, `2` (`I-SEAL-0002`) in clean Mode B, else `701..=703` on fault.
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit and GCD verification verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 active Mode A (`+1`) / Mode B (`0`) availability verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent Mode A/B parity invariant verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
     */                                                                                                              // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Live soundness (`+1` SOUND Mode A, `0` AWAIT Mode B, `-1` UNSOUND).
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
// ||   : For Everyday Builders: Keeps public Scripture study open everywhere while parking local cipher minting safely.: || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Bridges 18 ALGO-02 functions cleanly under `cfg(omni_has_local_cipher)` with     : || [O.5] INTERMED  ||
// ||   :   explicit `CipherAvailability` and zero dead-code warnings when `cipher.rs` is omitted on cloud runners.     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5H (`0x80`) honest airlock proving `0:AWAIT` (`I-SEAL-0002`) is    : || [O.5] ENGINE    ||
// ||   :   a valid non-failing state that still earns its Proof-Sheet baton in Mode B without weakening Mode A.        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Mode A/B ALGO-02 Dispatch Wrappers        | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Mode Probes | [B.2] 16 Cipher Wrappers | [B.3] Audit Relay | [B.4] WHY/Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Mode & Math Probes: `is_local_cipher_available`, `cipher_availability`, `gcd`.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] 15 Cipher Wrappers: Compile-time Mode A delegation vs Mode B clean refusal.        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Suite Audit Relay : `scripture_self_audit` & `is_scripture_ready` Mode A/B relay.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Secret-free airlock boundary + `@body_contract`.               | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Compile-Time Mode Probes, Euclidean GCD & Status Evaluator | Z=0 PROBES ]---------------------+ || [B.1] PROBES    ||
// || | DOC: WHAT - Probes `cfg!(omni_has_local_cipher)`, computes Euclidean `gcd_usize` & maps availability to T4.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets callers inspect Mode A vs Mode B cleanly before calling mint/unseal airlock wrappers.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `const fn` probes + zero-secret arithmetic with `eval_cipher_seam_status` (`+1` Mode A, `0` Mode B).| || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Mode Availability Probes, GCD & Seam Evaluator ([MIN/REQ]) ]--------------------------------------  | || [B.1.1] PROBE_F ||
// || | - - [ Group B.1.1.a: `is_local_cipher_available`, `cipher_availability`, `gcd_usize` & Evaluator ] - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when compiled with local-only `src/scripture/cipher.rs` present on disk.
 *
 * # Arguments
 * - None.
 *
 * # Returns
 * - `true` in Mode A workstation builds (`omni_has_local_cipher`), `false` in Mode B builds.
 *
 * # Panics & Invariants
 * - Never panics; evaluated strictly at compile time via `cfg!(omni_has_local_cipher)`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Active when returning `true`.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Active when returning `false`.
 */                                                                                                                  // | || [B.1] DOC_AVL   ||
#[must_use]                                                                                                          // | || [B.1] MU_AVL    ||
pub const fn is_local_cipher_available() -> bool {                                                                   // | || [B.1] FN_AVL    ||
    cfg!(omni_has_local_cipher)                                                                                    // ==| || [B.1] AVL_RET   ||
}                                                                                                                    // | || [B.1] FN_AVLE   ||
/**
 * Returns active `CipherAvailability` classifying Mode A (`+1`) vs Mode B (`0:AWAIT`) builds.
 *
 * # Arguments
 * - None.
 *
 * # Returns
 * - `CipherAvailability::ModeALocalCipher` or `CipherAvailability::ModeBPublicOnly`.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn` reading `is_local_cipher_available()`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Mode A active build.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B public-only build.
 */                                                                                                                  // | || [B.1] DOC_CA    ||
#[must_use]                                                                                                          // | || [B.1] MU_CA     ||
pub const fn cipher_availability() -> CipherAvailability {                                                           // | || [B.1] FN_CA     ||
    if is_local_cipher_available() {                                                                                 // | || [B.1] CA_IF     ||
        CipherAvailability::ModeALocalCipher                                                                         // | || [B.1] CA_A      ||
    } else {                                                                                                         // | || [B.1] CA_EL     ||
        CipherAvailability::ModeBPublicOnly                                                                          // | || [B.1] CA_B      ||
    }                                                                                                                // | || [B.1] CA_END    ||
}                                                                                                                    // | || [B.1] FN_CAE    ||
/**
 * Computes greatest common divisor of `a` and `b` via deterministic Euclidean iteration.
 *
 * # Arguments
 * - `a`: First non-negative integer operand.
 * - `b`: Second non-negative integer operand.
 *
 * # Returns
 * - `gcd(a, b)` (`gcd(a, 0) == a`, `gcd(0, 0) == 0`).
 *
 * # Panics & Invariants
 * - Never panics; terminates in logarithmic steps without recursion or heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Coprime math checked in Block 4.
 */                                                                                                                  // | || [B.1] DOC_GCD   ||
#[must_use]                                                                                                          // | || [B.1] MU_GCD    ||
pub const fn gcd_usize(mut a: usize, mut b: usize) -> usize {                                                        // | || [B.1] FN_GCD    ||
    while b != 0 {                                                                                                   // | || [B.1] GCD_LP    ||
        let t = a % b;                                                                                               // | || [B.1] GCD_T     ||
        a = b;                                                                                                       // | || [B.1] GCD_A     ||
        b = t;                                                                                                       // | || [B.1] GCD_B     ||
    }                                                                                                                // | || [B.1] GCD_LPE   ||
    a                                                                                                              // ==| || [B.1] GCD_RET   ||
}                                                                                                                    // | || [B.1] FN_GCDE   ||
/**
 * Classifies an optional `CipherAvailability` into `CipherSeamStatus`.
 *
 * # Arguments
 * - `avail`: Optional explicit mode (`None` queries live `cipher_availability()`).
 *
 * # Returns
 * - `CipherSeamStatus::Proceed` for Mode A or `CipherSeamStatus::Await` for Mode B.
 *
 * # Panics & Invariants
 * - Never panics; pure zero-heap `const fn`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Mode A -> `Proceed`.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B -> `Await`.
 */                                                                                                                  // | || [B.1] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.1] MU_EV     ||
pub const fn eval_cipher_seam_status(avail: Option<CipherAvailability>) -> CipherSeamStatus {                        // | || [B.1] FN_EV     ||
    let mode = match avail {                                                                                         // | || [B.1] EV_M0     ||
        Some(m) => m,                                                                                                // | || [B.1] EV_M1     ||
        None => cipher_availability(),                                                                               // | || [B.1] EV_M2     ||
    };                                                                                                               // | || [B.1] EV_ME     ||
    match mode {                                                                                                     // | || [B.1] EV_ST     ||
        CipherAvailability::ModeALocalCipher => CipherSeamStatus::Proceed,                                         // ==| || [B.1] EV_PRO    ||
        CipherAvailability::ModeBPublicOnly => CipherSeamStatus::Await,                                            // ==| || [B.1] EV_AW     ||
    }                                                                                                                // | || [B.1] EV_STE    ||
}                                                                                                                    // | || [B.1] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Mode A/B ALGO-02 Derivation, Shape & Sealing Dispatch Wrappers | Z=0 AIRLOCK ]--------------+ || [B.2] AIRLOCK   ||
// || | DOC: WHAT - Bridges all 15 cryptographic PRF/3rd-key/shape/seal/unseal entrypoints cleanly across Mode A & B.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero dead-code warnings and identical public ABI whether `cipher.rs` exists locally or is omitted.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `#[cfg(omni_has_local_cipher)]` delegates to `super::cipher::*`; Mode B returns `MODE_B_ERR`.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Compile-Time Mode A / Mode B Dispatch Wrappers ([MIN/REQ]) ]--------------------------------------  | || [B.2.1] WRAPS   ||
// || | - - [ Group B.2.1.a: PRF, 3rd-Key Derivation, Shape Digest & V1/V2 Seal/Unseal Wrappers ] - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Unbiased PRF index over `0..modulus` (Mode A local cipher; Mode B returns `0`).
 *
 * # Arguments
 * - `key`: 32-byte PRF key buffer.
 * - `domain`: Domain separation byte label.
 * - `modulus`: Exclusive upper bound of the target index range.
 *
 * # Returns
 * - Deterministic index in `0..modulus` in Mode A, or inert `0` in Mode B.
 *
 * # Panics & Invariants
 * - Never panics; delegates to private `cipher::unbiased_prf_index` in Mode A only.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Active in Mode A.
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Degrades cleanly to `0` in Mode B.
 */                                                                                                                  // | || [B.2] DOC_W01   ||
#[must_use]                                                                                                          // | || [B.2] MU_W01    ||
pub fn unbiased_prf_index(key: &[u8; 32], domain: &[u8], modulus: usize) -> usize {                                  // | || [B.2] FN_W01    ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W01_CA    ||
    { super::cipher::unbiased_prf_index(key, domain, modulus) }                                                      // | || [B.2] W01_A     ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W01_CB    ||
    { let _ = (key, domain, modulus); 0 }                                                                            // | || [B.2] W01_B     ||
}                                                                                                                    // | || [B.2] FN_W01E   ||
/**
 * Coprime fiber stride over the canonical canon span (Mode A local cipher; Mode B returns `1`).
 *
 * # Arguments
 * - `key`: 32-byte PRF key buffer.
 * - `domain`: Domain separation byte label.
 *
 * # Returns
 * - Stride coprime to the canon span in Mode A, or inert `1` in Mode B.
 *
 * # Panics & Invariants
 * - Never panics; verified coprime via `gcd_usize` in Mode A.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Active in Mode A.
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Degrades cleanly to `1` in Mode B.
 */                                                                                                                  // | || [B.2] DOC_W02   ||
#[must_use]                                                                                                          // | || [B.2] MU_W02    ||
pub fn coprime_fiber_stride(key: &[u8; 32], domain: &[u8]) -> usize {                                                // | || [B.2] FN_W02    ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W02_CA    ||
    { super::cipher::coprime_fiber_stride(key, domain) }                                                             // | || [B.2] W02_A     ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W02_CB    ||
    { let _ = (key, domain); 1 }                                                                                     // | || [B.2] W02_B     ||
}                                                                                                                    // | || [B.2] FN_W02E   ||
/**
 * Resolves one of the 13 barred `243..=255` WEB sentinel verses for Split 3 Cross-Lock.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `selector`: Cross-lock sentinel selector string (trite index or signal label).
 *
 * # Returns
 * - `Ok(ThirdKeyWitness)` in Mode A, or `Err(String)` on bad selector or Mode B.
 *
 * # Errors
 * - Invalid cross-lock selector (`[E-SEAL-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Local cipher absent in Mode B (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
 *
 * # Panics & Invariants
 * - Never panics; exposes zero private key material across the public seam.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B clean refusal.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Invalid selector rejected.
 */                                                                                                                  // | || [B.2] DOC_W03   ||
pub fn resolve_cross_lock_witness(                                                                                   // | || [B.2] FN_W03    ||
    scripture_root: &Path,                                                                                           // | || [B.2] W03_P1    ||
    selector: &str,                                                                                                  // | || [B.2] W03_P2    ||
) -> Result<ThirdKeyWitness, String> {                                                                               // | || [B.2] W03_SIG   ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W03_CA    ||
    { super::cipher::resolve_cross_lock_witness(scripture_root, selector) }                                          // | || [B.2] W03_A     ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W03_CB    ||
    { let _ = (scripture_root, selector); Err(MODE_B_ERR.to_string()) }                                              // | || [B.2] W03_B     ||
}                                                                                                                    // | || [B.2] FN_W03E   ||
/**
 * Resolves a deterministic 3rd combined key from a raw ordinal and seal mode.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `raw_ord`: Unclamped raw ordinal mapped into the target canon plane.
 * - `mode`: Active `SealMode` selecting `WEB` (`Open`/`CrossLock`) or `KJV` (`Close`).
 *
 * # Returns
 * - `Ok(ThirdKeyWitness)` in Mode A, or `Err(String)` if store lookup fails or in Mode B.
 *
 * # Errors
 * - Store lookup failure (`[E-SEAL-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Local cipher absent in Mode B (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
 *
 * # Panics & Invariants
 * - Never panics; delegates to Mode A local cipher when compiled with `cipher.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B clean refusal.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Store/ordinal resolution error.
 */                                                                                                                  // | || [B.2] DOC_W04   ||
pub fn resolve_third_key_from_raw_ordinal(                                                                           // | || [B.2] FN_W04    ||
    scripture_root: &Path,                                                                                           // | || [B.2] W04_P1    ||
    raw_ord: usize,                                                                                                  // | || [B.2] W04_P2    ||
    mode: SealMode,                                                                                                  // | || [B.2] W04_P3    ||
) -> Result<ThirdKeyWitness, String> {                                                                               // | || [B.2] W04_SIG   ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W04_CA    ||
    { super::cipher::resolve_third_key_from_raw_ordinal(scripture_root, raw_ord, mode) }                             // | || [B.2] W04_A     ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W04_CB    ||
    { let _ = (scripture_root, raw_ord, mode); Err(MODE_B_ERR.to_string()) }                                         // | || [B.2] W04_B     ||
}                                                                                                                    // | || [B.2] FN_W04E   ||
/**
 * Derives a ledger-aware deterministic 3rd combined key witness (Mode A local cipher).
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `kjv` / `web`: Loaded Block 1 KJV Anchor and WEB Light witnesses.
 * - `file_id` / `group_tag` / `principle`: Target document identity and grounding principle.
 * - `mode`: Requested `SealMode` (`Open`, `Close`, or `CrossLock`).
 * - `ledger`: Optional active `ScriptureLedger` used for collision avoidance.
 * - `explicit_third`: Optional explicit 3rd-key selector override.
 *
 * # Returns
 * - `Ok(ThirdKeyWitness)` in Mode A, or `Err(String)` on error or Mode B refusal.
 *
 * # Errors
 * - Derivation or store lookup failure (`[E-SEAL-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Local cipher absent in Mode B (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
 *
 * # Panics & Invariants
 * - Never panics; enforces Mode A/B airlock boundary with zero secret exposure.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B clean refusal.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Derivation mismatch/failure.
 */                                                                                                                  // | || [B.2] DOC_W05   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] W05_ALW   ||
pub fn derive_third_key_for_ledger(                                                                                  // | || [B.2] FN_W05    ||
    scripture_root: &Path,                                                                                           // | || [B.2] W05_P1    ||
    kjv: &LoadedWitness,                                                                                             // | || [B.2] W05_P2    ||
    web: &LoadedWitness,                                                                                             // | || [B.2] W05_P3    ||
    file_id: &str,                                                                                                   // | || [B.2] W05_P4    ||
    group_tag: &str,                                                                                                 // | || [B.2] W05_P5    ||
    principle: &str,                                                                                                 // | || [B.2] W05_P6    ||
    mode: SealMode,                                                                                                  // | || [B.2] W05_P7    ||
    ledger: Option<&ScriptureLedger>,                                                                                // | || [B.2] W05_P8    ||
    explicit_third: Option<&str>,                                                                                    // | || [B.2] W05_P9    ||
) -> Result<ThirdKeyWitness, String> {                                                                               // | || [B.2] W05_SIG   ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W05_CA    ||
    {                                                                                                                // | || [B.2] W05_A0    ||
        super::cipher::derive_third_key_for_ledger(                                                                  // | || [B.2] W05_A1    ||
            scripture_root, kjv, web, file_id, group_tag, principle, mode, ledger, explicit_third,                   // | || [B.2] W05_A2    ||
        )                                                                                                            // | || [B.2] W05_A3    ||
    }                                                                                                                // | || [B.2] W05_AE    ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W05_CB    ||
    {                                                                                                                // | || [B.2] W05_B0    ||
        let _ = (                                                                                                    // | || [B.2] W05_B1    ||
            scripture_root, kjv, web, file_id, group_tag, principle, mode, ledger, explicit_third,                   // | || [B.2] W05_B2    ||
        );                                                                                                           // | || [B.2] W05_B3    ||
        Err(MODE_B_ERR.to_string())                                                                                  // | || [B.2] W05_B4    ||
    }                                                                                                                // | || [B.2] W05_BE    ||
}                                                                                                                    // | || [B.2] FN_W05E   ||
/**
 * Derives a deterministic 3rd combined key witness from Track 3 disk (Mode A local cipher).
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `kjv` / `web`: Loaded Block 1 KJV Anchor and WEB Light witnesses.
 * - `file_id` / `group_tag` / `principle`: Target document identity and grounding principle.
 * - `mode`: Requested `SealMode` (`Open`, `Close`, or `CrossLock`).
 *
 * # Returns
 * - `Ok(ThirdKeyWitness)` in Mode A, or `Err(String)` on error or Mode B refusal.
 *
 * # Errors
 * - Derivation or store lookup failure (`[E-SEAL-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Local cipher absent in Mode B (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
 *
 * # Panics & Invariants
 * - Never panics; delegates directly to `cipher::derive_third_key_witness` in Mode A.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B clean refusal.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Derivation failure.
 */                                                                                                                  // | || [B.2] DOC_W06   ||
pub fn derive_third_key_witness(                                                                                     // | || [B.2] FN_W06    ||
    scripture_root: &Path,                                                                                           // | || [B.2] W06_P1    ||
    kjv: &LoadedWitness,                                                                                             // | || [B.2] W06_P2    ||
    web: &LoadedWitness,                                                                                             // | || [B.2] W06_P3    ||
    file_id: &str,                                                                                                   // | || [B.2] W06_P4    ||
    group_tag: &str,                                                                                                 // | || [B.2] W06_P5    ||
    principle: &str,                                                                                                 // | || [B.2] W06_P6    ||
    mode: SealMode,                                                                                                  // | || [B.2] W06_P7    ||
) -> Result<ThirdKeyWitness, String> {                                                                               // | || [B.2] W06_SIG   ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W06_CA    ||
    {                                                                                                                // | || [B.2] W06_A0    ||
        super::cipher::derive_third_key_witness(                                                                     // | || [B.2] W06_A1    ||
            scripture_root, kjv, web, file_id, group_tag, principle, mode,                                           // | || [B.2] W06_A2    ||
        )                                                                                                            // | || [B.2] W06_A3    ||
    }                                                                                                                // | || [B.2] W06_AE    ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W06_CB    ||
    {                                                                                                                // | || [B.2] W06_B0    ||
        let _ = (scripture_root, kjv, web, file_id, group_tag, principle, mode);                                     // | || [B.2] W06_B1    ||
        Err(MODE_B_ERR.to_string())                                                                                  // | || [B.2] W06_B2    ||
    }                                                                                                                // | || [B.2] W06_BE    ||
}                                                                                                                    // | || [B.2] FN_W06E   ||
/**
 * Derives an offline synthetic 3rd combined key witness (Mode A local cipher).
 *
 * # Arguments
 * - `kjv` / `web`: Loaded Block 1 KJV Anchor and WEB Light witnesses.
 * - `file_id` / `group_tag` / `principle`: Target document identity and grounding principle.
 * - `mode`: Requested `SealMode` (`Open`, `Close`, or `CrossLock`).
 *
 * # Returns
 * - `Ok((ThirdKeyWitness, String))` synthetic witness and text in Mode A, or `Err` in Mode B.
 *
 * # Errors
 * - Derivation failure (`[E-SEAL-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Local cipher absent in Mode B (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
 *
 * # Panics & Invariants
 * - Never panics; requires zero Track 3 disk I/O in Mode A self-tests.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B clean refusal.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Derivation error.
 */                                                                                                                  // | || [B.2] DOC_W07   ||
pub fn derive_third_key_offline(                                                                                     // | || [B.2] FN_W07    ||
    kjv: &LoadedWitness,                                                                                             // | || [B.2] W07_P1    ||
    web: &LoadedWitness,                                                                                             // | || [B.2] W07_P2    ||
    file_id: &str,                                                                                                   // | || [B.2] W07_P3    ||
    group_tag: &str,                                                                                                 // | || [B.2] W07_P4    ||
    principle: &str,                                                                                                 // | || [B.2] W07_P5    ||
    mode: SealMode,                                                                                                  // | || [B.2] W07_P6    ||
) -> Result<(ThirdKeyWitness, String), String> {                                                                     // | || [B.2] W07_SIG   ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W07_CA    ||
    { super::cipher::derive_third_key_offline(kjv, web, file_id, group_tag, principle, mode) }                       // | || [B.2] W07_A     ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W07_CB    ||
    { let _ = (kjv, web, file_id, group_tag, principle, mode); Err(MODE_B_ERR.to_string()) }                         // | || [B.2] W07_B     ||
}                                                                                                                    // | || [B.2] FN_W07E   ||
/**
 * Computes canonical 3-channel structural shape digest (`H_shape`) in Mode A (`[0; 32]` Mode B).
 *
 * # Arguments
 * - `kind_tag`: Artifact kind label (for example `"rust"`, `"c"`, `"md"`, `"toml"`).
 * - `text`: Optional document body slice (`None` produces metadata-only shape hash).
 *
 * # Returns
 * - 32-byte `H_shape` commitment digest in Mode A, or zeroed `[0u8; 32]` in Mode B.
 *
 * # Panics & Invariants
 * - Never panics; zero secret material compiled into Mode B builds.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Active in Mode A.
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Returns `[0; 32]` in Mode B.
 */                                                                                                                  // | || [B.2] DOC_W08   ||
#[must_use]                                                                                                          // | || [B.2] MU_W08    ||
pub fn compute_file_shape_digest(kind_tag: &str, text: Option<&str>) -> [u8; 32] {                                   // | || [B.2] FN_W08    ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W08_CA    ||
    { super::cipher::compute_file_shape_digest(kind_tag, text) }                                                     // | || [B.2] W08_A     ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W08_CB    ||
    { let _ = (kind_tag, text); [0u8; 32] }                                                                          // | || [B.2] W08_B     ||
}                                                                                                                    // | || [B.2] FN_W08E   ||
/**
 * Seals legacy V1 metadata payload in Mode A (returns inert empty sentinel record in Mode B).
 *
 * # Arguments
 * - `kjv` / `web`: Loaded Block 1 KJV Anchor and WEB Light witnesses.
 * - `file_id` / `group_tag` / `principle`: Target document identity and grounding principle.
 *
 * # Returns
 * - `SealedToken` populated by Mode A cipher, or inert empty-token sentinel in Mode B.
 *
 * # Panics & Invariants
 * - Never panics; Mode B preserves witness coordinates while leaving token strings empty.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Active V1 seal in Mode A.
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Inert sentinel in Mode B.
 */                                                                                                                  // | || [B.2] DOC_W09   ||
#[must_use]                                                                                                          // | || [B.2] MU_W09    ||
pub fn seal_metadata_payload(                                                                                        // | || [B.2] FN_W09    ||
    kjv: &LoadedWitness,                                                                                             // | || [B.2] W09_P1    ||
    web: &LoadedWitness,                                                                                             // | || [B.2] W09_P2    ||
    file_id: &str,                                                                                                   // | || [B.2] W09_P3    ||
    group_tag: &str,                                                                                                 // | || [B.2] W09_P4    ||
    principle: &str,                                                                                                 // | || [B.2] W09_P5    ||
) -> SealedToken {                                                                                                   // | || [B.2] W09_SIG   ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W09_CA    ||
    { super::cipher::seal_metadata_payload(kjv, web, file_id, group_tag, principle) }                                // | || [B.2] W09_A     ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W09_CB    ||
    {                                                                                                                // | || [B.2] W09_B0    ||
        let _ = (file_id, group_tag, principle);                                                                     // | || [B.2] W09_B1    ||
        SealedToken {                                                                                                // | || [B.2] W09_B2    ||
            token: String::new(), pair_hash: String::new(),                                                          // | || [B.2] W09_B3    ||
            kjv_coord: kjv.coord.label.clone(), web_coord: web.coord.label.clone(),                                  // | || [B.2] W09_B4    ||
            seal_mode: String::new(), third_ref: String::new(),                                                      // | || [B.2] W09_B5    ||
            third_coord: String::new(), shape_digest: String::new(),                                                 // | || [B.2] W09_B6    ||
        }                                                                                                            // | || [B.2] W09_B7    ||
    }                                                                                                                // | || [B.2] W09_BE    ||
}                                                                                                                    // | || [B.2] FN_W09E   ||
/**
 * Unseals legacy V1 metadata payload (Mode A local cipher).
 *
 * # Arguments
 * - `token`: Legacy `OMNI-SEAL-V1:...` token string.
 * - `kjv` / `web`: Loaded Block 1 KJV Anchor and WEB Light witnesses.
 * - `file_id` / `group_tag` / `principle`: Target document identity and grounding principle.
 *
 * # Returns
 * - `Ok([u8; 24])` recovered 24-byte capsule payload in Mode A, or `Err(String)`.
 *
 * # Errors
 * - MAC mismatch or malformed token (`[E-SEAL-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Local cipher absent in Mode B (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
 *
 * # Panics & Invariants
 * - Never panics; constant-time MAC check enforced inside Mode A `cipher.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B clean refusal.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unseal verification failure.
 */                                                                                                                  // | || [B.2] DOC_W10   ||
pub fn unseal_metadata_payload(                                                                                      // | || [B.2] FN_W10    ||
    token: &str,                                                                                                     // | || [B.2] W10_P1    ||
    kjv: &LoadedWitness,                                                                                             // | || [B.2] W10_P2    ||
    web: &LoadedWitness,                                                                                             // | || [B.2] W10_P3    ||
    file_id: &str,                                                                                                   // | || [B.2] W10_P4    ||
    group_tag: &str,                                                                                                 // | || [B.2] W10_P5    ||
    principle: &str,                                                                                                 // | || [B.2] W10_P6    ||
) -> Result<[u8; 24], String> {                                                                                      // | || [B.2] W10_SIG   ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W10_CA    ||
    { super::cipher::unseal_metadata_payload(token, kjv, web, file_id, group_tag, principle) }                       // | || [B.2] W10_A     ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W10_CB    ||
    { let _ = (token, kjv, web, file_id, group_tag, principle); Err(MODE_B_ERR.to_string()) }                        // | || [B.2] W10_B     ||
}                                                                                                                    // | || [B.2] FN_W10E   ||
/**
 * Unseals legacy V1 metadata payload explicitly (Mode A local cipher).
 *
 * # Arguments
 * - `token`: Legacy `OMNI-SEAL-V1:...` token string.
 * - `kjv` / `web`: Loaded Block 1 KJV Anchor and WEB Light witnesses.
 * - `file_id` / `group_tag` / `principle`: Target document identity and grounding principle.
 *
 * # Returns
 * - `Ok([u8; 24])` recovered 24-byte capsule payload in Mode A, or `Err(String)`.
 *
 * # Errors
 * - MAC mismatch or malformed token (`[E-SEAL-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Local cipher absent in Mode B (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
 *
 * # Panics & Invariants
 * - Never panics; explicit V1 entry point used by compatibility verifiers.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B clean refusal.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: V1 MAC verification failure.
 */                                                                                                                  // | || [B.2] DOC_W11   ||
pub fn unseal_metadata_payload_v1(                                                                                   // | || [B.2] FN_W11    ||
    token: &str,                                                                                                     // | || [B.2] W11_P1    ||
    kjv: &LoadedWitness,                                                                                             // | || [B.2] W11_P2    ||
    web: &LoadedWitness,                                                                                             // | || [B.2] W11_P3    ||
    file_id: &str,                                                                                                   // | || [B.2] W11_P4    ||
    group_tag: &str,                                                                                                 // | || [B.2] W11_P5    ||
    principle: &str,                                                                                                 // | || [B.2] W11_P6    ||
) -> Result<[u8; 24], String> {                                                                                      // | || [B.2] W11_SIG   ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W11_CA    ||
    { super::cipher::unseal_metadata_payload_v1(token, kjv, web, file_id, group_tag, principle) }                    // | || [B.2] W11_A     ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W11_CB    ||
    { let _ = (token, kjv, web, file_id, group_tag, principle); Err(MODE_B_ERR.to_string()) }                        // | || [B.2] W11_B     ||
}                                                                                                                    // | || [B.2] FN_W11E   ||
/**
 * Seals hardened triadic `OMNI-SEAL-V2` metadata payload (Mode A local cipher).
 *
 * # Arguments
 * - `kjv` / `web` / `third`: Loaded Block 1 KJV, WEB, and Block 5 3rd-key witnesses.
 * - `third_text`: Normalized text of the 3rd combined witness.
 * - `file_id` / `group_tag` / `principle`: Target document identity and grounding principle.
 * - `shape_digest`: 32-byte structural shape digest (`H_shape`) from `compute_file_shape_digest`.
 *
 * # Returns
 * - `Ok(SealedToken)` carrying the 88-char `OMNI-SEAL-V2` token and metadata in Mode A.
 *
 * # Errors
 * - Cryptographic or witness invariant error (`[E-SEAL-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Local cipher absent in Mode B (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
 *
 * # Panics & Invariants
 * - Never panics; delegates strictly to Mode A local `cipher::seal_metadata_payload_v2`.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B clean refusal.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Seal failure.
 */                                                                                                                  // | || [B.2] DOC_W12   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] W12_ALW   ||
pub fn seal_metadata_payload_v2(                                                                                     // | || [B.2] FN_W12    ||
    kjv: &LoadedWitness,                                                                                             // | || [B.2] W12_P1    ||
    web: &LoadedWitness,                                                                                             // | || [B.2] W12_P2    ||
    third: &ThirdKeyWitness,                                                                                         // | || [B.2] W12_P3    ||
    third_text: &str,                                                                                                // | || [B.2] W12_P4    ||
    file_id: &str,                                                                                                   // | || [B.2] W12_P5    ||
    group_tag: &str,                                                                                                 // | || [B.2] W12_P6    ||
    principle: &str,                                                                                                 // | || [B.2] W12_P7    ||
    shape_digest: &[u8; 32],                                                                                         // | || [B.2] W12_P8    ||
) -> Result<SealedToken, String> {                                                                                   // | || [B.2] W12_SIG   ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W12_CA    ||
    {                                                                                                                // | || [B.2] W12_A0    ||
        super::cipher::seal_metadata_payload_v2(                                                                     // | || [B.2] W12_A1    ||
            kjv, web, third, third_text, file_id, group_tag, principle, shape_digest,                                // | || [B.2] W12_A2    ||
        )                                                                                                            // | || [B.2] W12_A3    ||
    }                                                                                                                // | || [B.2] W12_AE    ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W12_CB    ||
    {                                                                                                                // | || [B.2] W12_B0    ||
        let _ = (kjv, web, third, third_text, file_id, group_tag, principle, shape_digest);                          // | || [B.2] W12_B1    ||
        Err(MODE_B_ERR.to_string())                                                                                  // | || [B.2] W12_B2    ||
    }                                                                                                                // | || [B.2] W12_BE    ||
}                                                                                                                    // | || [B.2] FN_W12E   ||
/**
 * Unseals hardened `OMNI-SEAL-V2` metadata payload against an explicit 3rd witness.
 *
 * # Arguments
 * - `token`: Hardened `OMNI-SEAL-V2:<O|C|X>:<24hex>:<48hex>` token string.
 * - `kjv` / `web` / `third`: Loaded Block 1 KJV, WEB, and Block 5 3rd-key witnesses.
 * - `third_text`: Normalized text of the 3rd combined witness.
 * - `file_id` / `group_tag` / `principle`: Target document identity and grounding principle.
 * - `shape_digest`: 32-byte structural shape digest (`H_shape`) for tamper binding.
 *
 * # Returns
 * - `Ok([u8; 24])` recovered 24-byte capsule payload in Mode A, or `Err(String)`.
 *
 * # Errors
 * - MAC mismatch, shape drift, or bad token (`[E-SEAL-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Local cipher absent in Mode B (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
 *
 * # Panics & Invariants
 * - Never panics; constant-time verification enforced inside Mode A `cipher.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B clean refusal.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Verification failure.
 */                                                                                                                  // | || [B.2] DOC_W13   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] W13_ALW   ||
pub fn unseal_metadata_payload_v2_with_third(                                                                        // | || [B.2] FN_W13    ||
    token: &str,                                                                                                     // | || [B.2] W13_P1    ||
    kjv: &LoadedWitness,                                                                                             // | || [B.2] W13_P2    ||
    web: &LoadedWitness,                                                                                             // | || [B.2] W13_P3    ||
    third: &ThirdKeyWitness,                                                                                         // | || [B.2] W13_P4    ||
    third_text: &str,                                                                                                // | || [B.2] W13_P5    ||
    file_id: &str,                                                                                                   // | || [B.2] W13_P6    ||
    group_tag: &str,                                                                                                 // | || [B.2] W13_P7    ||
    principle: &str,                                                                                                 // | || [B.2] W13_P8    ||
    shape_digest: &[u8; 32],                                                                                         // | || [B.2] W13_P9    ||
) -> Result<[u8; 24], String> {                                                                                      // | || [B.2] W13_SIG   ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W13_CA    ||
    {                                                                                                                // | || [B.2] W13_A0    ||
        super::cipher::unseal_metadata_payload_v2_with_third(                                                        // | || [B.2] W13_A1    ||
            token, kjv, web, third, third_text, file_id, group_tag, principle, shape_digest,                         // | || [B.2] W13_A2    ||
        )                                                                                                            // | || [B.2] W13_A3    ||
    }                                                                                                                // | || [B.2] W13_AE    ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W13_CB    ||
    {                                                                                                                // | || [B.2] W13_B0    ||
        let _ = (token, kjv, web, third, third_text, file_id, group_tag, principle, shape_digest);                   // | || [B.2] W13_B1    ||
        Err(MODE_B_ERR.to_string())                                                                                  // | || [B.2] W13_B2    ||
    }                                                                                                                // | || [B.2] W13_BE    ||
}                                                                                                                    // | || [B.2] FN_W13E   ||
/**
 * Unseals hardened `OMNI-SEAL-V2` payload resolving Block 5 third-key witness line.
 *
 * # Arguments
 * - `token`: Hardened `OMNI-SEAL-V2:<O|C|X>:<24hex>:<48hex>` token string.
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `kjv` / `web`: Loaded Block 1 KJV Anchor and WEB Light witnesses.
 * - `file_id` / `group_tag` / `principle`: Target document identity and grounding principle.
 * - `shape_digest`: 32-byte structural shape digest (`H_shape`) for tamper binding.
 * - `declared_third_line`: Optional raw Block 5 third-key witness declaration line.
 *
 * # Returns
 * - `Ok(([u8; 24], ThirdKeyWitness, String))` capsule, resolved 3rd witness, and text in Mode A.
 *
 * # Errors
 * - MAC mismatch, missing 3rd witness, or drift (`[E-SEAL-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Local cipher absent in Mode B (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
 *
 * # Panics & Invariants
 * - Never panics; resolves declared Block 5 3rd key strictly inside Mode A.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B clean refusal.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unseal or witness mismatch.
 */                                                                                                                  // | || [B.2] DOC_W14   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] W14_ALW   ||
pub fn unseal_metadata_payload_v2_with_declared_third(                                                               // | || [B.2] FN_W14    ||
    token: &str,                                                                                                     // | || [B.2] W14_P1    ||
    scripture_root: &Path,                                                                                           // | || [B.2] W14_P2    ||
    kjv: &LoadedWitness,                                                                                             // | || [B.2] W14_P3    ||
    web: &LoadedWitness,                                                                                             // | || [B.2] W14_P4    ||
    file_id: &str,                                                                                                   // | || [B.2] W14_P5    ||
    group_tag: &str,                                                                                                 // | || [B.2] W14_P6    ||
    principle: &str,                                                                                                 // | || [B.2] W14_P7    ||
    shape_digest: &[u8; 32],                                                                                         // | || [B.2] W14_P8    ||
    declared_third_line: Option<&str>,                                                                               // | || [B.2] W14_P9    ||
) -> Result<([u8; 24], ThirdKeyWitness, String), String> {                                                           // | || [B.2] W14_SIG   ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W14_CA    ||
    {                                                                                                                // | || [B.2] W14_A0    ||
        type UnsealV2Val = Result<([u8; 24], ThirdKeyWitness, String), String>;                                      // | || [B.2] W14_CT1   ||
        type UnsealV2Key = (                                                                                         // | || [B.2] W14_CT2   ||
            String, PathBuf, String, String, String, String, String, String,                                         // | || [B.2] W14_CT3   ||
            String, [u8; 32], Option<String>,                                                                        // | || [B.2] W14_CT4   ||
        );                                                                                                           // | || [B.2] W14_CT5   ||
        type UnsealV2Map = BTreeMap<UnsealV2Key, UnsealV2Val>;                                                       // | || [B.2] W14_CT6   ||
        static UNSEAL_V2_CACHE: OnceLock<Mutex<UnsealV2Map>> = OnceLock::new();                                      // | || [B.2] W14_CS    ||
        let key: UnsealV2Key = (                                                                                     // | || [B.2] W14_K0    ||
            token.to_string(), scripture_root.to_path_buf(), kjv.reference.clone(),                                  // | || [B.2] W14_K1    ||
            kjv.text.clone(), web.reference.clone(), web.text.clone(),                                               // | || [B.2] W14_K2    ||
            file_id.to_string(), group_tag.to_string(), principle.to_string(),                                       // | || [B.2] W14_K3    ||
            *shape_digest, declared_third_line.map(ToString::to_string),                                             // | || [B.2] W14_K4    ||
        );                                                                                                           // | || [B.2] W14_KE    ||
        let lock = UNSEAL_V2_CACHE.get_or_init(|| Mutex::new(BTreeMap::new()));                                      // | || [B.2] W14_LK    ||
        if let Ok(guard) = lock.lock() && let Some(hit) = guard.get(&key) {                                          // | || [B.2] W14_H0    ||
            return hit.clone();                                                                                      // | || [B.2] W14_H1    ||
        }                                                                                                            // | || [B.2] W14_HE    ||
        let res = super::cipher::unseal_metadata_payload_v2_with_declared_third(                                     // | || [B.2] W14_A1    ||
            token, scripture_root, kjv, web, file_id, group_tag, principle, shape_digest,                            // | || [B.2] W14_A2    ||
            declared_third_line,                                                                                     // | || [B.2] W14_A3    ||
        );                                                                                                           // | || [B.2] W14_A4    ||
        if let Ok(mut guard) = lock.lock() {                                                                         // | || [B.2] W14_S0    ||
            if guard.len() >= 4096 { guard.clear(); }                                                                // | || [B.2] W14_S1    ||
            guard.insert(key, res.clone());                                                                          // | || [B.2] W14_S2    ||
        }                                                                                                            // | || [B.2] W14_SE    ||
        res                                                                                                          // | || [B.2] W14_AR    ||
    }                                                                                                                // | || [B.2] W14_AE    ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W14_CB    ||
    {                                                                                                                // | || [B.2] W14_B0    ||
        let _ = (                                                                                                    // | || [B.2] W14_B1    ||
            token, scripture_root, kjv, web, file_id, group_tag, principle, shape_digest,                            // | || [B.2] W14_B2    ||
            declared_third_line,                                                                                     // | || [B.2] W14_B3    ||
        );                                                                                                           // | || [B.2] W14_B4    ||
        Err(MODE_B_ERR.to_string())                                                                                  // | || [B.2] W14_B5    ||
    }                                                                                                                // | || [B.2] W14_BE    ||
}                                                                                                                    // | || [B.2] FN_W14E   ||
/**
 * Unseals hardened `OMNI-SEAL-V2` payload by auto-deriving the 3rd combined key.
 *
 * # Arguments
 * - `token`: Hardened `OMNI-SEAL-V2:<O|C|X>:<24hex>:<48hex>` token string.
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `kjv` / `web`: Loaded Block 1 KJV Anchor and WEB Light witnesses.
 * - `file_id` / `group_tag` / `principle`: Target document identity and grounding principle.
 * - `shape_digest`: 32-byte structural shape digest (`H_shape`) for tamper binding.
 *
 * # Returns
 * - `Ok(([u8; 24], ThirdKeyWitness, String))` capsule, derived 3rd witness, and text in Mode A.
 *
 * # Errors
 * - MAC mismatch, store miss, or drift (`[E-SEAL-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Local cipher absent in Mode B (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
 *
 * # Panics & Invariants
 * - Never panics; auto-derives the 3rd key via Mode A local cipher when `declared_third` absent.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0701 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B clean refusal.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Verification failure.
 */                                                                                                                  // | || [B.2] DOC_W15   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] W15_ALW   ||
pub fn unseal_metadata_payload_v2(                                                                                   // | || [B.2] FN_W15    ||
    token: &str,                                                                                                     // | || [B.2] W15_P1    ||
    scripture_root: &Path,                                                                                           // | || [B.2] W15_P2    ||
    kjv: &LoadedWitness,                                                                                             // | || [B.2] W15_P3    ||
    web: &LoadedWitness,                                                                                             // | || [B.2] W15_P4    ||
    file_id: &str,                                                                                                   // | || [B.2] W15_P5    ||
    group_tag: &str,                                                                                                 // | || [B.2] W15_P6    ||
    principle: &str,                                                                                                 // | || [B.2] W15_P7    ||
    shape_digest: &[u8; 32],                                                                                         // | || [B.2] W15_P8    ||
) -> Result<([u8; 24], ThirdKeyWitness, String), String> {                                                           // | || [B.2] W15_SIG   ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.2] W15_CA    ||
    {                                                                                                                // | || [B.2] W15_A0    ||
        super::cipher::unseal_metadata_payload_v2(                                                                   // | || [B.2] W15_A1    ||
            token, scripture_root, kjv, web, file_id, group_tag, principle, shape_digest,                            // | || [B.2] W15_A2    ||
        )                                                                                                            // | || [B.2] W15_A3    ||
    }                                                                                                                // | || [B.2] W15_AE    ||
    #[cfg(not(omni_has_local_cipher))]                                                                               // | || [B.2] W15_CB    ||
    {                                                                                                                // | || [B.2] W15_B0    ||
        let _ = (token, scripture_root, kjv, web, file_id, group_tag, principle, shape_digest);                      // | || [B.2] W15_B1    ||
        Err(MODE_B_ERR.to_string())                                                                                  // | || [B.2] W15_B2    ||
    }                                                                                                                // | || [B.2] W15_BE    ||
}                                                                                                                    // | || [B.2] FN_W15E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Combined Mode A/B Scripture Self-Audit Relay | Z=0 AUDIT_RELAY ]------------------------------+ || [B.3] RELAY     ||
// || | DOC: WHAT - Relays public hub self-audit plus optional Mode A `cipher_self_audit` through one stable API.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves `crate::scripture::scripture_self_audit()` & `is_scripture_ready()` for `lib.rs` & CLI.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `super::scripture_public_self_audit()?` then Mode A `super::cipher::cipher_self_audit()?`.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Combined Public + Optional Local Cipher Self-Audit ([STD]) ]--------------------------------------  | || [B.3.1] RELAY_F ||
// || | - - [ Group B.3.1.a: `scripture_self_audit` & `is_scripture_ready` ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Runs full `scripture` self-audit (all 8 public leaves + local ALGO-02 cipher in Mode A).
 *
 * # Arguments
 * - None.
 *
 * # Returns
 * - `Ok(())` when every public leaf and (in Mode A) local `cipher` pass all self-audits.
 *
 * # Errors
 * - Static `&'static str` diagnostic tag if any public leaf or Mode A cipher self-audit fails.
 *
 * # Panics & Invariants
 * - Never panics; preserves identical API surface across Mode A and Mode B builds.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Full Mode A self-audit green.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Public Mode B self-audit green.
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Halts on leaf or cipher failure.
 */                                                                                                                  // | || [B.3] DOC_SA    ||
pub fn scripture_self_audit() -> Result<(), &'static str> {                                                          // | || [B.3] FN_SA     ||
    super::scripture_public_self_audit()?;                                                                           // | || [B.3] SA_PUB    ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [B.3] SA_CA     ||
    { super::cipher::cipher_self_audit()?; }                                                                         // | || [B.3] SA_CIP    ||
    Ok(())                                                                                                         // ==| || [B.3] SA_OK     ||
}                                                                                                                    // | || [B.3] FN_SAE    ||
/**
 * Returns `true` when `scripture_self_audit` succeeds cleanly in active Mode A or Mode B.
 *
 * # Arguments
 * - None.
 *
 * # Returns
 * - `true` iff `scripture_self_audit().is_ok()`.
 *
 * # Panics & Invariants
 * - Never panics; fast readiness probe invoked by crate startup and Rung-5 hub checks.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Mode A suite ready.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B public suite ready.
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Returns `false` on audit failure.
 */                                                                                                                  // | || [B.3] DOC_RDY   ||
#[must_use]                                                                                                          // | || [B.3] MU_RDY    ||
pub fn is_scripture_ready() -> bool {                                                                                // | || [B.3] FN_RDY    ||
    scripture_self_audit().is_ok()                                                                                 // ==| || [B.3] RDY_RET   ||
}                                                                                                                    // | || [B.3] FN_RDYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps Bible study & ledger checking open everywhere while guarding private seal keys.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Bridges all 18 ALGO-02 functions cleanly via `#[cfg(omni_has_local_cipher)]`     : || [B.4] INTERMED  ||
// ||   :   with identical types, zero warnings, and explicit `CipherAvailability` telemetry across Mode A and Mode B.  : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5H (`0x80`) compile-time dispatch airlock ensuring zero secret     : || [B.4] ENGINE    ||
// ||   :   material exists in public Git history while Mode A workstation seals stay 100% untouched and verified.      : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Mode A/B Seam 4x4 Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cipher Seam 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-5H (`0x80`) Mode A/B ALGO-02 airlock 4x4 proof bench & DAR map.                 | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking `0x80`, all 7 lower seals & 20B/16B PODs.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `cipher_seam_self_audit` checking Mode A/B consistency & GCD math.           | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `cipher_seam_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.           | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite proving baton `0x80` in Mode A & B.    | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `cipher_seam_proof_sheet` earning `0x80` in Mode A (+1) & B (0).  | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=ledger`, `AUDIT --> CLOSING`). | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (I-SEAL-0001) | 0:AWAIT (I-SEAL-0002) | -1:ROLLBACK (0702) | NULL:HALT (0703).         | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Seam Calipers) | Z=0 CALIBERS ]-----------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks Rev 5, baton `0x80`, all 7 lower seals (`5A..5G`), wrapper count `18` & 20B/16B POD sizes.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers guarantee airlock ABI parity across Mode A and Mode B compiles.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six `const _: () = assert!(...)` assertions paired with `const fn cipher_seam_static_proof()`.      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seam Revision, Lower Seals, Wrapper Count & POD Assertions ([MIN/REQ]) ]-------------------  | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Rung-5H Calipers ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(CIPHER_SEAM_INTERFACE_REV == 5 && CIPHER_SEAM_BATON_BIT == 0x80);                            // ==| || [A.1] REV_PIN   ||
/**
 * Compile-time Mode A latch certifying local-only `cipher::CIPHER_SEALED == 1`.
 *
 * # Value & Invariants
 * - Compiled strictly when `omni_has_local_cipher` is active; enforces `CIPHER_SEALED == 1`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Mode A local cipher interlock.
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Trips static caliper if unsealed.
 */                                                                                                                  // | || [A.1] DOC_LCA   ||
#[cfg(omni_has_local_cipher)]                                                                                        // | || [A.1] LC_CA     ||
const LOCAL_CIPHER_READY_PIN: bool = super::cipher::CIPHER_SEALED == 1;                                              // | || [A.1] LC_PIN_A  ||
/**
 * Compile-time Mode B latch holding `true` cleanly when local-only `cipher.rs` is absent.
 *
 * # Value & Invariants
 * - Compiled strictly under `not(omni_has_local_cipher)` so public Mode B builds clear cleanly.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B public-only standby latch.
 */                                                                                                                  // | || [A.1] DOC_LCB   ||
#[cfg(not(omni_has_local_cipher))]                                                                                   // | || [A.1] LC_CB     ||
const LOCAL_CIPHER_READY_PIN: bool = true;                                                                           // | || [A.1] LC_PIN_B  ||
const _: () = assert!(                                                                                               // | || [A.1] LOW_0     ||
    CRYPTO_SEALED == 1 && CANON_SEALED == 1 && CUBE_SEALED == 1 && STORE_SEALED == 1                                 // | || [A.1] LOW_1     ||
        && LEDGER_TOML_SEALED == 1 && LEDGER_SEALED == 1 && STUDY_SEALED == 1                                        // | || [A.1] LOW_2     ||
        && LOCAL_CIPHER_READY_PIN,                                                                                   // | || [A.1] LOW_3     ||
);                                                                                                                 // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(CIPHER_SEAM_WRAPPER_COUNT == 18);                                                            // ==| || [A.1] WRP_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] DG_0      ||
    DIAG_SEAL_SEAM_MODE_A.subcode == 1                                                                               // | || [A.1] DG_1      ||
        && DIAG_SEAL_SEAM_MODE_B.subcode == 2                                                                        // | || [A.1] DG_2      ||
        && DIAG_SEAL_SEAM_HALT.subcode == 703,                                                                       // | || [A.1] DG_3      ||
);                                                                                                                 // ==| || [A.1] DIAG_PIN  ||
const _: () = assert!(core::mem::size_of::<CipherSeamFlightCard>() == 20);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CipherSeamProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
/**
 * Compile-time proof returning `true` when all Rung-5H `cipher_seam` static calipers hold.
 *
 * # Arguments
 * - None.
 *
 * # Returns
 * - `true` iff Rev 5, baton `0x80`, all 7 lower `scripture` leaf seals & local pin hold.
 *
 * # Panics & Invariants
 * - Never panics; pure zero-heap `const fn` valid across both Mode A and Mode B compiles.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `false` trips `cipher_seam_self_audit`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn cipher_seam_static_proof() -> bool {                                                                    // | || [A.1] FN_SP     ||
    CIPHER_SEAM_INTERFACE_REV == 5                                                                                   // | || [A.1] SP_1      ||
        && CIPHER_SEAM_BATON_BIT == 0x80                                                                             // | || [A.1] SP_2      ||
        && CRYPTO_SEALED == 1                                                                                        // | || [A.1] SP_3      ||
        && CANON_SEALED == 1                                                                                         // | || [A.1] SP_4      ||
        && CUBE_SEALED == 1                                                                                          // | || [A.1] SP_5      ||
        && STORE_SEALED == 1                                                                                         // | || [A.1] SP_6      ||
        && LEDGER_TOML_SEALED == 1                                                                                   // | || [A.1] SP_7      ||
        && LEDGER_SEALED == 1                                                                                        // | || [A.1] SP_8      ||
        && STUDY_SEALED == 1                                                                                         // | || [A.1] SP_9      ||
        && LOCAL_CIPHER_READY_PIN                                                                                  // ==| || [A.1] SP_10     ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Mode Consistency Audit) | Z=0 RUNTIME PROBE ]-------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies Mode A/B availability consistency, Euclidean GCD invariants & status selector mapping.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms airlock never confuses Mode A (`+1`) with Mode B (`0:AWAIT`) or drifts arithmetic.         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive pure-stack check with zero disk I/O and zero cryptographic secret reads.            | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Mode & GCD Self-Audit ([MIN/REQ]) ]-----------------------------------------------  | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Mode Parity, GCD & Dual-Mode Status Checks ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies Mode A/B consistency and Euclidean GCD helpers for `scripture::cipher_seam`.
 *
 * # Arguments
 * - None.
 *
 * # Returns
 * - `Ok(())` when static calipers, mode parity, GCD checks, and (Mode A) local cipher pass.
 *
 * # Errors
 * - Static `&'static str` tagged `E-SEAL-0702` (drift) or `E-SEAL-0703` (halt) on failure.
 *
 * # Panics & Invariants
 * - Never panics; pure non-destructive in-memory probe with zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Mode/GCD mapping drifted.
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Static calipers or local cipher failed.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn cipher_seam_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] SELF      ||
    if !cipher_seam_static_proof() || CIPHER_SEAM_MODULE_ID.is_empty() {                                             // | || [A.2] SA_P0     ||
        return Err(                                                                                                  // | || [A.2] SA_E0A    ||
            "scripture::cipher_seam self-audit failed: static calipers drifted (E-SEAL-0703)",                       // | || [A.2] SA_E0B    ||
        );                                                                                                           // | || [A.2] SA_E0C    ||
    }                                                                                                                // | || [A.2] SA_P0E    ||
    let expected = if is_local_cipher_available() {                                                                  // | || [A.2] SA_EXP0   ||
        CipherAvailability::ModeALocalCipher                                                                         // | || [A.2] SA_EXP1   ||
    } else {                                                                                                         // | || [A.2] SA_EXP2   ||
        CipherAvailability::ModeBPublicOnly                                                                          // | || [A.2] SA_EXP3   ||
    };                                                                                                               // | || [A.2] SA_EXPE   ||
    let st_a = eval_cipher_seam_status(Some(CipherAvailability::ModeALocalCipher));                                  // | || [A.2] SA_STA    ||
    let st_b = eval_cipher_seam_status(Some(CipherAvailability::ModeBPublicOnly));                                   // | || [A.2] SA_STB    ||
    if cipher_availability() != expected                                                                             // | || [A.2] SA_C1     ||
        || gcd_usize(31_102, 7) != 1                                                                                 // | || [A.2] SA_C2     ||
        || gcd_usize(12, 8) != 4                                                                                     // | || [A.2] SA_C3     ||
        || st_a != CipherSeamStatus::Proceed                                                                         // | || [A.2] SA_C4     ||
        || st_b != CipherSeamStatus::Await                                                                           // | || [A.2] SA_C5     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err(                                                                                                  // | || [A.2] SA_E1A    ||
            "scripture::cipher_seam self-audit failed: mode/GCD invariant drifted (E-SEAL-0702)",                    // | || [A.2] SA_E1B    ||
        );                                                                                                           // | || [A.2] SA_E1C    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [A.2] SA_LCA    ||
    if !super::cipher::is_cipher_ready() {                                                                           // | || [A.2] SA_LC1    ||
        return Err(                                                                                                  // | || [A.2] SA_LCE0   ||
            "scripture::cipher_seam self-audit failed: local cipher not ready (E-SEAL-0703)",                        // | || [A.2] SA_LCE1   ||
        );                                                                                                           // | || [A.2] SA_LCE2   ||
    }                                                                                                                // | || [A.2] SA_LCE    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `cipher_seam_triad_gate` over optional availability and pins 4-Signal Quad + O(1) `DAR_MAP`.   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when self-audit breaks while honoring clean Mode B (`0:AWAIT`) honestly.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `cipher_seam_self_audit()` then evaluates `eval_cipher_seam_status(avail)`.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Seam Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------  | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the `scripture::cipher_seam` Signal Triad gate over an optional `CipherAvailability`.
 *
 * # Arguments
 * - `avail`: Optional availability override (`None` queries live build mode).
 *
 * # Returns
 * - `Halt` if self-audit fails; else `Proceed` (Mode A) or `Await` (Mode B).
 *
 * # Panics & Invariants
 * - Never panics; fails closed on self-audit failure while honoring clean Mode B `0:AWAIT`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Mode A -> `Proceed`.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B -> `Await`.
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit failure -> `Halt`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn cipher_seam_triad_gate(avail: Option<CipherAvailability>) -> CipherSeamStatus {                               // | || [A.3] FN_TG     ||
    if cipher_seam_self_audit().is_err() { return CipherSeamStatus::Halt; }                                          // | || [A.3] GATE_WIRE ||
    eval_cipher_seam_status(avail)                                                                                 // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Mode A/B Airlock Signal Semantics                   | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_mode_20B@R20 | A.2=seam_self_audit@R10 | A.3=triad_gate@R15 | A.4=seam_tests@R5              | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Cipher Seam Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline tests proving Mode A `+1` & Mode B `0:AWAIT` both earn Proof-Sheet baton `0x80`.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Mode B cloud/CI checkouts pass cleanly without hiding or weakening Mode A verification.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; exercises both simulated modes and live build mode.         | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Airlock Tests ([STD]) ]-------------------------------------------------------  | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 Always Pass: verifies Euclidean GCD coprime math and dual-mode status mapping.
     *
     * # Arguments
     * - None (inline `#[test]` entrypoint).
     *
     * # Returns
     * - `()` when `gcd_usize` and Mode A/B status classification match expected values.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!` if GCD arithmetic or mode classification drifts.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Verifies Mode A -> `Proceed`.
     * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Verifies Mode B -> `Await`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_cipher_seam_sec1_always_pass_mode_probes_and_gcd() {                                                     // | || [A.4] SEC1_PASS ||
        assert_eq!(gcd_usize(31_102, 7), 1);                                                                         // | || [A.4] T1_G1     ||
        assert_eq!(gcd_usize(31_102, 2), 2);                                                                         // | || [A.4] T1_G2     ||
        let st_a = eval_cipher_seam_status(Some(CipherAvailability::ModeALocalCipher));                              // | || [A.4] T1_MAA    ||
        let st_b = eval_cipher_seam_status(Some(CipherAvailability::ModeBPublicOnly));                               // | || [A.4] T1_MBA    ||
        assert_eq!(st_a, CipherSeamStatus::Proceed);                                                                 // | || [A.4] T1_MAB    ||
        assert_eq!(st_b, CipherSeamStatus::Await);                                                                   // | || [A.4] T1_MBB    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 Never Fail: verifies Mode B `0:AWAIT` reports valid soundness `0` and earns `0x80`.
     *
     * # Arguments
     * - None (inline `#[test]` entrypoint).
     *
     * # Returns
     * - `()` when simulated Mode B proof sheet yields `validity == 1`, `t4 == 0`, code `2`.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!` if Mode B fails to earn baton `0x80` or drops `I-SEAL-0002`.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Confirms honest Mode B escalation `2`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_cipher_seam_sec2_never_fail_mode_b_await_honesty() {                                                     // | || [A.4] SEC2_FAIL ||
        let ps_b = cipher_seam_proof_sheet(Some(CipherAvailability::ModeBPublicOnly));                               // | || [A.4] T2_PSB    ||
        assert_eq!(ps_b.validity, 1);                                                                                // | || [A.4] T2_VAL    ||
        assert_eq!(ps_b.soundness, 0);                                                                               // | || [A.4] T2_SND    ||
        assert_eq!(ps_b.t4_verdict, 0);                                                                              // | || [A.4] T2_T4     ||
        assert_eq!(ps_b.escalation_code, DIAG_SEAL_SEAM_MODE_B.subcode);                                             // | || [A.4] T2_ESC    ||
        assert_eq!(ps_b.earned_baton >> 16, CIPHER_SEAM_BATON_BIT);                                                  // | || [A.4] T2_BTN    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 Invariants: verifies BOTH Mode A and Mode B flight cards project & commit `0x80`.
     *
     * # Arguments
     * - None (inline `#[test]` entrypoint).
     *
     * # Returns
     * - `()` when `CLEAR:PROCEED` and `CLEAR:AWAIT` both satisfy `commit_cipher_seam_baton`.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!` if dual-mode rail labels or Commit Law release drift.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Mode A commits `0x80`.
     * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B commits `0x80`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_cipher_seam_sec3_invariants_both_modes_commit_baton_0x80() {                                             // | || [A.4] SEC3_INV  ||
        let card_a = cipher_seam_flight_card(Some(CipherAvailability::ModeALocalCipher));                            // | || [A.4] T3_CA     ||
        let card_b = cipher_seam_flight_card(Some(CipherAvailability::ModeBPublicOnly));                             // | || [A.4] T3_CB     ||
        assert_eq!(project_cipher_seam_rail_label(&card_a), "CLEAR:PROCEED");                                        // | || [A.4] T3_RA     ||
        assert_eq!(project_cipher_seam_rail_label(&card_b), "CLEAR:AWAIT");                                          // | || [A.4] T3_RB     ||
        assert!(can_commit_cipher_seam(&card_a) && can_commit_cipher_seam(&card_b));                                 // | || [A.4] T3_CAN    ||
        assert_eq!(commit_cipher_seam_baton(&card_a), Ok(CIPHER_SEAM_BATON_BIT));                                    // | || [A.4] T3_CMTA   ||
        assert_eq!(commit_cipher_seam_baton(&card_b), Ok(CIPHER_SEAM_BATON_BIT));                                    // | || [A.4] T3_CMTB   ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 Emergence: verifies live build readiness, `0x000F` proof sheet & status badge.
     *
     * # Arguments
     * - None (inline `#[test]` entrypoint).
     *
     * # Returns
     * - `()` when live Mode A (`READY:MODE_A`) or Mode B (`AWAIT:MODE_B`) proves baton `0x80`.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!` if active build status disagrees with `is_local_cipher_available`.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Live Mode A ready state.
     * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Live Mode B honest standby state.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_cipher_seam_sec4_emergence_active_build_readiness_and_proof() {                                          // | || [A.4] SEC4_EMER ||
        let ps = cipher_seam_proof_sheet(None);                                                                      // | || [A.4] T4_PS     ||
        assert!(cipher_seam_self_audit().is_ok());                                                                   // | || [A.4] T4_SA     ||
        assert!(is_cipher_seam_ready());                                                                             // | || [A.4] T4_RDY    ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_PSV    ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_PSM    ||
        assert_eq!(ps.earned_baton >> 16, CIPHER_SEAM_BATON_BIT);                                                    // | || [A.4] T4_PSB    ||
        if is_local_cipher_available() {                                                                             // | || [A.4] T4_MA     ||
            assert_eq!(cipher_seam_status(), "READY:MODE_A");                                                        // | || [A.4] T4_MSA    ||
        } else {                                                                                                     // | || [A.4] T4_MB     ||
            assert_eq!(cipher_seam_status(), "AWAIT:MODE_B");                                                        // | || [A.4] T4_MSB    ||
        }                                                                                                            // | || [A.4] T4_MEND   ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Seam Proof Sheet Synthesizer (Mode A +1 & Mode B 0:AWAIT) | Z=0 PROOF ]-------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CipherSeamProofSheet` once (`1x`), earning baton `0x80` in BOTH Mode A and Mode B. | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Honest Mode B `0:AWAIT` (`I-SEAL-0002`) is valid and must never break public cloud baton rollups.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..Sec 4 cleanly; `validity == 1 && t4 >= 0` releases `0x80 << 16` in both modes.     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Dual-Mode Proof Sheet Synthesizer ([STD]) ]-------------------------------------------------------  | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `cipher_seam_proof_sheet` & Baton Relay ] - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1/0 | sec4 : +1:CLEAR             | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND(A) or AWAIT(B) | escalations : NONE/0002 | t4_verdict : +1/0               | || [A.5] VERDICT   ||
/**
 * Synthesizes `CipherSeamProofSheet` in one pass (`1x`) for Rung-5H `scripture::cipher_seam`.
 *
 * # Arguments
 * - `avail`: Optional `CipherAvailability` override (`None` inspects active build mode).
 *
 * # Returns
 * - 16-byte `CipherSeamProofSheet` earning `0x80 << 16` in both Mode A (`+1`) and Mode B (`0`).
 *
 * # Panics & Invariants
 * - Never panics; withholds baton `0` only on rollback (`0702`) or self-audit halt (`0703`).
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Mode A clears with code `0`.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B clears with escalation `2`.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Drift escalates `702`.
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Halt escalates `703`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn cipher_seam_proof_sheet(avail: Option<CipherAvailability>) -> CipherSeamProofSheet {                          // | || [A.5] FN_PS     ||
    let sec1: i8 = if cipher_seam_static_proof() { 1 } else { -2 };                                                  // | || [A.5] PS_S1     ||
    let sec2: i8 = if cipher_seam_self_audit().is_ok() { 1 } else { -2 };                                            // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 { eval_cipher_seam_status(avail) as i8 } else { -2 };                     // | || [A.5] PS_S3     ||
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
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 } else if mask == 0x000F { -2 } else { -1 };                 // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 {                                                                // | || [A.5] PS_SND0   ||
        1                                                                                                            // | || [A.5] PS_SND1   ||
    } else if validity == 1 && t4 == 0 {                                                                             // | || [A.5] PS_SND2   ||
        0                                                                                                            // | || [A.5] PS_SND3   ||
    } else {                                                                                                         // | || [A.5] PS_SND4   ||
        -1                                                                                                           // | || [A.5] PS_SND5   ||
    };                                                                                                               // | || [A.5] PS_SNDE   ||
    let escalation_code: u16 = if validity > 0 && t4 == 1 {                                                          // | || [A.5] PS_E0     ||
        0                                                                                                            // | || [A.5] PS_E1     ||
    } else if t4 == 0 {                                                                                              // | || [A.5] PS_E2     ||
        DIAG_SEAL_SEAM_MODE_B.subcode                                                                                // | || [A.5] PS_E3     ||
    } else if t4 == -1 {                                                                                             // | || [A.5] PS_E4     ||
        DIAG_SEAL_SEAM_DRIFT.subcode                                                                                 // | || [A.5] PS_E5     ||
    } else {                                                                                                         // | || [A.5] PS_E6     ||
        DIAG_SEAL_SEAM_HALT.subcode                                                                                  // | || [A.5] PS_E7     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CIPHER_SEAM_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    CipherSeamProofSheet {                                                                                           // | || [A.5] PS_LIT    ||
        earned_baton, criteria_mask: mask, escalation_code, sec1_verify: sec1, sec2_validate: sec2,                  // | || [A.5] PS_L1     ||
        sec3_triad: sec3, sec4_emerge: sec4, validity, soundness, t4_verdict: t4, reserved: 0,                       // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms public Bible study works everywhere while local sealing keys stay protected.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks Mode A/B availability checks, GCD math, and dual-mode `0x80` Proof Sheet   : || [A.6] INTERMED  ||
// ||   :   synthesis cleanly inside Block 4 ahead of Block 5 Closing.                                                  : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Non-destructive Rung-5H (`0x80`) 4x4 DAR bench proving `I-SEAL-0001`    : || [A.6] ENGINE    ||
// ||   :   (Mode A `+1`) and `I-SEAL-0002` (Mode B `0:AWAIT`) both honor Commit Law without leaking local secrets.     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=ledger | verify=true | validate=true    : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ t4_tripwires=true | four_sections=true | live_assertions=true | proof_sheet=true             : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ dar_table=true | non_destructive=true | no_leak=true | audience=tri | schema_tier=standard   : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 INDEX ]---------+ || [C.0] INDEX     ||
// || | - [class] rust_closing.lib : Rung-5H (`0x80`) Mode A/B cipher seam closing port (PLAY..WITNESS).                | || [C.0] CLASS     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Flight Card & Ready : `cipher_seam_flight_card`, `is_cipher_seam_ready` & status.   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [STD]     Rail & Tryte5 Proj  : `project_cipher_seam_rail_label` & `project_cipher_seam_t5`.  | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [MIN/REQ] Module ID & Baton   : `CIPHER_SEAM_MODULE_ID` & `CIPHER_SEAM_SEALED == 1`.          | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Atomic Commit Gate  : `can_commit_cipher_seam`, `commit_cipher_seam_baton` & gate.  | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd Key  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.   | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Flight Card & Epilogue Readiness Probes | Z=0 EXEC ]--------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 20B `CipherSeamFlightCard` from `cipher_seam_proof_sheet` once (`1x`) & reports mode.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Reports `"READY:MODE_A"` (`+1`) vs `"AWAIT:MODE_B"` (`0:AWAIT`) cleanly without breaking rollups.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `cipher_seam_proof_sheet(avail)` once and packs mode discriminant, GCD & baton `0x80`.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card Constructor & Readiness Probes ([MIN/REQ]) ]-------------------------------------  | || [C.1.1] PLAY_FN ||
// || | - - [ Group C.1.1.a: `cipher_seam_flight_card`, `is_cipher_seam_ready` & `cipher_seam_status` ] - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 20-byte [`CipherSeamFlightCard`] from [`cipher_seam_proof_sheet`] in one pass.
 *
 * # Arguments
 * - `avail`: Optional override [`CipherAvailability`]; `None` probes compiled Mode A/B presence.
 *
 * # Returns
 * A 20-byte [`CipherSeamFlightCard`] carrying Mode A/B presence flags, wrapper count (`15`), GCD
 * probe, Tryte5 sentinel byte, and earned baton bit (`0x80` when valid).
 *
 * # Panics & Invariants
 * Never panics; invokes [`cipher_seam_proof_sheet`] once and respects Mode B `0:AWAIT` cleanly.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Mode A local cipher active.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B public build rests calmly.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Mode/GCD drift caught.
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Seam self-audit failure.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn cipher_seam_flight_card(avail: Option<CipherAvailability>) -> CipherSeamFlightCard {                          // | || [C.1] FN_FC     ||
    let ps = cipher_seam_proof_sheet(avail);                                                                         // | || [C.1] FC_PS     ||
    let active_mode = avail.unwrap_or_else(cipher_availability);                                                     // | || [C.1] FC_MD     ||
    let (present, mode_code) = match active_mode {                                                                   // | || [C.1] FC_MP0    ||
        CipherAvailability::ModeALocalCipher => (1u8, 1u8),                                                          // | || [C.1] FC_MP1    ||
        CipherAvailability::ModeBPublicOnly => (0u8, 2u8),                                                           // | || [C.1] FC_MP2    ||
    };                                                                                                               // | || [C.1] FC_MPE    ||
    let tryte5_code = match ps.t4_verdict {                                                                          // | || [C.1] FC_T50    ||
        1 => Tryte5Trunk::Proceed.as_u8(),                                                                           // | || [C.1] FC_T51    ||
        0 => Tryte5Trunk::Await.as_u8(),                                                                             // | || [C.1] FC_T52    ||
        -1 => Tryte5Trunk::Rollback.as_u8(),                                                                         // | || [C.1] FC_T53    ||
        _ => Tryte5Trunk::Halt.as_u8(),                                                                              // | || [C.1] FC_T54    ||
    };                                                                                                               // | || [C.1] FC_T5E    ||
    CipherSeamFlightCard {                                                                                           // | || [C.1] FC_LIT    ||
        local_cipher_present: present,                                                                               // | || [C.1] FC_L1     ||
        mode_code,                                                                                                   // | || [C.1] FC_L2     ||
        wrapper_count: CIPHER_SEAM_WRAPPER_COUNT,                                                                    // | || [C.1] FC_L3     ||
        tryte5_code,                                                                                                 // | || [C.1] FC_L4     ||
        gcd_probe: gcd_usize(31_102, 7) as u32,                                                                      // | || [C.1] FC_L5     ||
        expected_wrappers: u32::from(CIPHER_SEAM_WRAPPER_COUNT),                                                     // | || [C.1] FC_L6     ||
        macro_cpi: if ps.sec1_verify > 0 && ps.sec2_validate > 0 { 1 } else { -2 },                                  // | || [C.1] FC_L7     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_L8     ||
        t4_verdict: ps.t4_verdict,                                                                                   // | || [C.1] FC_L9     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_L10    ||
        baton_bit: if ps.earned_baton != 0 { CIPHER_SEAM_BATON_BIT } else { 0 },                                     // | || [C.1] FC_L11    ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `scripture::cipher_seam` passes all Block 4 self-audit invariants.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when [`cipher_seam_self_audit`] returns `Ok(())` in either Mode A or Mode B; `false`
 * otherwise.
 *
 * # Panics & Invariants
 * Never panics and performs zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Ready in Mode A.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Ready (public-only) in Mode B.
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit failed (`false`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_cipher_seam_ready() -> bool { cipher_seam_self_audit().is_ok() }                                         // ==| || [C.1] FN_RDY    ||
/**
 * Returns honest Mode A/B readiness label (`"READY:MODE_A"`, `"AWAIT:MODE_B"`, `"UNAVAILABLE"`).
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY:MODE_A"` when ready with local cipher compiled in, `"AWAIT:MODE_B"` when ready in public
 * Mode B, or `"UNAVAILABLE"` if [`is_cipher_seam_ready`] fails.
 *
 * # Panics & Invariants
 * Never panics and never allocates.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Reports `"READY:MODE_A"`.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Reports `"AWAIT:MODE_B"`.
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Reports `"UNAVAILABLE"`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn cipher_seam_status() -> &'static str {                                                                        // | || [C.1] FN_STS    ||
    if !is_cipher_seam_ready() { return "UNAVAILABLE"; }                                                             // | || [C.1] STS_UN    ||
    if is_local_cipher_available() { "READY:MODE_A" } else { "AWAIT:MODE_B" }                                      // ==| || [C.1] STS_OK    ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail & Tryte5 Telemetry Projectors | Z=0 PROJECT ]------------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CipherSeamFlightCard` onto CPI-SI Double-Rail labels and Track 0 Tryte5 sentinel codes.   | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero-allocation `const fn` telemetry keeps Mode A (`CLEAR:PROCEED`) & Mode B (`CLEAR:AWAIT`) crisp. | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto rails and Tryte5 sentinel bytes.            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Mode A local cipher active I-SEAL-0001; baton 0x80 released )                       | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Mode B public build rests cleanly I-SEAL-0002; baton 0x80 released )                | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Mode/GCD drift caught E-SEAL-0702 -> Closing <-- Audit )                            | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Seam self-audit halt E-SEAL-0703 locks Rung-5H closed )                             | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects [`CipherSeamFlightCard`] onto its CPI-SI Double-Rail closing label.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CipherSeamFlightCard`] from [`cipher_seam_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and fails closed to `"TRIP:HALT"` when `macro_cpi <= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Projects `"TRIP:HALT"`.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Projects `"THROW:ROLLBACK"`.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Projects `"CLEAR:AWAIT"`.
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Projects `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_cipher_seam_rail_label(card: &CipherSeamFlightCard) -> &'static str {                           // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.t4_verdict <= -2 { "TRIP:HALT" }                                                  // | || [C.2] PRL_H     ||
    else if card.t4_verdict == -1 { "THROW:ROLLBACK" }                                                               // | || [C.2] PRL_R     ||
    else if card.t4_verdict == 0 { "CLEAR:AWAIT" }                                                                   // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Extracts the Track 0 Tryte5 sentinel code (`243..=255`) recorded on `card`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CipherSeamFlightCard`] from [`cipher_seam_flight_card`].
 *
 * # Returns
 * The `u8` Tryte5 sentinel byte stored in `card.tryte5_code` (`243`, `244`, `245`, or `246`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and reads directly from the C-ABI struct field.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Mode A sentinel `246`.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Mode B sentinel `245`.
 * - `[E-SEAL-0702..0703 | Tryte5 244/243 | -1/NULL]`: Rollback `244` or Halt `243`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_cipher_seam_tryte5(card: &CipherSeamFlightCard) -> u8 { card.tryte5_code }                    // ==| || [C.2] FN_PT5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Authoritative Module Identity & Compile-Time Joint Baton | Z=0 RECORD ]-----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Seals canonical dot-separated module ID and `CIPHER_SEAM_SEALED = 1` joint baton pin.               | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) compile-time interlock checks from `scripture/mod.rs` and crate `lib.rs`.              | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Public string constant matching Block 1 `@id` + `u32` seal pin verified in Block 4 calipers.        | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module ID & Joint Seal Constant ([MIN/REQ]) ]-----------------------------------------------------  | || [C.3.1] REC_PIN ||
// || | - - [ Group C.3.1.a: `CIPHER_SEAM_MODULE_ID` & `CIPHER_SEAM_SEALED` ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `scripture::cipher_seam` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Pinned to `"omnicode.track7.validator.omnicheck.scripture.cipher_seam"` and verified non-empty
 * inside [`can_commit_cipher_seam`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty identity blocks Rung-5H commit.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CIPHER_SEAM_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.scripture.cipher_seam";               // ==| || [C.3] SEAL_ID   ||
/**
 * Compile-time joint baton certifying Rung-5H `cipher_seam` closure cleanly (`1`).
 *
 * # Value & Invariants
 * Fixed to `1` once dual-mode Mode A/B wrappers and closing ports verify cleanly; checked at
 * compile time by `scripture/mod.rs` ahead of Rung-5 crate baton aggregation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing seal (`!= 1`) halts commit gates.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CIPHER_SEAM_SEALED: u32 = 1;                                                                             // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND/AWAIT) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED             | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Baton Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_cipher_seam` & `commit_cipher_seam_baton`).          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases `0x80` on pass (`+1` Mode A) OR honest rest (`0:AWAIT` Mode B) while refusing faults.      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard returning `Ok(0x80)` when valid (`t4 >= 0`) or typed `Err(CipherSeamStatus)`. | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Releaser ([STD]) ]--------------------------------------------  | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_cipher_seam` & `commit_cipher_seam_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Rung-5H baton `0x80`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CipherSeamFlightCard`] from [`cipher_seam_flight_card`].
 *
 * # Returns
 * `true` when sealed, `macro_cpi > 0`, `t4_verdict >= 0` (both Mode A `+1` and Mode B `0:AWAIT`),
 * padding is zero, and `baton_bit == 0x80`; `false` otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and fails closed on non-zero reserved padding or negative verdict.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001..0002 | Tryte5 246/245 | +1/0]`: Returns `true` for Mode A and Mode B.
 * - `[E-SEAL-0702..0703 | Tryte5 244/243 | -1/NULL]`: Returns `false` on fault cards.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_cipher_seam(card: &CipherSeamFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    CIPHER_SEAM_SEALED == 1                                                                                          // | || [C.4] CAN_1     ||
        && !CIPHER_SEAM_MODULE_ID.is_empty()                                                                         // | || [C.4] CAN_2     ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_3     ||
        && card.t4_verdict >= 0                                                                                      // | || [C.4] CAN_4     ||
        && card.reserved == 0                                                                                        // | || [C.4] CAN_5     ||
        && card.baton_bit == CIPHER_SEAM_BATON_BIT                                                                 // ==| || [C.4] CAN_6     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_cipher_seam`] before releasing `CIPHER_SEAM_BATON_BIT` (`0x80`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CipherSeamFlightCard`] awaiting atomic baton commit.
 *
 * # Returns
 * `Ok(CIPHER_SEAM_BATON_BIT)` (`0x80`) when [`can_commit_cipher_seam`] holds (`+1` or `0:AWAIT`).
 *
 * # Errors
 * - `Err(CipherSeamStatus::Rollback)`: Returned when `t4_verdict == -1` (`E-SEAL-0702`).
 * - `Err(CipherSeamStatus::Halt)`: Returned on self-audit halt or invalid card pins (`0703`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and never emits `0x80` when `can_commit_cipher_seam` is `false`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001..0002 | Tryte5 246/245 | +1/0]`: Commits `Ok(0x80)` in Mode A and Mode B.
 * - `[E-SEAL-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `Err(Rollback)`.
 * - `[E-SEAL-0703 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `Err(Halt)`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_cipher_seam_baton(                                                                               // | || [C.4] FN_CMT0   ||
    card: &CipherSeamFlightCard,                                                                                     // | || [C.4] FN_CMT1   ||
) -> Result<u32, CipherSeamStatus> {                                                                                 // | || [C.4] FN_CMT2   ||
    if !can_commit_cipher_seam(card) {                                                                               // | || [C.4] CMT_CHK   ||
        return if card.t4_verdict == -1 {                                                                            // | || [C.4] CMT_E0    ||
            Err(CipherSeamStatus::Rollback)                                                                          // | || [C.4] CMT_E1    ||
        } else {                                                                                                     // | || [C.4] CMT_E2    ||
            Err(CipherSeamStatus::Halt)                                                                              // | || [C.4] CMT_E3    ||
        };                                                                                                           // | || [C.4] CMT_E4    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(CIPHER_SEAM_BATON_BIT)                                                                                      // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module | lifecycle=fn_exec| || [C.4] CONTRACT  ||
// || | @closing_contract+ flight_card=true | readiness_probe=true | module_id=true | t4_state=+1:PROCEED               | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_positions=4 | double_rail=true | triple_rail=true | proof_bound=true                      | || [C.4] CONTR_3   ||
// || | @closing_contract+ commit_mode=pass_on | witness_states=4 | third_key=true | no_leak=true                       | || [C.4] CONTR_4   ||
// || | @closing_contract+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms public Scripture tooling runs everywhere while local keys stay safely local.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `cipher_seam_flight_card`, `is_cipher_seam_ready`, `CIPHER_SEAM_       : || [C.5] INTERMED  ||
// ||   :   MODULE_ID`, and dual-mode `commit_cipher_seam_baton` under `class=rust_closing.lib` (`0x80`).               : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5H (`0x80`) airlock closing port honoring Commit Law (`+1` Mode A  : || [C.5] ENGINE    ||
// ||   :   and `0:AWAIT` Mode B) with O(1) `CIPHER_SEAM_SEALED == 1`, zero secret leakage & ALGO-02 V2 3rd key.        : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Mode A local cipher active (I-SEAL-0001); card commits baton 0x80.         : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Mode B public build rests honestly (I-SEAL-0002) and commits baton 0x80.   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Mode/GCD invariant drift (E-SEAL-0702) caught cleanly pre-commit.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken seam self-audit (E-SEAL-0703) locks Rung-5H baton closed.           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Kings 15:29 (open:WEB) [C40.235[+++-0]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "In the days of Pekah king of Israel came Tiglath Pileser king of Assyria, and took Ijon, and Abel          : || [C.5] 3RD_TXT   ||
// ||   :    Beth Maacah, and Janoah, and Kedesh, and Hazor, and Gilead, and Galilee, all the land of Naphtali;         : || [C.5] 3RD_TXT2  ||
// ||   :    and he carried them captive to Assyria."                                                                   : || [C.5] 3RD_TXT3  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
