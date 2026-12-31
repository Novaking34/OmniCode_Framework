// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 5F ALGO-02 Ledger Engine   | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/scripture/ledger.rs                                                      | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.scripture.ledger                                             | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 5F - Public ALGO-02 Witness Hash Chain, Combinator Roles & Ledger Cache Engine      | || [M.2] LAYER     ||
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
// || | @role          Manage ALGO-02 Witness Merkle Chains, Role Combinators, Domain Sorting & Integrity Verification  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-5F Slimmed Public Ledger Leaf)               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) deterministic chain verification, domain sort & mtime-cached default ledger queries         | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0 Entries | IDEAL=SHA-256 Chain + Groups | MAX=16B ProofSheet               | || [EXT] ENVELOPE  ||
// || | @tags          domain:ledger class:rust_metadata.lib schema_tier:standard                                       | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         below: error, crypto, canon, cube, store, ledger_toml | peer: cipher_seam | parent: mod.rs       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Re-exports 100% of `scripture::crypto` symbols so Mode A `cipher.rs` keeps exact ABI parity.  | || [M.6] INVAR 2   ||
// || |                3. Delegates TOML I/O to `ledger_toml.rs` and verifies running chain hashes with zero secrets.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 31:26                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "Take this book of the law, and put it in the side of the ark of the covenant of the LORD your God, that it : || [Z:-1] KJV_TXT  ||
// ||   :    may be there for a witness against thee."                                                                  : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Revelation 5:1                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "I saw, in the right hand of him who sat on the throne, a book written inside and outside, sealed shut with : || [Z:-1] WEB_TXT  ||
// ||   :    seven seals."                                                                                              : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C23.165[+--0-]] (Deuteronomy 31:26) | [C126.162[+----]] (Revelation 5:1) dual-witness coords  : || [Z:-1] ANCHOR   ||
// ||   : @principle     An ordered, verifiable hash chain keeps every witness pairing accountable across every track   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:9dab6c16cfdbc7c9f4c2089a:416ff6e2fed60e88bdf0a7e757aae3f915d5bf804fde67d0      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Tracks which Bible verses witness each file, keeps files grouped cleanly by track,   : || [M.8] HUMAN     ||
// ||   :     and catches any tampered link in the seal chain offline.                                                  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Slims `ledger.rs` by delegating hashing to `crypto.rs` and TOML rendering to   : || [M.8] INTERMED  ||
// ||   :     `ledger_toml.rs` while adding `ScriptureLedger::verify_chain_integrity` and preserving every public API.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-5F (`0x20`) ledger state engine pinning `E-SEAL-0511..0516`,     : || [M.8] ENGINE    ||
// ||   :     16B `LedgerProofSheet`, and 20B `LedgerFlightCard` with 100% `cipher.rs` re-export compatibility.         : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | ALGO-02 Ledger Axioms & Schema    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins & Codes | O.4 Types | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & ALGO-02 Ledger Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-5F (`0x20`) ALGO-02 Merkle chain, role combinator & cached ledger engine.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Multi-line `/*! ... */` docs pinning `E-SEAL-0511..0516`.            | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Import & Crypto API : `std` + downward leaves + 100% `pub use super::crypto::{...}` seam.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Ledger Pins & Codes : Rev 5, baton `0x20`, genesis hash & `DIAG_SEAL_LEDGER_*`.            | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Ledger Types & PODs : `LedgerEntry`, `LearnedGroup`, `ScriptureLedger`, roles & 20B/16B.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Mental model + verified `@intake_posture` (`OPENING --> BODY`).      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Rung-5F ALGO-02 ledger state, chain integrity verification & `E-SEAL-0511..0516`.         | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Slims `ledger.rs` into pure state/chain math while keeping 100% `cipher.rs` re-export stability.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` header (`<= 96` cols, zero rail pollution in `cargo doc`).    | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Ledger Overview & Rung-5F Diagnostic Codes ] - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung 5F (`0x20`) public ALGO-02 witness Merkle ledger, combinator roles & mtime-cached lookup.
 *
 * # Rung-5F Diagnostic & DAR Codes
 * - `[E-SEAL-0511 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Identical KJV and WEB witnesses.
 * - `[E-SEAL-0512 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Barred 243..255 slot in KJV/WEB.
 * - `[E-SEAL-0513 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: KJV/WEB combinator role clash.
 * - `[E-SEAL-0514 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Duplicate (KJV, WEB, 3rd) triad.
 * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Broken running SHA-256 chain.
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt     | NULL:HALT]`: Ledger self-audit or seal halt.
 *
 * # For Everyday Builders & Non-Programmers
 * Keeps a tamper-evident list of every sealed file, groups files cleanly by track, and verifies
 * that every link in the hash chain matches from genesis to head offline.
 *
 * # For Systems Programmers & Crate Architects
 * Delegates FIPS SHA-256/HMAC to `scripture::crypto` (re-exporting every symbol for Mode A
 * `cipher.rs` compatibility) and Option A TOML serialization to `scripture::ledger_toml`.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Import Firewall & `cipher.rs` Crypto Re-Export Seam | Z=0 FIREWALL ]-----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std` collections/sync/fs, downward leaves, Rung-1 `error` & re-exports `scripture::crypto`. | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves zero-diff compilation for local-only `cipher.rs` while breaking the old monolith cleanly. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named `use` + `pub use super::crypto::{...}` with zero glob imports or private constants.  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard-Library, Downward Seams & Crypto Re-Exports ([MIN/REQ]) ]--------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward Imports & Full `scripture::crypto` Compatibility Re-Exports ] - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::collections::{BTreeMap, BTreeSet};                                                                          // | || [O.2] USE_COL   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] USE_PATH  ||
use std::sync::{Arc, Mutex, OnceLock};                                                                               // | || [O.2] USE_SYNC  ||
use std::time::SystemTime;                                                                                           // | || [O.2] USE_TIME  ||
use super::canon::CANON_SEALED;                                                                                      // | || [O.2] USE_CAN   ||
use super::cipher_seam::{                                                                                            // | || [O.2] USE_CSM0  ||
    is_local_cipher_available, seal_metadata_payload, seal_metadata_payload_v2,                                      // | || [O.2] USE_CSM1  ||
};                                                                                                                   // | || [O.2] USE_CSME  ||
use super::cube::{CUBE_SEALED, ThirdKeyWitness};                                                                     // | || [O.2] USE_CUB   ||
use super::ledger_toml::{                                                                                            // | || [O.2] USE_LTM0  ||
    LEDGER_TOML_SEALED, parse_ledger_toml_entries_str, render_ledger_toml_string,                                    // | || [O.2] USE_LTM1  ||
};                                                                                                                   // | || [O.2] USE_LTME  ||
use super::store::{                                                                                                  // | || [O.2] USE_ST0   ||
    KJV_CANON_COUNT, LoadedWitness, STORE_SEALED, barred_variant_signal_for_ref,                                     // | || [O.2] USE_ST1   ||
    discover_default_ledger_path, normalize_citation_set, parse_single_citation,                                     // | || [O.2] USE_ST2   ||
    validate_distinct_witness_refs,                                                                                  // | || [O.2] USE_ST3   ||
};                                                                                                                   // | || [O.2] USE_STE   ||
use crate::error::{OmniDiagCode, Tryte5Trunk};                                                                       // | || [O.2] USE_ERR   ||
pub use super::crypto::{                                                                                             // | || [O.2] REX_C0    ||
    CRYPTO_SEALED, PUBLIC_SEAL_V2_PREFIX, SEAL_MATURITY, SEAL_PREFIX, SEAL_PREFIX_V1,                                // | || [O.2] REX_C1    ||
    SEAL_PREFIX_V2, SEAL_TOKEN_LEN, SEAL_TOKEN_LEN_V1, SEAL_TOKEN_LEN_V2, SealMode, SealVersion,                     // | || [O.2] REX_C2    ||
    SealedToken, constant_time_eq, decode_hex, detect_seal_version, encode_hex, hmac_sha256,                         // | || [O.2] REX_C3    ||
    is_valid_seal_syntax, is_valid_seal_v1_syntax, is_valid_seal_v2_syntax,                                          // | || [O.2] REX_C4    ||
    is_valid_v2_seal_syntax, sha256_bytes, sha256_hex,                                                               // | || [O.2] REX_C5    ||
};                                                                                                                 // ==| || [O.2] REX_CE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Ledger Revision, Genesis Hash & Diagnostic Pins | Z=0 PINS ]---------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x20`, 64-zero genesis chain hash & `DIAG_SEAL_LEDGER_*` (`0511..0516`).        | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures chain-integrity verification and combinator conflicts emit structured DAR codes cleanly.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` calipers (`0x20` disjoint inside `0x00FF`).                      | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI Revision, Baton Bit, Genesis Pin & Diagnostic Codes ([MIN/REQ]) ]------------------------------ | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rung-5F Constants & E-SEAL-0511..0516 Diagnostic Pins ] - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * ALGO-02 ledger engine interface ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified compile-time in Block 4 `[A.1]`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt]`: Revision mismatch fails Rung-5F commit gates closed.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const LEDGER_INTERFACE_REV: u32 = 5;                                                                           // ==| || [PIN] REV=5     ||
/**
 * Intra-folder baton bit assigned to Rung-5F `ledger` (`0x20`).
 *
 * # Value & Invariants
 * Disjoint bit `0x20u32` inside Rung-5 `SCRIPTURE_FULL_MASK` (`0x00FF`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt]`: Withheld (`0`) whenever Proof Sheet checks fail.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const LEDGER_BATON_BIT: u32 = 0x20;                                                                            // ==| || [PIN] BIT=0x20  ||
/**
 * Canonical 64-hex all-zero genesis chain hash anchoring sequence 1.
 *
 * # Value & Invariants
 * Fixed to 64 ASCII `'0'` characters; serves as `prev_chain` for the first entry (`seq = 1`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback]`: Chain verification starts from this genesis pin.
 */                                                                                                                  // | || [O.3] DOC_GEN   ||
pub const LEDGER_GENESIS_CHAIN_HASH: &str =                                                                          // | || [O.3] GEN_DEF   ||
    "0000000000000000000000000000000000000000000000000000000000000000";                                              // | || [PIN] GENESIS   ||
pub use crate::error::{                                                                                              // | || [O.3] REX_D0    ||
    DIAG_SEAL_LEDGER_BARRED_SLOT, DIAG_SEAL_LEDGER_CHAIN_DRIFT, DIAG_SEAL_LEDGER_DUP_TRIAD,                          // | || [O.3] REX_D1    ||
    DIAG_SEAL_LEDGER_HALT, DIAG_SEAL_LEDGER_ROLE_CLASH, DIAG_SEAL_LEDGER_SAME_WITNESS,                               // | || [O.3] REX_D2    ||
};                                                                                                                 // ==| || [PIN] E_0516    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Ledger Records, Combinator Roles, Cache & ABI PODs | Z=0 ONTOLOGY ]------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `LedgerEntry`, `LearnedGroup`, `ScriptureLedger`, `VerseCombinatorRole`, cache & PODs.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact public fields consumed by `cli/seal_cmd.rs`, `auditors::metadata` & `cipher.rs`.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` FlightCard (`20B`) and ProofSheet (`16B`) statically verified in Block 4 `A.1`.        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Ledger Schema Types, Cache Slot & Proof PODs ([STD]) ]--------------------------------------------- | || [O.4.1] TYPES   ||
// || | - - [ Group O.4.1.a: LedgerEntry, LearnedGroup, ScriptureLedger, Roles, Cache & 20B/16B PODs ] - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Single append-only seal record persisted inside `scripture_hash_ledger.toml`.
 *
 * # Fields
 * Stores `19` canonical ledger attributes spanning sequence/file identity (`seq`, `file_id`,
 * `file_path`, `group_tag`), dual witnesses (`kjv_ref`, `web_ref`, `kjv_coord`, `web_coord`,
 * `principle`), cryptographic chain state (`pair_hash`, `chain_hash`, `seal`), and V2 triadic
 * extensions (`seal_mode`, `third_ref`, `third_coord`, `variant_sentinel`, `seal_version`,
 * `shape_digest`, `t4_mint`).
 *
 * # Invariants
 * `chain_hash` equals `SHA256(prev_chain + "|" + pair_hash)` monotonically from genesis.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0511..0515 | Tryte5 244/0xF4 Rollback]`: Enforced on append and chain verification.
 */                                                                                                                  // | || [O.4] DOC_LE    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] LE_DRV    ||
pub struct LedgerEntry {                                                                                             // | || [O.4] LE_DEF    ||
    /**
     * 1-based monotonic sequence index.
     */                                                                                                              // | || [O.4] LE_D1     ||
    pub seq: usize,                                                                                                  // | || [O.4] LE_F1     ||
    /**
     * Canonical file ID (`omnicode.trackN...`).
     */                                                                                                              // | || [O.4] LE_D2     ||
    pub file_id: String,                                                                                             // | || [O.4] LE_F2     ||
    /**
     * Workspace-relative file path.
     */                                                                                                              // | || [O.4] LE_D3     ||
    pub file_path: String,                                                                                           // | || [O.4] LE_F3     ||
    /**
     * Architectural grouping tag (`track0.root.contract`, etc.).
     */                                                                                                              // | || [O.4] LE_D4     ||
    pub group_tag: String,                                                                                           // | || [O.4] LE_F4     ||
    /**
     * KJV Anchor (`0`) citation or chord.
     */                                                                                                              // | || [O.4] LE_D5     ||
    pub kjv_ref: String,                                                                                             // | || [O.4] LE_F5     ||
    /**
     * WEB Light (`+1`) citation or chord.
     */                                                                                                              // | || [O.4] LE_D6     ||
    pub web_ref: String,                                                                                             // | || [O.4] LE_F6     ||
    /**
     * KJV hypercube label.
     */                                                                                                              // | || [O.4] LE_D7     ||
    pub kjv_coord: String,                                                                                           // | || [O.4] LE_F7     ||
    /**
     * WEB hypercube label.
     */                                                                                                              // | || [O.4] LE_D8     ||
    pub web_coord: String,                                                                                           // | || [O.4] LE_F8     ||
    /**
     * Governing engineering principle bridging both witnesses.
     */                                                                                                              // | || [O.4] LE_D9     ||
    pub principle: String,                                                                                           // | || [O.4] LE_F9     ||
    /**
     * 64-hex `H_pair` digest.
     */                                                                                                              // | || [O.4] LE_D10    ||
    pub pair_hash: String,                                                                                           // | || [O.4] LE_F10    ||
    /**
     * 64-hex running Merkle `chain_hash` over `prev_chain`, `"|"`, and `pair_hash`.
     */                                                                                                              // | || [O.4] LE_D11    ||
    pub chain_hash: String,                                                                                          // | || [O.4] LE_F11    ||
    /**
     * Authenticated `OMNI-SEAL-V2:...` (or legacy V1) capsule token.
     */                                                                                                              // | || [O.4] LE_D12    ||
    pub seal: String,                                                                                                // | || [O.4] LE_F12    ||
    /**
     * Optional triadic seal mode (`""` legacy V1, `"open"`, `"close"`, or `"cross"`).
     */                                                                                                              // | || [O.4] LE_D13    ||
    pub seal_mode: String,                                                                                           // | || [O.4] LE_F13    ||
    /**
     * Optional resolved 3rd combined key citation on WEB (`--open`) or KJV (`--close`).
     */                                                                                                              // | || [O.4] LE_D14    ||
    pub third_ref: String,                                                                                           // | || [O.4] LE_F14    ||
    /**
     * Optional resolved 3rd combined key hypercube coordinate label.
     */                                                                                                              // | || [O.4] LE_D15    ||
    pub third_coord: String,                                                                                         // | || [O.4] LE_F15    ||
    /**
     * Optional WEB variant sentinel tryte (`243..=255`) when 3rd key hits variant band.
     */                                                                                                              // | || [O.4] LE_D16    ||
    pub variant_sentinel: Option<u8>,                                                                                // | || [O.4] LE_F16    ||
    /**
     * Seal format generation (`"V1"` or `"V2"`).
     */                                                                                                              // | || [O.4] LE_D17    ||
    pub seal_version: String,                                                                                        // | || [O.4] LE_F17    ||
    /**
     * Short 16-hex canonical file-shape commitment bound into V2 seal.
     */                                                                                                              // | || [O.4] LE_D18    ||
    pub shape_digest: String,                                                                                        // | || [O.4] LE_F18    ||
    /**
     * Evaluation verdict recorded at minting (`"+1:PROCEED"` or `"0:AWAIT"` bootstrap).
     */                                                                                                              // | || [O.4] LE_D19    ||
    pub t4_mint: String,                                                                                             // | || [O.4] LE_F19    ||
}                                                                                                                    // | || [O.4] LE_END    ||
/**
 * Learned architectural group summary aggregated across [`LedgerEntry`] rows.
 *
 * # Fields
 * - `name`: Group tag name (`track0.root.contract`, etc.).
 * - `member_count`: Number of sealed member files in this cluster.
 * - `group_chain_hash`: Cumulative SHA-256 chain across group members.
 * - `books`: Distinct Bible books anchoring this code group.
 * - `files`: Member `file_id` values belonging to this cluster.
 * - `cube_span`: Minimum/maximum hypercube index span across group witnesses.
 *
 * # Invariants
 * Recomputed deterministically by `ScriptureLedger::recompute_groups` in canonical domain order.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt]`: Verified during ledger self-audit.
 */                                                                                                                  // | || [O.4] DOC_LG    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] LG_DRV    ||
pub struct LearnedGroup {                                                                                            // | || [O.4] LG_DEF    ||
    /**
     * Group tag name.
     */                                                                                                              // | || [O.4] LG_D1     ||
    pub name: String,                                                                                                // | || [O.4] LG_F1     ||
    /**
     * Number of sealed member files in this cluster.
     */                                                                                                              // | || [O.4] LG_D2     ||
    pub member_count: usize,                                                                                         // | || [O.4] LG_F2     ||
    /**
     * Cumulative SHA-256 chain across group members.
     */                                                                                                              // | || [O.4] LG_D3     ||
    pub group_chain_hash: String,                                                                                    // | || [O.4] LG_F3     ||
    /**
     * Distinct Bible books anchoring this code group.
     */                                                                                                              // | || [O.4] LG_D4     ||
    pub books: Vec<String>,                                                                                          // | || [O.4] LG_F4     ||
    /**
     * Member `file_id` values belonging to this cluster.
     */                                                                                                              // | || [O.4] LG_D5     ||
    pub files: Vec<String>,                                                                                          // | || [O.4] LG_F5     ||
    /**
     * Minimum/maximum hypercube index span across group witnesses.
     */                                                                                                              // | || [O.4] LG_D6     ||
    pub cube_span: String,                                                                                           // | || [O.4] LG_F6     ||
}                                                                                                                    // | || [O.4] LG_END    ||
/**
 * Persistent ALGO-02 hash ledger and code-group affinity state.
 *
 * # Fields
 * - `algorithm`: Schema/algorithm revision (`"ALGO-02"`).
 * - `chain_head`: Latest chain digest (all-zero genesis when empty).
 * - `entries`: Ordered append-only [`LedgerEntry`] seal records.
 * - `groups`: Derived [`LearnedGroup`] clusters sorted deterministically by domain and name.
 *
 * # Invariants
 * `chain_head` equals the final entry's `chain_hash` (or [`LEDGER_GENESIS_CHAIN_HASH`] if empty).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0511..0515 | Tryte5 244/0xF4 Rollback]`: Checked by `verify_chain_integrity`.
 */                                                                                                                  // | || [O.4] DOC_SL    ||
#[derive(Debug, Clone, Default, PartialEq, Eq)]                                                                      // | || [O.4] SL_DRV    ||
pub struct ScriptureLedger {                                                                                         // | || [O.4] SL_DEF    ||
    /**
     * Schema/algorithm revision (`ALGO-02`).
     */                                                                                                              // | || [O.4] SL_D1     ||
    pub algorithm: String,                                                                                           // | || [O.4] SL_F1     ||
    /**
     * Latest chain digest (all-zero genesis when empty).
     */                                                                                                              // | || [O.4] SL_D2     ||
    pub chain_head: String,                                                                                          // | || [O.4] SL_F2     ||
    /**
     * Ordered append-only seal records.
     */                                                                                                              // | || [O.4] SL_D3     ||
    pub entries: Vec<LedgerEntry>,                                                                                   // | || [O.4] SL_F3     ||
    /**
     * Derived learned group clusters sorted deterministically by domain and group name.
     */                                                                                                              // | || [O.4] SL_D4     ||
    pub groups: Vec<LearnedGroup>,                                                                                   // | || [O.4] SL_F4     ||
}                                                                                                                    // | || [O.4] SL_END    ||
/**
 * Combinator partition role of a verse inside the active ALGO-02 ledger.
 *
 * # Variants
 * - `Open`: Virgin verse unused in either slot; eligible for KJV anchor or WEB link.
 * - `KjvAnchor`: Claimed as KJV Anchor (`0`); reusable with unused WEB links, barred as WEB.
 * - `WebLink`: Claimed as WEB Light (`+1`); reusable on other KJV anchors, barred as KJV.
 * - `LegacyDualRole`: Pre-`v0.2.0` legacy verse overlapping KJV and WEB roles.
 * - `BarredCrossLockSentinel`: One of the 13 barred `243..=255` WEB Cross-Lock invariants.
 *
 * # Invariants
 * Separates KJV anchors and WEB links cleanly to enforce unique `(KJV, WEB)` witness pairing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0512 | Tryte5 244/0xF4 Rollback]`: `BarredCrossLockSentinel` refused for normal slots.
 * - `[E-SEAL-0513 | Tryte5 244/0xF4 Rollback]`: Crossing KJV/WEB roles triggers role clash.
 */                                                                                                                  // | || [O.4] DOC_VR    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] VR_DRV    ||
pub enum VerseCombinatorRole {                                                                                       // | || [O.4] VR_DEF    ||
    /**
     * Virgin verse unused in either slot; eligible for KJV anchor or WEB link.
     */                                                                                                              // | || [O.4] VR_D1     ||
    Open,                                                                                                            // | || [O.4] VR_V1     ||
    /**
     * Claimed as KJV Anchor (`0`); reusable with unused WEB links, barred as WEB.
     */                                                                                                              // | || [O.4] VR_D2     ||
    KjvAnchor {                                                                                                      // | || [O.4] VR_V2     ||
        /**
         * Number of distinct WEB links already paired with this KJV anchor.
         */                                                                                                          // | || [O.4] VR_V2A    ||
        used_web_links: usize,                                                                                       // | || [O.4] VR_V2B    ||
        /**
         * Remaining canonical WEB verses available to pair with this KJV anchor.
         */                                                                                                          // | || [O.4] VR_V2C    ||
        remaining_web_links: usize,                                                                                  // | || [O.4] VR_V2D    ||
    },                                                                                                               // | || [O.4] VR_V2E    ||
    /**
     * Claimed as WEB Light (`+1`); reusable on other KJV anchors, barred as KJV.
     */                                                                                                              // | || [O.4] VR_D3     ||
    WebLink {                                                                                                        // | || [O.4] VR_V3     ||
        /**
         * Number of distinct KJV anchors already pointing to this WEB link.
         */                                                                                                          // | || [O.4] VR_V3A    ||
        linked_kjv_anchors: usize,                                                                                   // | || [O.4] VR_V3B    ||
    },                                                                                                               // | || [O.4] VR_V3E    ||
    /**
     * Pre-`v0.2.0` legacy verse overlapping KJV and WEB roles (honest `-1:OUTDATED` marker).
     */                                                                                                              // | || [O.4] VR_D4     ||
    LegacyDualRole {                                                                                                 // | || [O.4] VR_V4     ||
        /**
         * Legacy KJV anchor claim count.
         */                                                                                                          // | || [O.4] VR_V4A    ||
        kjv_uses: usize,                                                                                             // | || [O.4] VR_V4B    ||
        /**
         * Legacy WEB link claim count.
         */                                                                                                          // | || [O.4] VR_V4C    ||
        web_uses: usize,                                                                                             // | || [O.4] VR_V4D    ||
    },                                                                                                               // | || [O.4] VR_V4E    ||
    /**
     * One of the 13 barred `243..=255` WEB invariants reserved for Split 3 Cross-Lock.
     */                                                                                                              // | || [O.4] VR_D5     ||
    BarredCrossLockSentinel {                                                                                        // | || [O.4] VR_V5     ||
        /**
         * Tryte5 sentinel byte (`243..=255`).
         */                                                                                                          // | || [O.4] VR_V5A    ||
        trite: u8,                                                                                                   // | || [O.4] VR_V5B    ||
        /**
         * Track 0 ABI sentinel symbol.
         */                                                                                                          // | || [O.4] VR_V5C    ||
        symbol: &'static str,                                                                                        // | || [O.4] VR_V5D    ||
        /**
         * Quad-State T4 posture.
         */                                                                                                          // | || [O.4] VR_V5E    ||
        t4_state: &'static str,                                                                                      // | || [O.4] VR_V5F    ||
    },                                                                                                               // | || [O.4] VR_V5G    ||
}                                                                                                                    // | || [O.4] VR_END    ||
/**
 * Quad-state T4 outcome for `scripture::ledger` chain and state verification (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (1)`: Ledger chain, combinator rules, and TOML codec passed with zero drift.
 * - `Await (0)`: Empty genesis ledger standing calmly awaiting its first seal.
 * - `Rollback (-1)`: Chain drift, role clash, barred slot, or duplicate triad caught.
 * - `Halt (-2)`: Ledger self-audit invariant failed closed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte discriminant (`size = 1`, `align = 1`).
 *
 * # Invariants
 * Monotone T4 ordering (`-2 < -1 < 0 < +1`) for Proof Sheet aggregation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0511..0515 | Tryte5 244/0xF4 Rollback]`: Mapped to `Rollback`.
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt]`: Mapped to `Halt`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum LedgerStatus {                                                                                              // | || [O.4] ST_DEF    ||
    /**
     * Ledger chain, combinator rules and TOML codec passed with zero drift (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Empty genesis ledger standing calmly awaiting its first seal (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Chain drift, role clash, barred slot or duplicate triad caught (`E-SEAL-0511..0515`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Ledger self-audit invariant failed closed (`E-SEAL-0516 | NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding ALGO-02 Ledger Flight Card POD.
 *
 * # Fields
 * - `entry_count`: Total seal entries inspected in the ledger.
 * - `group_count`: Total learned group clusters derived from the ledger.
 * - `chain_verified_rows`: Count of consecutive chain-hash links verified from genesis.
 * - `macro_cpi`, `micro_si`, `t4_verdict`: Rails and combined quad-state T4 verdict.
 * - `tryte5_code`: Mapped Track 0 Tryte5 sentinel byte (`243..=255`).
 * - `baton_bit`: Earned Rung-5F baton bit (`0x20` on valid pass, `0` when blocked).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes (`4 + 4 + 4 + 4 * 1 + 4`), alignment `4`, zero padding.
 *
 * # Invariants
 * Size pinned by Block 4 `[A.1]` compile-time assert; `baton_bit == 0` on any fault.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0511..0516 | Tryte5 243/244]`: Encoded via `t4_verdict` and `tryte5_code`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct LedgerFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /**
     * Total seal entries inspected in the ledger.
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub entry_count: u32,                                                                                            // | || [POD] ENTRIES   ||
    /**
     * Total learned group clusters derived from the ledger.
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub group_count: u32,                                                                                            // | || [POD] GROUPS    ||
    /**
     * Count of consecutive chain-hash links verified cleanly from genesis.
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub chain_verified_rows: u32,                                                                                    // | || [POD] VERIFIED  ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip on self-audit failure).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail verdict (`+1/0/-1/-2` matching [`LedgerStatus`]).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Combined Quad-State T4 verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub t4_verdict: i8,                                                                                              // | || [POD] T4        ||
    /**
     * Mapped Track 0 Tryte5 sentinel byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub tryte5_code: u8,                                                                                             // | || [POD] TRYTE5    ||
    /**
     * Earned Rung-5F baton bit (`0x20` on valid pass, `0` when blocked).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding ALGO-02 Ledger Proof Sheet POD synthesized in Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned Rung-5F baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 hold).
 * - `escalation_code`: Zero when clean, else DAR subcode (`511..=516`).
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
 * - `[E-SEAL-0511..0516 | Tryte5 243/244]`: Encoded in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct LedgerProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-5F baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR subcode (`511..=516`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit and chain integrity probe verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 target ledger evaluation verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent combinator invariant verdict (`+1/0/-1/-2`).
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
// ||   : For Everyday Builders: Tracks which verses seal each file, sorts clusters cleanly, and verifies the chain.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `ScriptureLedger` state, combinator roles, mtime caching, and `verify_     : || [O.5] INTERMED  ||
// ||   :   chain_integrity` crisp while delegating crypto primitives to `crypto.rs` and TOML I/O to `ledger_toml.rs`.  : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5F (`0x20`) Merkle ledger engine locking `E-SEAL-0511..0516`,      : || [O.5] ENGINE    ||
// ||   :   100% `cipher.rs` crypto re-export ABI, and `20B`/`16B` POD proofs across Mode A and Mode B.                 : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | ALGO-02 Chain, Combinators & Cache        | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Domain Sort | [B.2] Ledger Engine | [B.3] Cache & Eval | [B.4] WHY/Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Domain Sorting    : Canonical domain ranks, sort keys & `VerseCombinatorRole` tags.| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Ledger State/Chain: `ScriptureLedger` minting, recompute, TOML & `verify_chain_*`. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Cache & Evaluator : Mtime default ledger cache + `eval_ledger_integrity_status`.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Slim state engine boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Architectural Domain Sorting & Combinator Role Labels | Z=0 SORTING ]-------------------------+ || [B.1] SORTING   ||
// || | DOC: WHAT - Maps `group_tag` & file paths into deterministic domain/sublayer ranks and formats role badges.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `[[seals]]` and `[groups.*]` clustered by permanent architectural track rather than churn.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure ASCII string matching returning deterministic tuple sort keys (`u8, u8, String, String, ...`). | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Domain Rank, Sort Key & Combinator Display Methods ([MIN/REQ]) ]----------------------------------- | || [B.1.1] SORT_FN ||
// || | - - [ Group B.1.1.a: `canonical_domain_*`, `canonical_hard_file_sort_key` & `display_tag` ] - - - - - - - - -   | || [GRP] B.1.1.a   ||
impl VerseCombinatorRole {                                                                                           // | || [B.1] IMP_VR    ||
    /**
     * Returns concise bracket tag emitted by `omnicheck seal --study` for this combinator role.
     *
     * # Arguments
     * - `self`: Reference to `VerseCombinatorRole` variant.
     *
     * # Returns
     * - Human-readable uppercase status badge (`OPEN`, `KJV_MINT ...`, `WEB_LINK ...`, etc.).
     *
     * # Panics & Invariants
     * - Never panics; deterministic formatting across all 5 combinator states.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0512 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Tags barred `CROSS_LOCK` slots.
     * - `[E-SEAL-0513 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Tags `LEGACY_OVERLAP` drift.
     */                                                                                                              // | || [B.1] DOC_TAG   ||
    #[must_use]                                                                                                      // | || [B.1] MU_TAG    ||
    pub fn display_tag(&self) -> String {                                                                            // | || [B.1] FN_TAG    ||
        match self {                                                                                                 // | || [B.1] TAG_MT    ||
            Self::Open => "OPEN".to_string(),                                                                        // | || [B.1] TAG_OP    ||
            Self::KjvAnchor { used_web_links, remaining_web_links } => {                                             // | || [B.1] TAG_KA    ||
                format!("KJV_MINT links={used_web_links} rem={remaining_web_links}")                                 // | || [B.1] TAG_KAF   ||
            }                                                                                                        // | || [B.1] TAG_KAE   ||
            Self::WebLink { linked_kjv_anchors } => {                                                                // | || [B.1] TAG_WL0   ||
                format!("WEB_LINK anchors={linked_kjv_anchors}")                                                     // | || [B.1] TAG_WL1   ||
            }                                                                                                        // | || [B.1] TAG_WLE   ||
            Self::LegacyDualRole { kjv_uses, web_uses } => {                                                         // | || [B.1] TAG_LD    ||
                format!("LEGACY_OVERLAP kjv={kjv_uses} web={web_uses}")                                              // | || [B.1] TAG_LDF   ||
            }                                                                                                        // | || [B.1] TAG_LDE   ||
            Self::BarredCrossLockSentinel { trite, symbol, .. } => {                                                 // | || [B.1] TAG_BC    ||
                format!("CROSS_LOCK 0x{trite:02X}:{symbol}")                                                         // | || [B.1] TAG_BCF   ||
            }                                                                                                        // | || [B.1] TAG_BCE   ||
        }                                                                                                            // | || [B.1] TAG_MTE   ||
    }                                                                                                                // | || [B.1] FN_TAGE   ||
}                                                                                                                    // | || [B.1] IMP_VRE   ||
/**
 * Maps a `group_tag` to `(canonical_domain_rank, domain_banner_label)` for static ledger order.
 *
 * # Arguments
 * - `group_tag`: Hierarchical group identifier (for example `"track7.validator.omnicheck"`).
 *
 * # Returns
 * - `(u8, String)` pairing deterministic domain rank (`0`, `1`, `10..19`, `99`) and banner title.
 *
 * # Panics & Invariants
 * - Never panics; pure ASCII lowercase prefix match with `99` fallback for auxiliary tags.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Domain ordering verified in Block 4.
 */                                                                                                                  // | || [B.1] DOC_DOM   ||
#[must_use]                                                                                                          // | || [B.1] MU_DOM    ||
pub fn canonical_domain_rank_and_label(group_tag: &str) -> (u8, String) {                                            // | || [B.1] FN_DOM    ||
    let lower = group_tag.to_ascii_lowercase();                                                                      // | || [B.1] DOM_LW    ||
    if lower.starts_with("root.") || lower.starts_with("workspace.") {                                               // | || [B.1] DOM_00    ||
        return (0, "DOMAIN 00 - REPOSITORY WORKSPACE ROOT".to_string());                                             // | || [B.1] DOM_00R   ||
    }                                                                                                                // | || [B.1] DOM_00E   ||
    if lower.starts_with("omnicode.docs.") || lower.starts_with("docs.") {                                           // | || [B.1] DOM_01    ||
        return (1, "DOMAIN 01 - LANGUAGE & FORMATTING DOCS".to_string());                                            // | || [B.1] DOM_01R   ||
    }                                                                                                                // | || [B.1] DOM_01E   ||
    if let Some(after) = lower.strip_prefix("track")                                                                 // | || [B.1] DOM_TK0   ||
        && let Some(first) = after.chars().next()                                                                    // | || [B.1] DOM_TK1   ||
        && let Some(n) = first.to_digit(10)                                                                          // | || [B.1] DOM_TK2   ||
        && (after.len() == 1 || after.as_bytes().get(1) == Some(&b'.'))                                              // | || [B.1] DOM_TK3   ||
    {                                                                                                                // | || [B.1] DOM_TKB   ||
        let rank = 10u8.saturating_add(n as u8);                                                                     // | || [B.1] DOM_RNK   ||
        let label = match n {                                                                                        // | || [B.1] DOM_LBL   ||
            0 => "DOMAIN 10 - TRACK 0 SILICON BEDROCK".to_string(),                                                  // | || [B.1] DOM_L0    ||
            7 => "DOMAIN 17 - TRACK 7 VALIDATOR & TOOLCHAIN".to_string(),                                            // | || [B.1] DOM_L7    ||
            _ => format!("DOMAIN {rank:02} - TRACK {n} ARCHITECTURE"),                                               // | || [B.1] DOM_LN    ||
        };                                                                                                           // | || [B.1] DOM_LBE   ||
        return (rank, label);                                                                                        // | || [B.1] DOM_TKR   ||
    }                                                                                                                // | || [B.1] DOM_TKE   ||
    (99, "DOMAIN 99 - AUXILIARY ARTIFACTS".to_string())                                                            // ==| || [B.1] DOM_AUX   ||
}                                                                                                                    // | || [B.1] FN_DOME   ||
/**
 * Returns the canonical domain section title for `group_tag`.
 *
 * # Arguments
 * - `group_tag`: Hierarchical group identifier from Block 1 metadata or ledger rows.
 *
 * # Returns
 * - Owned uppercase domain banner title matching `canonical_domain_rank_and_label(group_tag).1`.
 *
 * # Panics & Invariants
 * - Never panics; delegates directly to `canonical_domain_rank_and_label`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Anchors deterministic TOML banners.
 */                                                                                                                  // | || [B.1] DOC_DL    ||
#[must_use]                                                                                                          // | || [B.1] MU_DL     ||
pub fn canonical_domain_label(group_tag: &str) -> String {                                                           // | || [B.1] FN_DL     ||
    canonical_domain_rank_and_label(group_tag).1                                                                     // | || [B.1] DL_RET    ||
}                                                                                                                    // | || [B.1] FN_DLE    ||
/**
 * Assigns an intra-domain sublayer sort rank (`1..=90`) from `(group_tag, file_path)`.
 *
 * # Arguments
 * - `group_tag`: Hierarchical artifact group tag.
 * - `file_path`: Repository-relative file path.
 *
 * # Returns
 * - Deterministic `u8` sublayer rank ordering manifests, specs, bedrock, validator, and tests.
 *
 * # Panics & Invariants
 * - Never panics; pure ASCII substring classification with `90` fallback.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Pins canonical `[[seals]]` order.
 */                                                                                                                  // | || [B.1] DOC_SUB   ||
fn canonical_sublayer_rank(group_tag: &str, file_path: &str) -> u8 {                                                 // | || [B.1] FN_SUB    ||
    let g = group_tag.to_ascii_lowercase();                                                                          // | || [B.1] SUB_G     ||
    let p = file_path.to_ascii_lowercase();                                                                          // | || [B.1] SUB_P     ||
    if g.starts_with("root.manifest.") || p == "cargo.toml" { 1 }                                                    // | || [B.1] SUB_01    ||
    else if g.starts_with("workspace.cargo.") || p.ends_with(".cargo/config.toml") { 2 }                             // | || [B.1] SUB_02    ||
    else if g.contains(".root.spec") || p.ends_with("track.adoc") { 5 }                                              // | || [B.1] SUB_05    ||
    else if g.contains(".root.contract")                                                                             // | || [B.1] SUB_06A   ||
        || p.ends_with("track.toml")                                                                                 // | || [B.1] SUB_06B   ||
        || p.ends_with("track.frame")                                                                                // | || [B.1] SUB_06C   ||
    {                                                                                                                // | || [B.1] SUB_06D   ||
        6                                                                                                            // | || [B.1] SUB_06E   ||
    }                                                                                                                // | || [B.1] SUB_06F   ||
    else if g.contains(".root.build_") { 7 }                                                                         // | || [B.1] SUB_07    ||
    else if g.starts_with("omnicode.docs.") || g.contains(".docs.") { 10 }                                           // | || [B.1] SUB_10    ||
    else if g.contains(".data.abi") { 20 }                                                                           // | || [B.1] SUB_20    ||
    else if g.contains(".data.profiles") || g.contains(".data.") { 25 }                                              // | || [B.1] SUB_25    ||
    else if g.contains(".bedrock.headers") { 30 }                                                                    // | || [B.1] SUB_30    ||
    else if g.contains(".bedrock.rust") { 32 }                                                                       // | || [B.1] SUB_32    ||
    else if g.contains(".bedrock.") { 34 }                                                                           // | || [B.1] SUB_34    ||
    else if g.contains(".validator.rules") { 40 }                                                                    // | || [B.1] SUB_40    ||
    else if g.contains(".validator.templates") { 45 }                                                                // | || [B.1] SUB_45    ||
    else if g.contains(".validator.ledger") { 48 }                                                                   // | || [B.1] SUB_48    ||
    else if g.contains(".omnicheck.") || g.contains(".validator.omnicheck") { 50 }                                   // | || [B.1] SUB_50    ||
    else if g.contains(".infra.") { 60 }                                                                             // | || [B.1] SUB_60    ||
    else if g.contains(".tests.common") { 70 }                                                                       // | || [B.1] SUB_70    ||
    else if g.contains(".tests.unit") { 71 }                                                                         // | || [B.1] SUB_71    ||
    else if g.contains(".tests.functional") { 72 }                                                                   // | || [B.1] SUB_72    ||
    else if g.contains(".tests.integrated") { 73 }                                                                   // | || [B.1] SUB_73    ||
    else if g.contains(".tests.system") { 74 }                                                                       // | || [B.1] SUB_74    ||
    else if g.contains(".tests.") { 75 }                                                                             // | || [B.1] SUB_75    ||
    else if g.contains(".verify.") { 80 }                                                                            // | || [B.1] SUB_80    ||
    else { 90 }                                                                                                      // | || [B.1] SUB_90    ||
}                                                                                                                    // | || [B.1] FN_SUBE   ||
/**
 * Deterministic architectural sort key `(domain, sublayer, group, path, file_id)`.
 *
 * # Arguments
 * - `group_tag`: Hierarchical artifact group identifier.
 * - `file_id`: Unique dot-separated `@doc-id` / `@file-id` token.
 * - `file_path`: Repository-relative path string.
 *
 * # Returns
 * - 5-tuple sort key locking stable `[[seals]]` sequence order across remints.
 *
 * # Panics & Invariants
 * - Never panics; total strict ordering over `(domain_rank, sublayer_rank, group, path, id)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Prevents chain reorder drift.
 */                                                                                                                  // | || [B.1] DOC_SK    ||
#[must_use]                                                                                                          // | || [B.1] MU_SK     ||
pub fn canonical_hard_file_sort_key(                                                                                 // | || [B.1] FN_SK     ||
    group_tag: &str,                                                                                                 // | || [B.1] SK_A1     ||
    file_id: &str,                                                                                                   // | || [B.1] SK_A2     ||
    file_path: &str,                                                                                                 // | || [B.1] SK_A3     ||
) -> (u8, u8, String, String, String) {                                                                              // | || [B.1] SK_RET    ||
    let (domain_rank, _) = canonical_domain_rank_and_label(group_tag);                                               // | || [B.1] SK_DR     ||
    let sublayer_rank = canonical_sublayer_rank(group_tag, file_path);                                               // | || [B.1] SK_SR     ||
    (domain_rank, sublayer_rank, group_tag.to_string(), file_path.to_string(), file_id.to_string())                // ==| || [B.1] SK_TUP    ||
}                                                                                                                    // | || [B.1] FN_SKE    ||
/**
 * Extracts the macro cube high index from a formatted coordinate label (`"C<high>.<low>[...]"`).
 *
 * # Arguments
 * - `label`: Formatted 5D cube coordinate string stored on a `LedgerEntry`.
 *
 * # Returns
 * - `Some(high)` when `label` begins with `C<digits>.`, else `None`.
 *
 * # Panics & Invariants
 * - Never panics; pure zero-heap prefix slice parse.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Feeds `LearnedGroup::cube_span`.
 */                                                                                                                  // | || [B.1] DOC_PCI   ||
fn parse_cube_index(label: &str) -> Option<usize> {                                                                  // | || [B.1] FN_PCI    ||
    let rest = label.strip_prefix('C')?;                                                                             // | || [B.1] PCI_1     ||
    let (high_s, _) = rest.split_once('.')?;                                                                         // | || [B.1] PCI_2     ||
    high_s.parse().ok()                                                                                              // | || [B.1] PCI_3     ||
}                                                                                                                    // | || [B.1] FN_PCIE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> ScriptureLedger Merkle Engine, Combinators & Integrity Verification | Z=0 LEDGER ]----------+ || [B.2] ENGINE    ||
// || | DOC: WHAT - Implements `ScriptureLedger` lookup, combinator rules, minting, chain recompute & verification.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces 3-regime ALGO-02 witness exclusivity and detects any offline chain tampering cleanly.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Delegates TOML parse/render to `ledger_toml.rs` and SHA-256 to `crypto.rs` (`E-SEAL-0511..0515`).   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `ScriptureLedger` State Methods & Offline Chain Integrity Verifier ([MIN/REQ]) ]------------------  | || [B.2.1] METHODS ||
// || | - - [ Group B.2.1.a: Combinator Classification, V1/V2 Minting, Recompute & `verify_chain_integrity` ] - - - -   | || [GRP] B.2.1.a   ||
impl ScriptureLedger {                                                                                               // | || [B.2] IMP_SL    ||
    /**
     * Creates an empty ledger initialized with the 64-zero genesis `chain_head`.
     *
     * # Arguments
     * - None.
     *
     * # Returns
     * - Fresh `ScriptureLedger` with `algorithm == "ALGO-02"`, genesis hash, and zero entries.
     *
     * # Panics & Invariants
     * - Never panics; passes `verify_chain_integrity()` with `Ok(0)`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Anchors genesis chain head.
     */                                                                                                              // | || [B.2] DOC_EMP   ||
    #[must_use]                                                                                                      // | || [B.2] MU_EMP    ||
    pub fn empty() -> Self {                                                                                         // | || [B.2] FN_EMP    ||
        Self {                                                                                                       // | || [B.2] EMP_0     ||
            algorithm: "ALGO-02".to_string(),                                                                        // | || [B.2] EMP_1     ||
            chain_head: LEDGER_GENESIS_CHAIN_HASH.to_string(),                                                       // | || [B.2] EMP_2     ||
            entries: Vec::new(),                                                                                     // | || [B.2] EMP_3     ||
            groups: Vec::new(),                                                                                      // | || [B.2] EMP_4     ||
        }                                                                                                            // | || [B.2] EMP_E     ||
    }                                                                                                                // | || [B.2] FN_EMPE   ||
    /**
     * Resolves known `group_tag` for `file_id` from ledger entries, if present.
     *
     * # Arguments
     * - `self`: Reference to loaded `ScriptureLedger`.
     * - `file_id`: Target artifact `@doc-id` / `@file-id` string.
     *
     * # Returns
     * - `Some(&str)` borrowing the entry's `group_tag` on exact `file_id` match, else `None`.
     *
     * # Panics & Invariants
     * - Never panics; pure read-only linear scan over `self.entries`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Feeds group affinity lookups.
     */                                                                                                              // | || [B.2] DOC_GFF   ||
    #[must_use]                                                                                                      // | || [B.2] MU_GFF    ||
    pub fn group_for_file_id(&self, file_id: &str) -> Option<&str> {                                                 // | || [B.2] FN_GFF    ||
        self.entries.iter().find(|e| e.file_id == file_id).map(|e| e.group_tag.as_str())                             // | || [B.2] GFF_RET   ||
    }                                                                                                                // | || [B.2] FN_GFFE   ||
    /**
     * Classifies `reference` into its exact ALGO-02 combinator role across this ledger.
     *
     * # Arguments
     * - `self`: Reference to loaded `ScriptureLedger`.
     * - `reference`: Single or `+`-joined Scripture citation string (`"Book C:V"`).
     *
     * # Returns
     * - `VerseCombinatorRole` (`BarredCrossLockSentinel`, `Open`, `KjvAnchor`, `WebLink`, or
     *   `LegacyDualRole`).
     *
     * # Panics & Invariants
     * - Never panics; checks barred 243..=255 sentinels first and normalizes citation chords.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0512 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Flags barred sentinel refs.
     * - `[E-SEAL-0513 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Flags legacy role overlap.
     */                                                                                                              // | || [B.2] DOC_CLS   ||
    #[must_use]                                                                                                      // | || [B.2] MU_CLS    ||
    pub fn classify_verse_role(&self, reference: &str) -> VerseCombinatorRole {                                      // | || [B.2] FN_CLS    ||
        if let Some(sig) = barred_variant_signal_for_ref(reference) {                                                // | || [B.2] CLS_BAR   ||
            return VerseCombinatorRole::BarredCrossLockSentinel {                                                    // | || [B.2] CLS_BR0   ||
                trite: sig.trite, symbol: sig.symbol, t4_state: sig.t4_state,                                        // | || [B.2] CLS_BR1   ||
            };                                                                                                       // | || [B.2] CLS_BR2   ||
        }                                                                                                            // | || [B.2] CLS_BARE  ||
        let target = normalize_citation_set(reference);                                                              // | || [B.2] CLS_TGT   ||
        if target.is_empty() { return VerseCombinatorRole::Open; }                                                   // | || [B.2] CLS_EMP   ||
        let mut kjv_uses = 0usize;                                                                                   // | || [B.2] CLS_KU    ||
        let mut web_uses = 0usize;                                                                                   // | || [B.2] CLS_WU    ||
        let mut used_web_links: BTreeSet<String> = BTreeSet::new();                                                  // | || [B.2] CLS_UWL   ||
        let mut linked_kjv_anchors: BTreeSet<String> = BTreeSet::new();                                              // | || [B.2] CLS_LKA   ||
        let mut kjv_pool: BTreeSet<String> = BTreeSet::new();                                                        // | || [B.2] CLS_KP    ||
        for e in &self.entries {                                                                                     // | || [B.2] CLS_LP    ||
            let ek = normalize_citation_set(&e.kjv_ref);                                                             // | || [B.2] CLS_EK    ||
            let ew = normalize_citation_set(&e.web_ref);                                                             // | || [B.2] CLS_EW    ||
            for k in &ek { kjv_pool.insert(k.clone()); }                                                             // | || [B.2] CLS_KPI   ||
            if !ek.is_disjoint(&target) {                                                                            // | || [B.2] CLS_KI    ||
                kjv_uses += 1;                                                                                       // | || [B.2] CLS_KINC  ||
                used_web_links.insert(e.web_ref.to_ascii_lowercase());                                               // | || [B.2] CLS_KW    ||
            }                                                                                                        // | || [B.2] CLS_KIE   ||
            if !ew.is_disjoint(&target) {                                                                            // | || [B.2] CLS_WI    ||
                web_uses += 1;                                                                                       // | || [B.2] CLS_WINC  ||
                linked_kjv_anchors.insert(e.kjv_ref.to_ascii_lowercase());                                           // | || [B.2] CLS_WK    ||
            }                                                                                                        // | || [B.2] CLS_WIE   ||
        }                                                                                                            // | || [B.2] CLS_LPE   ||
        match (kjv_uses, web_uses) {                                                                                 // | || [B.2] CLS_MT    ||
            (0, 0) => VerseCombinatorRole::Open,                                                                     // | || [B.2] CLS_M0    ||
            (k, 0) if k > 0 => {                                                                                     // | || [B.2] CLS_MK    ||
                let eligible_web_total = KJV_CANON_COUNT.saturating_sub(kjv_pool.len());                             // | || [B.2] CLS_ET    ||
                let rem = eligible_web_total.saturating_sub(used_web_links.len());                                   // | || [B.2] CLS_RM    ||
                VerseCombinatorRole::KjvAnchor {                                                                     // | || [B.2] CLS_KA0   ||
                    used_web_links: used_web_links.len(), remaining_web_links: rem,                                  // | || [B.2] CLS_KA1   ||
                }                                                                                                    // | || [B.2] CLS_KA2   ||
            }                                                                                                        // | || [B.2] CLS_MKE   ||
            (0, w) if w > 0 => VerseCombinatorRole::WebLink {                                                        // | || [B.2] CLS_MW    ||
                linked_kjv_anchors: linked_kjv_anchors.len(),                                                        // | || [B.2] CLS_MW1   ||
            },                                                                                                       // | || [B.2] CLS_MWE   ||
            (k, w) => VerseCombinatorRole::LegacyDualRole { kjv_uses: k, web_uses: w },                              // | || [B.2] CLS_ML    ||
        }                                                                                                            // | || [B.2] CLS_MTE   ||
    }                                                                                                                // | || [B.2] FN_CLSE   ||
    /**
     * Surfaces honest pre-`v0.2.0` legacy ALGO-02 combinator gaps for an existing ledger entry.
     *
     * # Arguments
     * - `self`: Reference to loaded `ScriptureLedger`.
     * - `file_id` / `kjv_ref` / `web_ref`: Target artifact identity and witness pair.
     * - `mode` / `third_ref`: Optional V2 seal mode and Block 5 3rd-key reference.
     *
     * # Returns
     * - `Vec<String>` of human-readable legacy advisory notes (empty when cleanly v0.2.0-aligned).
     *
     * # Panics & Invariants
     * - Never panics; strictly read-only inspection skipping self-matches on `file_id`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0512 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Surfaces pre-v0.2.0 barred hit.
     * - `[E-SEAL-0513 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Surfaces legacy role overlap.
     */                                                                                                              // | || [B.2] DOC_GAP   ||
    #[must_use]                                                                                                      // | || [B.2] MU_GAP    ||
    pub fn legacy_combinator_gaps_for(                                                                               // | || [B.2] FN_GAP    ||
        &self,                                                                                                       // | || [B.2] GAP_A0    ||
        file_id: &str,                                                                                               // | || [B.2] GAP_A1    ||
        kjv_ref: &str,                                                                                               // | || [B.2] GAP_A2    ||
        web_ref: &str,                                                                                               // | || [B.2] GAP_A3    ||
        mode: Option<SealMode>,                                                                                      // | || [B.2] GAP_A4    ||
        third_ref: Option<&str>,                                                                                     // | || [B.2] GAP_A5    ||
    ) -> Vec<String> {                                                                                               // | || [B.2] GAP_SIG   ||
        let mut out = Vec::new();                                                                                    // | || [B.2] GAP_OUT   ||
        if mode == Some(SealMode::Open)                                                                              // | || [B.2] GAP_M0    ||
            && let Some(tref) = third_ref                                                                            // | || [B.2] GAP_M1    ||
            && let Some(sig) = barred_variant_signal_for_ref(tref)                                                   // | || [B.2] GAP_M2    ||
        {                                                                                                            // | || [B.2] GAP_MB    ||
            out.push(format!(                                                                                        // | || [B.2] GAP_P0    ||
                concat!(                                                                                             // | || [B.2] GAP_P1    ||
                    "legacy:algo02-unbarred-variant (open seal landed on barred 243..255 sentinel ",                 // | || [B.2] GAP_P2    ||
                    "0x{:02X} {} '{}' pre-v0.2.0; remint on v0.2.0 pass)",                                           // | || [B.2] GAP_P3    ||
                ),                                                                                                   // | || [B.2] GAP_P4    ||
                sig.trite, sig.symbol, sig.reference,                                                                // | || [B.2] GAP_P5    ||
            ));                                                                                                      // | || [B.2] GAP_P6    ||
        }                                                                                                            // | || [B.2] GAP_ME    ||
        let kjv_set = normalize_citation_set(kjv_ref);                                                               // | || [B.2] GAP_KS    ||
        let web_set = normalize_citation_set(web_ref);                                                               // | || [B.2] GAP_WS    ||
        let mut overlap_partner: Option<(String, &'static str)> = None;                                              // | || [B.2] GAP_OP    ||
        for e in &self.entries {                                                                                     // | || [B.2] GAP_LP    ||
            if e.file_id == file_id { continue; }                                                                    // | || [B.2] GAP_SKP   ||
            let ex_kjv = normalize_citation_set(&e.kjv_ref);                                                         // | || [B.2] GAP_EK    ||
            let ex_web = normalize_citation_set(&e.web_ref);                                                         // | || [B.2] GAP_EW    ||
            if !ex_kjv.is_disjoint(&web_set) {                                                                       // | || [B.2] GAP_C1    ||
                overlap_partner = Some((e.file_id.clone(), "WEB link overlaps KJV mint"));                           // | || [B.2] GAP_C1S   ||
                break;                                                                                               // | || [B.2] GAP_C1B   ||
            }                                                                                                        // | || [B.2] GAP_C1E   ||
            if !ex_web.is_disjoint(&kjv_set) {                                                                       // | || [B.2] GAP_C2    ||
                overlap_partner = Some((e.file_id.clone(), "KJV anchor overlaps WEB link"));                         // | || [B.2] GAP_C2S   ||
                break;                                                                                               // | || [B.2] GAP_C2B   ||
            }                                                                                                        // | || [B.2] GAP_C2E   ||
        }                                                                                                            // | || [B.2] GAP_LPE   ||
        if let Some((other_id, desc)) = overlap_partner {                                                            // | || [B.2] GAP_OV    ||
            out.push(format!(                                                                                        // | || [B.2] GAP_O0    ||
                concat!(                                                                                             // | || [B.2] GAP_O1    ||
                    "legacy:algo02-role-overlap ({} with '{}' in v0.1.3 ledger; ",                                   // | || [B.2] GAP_O2    ||
                    "re-pair on v0.2.0 pass)",                                                                       // | || [B.2] GAP_O3    ||
                ),                                                                                                   // | || [B.2] GAP_O4    ||
                desc,                                                                                                // | || [B.2] GAP_O4A   ||
                other_id,                                                                                            // | || [B.2] GAP_O4B   ||
            ));                                                                                                      // | || [B.2] GAP_O5    ||
        }                                                                                                            // | || [B.2] GAP_OVE   ||
        out                                                                                                          // | || [B.2] GAP_RET   ||
    }                                                                                                                // | || [B.2] FN_GAPE   ||
    /**
     * Appends or updates a legacy V1 seal record while blocking duplicate `(kjv, web)` pairs.
     *
     * # Arguments
     * - `self`: Mutable `ScriptureLedger` instance.
     * - `file_id` / `file_path` / `group_tag`: Target artifact identity and architectural group.
     * - `kjv` / `web`: Loaded KJV Anchor and WEB Light witnesses.
     * - `principle`: Single-line Scripture principle binding the artifact.
     *
     * # Returns
     * - `Ok(LedgerEntry)` of the newly sequenced and chain-hashed ledger entry, or `Err(String)`.
     *
     * # Errors
     * - Local cipher absent in Mode B (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
     * - Same-verse witnesses (`[E-SEAL-0511 | Tryte5 244/0xF4 Rollback]`).
     * - Duplicate `(kjv, web)` pair (`[E-SEAL-0514 | Tryte5 244/0xF4 Rollback]`).
     *
     * # Panics & Invariants
     * - Never panics; delegates directly to `mint_or_update_triadic`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0511 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Identical KJV/WEB witness.
     * - `[E-SEAL-0514 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Duplicate pair claimed.
     */                                                                                                              // | || [B.2] DOC_M1    ||
    pub fn mint_or_update(                                                                                           // | || [B.2] FN_M1     ||
        &mut self,                                                                                                   // | || [B.2] M1_A0     ||
        file_id: &str,                                                                                               // | || [B.2] M1_A1     ||
        file_path: &str,                                                                                             // | || [B.2] M1_A2     ||
        group_tag: &str,                                                                                             // | || [B.2] M1_A3     ||
        kjv: &LoadedWitness,                                                                                         // | || [B.2] M1_A4     ||
        web: &LoadedWitness,                                                                                         // | || [B.2] M1_A5     ||
        principle: &str,                                                                                             // | || [B.2] M1_A6     ||
    ) -> Result<LedgerEntry, String> {                                                                               // | || [B.2] M1_SIG    ||
        self.mint_or_update_triadic(file_id, file_path, group_tag, kjv, web, principle, None, None)                  // | || [B.2] M1_CALL   ||
    }                                                                                                                // | || [B.2] FN_M1E    ||
    /**
     * Appends or updates a triadic V1 compatibility record with optional mode & 3rd witness.
     *
     * # Arguments
     * - `self`: Mutable `ScriptureLedger` instance.
     * - `file_id` / `file_path` / `group_tag`: Target artifact identity and architectural group.
     * - `kjv` / `web`: Loaded KJV Anchor and WEB Light witnesses.
     * - `principle`: Single-line Scripture principle binding the artifact.
     * - `mode` / `third`: Optional seal mode and 3rd witness metadata.
     *
     * # Returns
     * - `Ok(LedgerEntry)` sequenced and hashed via `recompute_chains_and_groups`, or `Err(String)`.
     *
     * # Errors
     * - Mode B public build (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
     * - Identical witnesses (`[E-SEAL-0511 | Tryte5 244/0xF4 Rollback]`).
     * - Duplicate `(kjv, web)` claim (`[E-SEAL-0514 | Tryte5 244/0xF4 Rollback]`).
     *
     * # Panics & Invariants
     * - Never panics; preserves deterministic sort and chain head on every update.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0511 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Identical KJV/WEB witness.
     * - `[E-SEAL-0514 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Duplicate witness pair.
     */                                                                                                              // | || [B.2] DOC_MT    ||
    #[allow(clippy::too_many_arguments)]                                                                             // | || [B.2] MT_ALW    ||
    pub fn mint_or_update_triadic(                                                                                   // | || [B.2] FN_MT     ||
        &mut self,                                                                                                   // | || [B.2] MT_A0     ||
        file_id: &str,                                                                                               // | || [B.2] MT_A1     ||
        file_path: &str,                                                                                             // | || [B.2] MT_A2     ||
        group_tag: &str,                                                                                             // | || [B.2] MT_A3     ||
        kjv: &LoadedWitness,                                                                                         // | || [B.2] MT_A4     ||
        web: &LoadedWitness,                                                                                         // | || [B.2] MT_A5     ||
        principle: &str,                                                                                             // | || [B.2] MT_A6     ||
        mode: Option<SealMode>,                                                                                      // | || [B.2] MT_A7     ||
        third: Option<&ThirdKeyWitness>,                                                                             // | || [B.2] MT_A8     ||
    ) -> Result<LedgerEntry, String> {                                                                               // | || [B.2] MT_SIG    ||
        if !is_local_cipher_available() {                                                                            // | || [B.2] MT_MB     ||
            return Err(concat!(                                                                                      // | || [B.2] MT_MBE0   ||
                "ALGO-02 local cipher unavailable in Mode B public build; ",                                         // | || [B.2] MT_MBE1   ||
                "defer minting to PC",                                                                               // | || [B.2] MT_MBE2   ||
            ).to_string());                                                                                          // | || [B.2] MT_MBE3   ||
        }                                                                                                            // | || [B.2] MT_MBE    ||
        validate_distinct_witness_refs(&kjv.reference, &web.reference)?;                                             // | || [B.2] MT_VD     ||
        for existing in &self.entries {                                                                              // | || [B.2] MT_LP     ||
            if existing.kjv_ref == kjv.reference                                                                     // | || [B.2] MT_DUP0   ||
                && existing.web_ref == web.reference                                                                 // | || [B.2] MT_DUP1   ||
                && existing.file_id != file_id                                                                       // | || [B.2] MT_DUP2   ||
            {                                                                                                        // | || [B.2] MT_DUPB   ||
                return Err(format!(                                                                                  // | || [B.2] MT_DUPE0  ||
                    "Duplicate (KJV={}, WEB={}) pair already claimed by '{}'",                                       // | || [B.2] MT_DUPE1  ||
                    kjv.reference, web.reference, existing.file_id,                                                  // | || [B.2] MT_DUPE2  ||
                ));                                                                                                  // | || [B.2] MT_DUPE3  ||
            }                                                                                                        // | || [B.2] MT_DUPE   ||
        }                                                                                                            // | || [B.2] MT_LPE    ||
        let sealed = seal_metadata_payload(kjv, web, file_id, group_tag, principle);                                 // | || [B.2] MT_SL     ||
        let new_entry = LedgerEntry {                                                                                // | || [B.2] MT_NE0    ||
            seq: 0, file_id: file_id.to_string(), file_path: file_path.to_string(),                                  // | || [B.2] MT_NE1    ||
            group_tag: group_tag.to_string(), kjv_ref: kjv.reference.clone(),                                        // | || [B.2] MT_NE2    ||
            web_ref: web.reference.clone(),                                                                          // | || [B.2] MT_NE3A   ||
            kjv_coord: sealed.kjv_coord,                                                                             // | || [B.2] MT_NE3B   ||
            web_coord: sealed.web_coord,                                                                             // | || [B.2] MT_NE3C   ||
            principle: principle.to_string(),                                                                        // | || [B.2] MT_NE4A   ||
            pair_hash: sealed.pair_hash,                                                                             // | || [B.2] MT_NE4B   ||
            chain_hash: String::new(),                                                                               // | || [B.2] MT_NE4C   ||
            seal: sealed.token,                                                                                      // | || [B.2] MT_NE5    ||
            seal_mode: mode.map_or_else(String::new, |m| m.as_str().to_string()),                                    // | || [B.2] MT_NE6    ||
            third_ref: third.map_or_else(String::new, |t| t.reference.clone()),                                      // | || [B.2] MT_NE7    ||
            third_coord: third.map_or_else(String::new, |t| t.coord.label.clone()),                                  // | || [B.2] MT_NE8    ||
            variant_sentinel: third.and_then(|t| t.variant_sentinel),                                                // | || [B.2] MT_NE9    ||
            seal_version: "V1".to_string(), shape_digest: String::new(), t4_mint: String::new(),                     // | || [B.2] MT_NE10   ||
        };                                                                                                           // | || [B.2] MT_NEE    ||
        if let Some(slot) = self.entries.iter_mut().find(|e| e.file_id == file_id) {                                 // | || [B.2] MT_INS0   ||
            *slot = new_entry;                                                                                       // | || [B.2] MT_INS1   ||
        } else {                                                                                                     // | || [B.2] MT_INS2   ||
            self.entries.push(new_entry);                                                                            // | || [B.2] MT_INS3   ||
        }                                                                                                            // | || [B.2] MT_INSE   ||
        self.recompute_chains_and_groups();                                                                          // | || [B.2] MT_REC    ||
        self.entries                                                                                                 // | || [B.2] MT_FIND0  ||
            .iter()                                                                                                  // | || [B.2] MT_FIND1  ||
            .find(|e| e.file_id == file_id)                                                                          // | || [B.2] MT_FIND2  ||
            .cloned()                                                                                                // | || [B.2] MT_FIND3  ||
            .ok_or_else(|| "Internal ledger state lost entry after mint".to_string())                                // | || [B.2] MT_FINDE  ||
    }                                                                                                                // | || [B.2] FN_MTE    ||
    /**
     * Mints or updates a hardened `OMNI-SEAL-V2` triadic seal enforcing 3-regime exclusivity.
     *
     * # Arguments
     * - `self`: Mutable `ScriptureLedger` instance.
     * - `file_id` / `file_path` / `group_tag`: Target artifact identity and architectural group.
     * - `kjv` / `web` / `third`: Loaded KJV, WEB, and Block 5 3rd-key witnesses.
     * - `third_text` / `principle` / `shape_digest` / `t4_mint`: Text, principle, shape & T4 badge.
     *
     * # Returns
     * - `Ok(LedgerEntry)` carrying the hardened V2 seal token and recomputed Merkle chain hash.
     *
     * # Errors
     * - Same-verse witnesses (`[E-SEAL-0511 | Tryte5 244/0xF4 Rollback]`).
     * - Barred 243..=255 slot misuse (`[E-SEAL-0512 | Tryte5 244/0xF4 Rollback]`).
     * - KJV/WEB role clash (`[E-SEAL-0513 | Tryte5 244/0xF4 Rollback]`).
     * - Duplicate triadic claim (`[E-SEAL-0514 | Tryte5 244/0xF4 Rollback]`).
     * - Mode B cipher refusal (`[W-SEAL-0701 | Tryte5 245/0xF5 Await]`).
     *
     * # Panics & Invariants
     * - Never panics; verifies all 3-regime guards before mutating `self.entries`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0511 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Identical KJV/WEB pair.
     * - `[E-SEAL-0512 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Barred sentinel misuse.
     * - `[E-SEAL-0513 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Role-disjoint violation.
     * - `[E-SEAL-0514 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Duplicate triad claim.
     */                                                                                                              // | || [B.2] DOC_M2    ||
    #[allow(clippy::too_many_arguments)]                                                                             // | || [B.2] M2_ALW    ||
    pub fn mint_or_update_v2(                                                                                        // | || [B.2] FN_M2     ||
        &mut self,                                                                                                   // | || [B.2] M2_A0     ||
        file_id: &str,                                                                                               // | || [B.2] M2_A1     ||
        file_path: &str,                                                                                             // | || [B.2] M2_A2     ||
        group_tag: &str,                                                                                             // | || [B.2] M2_A3     ||
        kjv: &LoadedWitness,                                                                                         // | || [B.2] M2_A4     ||
        web: &LoadedWitness,                                                                                         // | || [B.2] M2_A5     ||
        third: &ThirdKeyWitness,                                                                                     // | || [B.2] M2_A6     ||
        third_text: &str,                                                                                            // | || [B.2] M2_A7     ||
        principle: &str,                                                                                             // | || [B.2] M2_A8     ||
        shape_digest: &[u8; 32],                                                                                     // | || [B.2] M2_A9     ||
        t4_mint: &str,                                                                                               // | || [B.2] M2_A10    ||
    ) -> Result<LedgerEntry, String> {                                                                               // | || [B.2] M2_SIG    ||
        validate_distinct_witness_refs(&kjv.reference, &web.reference)?;                                             // | || [B.2] M2_VD     ||
        if let Some(sig) = barred_variant_signal_for_ref(&kjv.reference) {                                           // | || [B.2] M2_BK     ||
            return Err(format!(                                                                                      // | || [B.2] M2_BK0    ||
                "ALGO-02 barred sentinel '{}' (0x{:02X} {}) cannot occupy Slot 1 KJV anchor",                        // | || [B.2] M2_BK1    ||
                sig.reference, sig.trite, sig.symbol,                                                                // | || [B.2] M2_BK2    ||
            ));                                                                                                      // | || [B.2] M2_BK3    ||
        }                                                                                                            // | || [B.2] M2_BKE    ||
        if let Some(sig) = barred_variant_signal_for_ref(&web.reference) {                                           // | || [B.2] M2_BW     ||
            return Err(format!(                                                                                      // | || [B.2] M2_BW0    ||
                "ALGO-02 barred sentinel '{}' (0x{:02X} {}) cannot occupy Slot 2 WEB link",                          // | || [B.2] M2_BW1    ||
                sig.reference, sig.trite, sig.symbol,                                                                // | || [B.2] M2_BW2    ||
            ));                                                                                                      // | || [B.2] M2_BW3    ||
        }                                                                                                            // | || [B.2] M2_BWE    ||
        if third.mode == SealMode::Open                                                                              // | || [B.2] M2_OP0    ||
            && (third.variant_sentinel.is_some()                                                                     // | || [B.2] M2_OP1    ||
                || barred_variant_signal_for_ref(&third.reference).is_some())                                        // | || [B.2] M2_OP2    ||
        {                                                                                                            // | || [B.2] M2_OPB    ||
            return Err(format!(                                                                                      // | || [B.2] M2_OPE0   ||
                concat!(                                                                                             // | || [B.2] M2_OPE1   ||
                    "ALGO-02 --open BARRED_CROSS_LOCK_SENTINEL: 3rd key '{}' ",                                      // | || [B.2] M2_OPE2   ||
                    "is barred to --cross-lock",                                                                     // | || [B.2] M2_OPE3   ||
                ),                                                                                                   // | || [B.2] M2_OPE4   ||
                third.reference,                                                                                     // | || [B.2] M2_OPE5   ||
            ));                                                                                                      // | || [B.2] M2_OPE6   ||
        }                                                                                                            // | || [B.2] M2_OPE    ||
        if third.mode == SealMode::CrossLock && third.variant_sentinel.is_none() {                                   // | || [B.2] M2_XL     ||
            return Err(format!(                                                                                      // | || [B.2] M2_XL0    ||
                "ALGO-02 --cross-lock requires a barred 243..=255 WEB sentinel (got '{}')",                          // | || [B.2] M2_XL1    ||
                third.reference,                                                                                     // | || [B.2] M2_XL2    ||
            ));                                                                                                      // | || [B.2] M2_XL3    ||
        }                                                                                                            // | || [B.2] M2_XLE    ||
        let kjv_set = normalize_citation_set(&kjv.reference);                                                        // | || [B.2] M2_KS     ||
        let web_set = normalize_citation_set(&web.reference);                                                        // | || [B.2] M2_WS     ||
        let third_set = normalize_citation_set(&third.reference);                                                    // | || [B.2] M2_TS     ||
        for existing in &self.entries {                                                                              // | || [B.2] M2_LP     ||
            if existing.file_id == file_id { continue; }                                                             // | || [B.2] M2_SKP    ||
            let ex_kjv = normalize_citation_set(&existing.kjv_ref);                                                  // | || [B.2] M2_EK     ||
            let ex_web = normalize_citation_set(&existing.web_ref);                                                  // | || [B.2] M2_EW     ||
            if !ex_kjv.is_disjoint(&web_set) {                                                                       // | || [B.2] M2_R1     ||
                return Err(format!(                                                                                  // | || [B.2] M2_R10    ||
                    concat!(                                                                                         // | || [B.2] M2_R11    ||
                        "ALGO-02 role-disjoint violation: WEB link '{}' is already an active KJV ",                  // | || [B.2] M2_R12    ||
                        "mint on '{}'",                                                                              // | || [B.2] M2_R13    ||
                    ),                                                                                               // | || [B.2] M2_R14    ||
                    web.reference, existing.file_id,                                                                 // | || [B.2] M2_R15    ||
                ));                                                                                                  // | || [B.2] M2_R16    ||
            }                                                                                                        // | || [B.2] M2_R1E    ||
            if !ex_web.is_disjoint(&kjv_set) {                                                                       // | || [B.2] M2_R2     ||
                return Err(format!(                                                                                  // | || [B.2] M2_R20    ||
                    concat!(                                                                                         // | || [B.2] M2_R21    ||
                        "ALGO-02 role-disjoint violation: KJV anchor '{}' is already ",                              // | || [B.2] M2_R22A   ||
                        "an active WEB link on '{}'",                                                                // | || [B.2] M2_R23A   ||
                    ),                                                                                               // | || [B.2] M2_R24    ||
                    kjv.reference, existing.file_id,                                                                 // | || [B.2] M2_R25    ||
                ));                                                                                                  // | || [B.2] M2_R26    ||
            }                                                                                                        // | || [B.2] M2_R2E    ||
            if ex_kjv == kjv_set && ex_web == web_set {                                                              // | || [B.2] M2_TD     ||
                let same_mode = existing.seal_mode == third.mode.as_str();                                           // | || [B.2] M2_SM     ||
                let same_third = normalize_citation_set(&existing.third_ref) == third_set;                           // | || [B.2] M2_ST     ||
                if existing.seal_version != "V2" || (same_mode && same_third) {                                      // | || [B.2] M2_TDC    ||
                    return Err(format!(                                                                              // | || [B.2] M2_TD0    ||
                        concat!(                                                                                     // | || [B.2] M2_TD1    ||
                            "Duplicate triadic seal (KJV={}, WEB={}, mode={}, third={}) already ",                   // | || [B.2] M2_TD2    ||
                            "claimed by '{}'",                                                                       // | || [B.2] M2_TD3    ||
                        ),                                                                                           // | || [B.2] M2_TD4    ||
                        kjv.reference, web.reference, third.mode.as_str(), third.reference,                          // | || [B.2] M2_TD5    ||
                        existing.file_id,                                                                            // | || [B.2] M2_TD6    ||
                    ));                                                                                              // | || [B.2] M2_TD7    ||
                }                                                                                                    // | || [B.2] M2_TDCE   ||
            }                                                                                                        // | || [B.2] M2_TDE    ||
        }                                                                                                            // | || [B.2] M2_LPE    ||
        let sealed = seal_metadata_payload_v2(                                                                       // | || [B.2] M2_SL0    ||
            kjv, web, third, third_text, file_id, group_tag, principle, shape_digest,                                // | || [B.2] M2_SL1    ||
        )?;                                                                                                          // | || [B.2] M2_SL2    ||
        let new_entry = LedgerEntry {                                                                                // | || [B.2] M2_NE0    ||
            seq: 0, file_id: file_id.to_string(), file_path: file_path.to_string(),                                  // | || [B.2] M2_NE1    ||
            group_tag: group_tag.to_string(), kjv_ref: kjv.reference.clone(),                                        // | || [B.2] M2_NE2    ||
            web_ref: web.reference.clone(),                                                                          // | || [B.2] M2_NE3A   ||
            kjv_coord: sealed.kjv_coord,                                                                             // | || [B.2] M2_NE3B   ||
            web_coord: sealed.web_coord,                                                                             // | || [B.2] M2_NE3C   ||
            principle: principle.to_string(),                                                                        // | || [B.2] M2_NE4A   ||
            pair_hash: sealed.pair_hash,                                                                             // | || [B.2] M2_NE4B   ||
            chain_hash: String::new(),                                                                               // | || [B.2] M2_NE4C   ||
            seal: sealed.token, seal_mode: sealed.seal_mode, third_ref: sealed.third_ref,                            // | || [B.2] M2_NE5    ||
            third_coord: sealed.third_coord, variant_sentinel: third.variant_sentinel,                               // | || [B.2] M2_NE6    ||
            seal_version: "V2".to_string(), shape_digest: sealed.shape_digest,                                       // | || [B.2] M2_NE7    ||
            t4_mint: t4_mint.to_string(),                                                                            // | || [B.2] M2_NE8    ||
        };                                                                                                           // | || [B.2] M2_NEE    ||
        if let Some(slot) = self.entries.iter_mut().find(|e| e.file_id == file_id) {                                 // | || [B.2] M2_INS0   ||
            *slot = new_entry;                                                                                       // | || [B.2] M2_INS1   ||
        } else {                                                                                                     // | || [B.2] M2_INS2   ||
            self.entries.push(new_entry);                                                                            // | || [B.2] M2_INS3   ||
        }                                                                                                            // | || [B.2] M2_INSE   ||
        self.recompute_chains_and_groups();                                                                          // | || [B.2] M2_REC    ||
        self.entries                                                                                                 // | || [B.2] M2_F0     ||
            .iter()                                                                                                  // | || [B.2] M2_F1     ||
            .find(|e| e.file_id == file_id)                                                                          // | || [B.2] M2_F2     ||
            .cloned()                                                                                                // | || [B.2] M2_F3     ||
            .ok_or_else(|| "Internal ledger state lost entry after V2 mint".to_string())                             // | || [B.2] M2_FE     ||
    }                                                                                                                // | || [B.2] FN_M2E    ||
    /**
     * Sorts entries deterministically by domain/sublayer and recomputes SHA-256 chain & groups.
     *
     * # Arguments
     * - `self`: Mutable `ScriptureLedger` whose `entries`, `groups`, and `chain_head` are updated.
     *
     * # Returns
     * - `()` after re-sequencing `seq = 1..=N`, updating every `chain_hash`, and rebuilding groups.
     *
     * # Panics & Invariants
     * - Never panics; resulting ledger strictly satisfies `self.verify_chain_integrity().is_ok()`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Maintains Merkle chain parity.
     */                                                                                                              // | || [B.2] DOC_REC   ||
    pub fn recompute_chains_and_groups(&mut self) {                                                                  // | || [B.2] FN_REC    ||
        self.algorithm = "ALGO-02".to_string();                                                                      // | || [B.2] REC_ALG   ||
        self.entries                                                                                                 // | || [B.2] REC_SRT0  ||
            .sort_by_key(|e| canonical_hard_file_sort_key(&e.group_tag, &e.file_id, &e.file_path));                  // | || [B.2] REC_SRT1  ||
        let mut prev = LEDGER_GENESIS_CHAIN_HASH.to_string();                                                        // | || [B.2] REC_PRV   ||
        for (idx, entry) in self.entries.iter_mut().enumerate() {                                                    // | || [B.2] REC_LP    ||
            entry.seq = idx + 1;                                                                                     // | || [B.2] REC_SEQ   ||
            let chain_input = if entry.seal_version == "V2" {                                                        // | || [B.2] REC_IN0   ||
                format!(                                                                                             // | || [B.2] REC_IN1A  ||
                    "{prev}|{}|V2|{}|{}",                                                                            // | || [B.2] REC_IN1B  ||
                    entry.pair_hash, entry.third_coord, entry.shape_digest,                                          // | || [B.2] REC_IN1C  ||
                )                                                                                                    // | || [B.2] REC_IN1D  ||
            } else {                                                                                                 // | || [B.2] REC_IN2   ||
                format!("{prev}|{}", entry.pair_hash)                                                                // | || [B.2] REC_IN3   ||
            };                                                                                                       // | || [B.2] REC_INE   ||
            let next_chain = sha256_hex(chain_input.as_bytes());                                                     // | || [B.2] REC_NX    ||
            entry.chain_hash = next_chain.clone();                                                                   // | || [B.2] REC_SET   ||
            prev = next_chain;                                                                                       // | || [B.2] REC_ADV   ||
        }                                                                                                            // | || [B.2] REC_LPE   ||
        self.chain_head = prev;                                                                                      // | || [B.2] REC_HD    ||
        let mut group_names: Vec<String> = self                                                                      // | || [B.2] REC_GN0   ||
            .entries                                                                                                 // | || [B.2] REC_GN1   ||
            .iter()                                                                                                  // | || [B.2] REC_GN2   ||
            .map(|e| e.group_tag.clone())                                                                            // | || [B.2] REC_GN3   ||
            .collect::<BTreeSet<_>>()                                                                                // | || [B.2] REC_GN4   ||
            .into_iter()                                                                                             // | || [B.2] REC_GN5   ||
            .collect();                                                                                              // | || [B.2] REC_GNE   ||
        group_names.sort_by_key(|g| canonical_hard_file_sort_key(g, "", ""));                                        // | || [B.2] REC_GSR   ||
        let mut learned = Vec::with_capacity(group_names.len());                                                     // | || [B.2] REC_LRN   ||
        for gname in group_names {                                                                                   // | || [B.2] REC_GLP   ||
            let members: Vec<&LedgerEntry> =                                                                         // | || [B.2] REC_MB0   ||
                self.entries.iter().filter(|e| e.group_tag == gname).collect();                                      // | || [B.2] REC_MB1   ||
            let mut g_chain = LEDGER_GENESIS_CHAIN_HASH.to_string();                                                 // | || [B.2] REC_GC    ||
            let mut books = BTreeSet::new();                                                                         // | || [B.2] REC_BK    ||
            let mut files = Vec::with_capacity(members.len());                                                       // | || [B.2] REC_FL    ||
            let mut cubes = Vec::new();                                                                              // | || [B.2] REC_CB    ||
            for m in &members {                                                                                      // | || [B.2] REC_MLP   ||
                g_chain = sha256_hex(format!("{g_chain}|{}", m.pair_hash).as_bytes());                               // | || [B.2] REC_GCH   ||
                files.push(m.file_id.clone());                                                                       // | || [B.2] REC_FP    ||
                for r in [&m.kjv_ref, &m.web_ref] {                                                                  // | || [B.2] REC_RLP   ||
                    for part in r.split('+') {                                                                       // | || [B.2] REC_PLP   ||
                        if let Ok((bk, _, _)) = parse_single_citation(part) { books.insert(bk); }                    // | || [B.2] REC_BI    ||
                    }                                                                                                // | || [B.2] REC_PLPE  ||
                }                                                                                                    // | || [B.2] REC_RLPE  ||
                for clab in [&m.kjv_coord, &m.web_coord] {                                                           // | || [B.2] REC_CLP   ||
                    if let Some(cnum) = parse_cube_index(clab) { cubes.push(cnum); }                                 // | || [B.2] REC_CI    ||
                }                                                                                                    // | || [B.2] REC_CLPE  ||
            }                                                                                                        // | || [B.2] REC_MLPE  ||
            let span = if let (Some(&lo), Some(&hi)) = (cubes.iter().min(), cubes.iter().max()) {                    // | || [B.2] REC_SP0   ||
                format!("C{lo}..C{hi}")                                                                              // | || [B.2] REC_SP1   ||
            } else {                                                                                                 // | || [B.2] REC_SP2   ||
                "C0..C0".to_string()                                                                                 // | || [B.2] REC_SP3   ||
            };                                                                                                       // | || [B.2] REC_SPE   ||
            learned.push(LearnedGroup {                                                                              // | || [B.2] REC_LG0   ||
                name: gname,                                                                                         // | || [B.2] REC_LG1   ||
                member_count: members.len(),                                                                         // | || [B.2] REC_LG2   ||
                group_chain_hash: g_chain,                                                                           // | || [B.2] REC_LG3   ||
                books: books.into_iter().collect(),                                                                  // | || [B.2] REC_LG4   ||
                files,                                                                                               // | || [B.2] REC_LG5   ||
                cube_span: span,                                                                                     // | || [B.2] REC_LG6   ||
            });                                                                                                      // | || [B.2] REC_LGE   ||
        }                                                                                                            // | || [B.2] REC_GLPE  ||
        self.groups = learned;                                                                                       // | || [B.2] REC_SETG  ||
    }                                                                                                                // | || [B.2] FN_RECE   ||
    /**
     * Verifies the running SHA-256 chain from genesis across every entry without local keys.
     *
     * # Arguments
     * - `self`: Reference to loaded `ScriptureLedger`.
     *
     * # Returns
     * - `Ok(usize)` entry count when every `seq`, `chain_hash`, and `chain_head` verifies cleanly.
     *
     * # Errors
     * - `DIAG_SEAL_LEDGER_CHAIN_DRIFT` (`[E-SEAL-0515 | Tryte5 244/0xF4 Rollback]`): chain tamper.
     *
     * # Panics & Invariants
     * - Never panics; compares every 64-hex hash via `crypto::constant_time_eq`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Sequence, link, or head drift.
     */                                                                                                              // | || [B.2] DOC_VCI   ||
    pub fn verify_chain_integrity(&self) -> Result<usize, OmniDiagCode> {                                            // | || [B.2] FN_VCI    ||
        let mut prev = LEDGER_GENESIS_CHAIN_HASH.to_string();                                                        // | || [B.2] VCI_PRV   ||
        for (idx, entry) in self.entries.iter().enumerate() {                                                        // | || [B.2] VCI_LP    ||
            if entry.seq != idx + 1 { return Err(DIAG_SEAL_LEDGER_CHAIN_DRIFT); }                                    // | || [B.2] VCI_SEQ   ||
            let chain_input = if entry.seal_version == "V2" {                                                        // | || [B.2] VCI_IN0   ||
                format!(                                                                                             // | || [B.2] VCI_IN1A  ||
                    "{prev}|{}|V2|{}|{}",                                                                            // | || [B.2] VCI_IN1B  ||
                    entry.pair_hash, entry.third_coord, entry.shape_digest,                                          // | || [B.2] VCI_IN1C  ||
                )                                                                                                    // | || [B.2] VCI_IN1D  ||
            } else {                                                                                                 // | || [B.2] VCI_IN2   ||
                format!("{prev}|{}", entry.pair_hash)                                                                // | || [B.2] VCI_IN3   ||
            };                                                                                                       // | || [B.2] VCI_INE   ||
            let expected = sha256_hex(chain_input.as_bytes());                                                       // | || [B.2] VCI_EXP   ||
            if !constant_time_eq(entry.chain_hash.as_bytes(), expected.as_bytes()) {                                 // | || [B.2] VCI_CMP   ||
                return Err(DIAG_SEAL_LEDGER_CHAIN_DRIFT);                                                            // | || [B.2] VCI_ERR   ||
            }                                                                                                        // | || [B.2] VCI_CMPE  ||
            prev = expected;                                                                                         // | || [B.2] VCI_ADV   ||
        }                                                                                                            // | || [B.2] VCI_LPE   ||
        if !constant_time_eq(self.chain_head.as_bytes(), prev.as_bytes()) {                                          // | || [B.2] VCI_HD    ||
            return Err(DIAG_SEAL_LEDGER_CHAIN_DRIFT);                                                                // | || [B.2] VCI_HDE   ||
        }                                                                                                            // | || [B.2] VCI_HDEND ||
        Ok(self.entries.len())                                                                                     // ==| || [B.2] VCI_OK    ||
    }                                                                                                                // | || [B.2] FN_VCIE   ||
    /**
     * Parses passive Option A `scripture_hash_ledger.toml` bytes via `scripture::ledger_toml`.
     *
     * # Arguments
     * - `raw`: Raw UTF-8 TOML ledger bytes read from disk or embedded fixture.
     *
     * # Returns
     * - `Ok(ScriptureLedger)` with recomputed Merkle chains and learned group tables.
     *
     * # Errors
     * - Invalid UTF-8 (`[E-SEAL-0501 | Tryte5 244/0xF4 Rollback]`) or syntax (`[E-SEAL-0502]`).
     *
     * # Panics & Invariants
     * - Never panics; delegates parsing strictly to Rung-5E `parse_ledger_toml_entries_str`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Rebuilds verified chain head.
     */                                                                                                              // | || [B.2] DOC_FTB   ||
    pub fn from_toml_bytes(raw: &[u8]) -> Result<Self, String> {                                                     // | || [B.2] FN_FTB    ||
        let mut ledger = Self::empty();                                                                              // | || [B.2] FTB_EMP   ||
        ledger.entries = parse_ledger_toml_entries_str(raw)?;                                                        // | || [B.2] FTB_PRS   ||
        ledger.recompute_chains_and_groups();                                                                        // | || [B.2] FTB_REC   ||
        Ok(ledger)                                                                                                 // ==| || [B.2] FTB_OK    ||
    }                                                                                                                // | || [B.2] FN_FTBE   ||
    /**
     * Serializes the ledger byte-identically via `ledger_toml::render_ledger_toml_string`.
     *
     * # Arguments
     * - `self`: Reference to `ScriptureLedger` to serialize.
     *
     * # Returns
     * - Canonical Option A `143+1` framed TOML ledger `String`.
     *
     * # Panics & Invariants
     * - Never panics; round-trips identically through `from_toml_bytes`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Round-trip proved in Block 4.
     */                                                                                                              // | || [B.2] DOC_TTS   ||
    #[must_use]                                                                                                      // | || [B.2] MU_TTS    ||
    pub fn to_toml_string(&self) -> String {                                                                         // | || [B.2] FN_TTS    ||
        render_ledger_toml_string(&self.algorithm, &self.entries, &self.groups, &self.chain_head)                  // ==| || [B.2] TTS_CALL  ||
    }                                                                                                                // | || [B.2] FN_TTSE   ||
}                                                                                                                    // | || [B.2] IMP_SLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Mtime-Cached Default Ledger Lookups & Integrity Evaluator | Z=0 CACHE ]-----------------------+ || [B.3] CACHE     ||
// || | DOC: WHAT - Caches default ledger reads by `(path, len, mtime)` and evaluates chain integrity to T4 states.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Avoids re-parsing the 10K-line ledger on every audited file during whole-repo verification.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Uses `OnceLock<Mutex<CachedLedgerSlot>>` + `verify_chain_integrity()` -> `LedgerStatus`.            | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Default Ledger Cache Helpers & Status Classifier ([STD]) ]----------------------------------------  | || [B.3.1] CACHE_S ||
// || | - - [ Group B.3.1.a: Mtime Cache Queries & `eval_ledger_integrity_status` ] - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Indexed read-only ledger cache record enabling `O(log N)` file-ID and combinator lookups.
 */                                                                                                                  // | || [B.3] DOC_CLI   ||
struct CachedLedgerIndex {                                                                                           // | || [B.3] CLI_DEF   ||
    len: u64,                                                                                                        // | || [B.3] CLI_LN    ||
    mtime: Option<SystemTime>,                                                                                       // | || [B.3] CLI_MT    ||
    ledger: Arc<ScriptureLedger>,                                                                                    // | || [B.3] CLI_LD    ||
    by_file_id: BTreeMap<String, usize>,                                                                             // | || [B.3] CLI_FID   ||
    kjv_owners: BTreeMap<String, Vec<usize>>,                                                                        // | || [B.3] CLI_KO    ||
    web_owners: BTreeMap<String, Vec<usize>>,                                                                        // | || [B.3] CLI_WO    ||
}                                                                                                                    // | || [B.3] CLI_END   ||
/**
 * Builds an indexed [`CachedLedgerIndex`] once per ledger load for `O(log N)` queries.
 */                                                                                                                  // | || [B.3] DOC_BLI   ||
fn build_cached_ledger_index(                                                                                        // | || [B.3] FN_BLI    ||
    len: u64,                                                                                                        // | || [B.3] BLI_A1    ||
    mtime: Option<SystemTime>,                                                                                       // | || [B.3] BLI_A2    ||
    parsed: ScriptureLedger,                                                                                         // | || [B.3] BLI_A3    ||
) -> CachedLedgerIndex {                                                                                             // | || [B.3] BLI_SIG   ||
    let mut by_file_id: BTreeMap<String, usize> = BTreeMap::new();                                                   // | || [B.3] BLI_FID   ||
    let mut kjv_owners: BTreeMap<String, Vec<usize>> = BTreeMap::new();                                              // | || [B.3] BLI_KO    ||
    let mut web_owners: BTreeMap<String, Vec<usize>> = BTreeMap::new();                                              // | || [B.3] BLI_WO    ||
    for (idx, e) in parsed.entries.iter().enumerate() {                                                              // | || [B.3] BLI_LP    ||
        by_file_id.insert(e.file_id.clone(), idx);                                                                   // | || [B.3] BLI_IF    ||
        for k in normalize_citation_set(&e.kjv_ref) {                                                                // | || [B.3] BLI_KL    ||
            kjv_owners.entry(k).or_default().push(idx);                                                              // | || [B.3] BLI_KI    ||
        }                                                                                                            // | || [B.3] BLI_KLE   ||
        for w in normalize_citation_set(&e.web_ref) {                                                                // | || [B.3] BLI_WL    ||
            web_owners.entry(w).or_default().push(idx);                                                              // | || [B.3] BLI_WI    ||
        }                                                                                                            // | || [B.3] BLI_WLE   ||
    }                                                                                                                // | || [B.3] BLI_LPE   ||
    CachedLedgerIndex {                                                                                              // | || [B.3] BLI_RET0  ||
        len, mtime, ledger: Arc::new(parsed), by_file_id, kjv_owners, web_owners,                                    // | || [B.3] BLI_RET1  ||
    }                                                                                                                // | || [B.3] BLI_RETE  ||
}                                                                                                                    // | || [B.3] FN_BLIE   ||
/**
 * Executes closure `f` against the `(path, len, mtime)`-cached indexed ledger for `path`.
 */                                                                                                                  // | || [B.3] DOC_WCI   ||
fn with_cached_indexed_ledger<R>(                                                                                    // | || [B.3] FN_WCI    ||
    path: &Path,                                                                                                     // | || [B.3] WCI_P     ||
    f: impl FnOnce(&CachedLedgerIndex) -> R,                                                                         // | || [B.3] WCI_F     ||
) -> Result<R, String> {                                                                                             // | || [B.3] WCI_SIG   ||
    static LEDGER_INDEX_CACHE: OnceLock<Mutex<BTreeMap<PathBuf, CachedLedgerIndex>>> =                               // | || [B.3] WCI_CS0   ||
        OnceLock::new();                                                                                             // | || [B.3] WCI_CS1   ||
    let meta = fs::metadata(path).map_err(|e| format!("Failed to stat ledger: {e}"))?;                               // | || [B.3] WCI_MT    ||
    let len = meta.len();                                                                                            // | || [B.3] WCI_LN    ||
    let mtime = meta.modified().ok();                                                                                // | || [B.3] WCI_TM    ||
    let key = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());                                         // | || [B.3] WCI_KY    ||
    let lock = LEDGER_INDEX_CACHE.get_or_init(|| Mutex::new(BTreeMap::new()));                                       // | || [B.3] WCI_LK    ||
    let mut guard = lock.lock().map_err(|_| "Ledger cache mutex poisoned".to_string())?;                             // | || [B.3] WCI_GD    ||
    let needs_reload = match guard.get(&key) {                                                                       // | || [B.3] WCI_NR0   ||
        Some(slot) => slot.len != len || slot.mtime != mtime,                                                        // | || [B.3] WCI_NR1   ||
        None => true,                                                                                                // | || [B.3] WCI_NR2   ||
    };                                                                                                               // | || [B.3] WCI_NRE   ||
    if needs_reload {                                                                                                // | || [B.3] WCI_RL    ||
        let bytes = fs::read(path).map_err(|e| format!("Failed to read ledger: {e}"))?;                              // | || [B.3] WCI_RD    ||
        let parsed = ScriptureLedger::from_toml_bytes(&bytes)?;                                                      // | || [B.3] WCI_PR    ||
        if guard.len() >= 8 { guard.clear(); }                                                                       // | || [B.3] WCI_CLR   ||
        guard.insert(key.clone(), build_cached_ledger_index(len, mtime, parsed));                                    // | || [B.3] WCI_ST    ||
    }                                                                                                                // | || [B.3] WCI_RLE   ||
    guard.get(&key).map(f).ok_or_else(|| "Cached ledger slot missing".to_string())                                   // | || [B.3] WCI_RET   ||
}                                                                                                                    // | || [B.3] FN_WCIE   ||
/**
 * Loads a read-only `Arc<ScriptureLedger>` through the `(path, len, mtime)` in-process cache.
 *
 * # Arguments
 * - `path`: Path to the `scripture_hash_ledger.toml` file on disk.
 *
 * # Returns
 * - `Ok(Arc<ScriptureLedger>)` reloaded automatically whenever file length or mtime changes.
 *
 * # Errors
 * - I/O or TOML parse failure (`[E-SEAL-0515 | Tryte5 244/0xF4 Rollback]`).
 *
 * # Panics & Invariants
 * - Never panics; strictly read-only shared `Arc` suitable for `--study` and `--verify`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Returned on invalid ledger TOML.
 */                                                                                                                  // | || [B.3] DOC_LLC   ||
pub fn load_ledger_cached(path: &Path) -> Result<Arc<ScriptureLedger>, String> {                                     // | || [B.3] FN_LLC    ||
    with_cached_indexed_ledger(path, |slot| Arc::clone(&slot.ledger))                                                // | || [B.3] LLC_RET   ||
}                                                                                                                    // | || [B.3] FN_LLCE   ||
/**
 * Executes read-only closure `f` against the `(path, len, mtime)`-cached default ledger.
 *
 * # Type Parameters
 * - `R`: Return type produced by closure `f`.
 *
 * # Arguments
 * - `f`: Closure borrowing the cached `CachedLedgerIndex` reference.
 *
 * # Returns
 * - `Some(R)` when the default ledger is found, valid, and lockable, else `None`.
 *
 * # Panics & Invariants
 * - Never panics; reloads from disk automatically whenever path, length, or mtime changes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Invalid TOML returns `None`.
 */                                                                                                                  // | || [B.3] DOC_WCD   ||
fn with_cached_default_ledger<R>(f: impl FnOnce(&CachedLedgerIndex) -> R) -> Option<R> {                             // | || [B.3] FN_WCD    ||
    let lp = discover_default_ledger_path()?;                                                                        // | || [B.3] WCD_LP    ||
    with_cached_indexed_ledger(&lp, f).ok()                                                                          // | || [B.3] WCD_RET   ||
}                                                                                                                    // | || [B.3] FN_WCDE   ||
/**
 * Resolves known `group_tag` for `file_id` from the mtime/size-cached default ledger in O(log N).
 *
 * # Arguments
 * - `file_id`: Target artifact `@doc-id` / `@file-id` string.
 *
 * # Returns
 * - `Some(String)` owning the matching `group_tag` if present in the default ledger, else `None`.
 *
 * # Panics & Invariants
 * - Never panics; zero redundant disk reads while the default ledger file stamp is unchanged.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Read-only default ledger helper.
 */                                                                                                                  // | || [B.3] DOC_GFD   ||
#[must_use]                                                                                                          // | || [B.3] MU_GFD    ||
pub fn group_for_file_id_from_default_ledger(file_id: &str) -> Option<String> {                                      // | || [B.3] FN_GFD    ||
    with_cached_default_ledger(|slot| {                                                                              // | || [B.3] GFD_C0    ||
        slot.by_file_id.get(file_id).map(|&i| slot.ledger.entries[i].group_tag.clone())                              // | || [B.3] GFD_C1    ||
    })                                                                                                               // | || [B.3] GFD_C2    ||
    .flatten()                                                                                                       // | || [B.3] GFD_C3    ||
}                                                                                                                    // | || [B.3] FN_GFDE   ||
/**
 * Queries the cached default ledger for honest `-1:OUTDATED` pre-`v0.2.0` combinator gaps.
 *
 * # Arguments
 * - `file_id` / `kjv_ref` / `web_ref`: Target artifact identity and witness pair.
 * - `mode` / `third_ref`: Optional V2 seal mode and Block 5 3rd-key reference.
 *
 * # Returns
 * - `Vec<String>` of legacy advisory findings (falls back to local barred check if ledger absent).
 *
 * # Panics & Invariants
 * - Never panics; runs in O(log N) via pre-indexed citation maps matching legacy checks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0512 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Reports barred open-seal gap.
 * - `[E-SEAL-0513 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Reports legacy role overlap.
 */                                                                                                                  // | || [B.3] DOC_LGD   ||
#[must_use]                                                                                                          // | || [B.3] MU_LGD    ||
pub fn legacy_combinator_gaps_from_default_ledger(                                                                   // | || [B.3] FN_LGD    ||
    file_id: &str,                                                                                                   // | || [B.3] LGD_A1    ||
    kjv_ref: &str,                                                                                                   // | || [B.3] LGD_A2    ||
    web_ref: &str,                                                                                                   // | || [B.3] LGD_A3    ||
    mode: Option<SealMode>,                                                                                          // | || [B.3] LGD_A4    ||
    third_ref: Option<&str>,                                                                                         // | || [B.3] LGD_A5    ||
) -> Vec<String> {                                                                                                   // | || [B.3] LGD_SIG   ||
    let mut local_only = Vec::new();                                                                                 // | || [B.3] LGD_LOC   ||
    if mode == Some(SealMode::Open)                                                                                  // | || [B.3] LGD_OP0   ||
        && let Some(tref) = third_ref                                                                                // | || [B.3] LGD_OP1   ||
        && let Some(sig) = barred_variant_signal_for_ref(tref)                                                       // | || [B.3] LGD_OP2   ||
    {                                                                                                                // | || [B.3] LGD_OPB   ||
        local_only.push(format!(                                                                                     // | || [B.3] LGD_P0    ||
            concat!(                                                                                                 // | || [B.3] LGD_P1    ||
                "legacy:algo02-unbarred-variant (open seal landed on barred 243..255 sentinel ",                     // | || [B.3] LGD_P2    ||
                "0x{:02X} {} '{}' pre-v0.2.0; remint on v0.2.0 pass)",                                               // | || [B.3] LGD_P3    ||
            ),                                                                                                       // | || [B.3] LGD_P4    ||
            sig.trite, sig.symbol, sig.reference,                                                                    // | || [B.3] LGD_P5    ||
        ));                                                                                                          // | || [B.3] LGD_P6    ||
    }                                                                                                                // | || [B.3] LGD_OPE   ||
    with_cached_default_ledger(|slot| {                                                                              // | || [B.3] LGD_C0    ||
        let &self_idx = slot.by_file_id.get(file_id)?;                                                               // | || [B.3] LGD_C1    ||
        let entry = &slot.ledger.entries[self_idx];                                                                  // | || [B.3] LGD_C1B   ||
        let kjv_set = normalize_citation_set(kjv_ref);                                                               // | || [B.3] LGD_C2A   ||
        let web_set = normalize_citation_set(web_ref);                                                               // | || [B.3] LGD_C2B   ||
        if normalize_citation_set(&entry.kjv_ref) != kjv_set                                                         // | || [B.3] LGD_C2    ||
            || normalize_citation_set(&entry.web_ref) != web_set                                                     // | || [B.3] LGD_C3    ||
        {                                                                                                            // | || [B.3] LGD_C3B   ||
            return None;                                                                                             // | || [B.3] LGD_C3C   ||
        }                                                                                                            // | || [B.3] LGD_C4    ||
        let mut out = local_only.clone();                                                                            // | || [B.3] LGD_O0    ||
        let mut best: Option<(usize, &'static str)> = None;                                                          // | || [B.3] LGD_BST   ||
        for w in &web_set {                                                                                          // | || [B.3] LGD_WL    ||
            if let Some(owners) = slot.kjv_owners.get(w) {                                                           // | || [B.3] LGD_WG    ||
                for &idx in owners {                                                                                 // | || [B.3] LGD_WI    ||
                    if idx != self_idx && best.is_none_or(|(b, _)| idx < b) {                                        // | || [B.3] LGD_WC    ||
                        best = Some((idx, "WEB link overlaps KJV mint"));                                            // | || [B.3] LGD_WS    ||
                    }                                                                                                // | || [B.3] LGD_WCE   ||
                }                                                                                                    // | || [B.3] LGD_WIE   ||
            }                                                                                                        // | || [B.3] LGD_WGE   ||
        }                                                                                                            // | || [B.3] LGD_WLE   ||
        for k in &kjv_set {                                                                                          // | || [B.3] LGD_KL    ||
            if let Some(owners) = slot.web_owners.get(k) {                                                           // | || [B.3] LGD_KG    ||
                for &idx in owners {                                                                                 // | || [B.3] LGD_KI    ||
                    if idx != self_idx && best.is_none_or(|(b, _)| idx < b) {                                        // | || [B.3] LGD_KC    ||
                        best = Some((idx, "KJV anchor overlaps WEB link"));                                          // | || [B.3] LGD_KS    ||
                    }                                                                                                // | || [B.3] LGD_KCE   ||
                }                                                                                                    // | || [B.3] LGD_KIE   ||
            }                                                                                                        // | || [B.3] LGD_KGE   ||
        }                                                                                                            // | || [B.3] LGD_KLE   ||
        if let Some((other_idx, desc)) = best {                                                                      // | || [B.3] LGD_OV    ||
            let other_id = &slot.ledger.entries[other_idx].file_id;                                                  // | || [B.3] LGD_OID   ||
            out.push(format!(                                                                                        // | || [B.3] LGD_OV0   ||
                concat!(                                                                                             // | || [B.3] LGD_OV1   ||
                    "legacy:algo02-role-overlap ({} with '{}' in v0.1.3 ledger; ",                                   // | || [B.3] LGD_OV2   ||
                    "re-pair on v0.2.0 pass)",                                                                       // | || [B.3] LGD_OV3   ||
                ),                                                                                                   // | || [B.3] LGD_OV4   ||
                desc, other_id,                                                                                      // | || [B.3] LGD_OV5   ||
            ));                                                                                                      // | || [B.3] LGD_OV6   ||
        }                                                                                                            // | || [B.3] LGD_OVE   ||
        Some(out)                                                                                                    // | || [B.3] LGD_C5    ||
    })                                                                                                               // | || [B.3] LGD_C9    ||
    .flatten()                                                                                                       // | || [B.3] LGD_C10   ||
    .unwrap_or(local_only)                                                                                         // ==| || [B.3] LGD_RET   ||
}                                                                                                                    // | || [B.3] FN_LGDE   ||
/**
 * Classifies an optional `ScriptureLedger` into `LedgerStatus` via `verify_chain_integrity`.
 *
 * # Arguments
 * - `ledger`: Optional ledger reference (`None` validates baseline genesis readiness).
 *
 * # Returns
 * - `Proceed` for `None` or valid populated ledger, `Await` for valid empty, `Rollback` on drift.
 *
 * # Panics & Invariants
 * - Never panics; strictly read-only verification requiring zero local cipher keys.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Broken chain -> `Rollback`.
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Feeds Block 4 triad verification.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_ledger_integrity_status(ledger: Option<&ScriptureLedger>) -> LedgerStatus {                              // | || [B.3] FN_EV     ||
    let Some(ldg) = ledger else { return LedgerStatus::Proceed; };                                                   // | || [B.3] EV_NONE   ||
    match ldg.verify_chain_integrity() {                                                                             // | || [B.3] EV_MT     ||
        Ok(0) => LedgerStatus::Await,                                                                                // | || [B.3] EV_ZERO   ||
        Ok(_) => LedgerStatus::Proceed,                                                                            // ==| || [B.3] EV_PRO    ||
        Err(_) => LedgerStatus::Rollback,                                                                            // | || [B.3] EV_RB     ||
    }                                                                                                                // | || [B.3] EV_MTE    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps every witness record sorted, role-clean, and tamper-checked offline.             : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Slims `ledger.rs` by delegating hashing to `crypto.rs` and Option A TOML I/O to  : || [B.4] INTERMED  ||
// ||   :   `ledger_toml.rs`, adding `verify_chain_integrity` while preserving 100% of external and `cipher.rs` APIs.   : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5F (`0x20`) Merkle ledger engine enforcing 3-regime combinators,   : || [B.4] ENGINE    ||
// ||   :   constant-time chain comparisons, and zero secrets across Mode A and Mode B checkouts.                       : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | ALGO-02 Ledger 4x4 Bench| [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & ALGO-02 Ledger 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-5F (`0x20`) ALGO-02 ledger state, Merkle chain & combinator 4x4 proof bench.    | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking `0x20`, lower seals, genesis & 20B/16B PODs. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `ledger_self_audit` checking SHA-256/HMAC re-export & chain tamper catch.    | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `ledger_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.                | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite verifying chain integrity & `0x20`.    | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `ledger_proof_sheet` synthesizing 16B POD once (`1x`).            | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=ledger`, `AUDIT --> CLOSING`). | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (empty) | -1:ROLLBACK (E-SEAL-0511..0515) | NULL:HALT (E-SEAL-0516).         | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Ledger Calipers) | Z=0 CALIBERS ]---------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks Rev 5, baton `0x20`, lower Rung-5A..5E seals, genesis 64-hex & 20B/16B POD layouts.           | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers catch baton collisions or ABI drift before runtime.                 | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six `const _: () = assert!(...)` assertions paired with `const fn ledger_static_proof()`.           | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Ledger Revision, Lower Seals, Genesis & POD Assertions ([MIN/REQ]) ]-----------------------  | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Rung-5F Calipers ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(LEDGER_INTERFACE_REV == 5 && LEDGER_BATON_BIT == 0x20);                                      // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] LOW_0     ||
    CRYPTO_SEALED == 1 && CANON_SEALED == 1 && CUBE_SEALED == 1                                                      // | || [A.1] LOW_1     ||
        && STORE_SEALED == 1 && LEDGER_TOML_SEALED == 1,                                                             // | || [A.1] LOW_2     ||
);                                                                                                                 // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(LEDGER_GENESIS_CHAIN_HASH.len() == 64 && PUBLIC_SEAL_V2_PREFIX.len() == 13);                 // ==| || [A.1] GEN_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] DIAG_0    ||
    DIAG_SEAL_LEDGER_SAME_WITNESS.subcode == 511 && DIAG_SEAL_LEDGER_HALT.subcode == 516,                            // | || [A.1] DIAG_1    ||
);                                                                                                                 // ==| || [A.1] DIAG_PIN  ||
const _: () = assert!(core::mem::size_of::<LedgerFlightCard>() == 20);                                             // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<LedgerProofSheet>() == 16);                                             // ==| || [A.1] PS_SIZE   ||
/**
 * Compile-time proof returning `true` when all Rung-5F `ledger` static calipers hold cleanly.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when revision `5`, baton `0x20`, lower seals (`crypto`, `canon`, `cube`, `store`,
 * `ledger_toml`), and 64-hex genesis chain length all verify identically.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and mirrors compile-time assertions for Block 4 Proof Sheets.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Rung-5F calipers hold.
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Caliper drift blocks ledger commit.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn ledger_static_proof() -> bool {                                                                         // | || [A.1] FN_SP     ||
    LEDGER_INTERFACE_REV == 5                                                                                        // | || [A.1] SP_1      ||
        && LEDGER_BATON_BIT == 0x20                                                                                  // | || [A.1] SP_2      ||
        && CRYPTO_SEALED == 1                                                                                        // | || [A.1] SP_3      ||
        && CANON_SEALED == 1                                                                                         // | || [A.1] SP_4      ||
        && CUBE_SEALED == 1                                                                                          // | || [A.1] SP_5      ||
        && STORE_SEALED == 1                                                                                         // | || [A.1] SP_6      ||
        && LEDGER_TOML_SEALED == 1                                                                                   // | || [A.1] SP_7      ||
        && LEDGER_GENESIS_CHAIN_HASH.len() == 64                                                                   // ==| || [A.1] SP_8      ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Ledger Self-Audit) | Z=0 RUNTIME PROBE ]------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies NIST SHA-256 & RFC 4231 HMAC re-exports, chain integrity & tamper rejection in memory.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms crypto compatibility seam (`cipher.rs`) and Merkle chain verification never silently drift.| || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory probes checking positive genesis + tampered `chain_head` rejection.       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Ledger & Chain Self-Audit ([MIN/REQ]) ]-------------------------------------------  | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Crypto Vector Re-Export, Chain Verification & Domain Sort Checks ] - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies FIPS SHA-256/HMAC re-exports, Merkle chain checks, and domain ranking for `ledger`.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `Ok(())` when static calipers, NIST SHA-256(`"abc"`), RFC 4231 HMAC-SHA256, empty genesis
 * verification, tampered `chain_head` rejection (`E-SEAL-0515`), and domain rank ordering pass.
 *
 * # Errors
 * Returns `Err(&'static str)` tagged `E-SEAL-0516` if any ledger or crypto re-export drifts.
 *
 * # Panics & Invariants
 * Never panics and performs zero filesystem access; executes deterministically in Mode A and B.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Ledger self-audit verified clean.
 * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Tampered chain probe caught.
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Ledger self-audit tripwire triggered.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn ledger_self_audit() -> Result<(), &'static str> {                                                             // | || [A.2] SELF      ||
    if !ledger_static_proof() || LEDGER_MODULE_ID.is_empty() {                                                       // | || [A.2] SA_P0     ||
        return Err("scripture::ledger self-audit failed: static calipers drifted (E-SEAL-0516)");                    // | || [A.2] SA_E0     ||
    }                                                                                                                // | || [A.2] SA_P0E    ||
    if sha256_hex(b"abc") != "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" {                    // | || [A.2] SA_SHA    ||
        return Err(                                                                                                  // | || [A.2] SA_E1A    ||
            "scripture::ledger self-audit failed: NIST SHA-256('abc') drifted (E-SEAL-0516)",                        // | || [A.2] SA_E1B    ||
        );                                                                                                           // | || [A.2] SA_E1C    ||
    }                                                                                                                // | || [A.2] SA_SHAE   ||
    if encode_hex(&hmac_sha256(&[0x0bu8; 20], b"Hi There"))                                                          // | || [A.2] SA_HM0    ||
        != "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"                                        // | || [A.2] SA_HM1    ||
    {                                                                                                                // | || [A.2] SA_HMB    ||
        return Err("scripture::ledger self-audit failed: RFC 4231 HMAC drifted (E-SEAL-0516)");                      // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_HME    ||
    let empty = ScriptureLedger::empty();                                                                            // | || [A.2] SA_EMP    ||
    let mut bad = ScriptureLedger::empty();                                                                          // | || [A.2] SA_BAD    ||
    bad.chain_head = "f".repeat(64);                                                                                 // | || [A.2] SA_BSET   ||
    if empty.verify_chain_integrity() != Ok(0)                                                                       // | || [A.2] SA_C3A    ||
        || bad.verify_chain_integrity() != Err(DIAG_SEAL_LEDGER_CHAIN_DRIFT)                                         // | || [A.2] SA_C3B    ||
        || canonical_domain_rank_and_label("track7.validator.omnicheck").0 != 17                                     // | || [A.2] SA_C3C    ||
    {                                                                                                                // | || [A.2] SA_C3B0   ||
        return Err("scripture::ledger self-audit failed: chain/domain gate drifted (E-SEAL-0516)");                  // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `ledger_triad_gate` over an optional ledger and pins 4-Signal Quad + O(1) `DAR_MAP`.           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when self-audit breaks before releasing baton `0x20`.                         | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `ledger_self_audit()` then evaluates `eval_ledger_integrity_status(ledger)`.                  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Ledger Signal Triad Gate & DAR Coordinates ([STD]) ]----------------------------------------------  | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the `scripture::ledger` Signal Triad gate over an optional [`ScriptureLedger`].
 *
 * # Arguments
 * - `ledger`: Optional reference to a [`ScriptureLedger`] verified after self-audit.
 *
 * # Returns
 * [`LedgerStatus::Halt`] on self-audit failure, [`LedgerStatus::Rollback`] on Merkle chain drift,
 * [`LedgerStatus::Await`] on a valid empty genesis ledger, or [`LedgerStatus::Proceed`] when valid
 * and populated (or `None`).
 *
 * # Panics & Invariants
 * Never panics and performs zero disk I/O; fails closed to `Halt` when self-audit breaks.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Valid populated ledger or standby.
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Valid empty genesis ledger.
 * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Merkle chain/head drift caught.
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Ledger self-audit failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn ledger_triad_gate(ledger: Option<&ScriptureLedger>) -> LedgerStatus {                                         // | || [A.3] FN_TG     ||
    if ledger_self_audit().is_err() { return LedgerStatus::Halt; }                                                   // | || [A.3] GATE_WIRE ||
    eval_ledger_integrity_status(ledger)                                                                           // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State ALGO-02 Ledger Signal Semantics                     | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_genesis_20B@R20 | A.2=chain_self_audit@R10 | A.3=triad_gate@R15 | A.4=ledger_tests@R5        | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section ALGO-02 Ledger Unit Suite | Z=0 UNIT_TESTS ]-------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline unit tests covering chain recompute/verify, tamper catch, combinators & Proof Sheet.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees offline Merkle verification & role partition hold identically across Mode A and Mode B.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` using synthetic in-memory entries with zero disk writes.     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Ledger Tests ([STD]) ]--------------------------------------------------------  | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Builds a deterministic in-memory [`LedgerEntry`] fixture for Rung-5F ledger unit tests.
     *
     * # Arguments
     * - `fid`: Canonical dot-separated `file_id` string for the synthetic entry.
     * - `grp`: Domain `group_tag` controlling canonical sort order.
     * - `kjv`: Synthetic KJV anchor reference string.
     * - `web`: Synthetic WEB link reference string.
     *
     * # Returns
     * A populated V2 [`LedgerEntry`] ready for chain recomputation and role classification tests.
     *
     * # Panics & Invariants
     * Pure in-memory fixture builder with zero disk I/O; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Fixture entry ready for tests.
     */                                                                                                              // | || [A.4] DOC_MK    ||
    fn sample_entry(fid: &str, grp: &str, kjv: &str, web: &str) -> LedgerEntry {                                     // | || [A.4] MK_ENT    ||
        LedgerEntry {                                                                                                // | || [A.4] MK_0      ||
            seq: 0,                                                                                                  // | || [A.4] MK_1A     ||
            file_id: fid.to_string(),                                                                                // | || [A.4] MK_1B     ||
            file_path: format!("src/{fid}.rs"),                                                                      // | || [A.4] MK_1C     ||
            group_tag: grp.to_string(),                                                                              // | || [A.4] MK_1D     ||
            kjv_ref: kjv.to_string(),                                                                                // | || [A.4] MK_2A     ||
            web_ref: web.to_string(),                                                                                // | || [A.4] MK_2B     ||
            kjv_coord: "C1.1[-----]".to_string(),                                                                    // | || [A.4] MK_2C     ||
            web_coord: "C2.2[----0]".to_string(), principle: "Test principle".to_string(),                           // | || [A.4] MK_3      ||
            pair_hash: sha256_hex(fid.as_bytes()), chain_hash: String::new(),                                        // | || [A.4] MK_4      ||
            seal: concat!(                                                                                           // | || [A.4] MK_5A     ||
                "OMNI-SEAL-V2:O:000000000000000000000000:",                                                          // | || [A.4] MK_5B     ||
                "111111111111111111111111111111111111111111111111",                                                  // | || [A.4] MK_5C     ||
            ).into(),                                                                                                // | || [A.4] MK_5D     ||
            seal_mode: "open".to_string(), third_ref: "Psalms 1:1".to_string(),                                      // | || [A.4] MK_6      ||
            third_coord: "C58.1[-----]".to_string(),                                                                 // | || [A.4] MK_7A     ||
            variant_sentinel: None,                                                                                  // | || [A.4] MK_7B     ||
            seal_version: "V2".to_string(),                                                                          // | || [A.4] MK_7C     ||
            shape_digest: "0123456789abcdef".to_string(), t4_mint: "+1:PROCEED".to_string(),                         // | || [A.4] MK_8      ||
        }                                                                                                            // | || [A.4] MK_E      ||
    }                                                                                                                // | || [A.4] MK_ENTE   ||
    /**
     * Sec 1 Always-Pass unit test verifying chain recomputation, domain sorting, and TOML parity.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` on green assertion pass.
     *
     * # Panics & Invariants
     * Panics via `assert!` if chain recomputation, domain sort order, or TOML `chain_head` drifts.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Ledger chain roundtrip clean.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_ledger_sec1_always_pass_chain_recompute_verify_and_toml_roundtrip() {                                    // | || [A.4] SEC1_PASS ||
        let mut ldg = ScriptureLedger::empty();                                                                      // | || [A.4] T1_L0     ||
        let e1 = sample_entry("a.one", "track7.validator.omnicheck", "Genesis 1:1", "John 1:1");                     // | || [A.4] T1_E1A    ||
        let e2 = sample_entry("b.two", "root.manifest.build_rust", "Psalms 1:2", "Romans 1:1");                      // | || [A.4] T1_E2A    ||
        ldg.entries.push(e1);                                                                                        // | || [A.4] T1_E1     ||
        ldg.entries.push(e2);                                                                                        // | || [A.4] T1_E2     ||
        ldg.recompute_chains_and_groups();                                                                           // | || [A.4] T1_REC    ||
        assert_eq!(ldg.verify_chain_integrity(), Ok(2));                                                             // | || [A.4] T1_VCI    ||
        assert_eq!(ldg.entries[0].group_tag, "root.manifest.build_rust");                                            // | || [A.4] T1_ORD    ||
        let text = ldg.to_toml_string();                                                                             // | || [A.4] T1_TOML   ||
        let back = ScriptureLedger::from_toml_bytes(text.as_bytes()).unwrap();                                       // | || [A.4] T1_BACK   ||
        assert_eq!(back.chain_head, ldg.chain_head);                                                                 // | || [A.4] T1_HD     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 Never-Fail unit test verifying detection of tampered chain links and head drift.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` on green assertion pass.
     *
     * # Panics & Invariants
     * Panics via `assert!` if a modified entry `chain_hash` bypasses `verify_chain_integrity` or
     * fails to route to `LedgerStatus::Rollback`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Tampered chain link caught.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_ledger_sec2_never_fail_catches_tampered_chain_link_and_head() {                                          // | || [A.4] SEC2_FAIL ||
        let mut ldg = ScriptureLedger::empty();                                                                      // | || [A.4] T2_L0     ||
        let e1 = sample_entry("a.one", "track7.validator.omnicheck", "Genesis 1:1", "John 1:1");                     // | || [A.4] T2_E1A    ||
        ldg.entries.push(e1);                                                                                        // | || [A.4] T2_E1     ||
        ldg.recompute_chains_and_groups();                                                                           // | || [A.4] T2_REC    ||
        let mut bad_link = ldg.clone();                                                                              // | || [A.4] T2_BL     ||
        bad_link.entries[0].chain_hash = "0".repeat(64);                                                             // | || [A.4] T2_BLT    ||
        assert_eq!(bad_link.verify_chain_integrity(), Err(DIAG_SEAL_LEDGER_CHAIN_DRIFT));                            // | || [A.4] T2_BLE    ||
        assert_eq!(eval_ledger_integrity_status(Some(&bad_link)), LedgerStatus::Rollback);                           // | || [A.4] T2_BRB    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 Invariant unit test verifying verse combinator roles and canonical domain rank order.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` on green assertion pass.
     *
     * # Panics & Invariants
     * Panics via `assert!` if `KjvAnchor`, `WebLink`, `Open` role classification or Track 0 rank
     * (`10`) drifts.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Role partition invariants hold.
     * - `[E-SEAL-0513 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Role-disjoint guard verified.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_ledger_sec3_invariants_combinator_roles_and_domain_ranks() {                                             // | || [A.4] SEC3_INV  ||
        let mut ldg = ScriptureLedger::empty();                                                                      // | || [A.4] T3_L0     ||
        let e1 = sample_entry("a.one", "track0.bedrock.headers", "Genesis 1:1", "John 1:1");                         // | || [A.4] T3_E1A    ||
        ldg.entries.push(e1);                                                                                        // | || [A.4] T3_E1     ||
        ldg.recompute_chains_and_groups();                                                                           // | || [A.4] T3_REC    ||
        let role = ldg.classify_verse_role("Genesis 1:1");                                                           // | || [A.4] T3_KA0    ||
        assert!(matches!(role, VerseCombinatorRole::KjvAnchor { .. }));                                              // | || [A.4] T3_KA     ||
        assert!(matches!(ldg.classify_verse_role("John 1:1"), VerseCombinatorRole::WebLink { .. }));                 // | || [A.4] T3_WL     ||
        assert_eq!(ldg.classify_verse_role("Psalms 23:1"), VerseCombinatorRole::Open);                               // | || [A.4] T3_OP     ||
        assert_eq!(canonical_domain_rank_and_label("track0.bedrock.headers").0, 10);                                 // | || [A.4] T3_DOM    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 Emergence unit test verifying Proof Sheet, Flight Card, rails, and `0x20` baton gate.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` on green assertion pass.
     *
     * # Panics & Invariants
     * Panics via `assert!` if `ledger_proof_sheet`, readiness telemetry, Double-Rail label, or
     * atomic `commit_ledger_baton` drifts.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Ledger commits baton `0x20`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_ledger_sec4_emergence_proof_sheet_flight_card_and_baton() {                                              // | || [A.4] SEC4_EMER ||
        let ps = ledger_proof_sheet(None);                                                                           // | || [A.4] T4_PS     ||
        let card = ledger_flight_card(None);                                                                         // | || [A.4] T4_FC     ||
        assert!(ledger_self_audit().is_ok());                                                                        // | || [A.4] T4_SA     ||
        assert!(is_ledger_ready());                                                                                  // | || [A.4] T4_RDY    ||
        assert_eq!(ledger_status(), "READY");                                                                        // | || [A.4] T4_STS    ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_PSV    ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_PSM    ||
        assert_eq!(ps.earned_baton >> 16, LEDGER_BATON_BIT);                                                         // | || [A.4] T4_PSB    ||
        assert_eq!(project_ledger_rail_label(&card), "CLEAR:PROCEED");                                               // | || [A.4] T4_RAIL   ||
        assert!(can_commit_ledger(&card));                                                                           // | || [A.4] T4_CAN    ||
        assert_eq!(commit_ledger_baton(&card), Ok(LEDGER_BATON_BIT));                                                // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Ledger Proof Sheet Synthesizer (1x Synthesis) | Z=0 PROOF SYNTHESIS ]---------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `LedgerProofSheet` from calipers, self-audit & optional ledger chain once (`1x`).   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `scripture/mod.rs` single-pass `0x00FF` baton rollup without quadratic re-auditing.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..Sec 4 cleanly and emits earned baton `0x20 << 16` when valid and `t4 >= 0`.        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Ledger Proof Sheet Synthesizer ([STD]) ]--------------------------------------------  | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `ledger_proof_sheet` & Baton Relay ] - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Synthesizes [`LedgerProofSheet`] in one pass (`1x`) for Rung-5F `scripture::ledger`.
 *
 * # Arguments
 * - `ledger`: Optional [`ScriptureLedger`] evaluated alongside static calipers and self-audit.
 *
 * # Returns
 * A 16-byte [`LedgerProofSheet`] packing `earned_baton` (`0x20 << 16` when valid), `criteria_mask`,
 * exact `escalation_code` (`0`, `515`, or `516`), section verdicts, and T4 verdict.
 *
 * # Panics & Invariants
 * Never panics and performs zero disk I/O; releases baton `0x20` only when `validity > 0` and
 * `t4_verdict >= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Releases baton `0x20`.
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Valid empty ledger releases at `0`.
 * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Chain drift escalates `515`.
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit halt escalates `516`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn ledger_proof_sheet(ledger: Option<&ScriptureLedger>) -> LedgerProofSheet {                                    // | || [A.5] FN_PS     ||
    let sec1: i8 = if ledger_static_proof() { 1 } else { -2 };                                                       // | || [A.5] PS_S1     ||
    let sec2: i8 = if ledger_self_audit().is_ok() { 1 } else { -2 };                                                 // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_ledger_integrity_status(ledger) as i8                                                                   // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        -2                                                                                                           // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3     ||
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
    let escalation_code: u16 = if validity > 0 && t4 >= 0 {                                                          // | || [A.5] PS_E0     ||
        0                                                                                                            // | || [A.5] PS_E1     ||
    } else if t4 == -1 {                                                                                             // | || [A.5] PS_E2     ||
        DIAG_SEAL_LEDGER_CHAIN_DRIFT.subcode                                                                         // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        DIAG_SEAL_LEDGER_HALT.subcode                                                                                // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (LEDGER_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                     // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    LedgerProofSheet {                                                                                               // | || [A.5] PS_LIT    ||
        earned_baton, criteria_mask: mask, escalation_code, sec1_verify: sec1, sec2_validate: sec2,                  // | || [A.5] PS_L1     ||
        sec3_triad: sec3, sec4_emerge: sec4, validity, soundness, t4_verdict: t4, reserved: 0,                       // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves the Master Seal Ledger catches any altered hash link or broken chain offline.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks crypto re-export parity, chain integrity verification, combinator roles,   : || [A.6] INTERMED  ||
// ||   :   and 16B Proof Sheet baton relay inside Block 4 ahead of Block 5 Closing.                                    : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Non-destructive Rung-5F (`0x20`) 4x4 DAR bench verifying `ALGO-02`      : || [A.6] ENGINE    ||
// ||   :   chain soundness (`E-SEAL-0515`) under `domain=ledger` with zero local-cipher dependency.                    : || [A.6] ENGINE+   ||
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
// || | - [class] rust_closing.lib : Rung-5F (`0x20`) ALGO-02 ledger state engine closing port (PLAY..WITNESS).         | || [C.0] CLASS     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Flight Card & Ready : `ledger_flight_card`, `is_ledger_ready` & `ledger_status`.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [STD]     Rail & Tryte5 Proj  : `project_ledger_rail_label` & `project_ledger_tryte5`.        | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [MIN/REQ] Module ID & Baton   : `LEDGER_MODULE_ID` & `LEDGER_SEALED == 1`.                    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Atomic Commit Gate  : `can_commit_ledger`, `commit_ledger_baton` & contract.        | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd Key  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.   | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Flight Card & Epilogue Readiness Probes | Z=0 EXEC ]--------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 20B `LedgerFlightCard` from `ledger_proof_sheet` once (`1x`) & exposes readiness.       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Exposes entry/group/verified-chain counts and earned `0x20` baton cleanly to `scripture/mod.rs`.    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `ledger_proof_sheet(ledger)` once and maps its T4 verdict into the 20B C-ABI Flight Card.     | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card Constructor & Readiness Probes ([MIN/REQ]) ]-------------------------------------  | || [C.1.1] PLAY_FN ||
// || | - - [ Group C.1.1.a: `ledger_flight_card`, `is_ledger_ready` & `ledger_status` ] - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 20-byte [`LedgerFlightCard`] from [`ledger_proof_sheet`] in one pass (`1x`).
 *
 * # Arguments
 * - `ledger`: Optional [`ScriptureLedger`] probed for entry, group, and verified-chain row counts.
 *
 * # Returns
 * A 20-byte [`LedgerFlightCard`] carrying entry/group/chain counts, macro/micro verdicts, Tryte5
 * sentinel byte, and Rung-5F baton bit (`0x20` when valid).
 *
 * # Panics & Invariants
 * Never panics and performs zero disk I/O; invokes [`ledger_proof_sheet`] once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Valid ledger chain (`0x20`).
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Valid empty genesis ledger (`0x20`).
 * - `[E-SEAL-0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Merkle chain/head drift caught.
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Ledger self-audit failure.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn ledger_flight_card(ledger: Option<&ScriptureLedger>) -> LedgerFlightCard {                                    // | || [C.1] FN_FC     ||
    let ps = ledger_proof_sheet(ledger);                                                                             // | || [C.1] FC_PS     ||
    let (entry_count, group_count, chain_verified_rows) = match ledger {                                             // | || [C.1] FC_C0     ||
        Some(ldg) => (                                                                                               // | || [C.1] FC_C1     ||
            ldg.entries.len() as u32,                                                                                // | || [C.1] FC_C2     ||
            ldg.groups.len() as u32,                                                                                 // | || [C.1] FC_C3     ||
            ldg.verify_chain_integrity().unwrap_or(0) as u32,                                                        // | || [C.1] FC_C4     ||
        ),                                                                                                           // | || [C.1] FC_C5     ||
        None => (0, 0, 0),                                                                                           // | || [C.1] FC_C6     ||
    };                                                                                                               // | || [C.1] FC_CE     ||
    let tryte5_code = match ps.t4_verdict {                                                                          // | || [C.1] FC_T50    ||
        1 => Tryte5Trunk::Proceed.as_u8(),                                                                           // | || [C.1] FC_T51    ||
        0 => Tryte5Trunk::Await.as_u8(),                                                                             // | || [C.1] FC_T52    ||
        -1 => Tryte5Trunk::Rollback.as_u8(),                                                                         // | || [C.1] FC_T53    ||
        _ => Tryte5Trunk::Halt.as_u8(),                                                                              // | || [C.1] FC_T54    ||
    };                                                                                                               // | || [C.1] FC_T5E    ||
    LedgerFlightCard {                                                                                               // | || [C.1] FC_LIT    ||
        entry_count,                                                                                                 // | || [C.1] FC_L1     ||
        group_count,                                                                                                 // | || [C.1] FC_L2     ||
        chain_verified_rows,                                                                                         // | || [C.1] FC_L3     ||
        macro_cpi: if ps.sec1_verify > 0 && ps.sec2_validate > 0 { 1 } else { -2 },                                  // | || [C.1] FC_L4     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_L5     ||
        t4_verdict: ps.t4_verdict,                                                                                   // | || [C.1] FC_L6     ||
        tryte5_code,                                                                                                 // | || [C.1] FC_L7     ||
        baton_bit: if ps.earned_baton != 0 { LEDGER_BATON_BIT } else { 0 },                                          // | || [C.1] FC_L8     ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `scripture::ledger` passes all Block 4 self-audit invariants.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when [`ledger_self_audit`] returns `Ok(())`; `false` otherwise.
 *
 * # Panics & Invariants
 * Never panics and performs zero filesystem access.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Rung-5F ledger engine ready.
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit failed (`false`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_ledger_ready() -> bool { ledger_self_audit().is_ok() }                                                   // ==| || [C.1] FN_RDY    ||
/**
 * Returns concise readiness label (`"READY"` or `"UNAVAILABLE"`) for Rung-5F telemetry.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_ledger_ready`] succeeds; `"UNAVAILABLE"` otherwise.
 *
 * # Panics & Invariants
 * Never panics and never allocates; delegates directly to [`is_ledger_ready`].
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Reports `"READY"`.
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Reports `"UNAVAILABLE"`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn ledger_status() -> &'static str { if is_ledger_ready() { "READY" } else { "UNAVAILABLE" } }                 // ==| || [C.1] FN_STS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail & Tryte5 Telemetry Projectors | Z=0 PROJECT ]------------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `LedgerFlightCard` onto CPI-SI Double-Rail labels and Track 0 Tryte5 sentinel codes.       | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero-allocation `const fn` telemetry keeps diagnostic logging and DAR routing uniform across rungs. | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto rails and Tryte5 sentinel bytes.            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Merkle chain, groups & crypto seam valid; baton 0x20 released )                     | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Empty genesis ledger rests calmly at Tryte5 245 )                                   | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Chain/role drift E-SEAL-0511..0515 -> Closing <-- Audit )                           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Ledger self-audit halt E-SEAL-0516 locks Rung-5F closed )                           | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects [`LedgerFlightCard`] onto its CPI-SI Double-Rail closing label.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`LedgerFlightCard`] produced by [`ledger_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and fails closed to `"TRIP:HALT"` when `macro_cpi <= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Projects `"TRIP:HALT"`.
 * - `[E-SEAL-0511..0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Projects `"THROW:ROLLBACK"`.
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Projects `"CLEAR:AWAIT"`.
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Projects `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_ledger_rail_label(card: &LedgerFlightCard) -> &'static str {                                    // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.t4_verdict <= -2 { "TRIP:HALT" }                                                  // | || [C.2] PRL_H     ||
    else if card.t4_verdict == -1 { "THROW:ROLLBACK" }                                                               // | || [C.2] PRL_R     ||
    else if card.t4_verdict == 0 { "CLEAR:AWAIT" }                                                                   // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Extracts the Track 0 Tryte5 sentinel code (`243..=255`) recorded on `card`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`LedgerFlightCard`] produced by [`ledger_flight_card`].
 *
 * # Returns
 * The `u8` Tryte5 sentinel byte stored in `card.tryte5_code` (`243`, `244`, `245`, or `246`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and reads directly from the C-ABI struct field.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Ready sentinel `246`.
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Empty genesis sentinel `245`.
 * - `[E-SEAL-0515..0516 | Tryte5 244/243 | -1/NULL]`: Rollback `244` or Halt `243`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_ledger_tryte5(card: &LedgerFlightCard) -> u8 { card.tryte5_code }                             // ==| || [C.2] FN_PT5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Authoritative Module Identity & Compile-Time Joint Baton | Z=0 RECORD ]-----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Seals canonical dot-separated module ID and `LEDGER_SEALED = 1` joint baton pin.                    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) compile-time interlock checks from `study.rs`, `cipher_seam.rs` & `scripture/mod.rs`.  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Public string constant matching Block 1 `@id` + `u32` seal pin verified in Block 4 calipers.        | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module ID & Joint Seal Constant ([MIN/REQ]) ]-----------------------------------------------------  | || [C.3.1] REC_PIN ||
// || | - - [ Group C.3.1.a: `LEDGER_MODULE_ID` & `LEDGER_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `scripture::ledger` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Pinned to `"omnicode.track7.validator.omnicheck.scripture.ledger"` and verified non-empty inside
 * [`can_commit_ledger`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty identity blocks Rung-5F commit.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const LEDGER_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.scripture.ledger";                         // ==| || [C.3] SEAL_ID   ||
/**
 * Compile-time joint baton certifying Rung-5F `ledger` closure cleanly (`1`).
 *
 * # Value & Invariants
 * Fixed to `1` once Merkle chain verification, combinator role partition, and closing ports verify
 * cleanly; checked at compile time by `study.rs`, `cipher.rs`, `cipher_seam.rs`, and `mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing seal (`!= 1`) halts commit gates.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const LEDGER_SEALED: u32 = 1;                                                                                  // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Baton Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_ledger` & `commit_ledger_baton`).                    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-5F baton `0x20` ONLY when `macro_cpi > 0`, `t4_verdict >= 0` & `baton_bit == 0x20`.   | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard returning `Ok(0x20)` on pass/rest or typed `Err(LedgerStatus)` on fault.      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Releaser ([STD]) ]--------------------------------------------  | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_ledger` & `commit_ledger_baton` ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Rung-5F baton `0x20`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`LedgerFlightCard`] evaluated by [`ledger_flight_card`].
 *
 * # Returns
 * `true` when sealed, `macro_cpi > 0`, `t4_verdict >= 0`, and `baton_bit == 0x20`; `false` on any
 * chain drift or missing baton pin.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and fails closed on negative verdicts.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Returns `true` for clear cards.
 * - `[E-SEAL-0511..0516 | Tryte5 244/243 | -1/NULL]`: Returns `false` on fault cards.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_ledger(card: &LedgerFlightCard) -> bool {                                                    // | || [C.4] FN_CAN    ||
    LEDGER_SEALED == 1                                                                                               // | || [C.4] CAN_1     ||
        && !LEDGER_MODULE_ID.is_empty()                                                                              // | || [C.4] CAN_2     ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_3     ||
        && card.t4_verdict >= 0                                                                                      // | || [C.4] CAN_4     ||
        && card.baton_bit == LEDGER_BATON_BIT                                                                      // ==| || [C.4] CAN_5     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_ledger`] before releasing `LEDGER_BATON_BIT` (`0x20`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`LedgerFlightCard`] awaiting atomic baton commit.
 *
 * # Returns
 * `Ok(LEDGER_BATON_BIT)` (`0x20`) when [`can_commit_ledger`] holds.
 *
 * # Errors
 * - `Err(LedgerStatus::Rollback)`: Returned when `t4_verdict == -1` (`E-SEAL-0511..0515`).
 * - `Err(LedgerStatus::Halt)`: Returned on self-audit halt or broken card pins (`0516`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and never emits `0x20` when `can_commit_ledger(card)` is `false`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Commits `Ok(0x20)`.
 * - `[E-SEAL-0511..0515 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `Err(Rollback)`.
 * - `[E-SEAL-0516 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `Err(Halt)`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_ledger_baton(card: &LedgerFlightCard) -> Result<u32, LedgerStatus> {                             // | || [C.4] FN_CMT    ||
    if !can_commit_ledger(card) {                                                                                    // | || [C.4] CMT_CHK   ||
        return if card.t4_verdict == -1 {                                                                            // | || [C.4] CMT_E0    ||
            Err(LedgerStatus::Rollback)                                                                              // | || [C.4] CMT_E1    ||
        } else {                                                                                                     // | || [C.4] CMT_E2    ||
            Err(LedgerStatus::Halt)                                                                                  // | || [C.4] CMT_E3    ||
        };                                                                                                           // | || [C.4] CMT_E4    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(LEDGER_BATON_BIT)                                                                                           // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module | lifecycle=fn_exec| || [C.4] CONTRACT  ||
// || | @closing_contract+ flight_card=true | readiness_probe=true | module_id=true | t4_state=+1:PROCEED               | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_positions=4 | double_rail=true | triple_rail=true | proof_bound=true                      | || [C.4] CONTR_3   ||
// || | @closing_contract+ commit_mode=pass_on | witness_states=4 | third_key=true | no_leak=true                       | || [C.4] CONTR_4   ||
// || | @closing_contract+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms every file seal link and track group holds true offline without hidden keys.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `ledger_flight_card`, `is_ledger_ready`, `LEDGER_MODULE_ID`, and       : || [C.5] INTERMED  ||
// ||   :   `commit_ledger_baton` under `class=rust_closing.lib` while preserving 100% `cipher.rs` crypto re-exports.   : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5F (`0x20`) closing port certifying offline Merkle integrity       : || [C.5] ENGINE    ||
// ||   :   (`verify_chain_integrity`), combinator role safety, O(1) `LEDGER_SEALED == 1` & ALGO-02 V2 3rd key.         : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Ledger chain, groups & crypto seam verify cleanly; card commits 0x20.      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Empty genesis ledger rests calmly at 0:AWAIT awaiting first seal.          : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Chain drift (E-SEAL-0515) or role clash (E-SEAL-0511..0514) caught safely. : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken ledger self-audit (E-SEAL-0516) locks Rung-5F baton closed.         : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Nehemiah 9:11 (open:WEB) [C51.131[00+0+]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "You divided the sea before them, so that they went through the midst of the sea on the dry land;           : || [C.5] 3RD_TXT   ||
// ||   :    and their pursuers you did cast into the depths, as a stone into the mighty waters."                       : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
