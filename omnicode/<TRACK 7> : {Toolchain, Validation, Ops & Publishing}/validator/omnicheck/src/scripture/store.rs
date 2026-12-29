// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 5D Track 3 Store Leaf      | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/scripture/store.rs                                                       | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.scripture.store                                              | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 5D - Offline Track 3 KJV/WEB Corpus, Tryte5 Sentinels & Chapter Context Store       | || [M.2] LAYER     ||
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
// || | @role          Discover Offline Track 3 KJV/WEB Stores, Cache Indexes, Load Witnesses & Chapter Context Windows | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-5D Public Track 3 Store Leaf)                | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) mtime-cached verse/index lookup across 31,102 KJV + 31,115 WEB verses & 13 Tryte5 sentinels | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=13 Sentinels | IDEAL=31,102 KJV / 31,115 WEB | MAX=25 Passage Radius        | || [EXT] ENVELOPE  ||
// || | @tags          domain:ledger class:rust_metadata.lib schema_tier:standard                                       | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         below: error (0x0002), crypto (0x01), canon (0x02), cube (0x04) | parent: scripture/mod.rs       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Preserves 100% of `pub` & `pub(super)` cache/store contracts consumed by Mode A `cipher.rs`.  | || [M.6] INVAR 2   ||
// || |                3. Enforces Deuteronomy 19:15 distinct KJV/WEB witnesses & Track 0 `Tryte5Trunk` sentinel parity.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Chronicles 17:12                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "And Jehoshaphat waxed great exceedingly; and he built in Judah castles, and cities of store."              : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Leviticus 26:10                                                                                : || [Z:-1] WEB (+1) ||
// ||   :   "You shall eat old store long kept, and you shall move out the old because of the new."                     : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C47.114[00-+-]] (2 Chronicles 17:12) | [C14.132[00++-]] (Leviticus 26:10) dual-witness coords : || [Z:-1] ANCHOR   ||
// ||   : @principle     Offline KJV and WEB stores deliver verified verse text and surrounding chapter context cleanly : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:acb8d779bd24a53bd8dc2f5c:b241d3cff9403bf4f54801a5227cb1b1c7a3eef8695b617c      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Finds Track 3's offline KJV and WEB Scripture files, reads clean ASCII verses, and   : || [M.8] HUMAN     ||
// ||   :     loads surrounding chapter passages so every citation is read in full context instead of in isolation.     : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides mtime-cached CSV/verse I/O, `BARRED_VARIANT_REFS` (243..=255),        : || [M.8] INTERMED  ||
// ||   :     `load_witness_from_store`, `load_passage_window`, `load_chapter_passage`, & `validate_store_citation`.    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-5D (`0x08`) Track 3 I/O engine aligning `Tryte5Trunk` 1:1 with   : || [M.8] ENGINE    ||
// ||   :     `sentinels.toml`, carrying `E-SEAL-0401..0406`, 16B `StoreProofSheet` & 20B `StoreFlightCard` PODs.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Track 3 Store, Sentinels & Context| [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & Cache | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-5D Track 3 Store Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Track 3 KJV/WEB corpus, 13 Tryte5 sentinels & passage window ontology.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs mapping `E-SEAL-0401..0406` DAR codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : `std`, Rung-1 `error`, Rung-5A..5C `crypto`/`canon`/`cube` imports. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Store Pins : Rev 5, `66` books, `31,102`/`31,115`, `BARRED_VARIANT_REFS`, 0x08.  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, Passage, Cache: `LoadedWitness`, `PassageWindow`, `ScriptureStoreCache` & PODs.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Track 3 Store Charter | Z=0 THRESHOLD ]-----------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Track 3 offline KJV/WEB store discovery, Tryte5 sentinels & chapter passage loading.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Grounds every study and seal in exact offline verse files + surrounding chapter context.            | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line rustdoc window (`<= 96` cols, zero rail pollution in `cargo doc`).       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-5D Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Public Track 3 KJV/WEB Scripture corpus discovery, mtime-cached index/verse store, Tryte5
 * `243..=255` sentinel registry, witness resolution, and surrounding chapter passage windows.
 *
 * ### For Everyday Builders & Non-Programmers
 * Finds Track 3's offline Bible files automatically, cleans verse text to pure 7-bit ASCII,
 * enforces distinct KJV/WEB pairs (`Deuteronomy 19:15`), and loads surrounding chapter passages so
 * verses are always read in full context.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands as Rung `5D` (`STORE_BATON_BIT = 0x08`) aligning `prelock_sentinel_for_trite` 1:1 with
 * Track 0 `Tryte5Trunk`, dogfooding `scripture::canon`, and preserving all `pub(super)` cache
 * contracts consumed by Mode A `cipher.rs`.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed citation syntax.
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus       | -1:ROLLBACK]`: Missing offline verse/index.
 * - `[E-SEAL-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: KJV and WEB same-verse clash.
 * - `[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unsupported translation plane.
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: Citation outside 66-book canon.
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt          | NULL:HALT  ]`: Rung-5D self-audit tripwire.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Minimal Zero-Dep Import Firewall | Z=0 FIREWALL ]------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std` collections/fs/sync, Rung-1 `error`, and Rung-5A..5C `crypto`/`canon`/`cube`.          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `store.rs` free of upward `ledger`/`study`/`rules` edges while serving Mode A & B cleanly.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to `O.2.1` with zero external crate dependencies.                   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Std FS/Sync & Rung-5A..5C Downward Imports ([MIN/REQ]) ]------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Std I/O/Cache, Error Trunks & Scripture Lower-Leaf Bindings ] - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::collections::{BTreeMap, BTreeSet};                                                                          // | || [O.2] USE_COL   ||
use std::env;                                                                                                        // | || [O.2] USE_ENV   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] USE_PATH  ||
use std::sync::{Arc, Mutex, OnceLock};                                                                               // | || [O.2] USE_SYNC  ||
use std::time::SystemTime;                                                                                           // | || [O.2] USE_TIME  ||
use super::canon::{                                                                                                  // | || [O.2] USE_CN0   ||
    CANON_SEALED, CANON_TOTAL_BOOKS, CanonicalBookSpec, lookup_canonical_book,                                       // | || [O.2] USE_CN1   ||
    validate_canonical_citation,                                                                                     // | || [O.2] USE_CN2   ||
};                                                                                                                   // | || [O.2] USE_CNE   ||
use super::crypto::{CRYPTO_SEALED, SealMode, sha256_bytes};                                                          // | || [O.2] USE_CRY   ||
use super::cube::{CUBE_SEALED, CubeCoord, ThirdKeyWitness, coord_from_ordinal};                                      // | || [O.2] USE_CUB   ||
use crate::error::{ERROR_SEALED, OmniDiagCode, Tryte5Trunk};                                                       // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Corpus Totals, 13 Barred Sentinels & DAR Code Pins | Z=0 PINS ]------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, `66` books, `31,102`/`31,115`, `BARRED_VARIANT_REFS`, radius cap & `E-SEAL-0401..6`.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees exact KJV/WEB canon counts and 13 Cross-Lock barred slots never drift across tools.      | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions against Track 0 `sentinels.toml` (`13` slots). | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Pin, Canon Counts, Barred Sentinels & E-SEAL-0401..0406 ([MIN/REQ]) ]-------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Store Bounds, 13 Barred WEB Refs & Diagnostic Presets ] - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface ABI revision pin for Rung-5D `scripture::store` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified compile-time in Block 4 `[A.1]` and stamped into [`StoreFlightCard`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt]`: Revision mismatch fails Rung-5D commit gates closed.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const STORE_INTERFACE_REV: u32 = 5;                                                                            // ==| || [PIN] REV=5     ||
/**
 * Earned intra-folder baton bit assigned to Rung-5D `store` (`0x08`).
 *
 * # Value & Invariants
 * Disjoint bit `0x08u32` inside Rung-5 `SCRIPTURE_FULL_MASK` (`0x00FF`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt]`: Withheld (`0`) whenever Proof Sheet checks fail.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const STORE_BATON_BIT: u32 = 0x08;                                                                             // ==| || [PIN] BATON=08  ||
/**
 * Canonical count of Protestant Bible books indexed by Track 3 (`66`).
 *
 * # Value & Invariants
 * Aliased directly to `CANON_TOTAL_BOOKS` (`66usize`) from Rung-5B `scripture::canon`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds]`: Citations outside the 66 books are rejected.
 */                                                                                                                  // | || [O.3] DOC_CB    ||
pub const CANONICAL_BOOK_COUNT: usize = CANON_TOTAL_BOOKS;                                                           // | || [PIN] BKS=66    ||
/**
 * Canonical KJV verse span (`31,102`).
 *
 * # Value & Invariants
 * Fixed to `31_102usize`; exact count of canonical KJV verses across all 66 books.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt]`: Locked compile-time against corpus truncation.
 */                                                                                                                  // | || [O.3] DOC_KJV   ||
pub const KJV_CANON_COUNT: usize = 31_102;                                                                           // | || [PIN] KJV=31102 ||
/**
 * Canonical WEB verse count (`31,102` canonical + `13` variant sentinels `243..=255`).
 *
 * # Value & Invariants
 * Fixed to `31_115usize` (`KJV_CANON_COUNT + PRELOCK_SENTINEL_COUNT`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt]`: Locked compile-time in Block 4 `[A.1]`.
 */                                                                                                                  // | || [O.3] DOC_WEB   ||
pub const WEB_CANON_COUNT: usize = 31_115;                                                                           // | || [PIN] WEB=31115 ||
/**
 * Number of WEB-only invariant sentinel verses barred to Split 3 Cross-Lock (`13`).
 *
 * # Value & Invariants
 * Fixed to `13usize` matching `BARRED_VARIANT_REFS.len()` and Track 0 `243..=255` trytes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt]`: Locked compile-time against Track 0 sentinel count.
 */                                                                                                                  // | || [O.3] DOC_SC    ||
pub const PRELOCK_SENTINEL_COUNT: usize = 13;                                                                        // | || [PIN] SNT=13    ||
/**
 * Maximum verse radius permitted by [`load_passage_window`] (`25` verses on each side).
 *
 * # Value & Invariants
 * Fixed to `25usize`; caps context windows to bounded chapter slices (`<= 51` verses).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds]`: Larger radii clamp cleanly to `25`.
 */                                                                                                                  // | || [O.3] DOC_MR    ||
pub const MAX_PASSAGE_WINDOW_RADIUS: usize = 25;                                                                     // | || [PIN] RAD=25    ||
/**
 * Exact 13 barred WEB invariant references (`243..=255`) from `web-variant-index.csv`.
 *
 * # Value & Invariants
 * Strictly ascending `(trite, citation)` pairs from `243` through `255` reserved exclusively for
 * Split 3 Cross-Lock and pre-lock Track 0 sentinel signaling.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0512 | Tryte5 244/0xF4 Rollback]`: Claiming these in normal KJV/WEB slots fails.
 */                                                                                                                  // | || [O.3] DOC_BAR   ||
pub const BARRED_VARIANT_REFS: [(u8, &str); 13] = [                                                                  // | || [O.3] BAR_0     ||
    (243, "1 Corinthians 16:27"),                                                                                    // | || [O.3] BAR_243   ||
    (244, "1 Peter 5:20"),                                                                                           // | || [O.3] BAR_244   ||
    (245, "1 Timothy 3:18"),                                                                                         // | || [O.3] BAR_245   ||
    (246, "2 Kings 22:53"),                                                                                          // | || [O.3] BAR_246   ||
    (247, "Amos 3:21"),                                                                                              // | || [O.3] BAR_247   ||
    (248, "Colossians 4:23"),                                                                                        // | || [O.3] BAR_248   ||
    (249, "Ezekiel 5:22"),                                                                                           // | || [O.3] BAR_249   ||
    (250, "Jonah 1:21"),                                                                                             // | || [O.3] BAR_250   ||
    (251, "Nehemiah 10:44"),                                                                                         // | || [O.3] BAR_251   ||
    (252, "Numbers 27:34"),                                                                                          // | || [O.3] BAR_252   ||
    (253, "Psalms 42:17"),                                                                                           // | || [O.3] BAR_253   ||
    (254, "Revelation 1:25"),                                                                                        // | || [O.3] BAR_254   ||
    (255, "Zechariah 2:23"),                                                                                         // | || [O.3] BAR_255   ||
];                                                                                                                   // | || [O.3] BAR_E     ||
pub use crate::error::{                                                                                              // | || [O.3] REX_D0    ||
    DIAG_SEAL_STORE_BAD_PLANE, DIAG_SEAL_STORE_BAD_REF, DIAG_SEAL_STORE_HALT,                                        // | || [O.3] REX_D1    ||
    DIAG_SEAL_STORE_MISSING_VERSE, DIAG_SEAL_STORE_OUT_OF_CANON, DIAG_SEAL_STORE_SAME_WITNESS,                       // | || [O.3] REX_D2    ||
};                                                                                                                 // ==| || [PIN] E_0406    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Witness, Sentinel, Passage Context, Cache & C-ABI Proof PODs | Z=0 ONTOLOGY ]--------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `LoadedWitness`, `PrelockSentinelSignal`, `VariantVerse`, `PassageWindow`, cache & PODs.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of `pub`/`pub(super)` store contracts while adding Bread-of-Life passage windows.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `O.4.1` defines public & cache types; `O.4.2` defines `StoreStatus`, 20B Card & 16B ProofSheet.     | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Witness, Sentinel, Passage Context & Internal Cache Types ([MIN/REQ]) ]---------------------------- | || [O.4.1] TYPES   ||
// || | - - [ Group O.4.1.a: LoadedWitness, PrelockSentinelSignal, VariantVerse, PassageWindow & Cache ] - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Loaded offline verse (or multi-verse chord) containing ASCII text and hypercube coords.
 *
 * # Fields
 * - `reference`: Canonical citation string (`Book C:V` or `+`-joined chord).
 * - `text`: Normalized pure 7-bit ASCII verse text (BOM/CRLF/footnote cleaned).
 * - `coord`: Resolved [`CubeCoord`] hypercube coordinate tag (`C<high>.<low>...`).
 *
 * # Invariants
 * `text` is guaranteed pure 7-bit ASCII with collapsed whitespace and zero BOM/CR bytes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc]`: Malformed citation fails witness loading.
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`: Missing offline verse file fails loading.
 */                                                                                                                  // | || [O.4] DOC_LW    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] LW_DRV    ||
pub struct LoadedWitness {                                                                                           // | || [O.4] LW_DEF    ||
    /**
     * Canonical citation string (`Book C:V` or `+`-joined chord).
     */                                                                                                              // | || [O.4] LW_F1     ||
    pub reference: String,                                                                                           // | || [O.4] LW_REF    ||
    /**
     * Normalized pure 7-bit ASCII verse text (BOM/CRLF/footnote cleaned).
     */                                                                                                              // | || [O.4] LW_F2     ||
    pub text: String,                                                                                                // | || [O.4] LW_TXT    ||
    /**
     * Resolved hypercube coordinate tag (`C<high>.<low>...`).
     */                                                                                                              // | || [O.4] LW_F3     ||
    pub coord: CubeCoord,                                                                                            // | || [O.4] LW_CRD    ||
}                                                                                                                    // | || [O.4] LW_END    ||
/**
 * Diagnostic pre-lock sentinel signal (`243..=255`) aligned 1:1 with Track 0 `sentinels.toml`.
 *
 * # Fields
 * - `trite`: Out-of-band Tryte5 octet value (`243..=255` / `0xF3..=0xFF`).
 * - `symbol`: Track 0 ABI sentinel symbol (e.g., `SENTINEL_PROCEED`, `TRAP_PARITY_CRC`).
 * - `band`: Track 0 sentinel band (`quad_control`, `escape_frame`, `hardware_trap`,
 *   `void_ceiling`).
 * - `t4_state`: Quad-State T4 posture (`+1:PROCEED`, `0:AWAIT`, `-1:ROLLBACK`, `NULL:HALT`).
 * - `recoverable`: Whether this sentinel band is deterministically recoverable.
 * - `reference`: Canonical WEB variant citation bound to this trite slot.
 * - `meaning`: Plain-English Track 0 diagnostic meaning before locking.
 *
 * # Invariants
 * `trite` lies strictly in `243..=255` matching [`BARRED_VARIANT_REFS`] 1:1.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0512 | Tryte5 244/0xF4 Rollback]`: Guards barred slots against non-CrossLock claims.
 */                                                                                                                  // | || [O.4] DOC_PSN   ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] PSN_DRV   ||
pub struct PrelockSentinelSignal {                                                                                   // | || [O.4] PSN_DEF   ||
    /**
     * Out-of-band Tryte5 octet value (`243..=255` / `0xF3..=0xFF`).
     */                                                                                                              // | || [O.4] PSN_F1    ||
    pub trite: u8,                                                                                                   // | || [O.4] PSN_TR    ||
    /**
     * Track 0 ABI sentinel symbol (e.g., `SENTINEL_PROCEED`, `TRAP_PARITY_CRC`).
     */                                                                                                              // | || [O.4] PSN_F2    ||
    pub symbol: &'static str,                                                                                        // | || [O.4] PSN_SYM   ||
    /**
     * Track 0 sentinel band (`quad_control`, `escape_frame`, `hardware_trap`, `void_ceiling`).
     */                                                                                                              // | || [O.4] PSN_F3    ||
    pub band: &'static str,                                                                                          // | || [O.4] PSN_BND   ||
    /**
     * Quad-State T4 posture (`+1:PROCEED`, `0:AWAIT`, `-1:ROLLBACK`, `NULL:HALT`).
     */                                                                                                              // | || [O.4] PSN_F4    ||
    pub t4_state: &'static str,                                                                                      // | || [O.4] PSN_T4    ||
    /**
     * Whether this sentinel band is deterministically recoverable.
     */                                                                                                              // | || [O.4] PSN_F5    ||
    pub recoverable: bool,                                                                                           // | || [O.4] PSN_REC   ||
    /**
     * Canonical WEB variant citation bound to this trite slot.
     */                                                                                                              // | || [O.4] PSN_F6    ||
    pub reference: String,                                                                                           // | || [O.4] PSN_REF   ||
    /**
     * Plain-English Track 0 diagnostic meaning before locking.
     */                                                                                                              // | || [O.4] PSN_F7    ||
    pub meaning: &'static str,                                                                                       // | || [O.4] PSN_MNG   ||
}                                                                                                                    // | || [O.4] PSN_END   ||
/**
 * Single WEB-only variant entry (`243..=255`) loaded from `web-variant-index.csv`.
 *
 * # Fields
 * - `trite`: Spare tryte slot (`243..=255` / `0xF3..=0xFF`).
 * - `book`: Canonical book name.
 * - `chapter`: 1-based chapter number.
 * - `verse`: 1-based verse number.
 * - `summary`: Manuscript/variant summary from Track 3 index.
 *
 * # Invariants
 * Exactly 13 variant entries exist in canonical Track 3 WEB indexes (`243..=255`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`: Empty vector returned if variant CSV is absent.
 */                                                                                                                  // | || [O.4] DOC_VV    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] VV_DRV    ||
pub struct VariantVerse {                                                                                            // | || [O.4] VV_DEF    ||
    /**
     * Spare tryte slot (`243..=255` / `0xF3..=0xFF`).
     */                                                                                                              // | || [O.4] VV_F1     ||
    pub trite: u8,                                                                                                   // | || [O.4] VV_TR     ||
    /**
     * Canonical book name.
     */                                                                                                              // | || [O.4] VV_F2     ||
    pub book: String,                                                                                                // | || [O.4] VV_BK     ||
    /**
     * 1-based chapter number.
     */                                                                                                              // | || [O.4] VV_F3     ||
    pub chapter: usize,                                                                                              // | || [O.4] VV_CH     ||
    /**
     * 1-based verse number.
     */                                                                                                              // | || [O.4] VV_F4     ||
    pub verse: usize,                                                                                                // | || [O.4] VV_VS     ||
    /**
     * Manuscript/variant summary from Track 3 index.
     */                                                                                                              // | || [O.4] VV_F5     ||
    pub summary: String,                                                                                             // | || [O.4] VV_SUM    ||
}                                                                                                                    // | || [O.4] VV_END    ||
/**
 * Single verse entry inside a [`PassageWindow`] loaded for contextual Bible reading.
 *
 * # Fields
 * - `verse`: 1-based verse number within the chapter.
 * - `reference`: Canonical reference (`"John 6:35"`).
 * - `text`: Normalized pure 7-bit ASCII verse text.
 * - `coord`: Resolved [`CubeCoord`] hypercube coordinate address.
 *
 * # Invariants
 * Ordered strictly ascending by `verse` inside [`PassageWindow::verses`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`: Unreadable verse files fail passage loading.
 */                                                                                                                  // | || [O.4] DOC_PV    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] PV_DRV    ||
pub struct PassageVerse {                                                                                            // | || [O.4] PV_DEF    ||
    /**
     * 1-based verse number within the chapter.
     */                                                                                                              // | || [O.4] PV_F1     ||
    pub verse: usize,                                                                                                // | || [O.4] PV_NUM    ||
    /**
     * Canonical reference (`"John 6:35"`).
     */                                                                                                              // | || [O.4] PV_F2     ||
    pub reference: String,                                                                                           // | || [O.4] PV_REF    ||
    /**
     * Normalized pure 7-bit ASCII verse text.
     */                                                                                                              // | || [O.4] PV_F3     ||
    pub text: String,                                                                                                // | || [O.4] PV_TXT    ||
    /**
     * Resolved hypercube coordinate address.
     */                                                                                                              // | || [O.4] PV_F4     ||
    pub coord: CubeCoord,                                                                                            // | || [O.4] PV_CRD    ||
}                                                                                                                    // | || [O.4] PV_END    ||
/**
 * Contiguous chapter passage window loaded offline for Word-First contextual Scripture reading.
 *
 * # Fields
 * - `translation`: Active translation plane (`"KJV"` or `"WEB"`).
 * - `book`: Canonical book name (`"John"`, `"Psalms"`, etc.).
 * - `chapter`: 1-based chapter number.
 * - `center_verse`: Focal verse number around which the window was centered.
 * - `start_verse`, `end_verse`: Inclusive first and last verse numbers in `verses`.
 * - `verses`: Ordered contiguous [`PassageVerse`] entries present on disk.
 *
 * # Invariants
 * `start_verse <= center_verse <= end_verse` and window radius never exceeds `25`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc]`: Unsupported translation rejected cleanly.
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds]`: Out-of-canon book/chapter rejected cleanly.
 */                                                                                                                  // | || [O.4] DOC_PW    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] PW_DRV    ||
pub struct PassageWindow {                                                                                           // | || [O.4] PW_DEF    ||
    /**
     * Active translation plane (`"KJV"` or `"WEB"`).
     */                                                                                                              // | || [O.4] PW_F1     ||
    pub translation: String,                                                                                         // | || [O.4] PW_TR     ||
    /**
     * Canonical book name (`"John"`, `"Psalms"`, etc.).
     */                                                                                                              // | || [O.4] PW_F2     ||
    pub book: String,                                                                                                // | || [O.4] PW_BK     ||
    /**
     * 1-based chapter number.
     */                                                                                                              // | || [O.4] PW_F3     ||
    pub chapter: usize,                                                                                              // | || [O.4] PW_CH     ||
    /**
     * Focal verse number around which the window was centered (`1` for whole-chapter reads).
     */                                                                                                              // | || [O.4] PW_F4     ||
    pub center_verse: usize,                                                                                         // | || [O.4] PW_CTR    ||
    /**
     * First verse number included in `verses`.
     */                                                                                                              // | || [O.4] PW_F5     ||
    pub start_verse: usize,                                                                                          // | || [O.4] PW_ST     ||
    /**
     * Last verse number included in `verses`.
     */                                                                                                              // | || [O.4] PW_F6     ||
    pub end_verse: usize,                                                                                            // | || [O.4] PW_EN     ||
    /**
     * Ordered contiguous verses present on disk within `start_verse..=end_verse`.
     */                                                                                                              // | || [O.4] PW_F7     ||
    pub verses: Vec<PassageVerse>,                                                                                   // | || [O.4] PW_VS     ||
}                                                                                                                    // | || [O.4] PW_END    ||
/**
 * Canonical `(book, chapter, verse)` lookup key shared with sibling `scripture::cipher`.
 */                                                                                                                  // | || [O.4] DOC_OK    ||
pub(super) type OrdinalKey = (String, usize, usize);                                                                 // | || [O.4] TY_OK     ||
/**
 * Native `(ordinal, book, chapter, verse)` row shared with sibling `scripture::cipher`.
 */                                                                                                                  // | || [O.4] DOC_OR    ||
pub(super) type OrdinalRow = (usize, String, usize, usize);                                                          // | || [O.4] TY_OR     ||
type StoreStamp = (u64, Option<SystemTime>);                                                                         // | || [O.4] TY_ST     ||
type StoreCacheSig = (StoreStamp, StoreStamp, StoreStamp, StoreStamp);                                               // | || [O.4] TY_SIG    ||
type StoreCacheEntry = (StoreCacheSig, Arc<ScriptureStoreCache>);                                                    // | || [O.4] TY_ENT    ||
type StoreCacheMap = BTreeMap<PathBuf, StoreCacheEntry>;                                                             // | || [O.4] TY_MAP    ||
type VerseTextCache = BTreeMap<PathBuf, (StoreStamp, String)>;                                                       // | || [O.4] TY_VTC    ||
/**
 * Mtime-keyed process cache for Track 3 KJV/WEB CSV indexes and normalized verse texts.
 *
 * # Fields
 * - `root`: Canonical Track 3 Scripture root directory path.
 * - `kjv_lookup`, `web_lookup`: Lazily initialized citation-to-ordinal maps.
 * - `kjv_rows`, `web_rows`, `canon_web_rows`: Lazily parsed ordinal tables.
 * - `variants`: Lazily loaded 13-entry WEB variant sentinel list.
 * - `verse_texts`: Mutex-guarded per-file mtime-stamped normalized ASCII verse cache.
 *
 * # Invariants
 * Invalidates automatically whenever any of the 4 CSV index file sizes or mtimes change.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`: Cached `Err(String)` surfaces missing CSV files.
 */                                                                                                                  // | || [O.4] DOC_SC    ||
pub(super) struct ScriptureStoreCache {                                                                              // | || [O.4] SC_DEF    ||
    /**
     * Canonical Track 3 Scripture store root directory.
     */                                                                                                              // | || [O.4] SC_DRT    ||
    root: PathBuf,                                                                                                   // | || [O.4] SC_RT     ||
    /**
     * Lazily loaded KJV `(book, chapter, verse) -> ordinal` index.
     */                                                                                                              // | || [O.4] SC_DKL    ||
    kjv_lookup: OnceLock<Result<BTreeMap<OrdinalKey, usize>, String>>,                                               // | || [O.4] SC_KL     ||
    /**
     * Lazily loaded WEB `(book, chapter, verse) -> ordinal` index.
     */                                                                                                              // | || [O.4] SC_DWL    ||
    web_lookup: OnceLock<Result<BTreeMap<OrdinalKey, usize>, String>>,                                               // | || [O.4] SC_WL     ||
    /**
     * Lazily loaded native KJV ordinal rows (`1..=31102`).
     */                                                                                                              // | || [O.4] SC_DKR    ||
    kjv_rows: OnceLock<Result<Vec<OrdinalRow>, String>>,                                                             // | || [O.4] SC_KR     ||
    /**
     * Lazily loaded native WEB ordinal rows (`1..=31115`).
     */                                                                                                              // | || [O.4] SC_DWR    ||
    web_rows: OnceLock<Result<Vec<OrdinalRow>, String>>,                                                             // | || [O.4] SC_WR     ||
    /**
     * Lazily loaded canonical WEB ordinal rows excluding the 13 barred variants.
     */                                                                                                              // | || [O.4] SC_DCW    ||
    canon_web_rows: OnceLock<Result<Vec<OrdinalRow>, String>>,                                                       // | || [O.4] SC_CW     ||
    /**
     * Lazily loaded Track 3 `web-variant-index.csv` sentinel table.
     */                                                                                                              // | || [O.4] SC_DVR    ||
    variants: OnceLock<Vec<VariantVerse>>,                                                                           // | || [O.4] SC_VR     ||
    /**
     * Mtime-guarded cache of normalized pure 7-bit ASCII verse files.
     */                                                                                                              // | || [O.4] SC_DVT    ||
    verse_texts: Mutex<VerseTextCache>,                                                                              // | || [O.4] SC_VT     ||
}                                                                                                                    // | || [O.4] SC_END    ||
static SCRIPTURE_STORE_CACHE: OnceLock<Mutex<StoreCacheMap>> = OnceLock::new();                                      // | || [O.4] SC_STAT   ||
// || | ---[ O.4.2: StoreStatus, 20B Flight Card & 16B Proof Sheet PODs ([STD]) ]-------------------------------------- | || [O.4.2] PODS    ||
// || | - - [ Group O.4.2.a: StoreStatus, 20B StoreFlightCard & 16B StoreProofSheet ] - - - - - - - - - - - - - - - -   | || [GRP] O.4.2.a   ||
/**
 * Quad-state T4 outcome for Rung-5D `scripture::store` validation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (1)`: Citation syntax, canon bounds, and witness distinctness verified.
 * - `Await (0)`: Optional store probe resting cleanly at standby.
 * - `Rollback (-1)`: Malformed citation, out-of-canon chapter, or same-verse clash.
 * - `Halt (-2)`: Static caliper or store self-audit tripwire failed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte discriminant (`size = 1`, `align = 1`).
 *
 * # Invariants
 * Monotone T4 ordering (`-2 < -1 < 0 < +1`) for Proof Sheet aggregation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0401..0405 | Tryte5 248/249/251]`: Mapped to `Rollback`.
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt]`: Mapped to `Halt`.
 */                                                                                                                  // | || [O.4] DOC_SS    ||
#[repr(i8)]                                                                                                          // | || [O.4] SS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] SS_DRV    ||
pub enum StoreStatus {                                                                                               // | || [O.4] SS_DEF    ||
    /**
     * Citation syntax, canon bounds, and witness distinctness verified (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] SS_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Optional store probe resting cleanly at standby (`0:AWAIT`).
     */                                                                                                              // | || [O.4] SS_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Malformed citation, out-of-canon chapter, or same-verse clash (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] SS_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Static caliper or store self-audit tripwire failed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] SS_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] SS_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Store Flight Card POD emitted in Block 5 `[C.1]`.
 *
 * # Fields
 * - `rev`: Interface revision pin (`STORE_INTERFACE_REV == 5`).
 * - `baton_mask`: Earned Rung-5D baton bit (`0x08`, else `0`).
 * - `kjv_count`: Canonical KJV verse span (`31,102`).
 * - `dar_code`: Zero when clean, else DAR subcode (`401..=406`).
 * - `book_count`, `sentinel_count`, `max_radius`: Store ceilings (`66`, `13`, `25`).
 * - `tryte5_trunk`: Track 0 aligned Tryte5 sentinel trunk byte (`243..=255`).
 * - `macro_cpi`, `micro_si`: Macro CPI- and Micro -SI rails.
 * - `reserved0`, `reserved`: Explicit zero padding bytes locking `20`-byte size.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes (`4 + 4 + 2 + 2 + 8 * 1`), alignment `4`, zero padding.
 *
 * # Invariants
 * Size pinned by Block 4 `[A.1]` compile-time assert; `reserved0 == 0` and `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0401..0406 | Tryte5 243/248/249/251]`: Encoded in `dar_code` and `tryte5_trunk`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct StoreFlightCard {                                                                                         // | || [O.4] FC_DEF    ||
    /**
     * Interface revision pin (`STORE_INTERFACE_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /**
     * Earned Rung-5D baton bit (`STORE_BATON_BIT = 0x08`, else `0`).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * Canonical KJV verse span (`KJV_CANON_COUNT as u16 == 31102`).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub kjv_count: u16,                                                                                              // | || [POD] KJV       ||
    /**
     * Zero when clean, else DAR subcode (`401..=406`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub dar_code: u16,                                                                                               // | || [POD] DAR       ||
    /**
     * Canonical book count (`66`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub book_count: u8,                                                                                              // | || [POD] BOOKS     ||
    /**
     * Track 0 barred WEB variant sentinel count (`13`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub sentinel_count: u8,                                                                                          // | || [POD] SNT       ||
    /**
     * Maximum passage context window radius (`25`).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub max_radius: u8,                                                                                              // | || [POD] RAD       ||
    /**
     * Track 0 aligned Tryte5 sentinel trunk byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRUNK     ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F9     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_F10    ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Explicit zero alignment pad `0` locking exact 20-byte ABI size.
     */                                                                                                              // | || [O.4] FC_F11    ||
    pub reserved0: u8,                                                                                               // | || [POD] PAD0      ||
    /**
     * Explicit zero alignment pad `1` locking exact 20-byte ABI size.
     */                                                                                                              // | || [O.4] FC_F12    ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Store Proof Sheet POD synthesized in Block 4 `[A.5]`.
 *
 * # Fields
 * - `earned_baton`: Earned Rung-5D baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 hold).
 * - `escalation_code`: Zero when clean, else DAR subcode (`401..=406`).
 * - `sec1_verify`, `sec2_validate`, `sec3_triad`, `sec4_emerge`: Per-section T4 verdicts.
 * - `validity`, `soundness`, `t4_verdict`: Formal validity, live soundness, monotone meet.
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes (`4 + 2 + 2 + 8 * 1`), alignment `4`, zero hidden padding.
 *
 * # Invariants
 * Size pinned by Block 4 `[A.1]` compile-time assert; `earned_baton == 0` on any failure.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0401..0406 | Tryte5 243/248/249/251]`: Encoded in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct StoreProofSheet {                                                                                         // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-5D baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR subcode (`401..=406`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers and downward seals verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 store and Tryte5 sentinel self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 live witness/citation probe verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent readiness invariant verdict (`+1`, `0`, `-1`, or `-2`).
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
// ||   : For Everyday Builders: Locks KJV/WEB verse counts, the 13 special sentinel verses, and safe passage window    : || [O.5] HUMAN     ||
// ||   :   limits upfront before any offline Bible file is opened.                                                     : || [O.5] HUMAN+    ||
// ||   : For Intermediate Developers: Publishes `LoadedWitness`, `PrelockSentinelSignal`, `VariantVerse`,              : || [O.5] INTERMED  ||
// ||   :   `PassageVerse`, `PassageWindow`, `ScriptureStoreCache`, and `E-SEAL-0401..0406` diagnostic presets cleanly. : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5D (`0x08`) store ontology interlocking downward on `error`,       : || [O.5] ENGINE    ||
// ||   :   `crypto`, `canon`, and `cube` with 1:1 `pub(super)` Mode-A `cipher.rs` cache layout compatibility.          : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Track 3 Sentinels, Cache & Passage Store  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Sentinels/Refs | [B.2] Cache & Witness | [B.3] Passages | [B.4] WHY/Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Sentinels & Refs: `prelock_sentinel_for_trite`, discovery, normalize & citations.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Cache & Witness : `ScriptureStoreCache`, CSV tables, `load_witness_from_store`.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Passage Context : `load_passage_window`, `load_chapter_passage` & status eval.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate: Pure Track 3 offline I/O engine with zero private cipher keys.   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Track 0 Tryte5 Sentinels, Discovery, Normalization & Citation Parsing | Z=0 STORE CORE ]------+ || [B.1] CORE      ||
// || | DOC: WHAT - Aligns 13 barred sentinels with `Tryte5Trunk`, discovers Track 3 roots & normalizes citations/text. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods Rung-1 `Tryte5Trunk` and Rung-5B `canon` so sentinel/book drift is structurally impossible.| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure ASCII citation parser + `LoadedWitness::txt_paths` + Track 0 `VX02` binary ordinal verifier.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Sentinels, Path Discovery, Text Cleaning & Citation Parsers ([MIN/REQ]) ]-------------------------- | || [B.1.1] SNT_FNS ||
// || | - - [ Group B.1.1.a: `LoadedWitness`, Tryte5 Sentinels, Discovery & Normalization ] - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
impl LoadedWitness {                                                                                                 // | || [B.1] IMPL_LW   ||
    /**
     * Resolves direct `.txt` verse file path(s) under `scripture_root/<translation>/`.
     *
     * # Arguments
     * - `self`: `LoadedWitness` carrying a single or `+`-joined chord `reference`.
     * - `scripture_root`: Root directory of Track 3 Scripture on disk.
     * - `translation`: Translation plane folder (`"KJV"` or `"WEB"`).
     *
     * # Returns
     * - `Vec<PathBuf>` containing one resolved `Verse_<V>.txt` path per parseable chord member.
     *
     * # Panics & Invariants
     * - Never panics; skips malformed segments without mutating `self`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unparseable refs skipped.
     * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Resolved paths checked on read.
     */                                                                                                              // | || [B.1] DOC_TP    ||
    #[must_use]                                                                                                      // | || [B.1] MU_TP     ||
    pub fn txt_paths(&self, scripture_root: &Path, translation: &str) -> Vec<PathBuf> {                              // | || [B.1] FN_TP     ||
        let mut out = Vec::new();                                                                                    // | || [B.1] TP_OUT    ||
        for part in self.reference.split('+').map(str::trim).filter(|s| !s.is_empty()) {                             // | || [B.1] TP_LP     ||
            if let Ok((book, chap, verse)) = parse_single_citation(part) {                                           // | || [B.1] TP_PR     ||
                out.push(resolve_verse_txt_path(scripture_root, translation, &book, chap, verse));                   // | || [B.1] TP_PSH    ||
            }                                                                                                        // | || [B.1] TP_PE     ||
        }                                                                                                            // | || [B.1] TP_LE     ||
        out                                                                                                        // ==| || [B.1] TP_RET    ||
    }                                                                                                                // | || [B.1] FN_TPE    ||
}                                                                                                                    // | || [B.1] IMPL_LWE  ||
/**
 * Returns `true` when `book_num` lies inside the canonical `1..=66` Bible book index.
 *
 * # Arguments
 * - `book_num`: 1-based canonical book ordinal to check.
 *
 * # Returns
 * - `true` iff `1 <= book_num <= CANONICAL_BOOK_COUNT` (`66`).
 *
 * # Panics & Invariants
 * - Never panics; pure zero-heap `const fn`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Out-of-canon book bounds.
 */                                                                                                                  // | || [B.1] DOC_CBN   ||
#[must_use]                                                                                                          // | || [B.1] MU_CBN    ||
pub const fn is_canonical_book_number(book_num: usize) -> bool {                                                     // | || [B.1] FN_CBN    ||
    book_num >= 1 && book_num <= CANONICAL_BOOK_COUNT                                                              // ==| || [B.1] CBN_RET   ||
}                                                                                                                    // | || [B.1] FN_CBNE   ||
/**
 * Maps a Tryte5 out-of-band sentinel byte (`243..=255`) to Track 0 `sentinels.toml` semantics,
 * deriving `symbol`, `t4_state`, and `recoverable` directly from Rung-1 `Tryte5Trunk`.
 *
 * # Arguments
 * - `trite`: Raw Tryte5 sentinel byte expected in `243..=255`.
 *
 * # Returns
 * - `Some(PrelockSentinelSignal)` for `243..=255`, or `None` for normal cube slots `0..243`.
 *
 * # Panics & Invariants
 * - Never panics; table indices align 1:1 with `BARRED_VARIANT_REFS` (`13` sentinels).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Sentinel parity checked in Block 4.
 */                                                                                                                  // | || [B.1] DOC_PS    ||
#[must_use]                                                                                                          // | || [B.1] MU_PS     ||
pub fn prelock_sentinel_for_trite(trite: u8) -> Option<PrelockSentinelSignal> {                                      // | || [B.1] FN_PS     ||
    let trunk = Tryte5Trunk::from_u8(trite)?;                                                                        // | || [B.1] PS_TRK    ||
    let idx = trite.checked_sub(243)? as usize;                                                                      // | || [B.1] PS_IX     ||
    let (_, reference) = *BARRED_VARIANT_REFS.get(idx)?;                                                             // | || [B.1] PS_RF     ||
    let (band, meaning) = match trite {                                                                              // | || [B.1] PS_M      ||
        243 => ("quad_control", "Terminal fault or freeze-guard boundary"),                                          // | || [B.1] PS_243    ||
        244 => ("quad_control", "Deterministic state rewind or reverse-walk check"),                                 // | || [B.1] PS_244    ||
        245 => ("quad_control", "Synchronous hold or operator deliberation gate"),                                   // | || [B.1] PS_245    ||
        246 => ("quad_control", "Verified forward continuation witness"),                                            // | || [B.1] PS_246    ||
        247 => ("escape_frame", "Multi-tryte frame or cross-domain escape boundary"),                                // | || [B.1] PS_247    ||
        248 => ("hardware_trap", "Alignment or physical memory bus trap"),                                           // | || [B.1] PS_248    ||
        249 => ("hardware_trap", "Capability slice or range bounds check"),                                          // | || [B.1] PS_249    ||
        250 => ("hardware_trap", "Interrupt or preemption boundary"),                                                // | || [B.1] PS_250    ||
        251 => ("hardware_trap", "Bit-rot, ECC, or hash/CRC parity check"),                                          // | || [B.1] PS_251    ||
        252 => ("hardware_trap", "Deadline budget or livelock watchdog check"),                                      // | || [B.1] PS_252    ||
        253 => ("hardware_trap", "Thermal envelope or brown-out throttle"),                                          // | || [B.1] PS_253    ||
        254 => ("hardware_trap", "Reserved future ISA silicon trap"),                                                // | || [B.1] PS_254    ||
        255 => ("void_ceiling", "Uninitialized 0xFF poison or void ceiling"),                                        // | || [B.1] PS_255    ||
        _ => return None,                                                                                            // | || [B.1] PS_NO     ||
    };                                                                                                               // | || [B.1] PS_ME     ||
    Some(PrelockSentinelSignal {                                                                                     // | || [B.1] PS_LIT    ||
        trite,                                                                                                       // | || [B.1] PS_L0     ||
        symbol: trunk.short_symbol(),                                                                                // | || [B.1] PS_L1     ||
        band,                                                                                                        // | || [B.1] PS_L2     ||
        t4_state: trunk.t4_state_token(),                                                                            // | || [B.1] PS_L3     ||
        recoverable: trunk.is_recoverable(),                                                                         // | || [B.1] PS_L4     ||
        reference: reference.to_string(),                                                                            // | || [B.1] PS_L5     ||
        meaning,                                                                                                     // | || [B.1] PS_L6     ||
    })                                                                                                             // ==| || [B.1] PS_RET    ||
}                                                                                                                    // | || [B.1] FN_PSE    ||
/**
 * Returns `PrelockSentinelSignal` when `citation` (or any chord member) matches one of the
 * 13 barred `243..=255` WEB invariant references.
 *
 * # Arguments
 * - `citation`: Single or `+`-joined Scripture reference string to inspect.
 *
 * # Returns
 * - `Some(PrelockSentinelSignal)` when a barred Tryte5 sentinel verse is cited, else `None`.
 *
 * # Panics & Invariants
 * - Never panics; normalizes citations case-insensitively before subset matching.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Guards Split 3 barred slots.
 */                                                                                                                  // | || [B.1] DOC_BV    ||
#[must_use]                                                                                                          // | || [B.1] MU_BV     ||
pub fn barred_variant_signal_for_ref(citation: &str) -> Option<PrelockSentinelSignal> {                              // | || [B.1] FN_BV     ||
    let cited = normalize_citation_set(citation);                                                                    // | || [B.1] BV_CT     ||
    for (trite, bref) in BARRED_VARIANT_REFS {                                                                       // | || [B.1] BV_LP     ||
        let bset = normalize_citation_set(bref);                                                                     // | || [B.1] BV_BS     ||
        if !bset.is_empty() && bset.is_subset(&cited) {                                                              // | || [B.1] BV_SUB    ||
            return prelock_sentinel_for_trite(trite);                                                                // | || [B.1] BV_OK     ||
        }                                                                                                            // | || [B.1] BV_SE     ||
    }                                                                                                                // | || [B.1] BV_LE     ||
    None                                                                                                           // ==| || [B.1] BV_RET    ||
}                                                                                                                    // | || [B.1] FN_BVE    ||
/**
 * Discovers the offline Track 3 (or legacy Track 4) Scripture store on disk.
 *
 * # Arguments
 * - None (reads `OMNICODE_SCRIPTURE_DIR`, `current_dir()`, and `CARGO_MANIFEST_DIR` ancestors).
 *
 * # Returns
 * - `Some(PathBuf)` pointing to a directory containing both `KJV/` and `WEB/`, else `None`.
 *
 * # Panics & Invariants
 * - Never panics; strictly read-only ancestor walk with zero network calls.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: `None` when Track 3 store absent.
 */                                                                                                                  // | || [B.1] DOC_DR    ||
#[must_use]                                                                                                          // | || [B.1] MU_DR     ||
pub fn discover_scripture_root() -> Option<PathBuf> {                                                                // | || [B.1] FN_DR     ||
    if let Ok(explicit) = env::var("OMNICODE_SCRIPTURE_DIR") {                                                       // | || [B.1] DR_ENV    ||
        let p = PathBuf::from(explicit);                                                                             // | || [B.1] DR_P      ||
        if p.join("KJV").is_dir() && p.join("WEB").is_dir() { return Some(p); }                                      // | || [B.1] DR_OK     ||
    }                                                                                                                // | || [B.1] DR_EE     ||
    let t3_rel = "<TRACK 3> : {Storage, VFS & Grounded Memory}/bedrock/scripture";                                   // | || [B.1] DR_T3     ||
    let t4_rel = "<TRACK 4> : {Variable Storage & Episodic Memory}/scripture";                                       // | || [B.1] DR_T4     ||
    let mut seeds = Vec::new();                                                                                      // | || [B.1] DR_SD     ||
    if let Ok(cwd) = env::current_dir() { seeds.push(cwd); }                                                         // | || [B.1] DR_CW     ||
    seeds.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));                                                           // | || [B.1] DR_MD     ||
    for rel in [t3_rel, t4_rel] {                                                                                    // | || [B.1] DR_L1     ||
        for start in &seeds {                                                                                        // | || [B.1] DR_L2     ||
            for anc in start.ancestors() {                                                                           // | || [B.1] DR_L3     ||
                for cand in [anc.join(rel), anc.join("omnicode").join(rel)] {                                        // | || [B.1] DR_L4     ||
                    if cand.join("KJV").is_dir() && cand.join("WEB").is_dir() { return Some(cand); }                 // | || [B.1] DR_HIT    ||
                }                                                                                                    // | || [B.1] DR_L4E    ||
            }                                                                                                        // | || [B.1] DR_L3E    ||
        }                                                                                                            // | || [B.1] DR_L2E    ||
    }                                                                                                                // | || [B.1] DR_L1E    ||
    None                                                                                                           // ==| || [B.1] DR_RET    ||
}                                                                                                                    // | || [B.1] FN_DRE    ||
/**
 * Discovers default Track 7 ledger path `validator/ledger/scripture_hash_ledger.toml`.
 *
 * # Arguments
 * - None (walks ancestors of `current_dir()` and `CARGO_MANIFEST_DIR`).
 *
 * # Returns
 * - `Some(PathBuf)` when the active ledger file is found on disk, else `None`.
 *
 * # Panics & Invariants
 * - Never panics; strictly read-only filesystem probe.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: `None` when ledger path missing.
 */                                                                                                                  // | || [B.1] DOC_DL    ||
#[must_use]                                                                                                          // | || [B.1] MU_DL     ||
pub fn discover_default_ledger_path() -> Option<PathBuf> {                                                           // | || [B.1] FN_DL     ||
    let rel = "validator/ledger/scripture_hash_ledger.toml";                                                         // | || [B.1] DL_RL     ||
    let t7 = "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}";                                                // | || [B.1] DL_T7     ||
    let mut seeds = Vec::new();                                                                                      // | || [B.1] DL_SD     ||
    if let Ok(cwd) = env::current_dir() { seeds.push(cwd); }                                                         // | || [B.1] DL_CW     ||
    seeds.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));                                                           // | || [B.1] DL_MD     ||
    for start in seeds {                                                                                             // | || [B.1] DL_L1     ||
        for anc in start.ancestors() {                                                                               // | || [B.1] DL_L2     ||
            for cand in [                                                                                            // | || [B.1] DL_L3     ||
                anc.join(rel),                                                                                       // | || [B.1] DL_C0     ||
                anc.join(t7).join(rel),                                                                              // | || [B.1] DL_C1     ||
                anc.join("omnicode").join(t7).join(rel),                                                             // | || [B.1] DL_C2     ||
            ] {                                                                                                      // | || [B.1] DL_C3     ||
                if cand.is_file() { return Some(cand); }                                                             // | || [B.1] DL_HIT    ||
            }                                                                                                        // | || [B.1] DL_L3E    ||
        }                                                                                                            // | || [B.1] DL_L2E    ||
    }                                                                                                                // | || [B.1] DL_L1E    ||
    None                                                                                                           // ==| || [B.1] DL_RET    ||
}                                                                                                                    // | || [B.1] FN_DLE    ||
/**
 * Strips BOM, CR/LF, `{...}` WEB notes, smart quotes, and multi-spaces into pure 7-bit ASCII.
 *
 * # Arguments
 * - `raw`: Raw verse text read from Track 3 `.txt` files or parallel CSV rows.
 *
 * # Returns
 * - Trimmed single-spaced 7-bit ASCII `String` suitable for deterministic ALGO-02 hashing.
 *
 * # Panics & Invariants
 * - Never panics; nested `{...}` footnotes saturate cleanly at depth `0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Normalization verified in Block 4.
 */                                                                                                                  // | || [B.1] DOC_NV    ||
#[must_use]                                                                                                          // | || [B.1] MU_NV     ||
pub fn normalize_verse_text(raw: &str) -> String {                                                                   // | || [B.1] FN_NV     ||
    let cleaned = raw                                                                                                // | || [B.1] NV_CL0    ||
        .trim_start_matches('\u{feff}')                                                                              // | || [B.1] NV_CL1    ||
        .replace("\r\n", " ")                                                                                        // | || [B.1] NV_CL2    ||
        .replace(['\r', '\n'], " ");                                                                                 // | || [B.1] NV_CL     ||
    let mut no_notes = String::with_capacity(cleaned.len());                                                         // | || [B.1] NV_NN     ||
    let mut depth = 0usize;                                                                                          // | || [B.1] NV_DP     ||
    for ch in cleaned.chars() {                                                                                      // | || [B.1] NV_LP     ||
        match ch {                                                                                                   // | || [B.1] NV_M      ||
            '{' => depth += 1,                                                                                       // | || [B.1] NV_OB     ||
            '}' => depth = depth.saturating_sub(1),                                                                  // | || [B.1] NV_CB     ||
            _ if depth == 0 => {                                                                                     // | || [B.1] NV_CH     ||
                let ascii = match ch {                                                                               // | || [B.1] NV_AM     ||
                    '\u{2018}' | '\u{2019}' => '\'',                                                                 // | || [B.1] NV_SQ     ||
                    '\u{201C}' | '\u{201D}' => '"',                                                                  // | || [B.1] NV_DQ     ||
                    '\u{2013}' | '\u{2014}' => '-',                                                                  // | || [B.1] NV_DH     ||
                    c if c.is_ascii() => c,                                                                          // | || [B.1] NV_AS     ||
                    _ => ' ',                                                                                        // | || [B.1] NV_SP     ||
                };                                                                                                   // | || [B.1] NV_AME    ||
                no_notes.push(ascii);                                                                                // | || [B.1] NV_PSH    ||
            }                                                                                                        // | || [B.1] NV_CHE    ||
            _ => {}                                                                                                  // | || [B.1] NV_OT     ||
        }                                                                                                            // | || [B.1] NV_ME     ||
    }                                                                                                                // | || [B.1] NV_LE     ||
    let mut collapsed = String::with_capacity(no_notes.len());                                                       // | || [B.1] NV_CP     ||
    let mut prev_space = true;                                                                                       // | || [B.1] NV_PS     ||
    for ch in no_notes.chars() {                                                                                     // | || [B.1] NV_L2     ||
        if ch.is_ascii_whitespace() {                                                                                // | || [B.1] NV_WS     ||
            if !prev_space { collapsed.push(' '); }                                                                  // | || [B.1] NV_W1     ||
            prev_space = true;                                                                                       // | || [B.1] NV_W2     ||
        } else {                                                                                                     // | || [B.1] NV_EL     ||
            collapsed.push(ch);                                                                                      // | || [B.1] NV_W3     ||
            prev_space = false;                                                                                      // | || [B.1] NV_W4     ||
        }                                                                                                            // | || [B.1] NV_WSE    ||
    }                                                                                                                // | || [B.1] NV_L2E    ||
    collapsed.trim().to_string()                                                                                   // ==| || [B.1] NV_RET    ||
}                                                                                                                    // | || [B.1] FN_NVE    ||
/**
 * Parses one citation (`"Proverbs 22:28"`, `"1 Thessalonians 5:21"`) into `(book, chapter, verse)`.
 *
 * # Arguments
 * - `citation`: Single Scripture reference string formatted as `<Book> <Chapter>:<Verse>`.
 *
 * # Returns
 * - `Ok((canonical_book, chapter, verse))` on valid syntax, or `Err(String)` on parse errors.
 *
 * # Errors
 * - Missing space, `:`, or non-numeric chapter/verse (`[E-SEAL-0401 | Tryte5 251/0xFB]`).
 *
 * # Panics & Invariants
 * - Never panics; canonicalizes known books via `canon::lookup_canonical_book`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed citation syntax.
 */                                                                                                                  // | || [B.1] DOC_PC    ||
pub fn parse_single_citation(citation: &str) -> Result<(String, usize, usize), String> {                             // | || [B.1] FN_PC     ||
    let trimmed = citation.trim();                                                                                   // | || [B.1] PC_TR     ||
    let (book_raw, cv) = trimmed                                                                                     // | || [B.1] PC_SP0    ||
        .rsplit_once(' ')                                                                                            // | || [B.1] PC_SP1    ||
        .ok_or_else(|| format!("Invalid Scripture reference '{citation}' (expected Book C:V)"))?;                    // | || [B.1] PC_SP2    ||
    let (chap_s, verse_s) = cv                                                                                       // | || [B.1] PC_CV0    ||
        .split_once(':')                                                                                             // | || [B.1] PC_CV1    ||
        .ok_or_else(|| format!("Invalid chapter:verse '{cv}' in '{citation}'"))?;                                    // | || [B.1] PC_CV2    ||
    let chap: usize = chap_s                                                                                         // | || [B.1] PC_CH0    ||
        .trim()                                                                                                      // | || [B.1] PC_CH1    ||
        .parse()                                                                                                     // | || [B.1] PC_CH2    ||
        .map_err(|_| format!("Invalid chapter number '{chap_s}'"))?;                                                 // | || [B.1] PC_CH     ||
    let verse: usize = verse_s                                                                                       // | || [B.1] PC_VS0    ||
        .trim()                                                                                                      // | || [B.1] PC_VS1    ||
        .parse()                                                                                                     // | || [B.1] PC_VS2    ||
        .map_err(|_| format!("Invalid verse number '{verse_s}'"))?;                                                  // | || [B.1] PC_VS     ||
    let book = canonicalize_book_name(book_raw);                                                                     // | || [B.1] PC_BK     ||
    Ok((book, chap, verse))                                                                                        // ==| || [B.1] PC_RET    ||
}                                                                                                                    // | || [B.1] FN_PCE    ||
/**
 * Parses and validates a single citation against the 66-book Protestant Canon (`canon.rs`).
 *
 * # Arguments
 * - `citation`: Single Scripture reference string (`"Book C:V"`).
 *
 * # Returns
 * - `Ok((CanonicalBookSpec, chapter, verse))` when both syntax and canonical bounds hold.
 *
 * # Errors
 * - `DIAG_SEAL_STORE_BAD_REF` (`[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc]`): bad syntax.
 * - `DIAG_SEAL_STORE_OUT_OF_CANON` (`[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds]`): out of canon.
 *
 * # Panics & Invariants
 * - Never panics; dogfoods Rung-5B `validate_canonical_citation` before disk access.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed `Book C:V`.
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Unknown book/chapter/verse 0.
 */                                                                                                                  // | || [B.1] DOC_VSC   ||
pub fn validate_store_citation(                                                                                      // | || [B.1] FN_VSC0   ||
    citation: &str,                                                                                                  // | || [B.1] FN_VSC1   ||
) -> Result<(CanonicalBookSpec, usize, usize), OmniDiagCode> {                                                       // | || [B.1] FN_VSC    ||
    let (book, chap, verse) = parse_single_citation(citation).map_err(|_| DIAG_SEAL_STORE_BAD_REF)?;                 // | || [B.1] VSC_PR    ||
    let spec = validate_canonical_citation(&book, chap, verse)                                                       // | || [B.1] VSC_CN0   ||
        .map_err(|_| DIAG_SEAL_STORE_OUT_OF_CANON)?;                                                                 // | || [B.1] VSC_CN    ||
    Ok((spec, chap, verse))                                                                                        // ==| || [B.1] VSC_RET   ||
}                                                                                                                    // | || [B.1] FN_VSCE   ||
/**
 * Canonicalizes book names via Rung-5B `lookup_canonical_book`, preserving unknown text safely.
 *
 * # Arguments
 * - `raw`: Raw book name, Track 3 underscore directory slug, or abbreviation.
 *
 * # Returns
 * - Canonical display book name (`"Psalms"`, `"Song of Solomon"`, etc.) or normalized fallback.
 *
 * # Panics & Invariants
 * - Never panics; maps legacy `"Psalm"` to `"Psalms"` even if fallback path runs.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Aligns store keys with canon.
 */                                                                                                                  // | || [B.1] DOC_CB    ||
pub(super) fn canonicalize_book_name(raw: &str) -> String {                                                          // | || [B.1] FN_CB     ||
    if let Some(spec) = lookup_canonical_book(raw) {                                                                 // | || [B.1] CB_HIT    ||
        return spec.name.to_string();                                                                                // | || [B.1] CB_OK     ||
    }                                                                                                                // | || [B.1] CB_HE     ||
    let norm = raw.trim().replace('_', " ");                                                                         // | || [B.1] CB_NM     ||
    if norm == "Psalm" { "Psalms".to_string() } else { norm }                                                      // ==| || [B.1] CB_RET    ||
}                                                                                                                    // | || [B.1] FN_CBE    ||
/**
 * Generates Track 3 directory candidates (`Psalms` + legacy `Psalm`) for a canonical book name.
 *
 * # Arguments
 * - `canonical_book`: Canonical space-separated book name (for example `"Song of Solomon"`).
 *
 * # Returns
 * - `Vec<String>` of underscore-encoded directory slugs to probe in priority order.
 *
 * # Panics & Invariants
 * - Never panics; always returns at least one directory candidate.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Guides disk path resolution.
 */                                                                                                                  // | || [B.1] DOC_BD    ||
fn book_to_dir_candidates(canonical_book: &str) -> Vec<String> {                                                     // | || [B.1] FN_BD     ||
    let mut out = vec![canonical_book.replace(' ', "_")];                                                            // | || [B.1] BD_OUT    ||
    if canonical_book == "Psalms" { out.push("Psalm".to_string()); }                                                 // | || [B.1] BD_PS     ||
    out                                                                                                            // ==| || [B.1] BD_RET    ||
}                                                                                                                    // | || [B.1] FN_BDE    ||
/**
 * Returns canonical relative path (`<translation>/<Book_Dir>/Chapter_<C>/Verse_<V>.txt`).
 *
 * # Arguments
 * - `translation`: Translation plane folder (`"KJV"` or `"WEB"`).
 * - `book`: Book name or alias canonicalized via `canonicalize_book_name`.
 * - `chap`: 1-based canonical chapter number.
 * - `verse`: 1-based canonical verse number.
 *
 * # Returns
 * - Slash-normalized relative Track 3 verse `.txt` path `String`.
 *
 * # Panics & Invariants
 * - Never panics; pure string formatting with zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Identifies Track 3 verse file.
 */                                                                                                                  // | || [B.1] DOC_VR    ||
#[must_use]                                                                                                          // | || [B.1] MU_VR     ||
pub fn verse_txt_rel_path(translation: &str, book: &str, chap: usize, verse: usize) -> String {                      // | || [B.1] FN_VR     ||
    let dir_name = canonicalize_book_name(book).replace(' ', "_");                                                   // | || [B.1] VR_DN     ||
    format!("{translation}/{dir_name}/Chapter_{chap}/Verse_{verse}.txt")                                           // ==| || [B.1] VR_RET    ||
}                                                                                                                    // | || [B.1] FN_VRE    ||
/**
 * Resolves direct `.txt` file path under `scripture_root`, preferring an existing disk match.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `translation`: Translation plane folder (`"KJV"` or `"WEB"`).
 * - `book`: Book name, directory slug, or alias.
 * - `chap`: 1-based canonical chapter number.
 * - `verse`: 1-based canonical verse number.
 *
 * # Returns
 * - `PathBuf` of the first existing candidate on disk, or the primary canonical path fallback.
 *
 * # Panics & Invariants
 * - Never panics; `book_to_dir_candidates` always yields at least one element.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing file fails on later read.
 */                                                                                                                  // | || [B.1] DOC_RP    ||
#[must_use]                                                                                                          // | || [B.1] MU_RP     ||
pub fn resolve_verse_txt_path(                                                                                       // | || [B.1] FN_RP1    ||
    scripture_root: &Path,                                                                                           // | || [B.1] FN_RP2    ||
    translation: &str,                                                                                               // | || [B.1] FN_RP3    ||
    book: &str,                                                                                                      // | || [B.1] FN_RP4    ||
    chap: usize,                                                                                                     // | || [B.1] FN_RP5    ||
    verse: usize,                                                                                                    // | || [B.1] FN_RP6    ||
) -> PathBuf {                                                                                                       // | || [B.1] FN_RP7    ||
    let canon = canonicalize_book_name(book);                                                                        // | || [B.1] RP_CN     ||
    let cands = book_to_dir_candidates(&canon);                                                                      // | || [B.1] RP_CD     ||
    let trans_dir = scripture_root.join(translation);                                                                // | || [B.1] RP_TD     ||
    for dir_name in &cands {                                                                                         // | || [B.1] RP_LP     ||
        let p = trans_dir                                                                                            // | || [B.1] RP_P0     ||
            .join(dir_name)                                                                                          // | || [B.1] RP_P1     ||
            .join(format!("Chapter_{chap}"))                                                                         // | || [B.1] RP_P2     ||
            .join(format!("Verse_{verse}.txt"));                                                                     // | || [B.1] RP_P      ||
        if p.is_file() { return p; }                                                                                 // | || [B.1] RP_OK     ||
    }                                                                                                                // | || [B.1] RP_LE     ||
    trans_dir                                                                                                        // | || [B.1] RP_R0     ||
        .join(&cands[0])                                                                                             // | || [B.1] RP_R1     ||
        .join(format!("Chapter_{chap}"))                                                                             // | || [B.1] RP_R2     ||
        .join(format!("Verse_{verse}.txt"))                                                                        // ==| || [B.1] RP_RET    ||
}                                                                                                                    // | || [B.1] FN_RPE    ||
/**
 * Reads packed `(low, high)` coords for 1-based `ordinal` from `parallel-ordinal-index.bin`.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture containing `indexes/parallel/`.
 * - `ordinal`: 1-based sequential verse ordinal (`>= 1`).
 *
 * # Returns
 * - `Some((low, high))` when the `VX01`/`VX02` binary index exists and contains `ordinal`.
 *
 * # Panics & Invariants
 * - Never panics; verifies magic header (`VX01`/`VX02`) and explicit byte bounds before indexing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing/truncated bin -> `None`.
 */                                                                                                                  // | || [B.1] DOC_VB    ||
#[must_use]                                                                                                          // | || [B.1] MU_VB     ||
pub fn verify_ordinal_bin_entry(scripture_root: &Path, ordinal: usize) -> Option<(u8, u8)> {                         // | || [B.1] FN_VB     ||
    if ordinal == 0 { return None; }                                                                                 // | || [B.1] VB_Z      ||
    let bin_path = scripture_root                                                                                    // | || [B.1] VB_P0     ||
        .join("indexes").join("parallel").join("ordinal").join("parallel-ordinal-index.bin");                        // | || [B.1] VB_P1     ||
    let raw = fs::read(bin_path).ok()?;                                                                              // | || [B.1] VB_RD     ||
    if raw.len() < 6 || (&raw[0..4] != b"VX02" && &raw[0..4] != b"VX01") { return None; }                            // | || [B.1] VB_MG     ||
    let off = 4 + (ordinal - 1) * 2;                                                                                 // | || [B.1] VB_OF     ||
    if off + 1 >= raw.len() { return None; }                                                                         // | || [B.1] VB_BD     ||
    Some((raw[off], raw[off + 1]))                                                                                 // ==| || [B.1] VB_RET    ||
}                                                                                                                    // | || [B.1] FN_VBE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Mtime-Cached Track 3 Store, CSV Tables & Witness Resolution | Z=0 STORE CACHE ]-------------+ || [B.2] CACHE     ||
// || | DOC: WHAT - Implements `ScriptureStoreCache`, CSV ordinal/variant loaders & witness loading (`KJV`/`WEB`).      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 1:1 `pub(super)` contracts for Mode A `cipher.rs` while keeping multi-file checks fast.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Keyed by `(len, mtime)` across the 4 Track 3 CSV index files so disk updates invalidate cleanly.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Process Store Cache, CSV Parsers & Witness Loaders ([MIN/REQ]) ]----------------------------------- | || [B.2.1] CAC_FNS ||
// || | - - [ Group B.2.1.a: `ScriptureStoreCache`, Native/Canon Tables, Distinct Guard & 3rd-Key Loader ] - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Captures `(file_len, modified_time)` cache invalidation stamp for one Track 3 index file.
 *
 * # Arguments
 * - `path`: Path to a Track 3 CSV index or verse file.
 *
 * # Returns
 * - `(len, Option<SystemTime>)` from `fs::metadata`, or `(0, None)` if unreadable.
 *
 * # Panics & Invariants
 * - Never panics; degrades cleanly to `(0, None)` on missing files.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Tracks disk index availability.
 */                                                                                                                  // | || [B.2] DOC_FS    ||
fn file_stamp(path: &Path) -> StoreStamp {                                                                           // | || [B.2] FN_FS     ||
    match fs::metadata(path) { Ok(m) => (m.len(), m.modified().ok()), Err(_) => (0, None) }                          // | || [B.2] FS_RET    ||
}                                                                                                                    // | || [B.2] FN_FSE    ||
/**
 * Builds the 4-file cache invalidation signature across KJV, WEB, variant, and parallel CSVs.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 *
 * # Returns
 * - `StoreCacheSig` tuple of four `StoreStamp` entries detecting any on-disk index edit.
 *
 * # Panics & Invariants
 * - Never panics; pure metadata read across the four Track 3 index paths.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Detects index updates cleanly.
 */                                                                                                                  // | || [B.2] DOC_SG    ||
fn store_cache_sig(scripture_root: &Path) -> StoreCacheSig {                                                         // | || [B.2] FN_SG     ||
    let idx = scripture_root.join("indexes");                                                                        // | || [B.2] SG_IX     ||
    let kjv = file_stamp(&idx.join("kjv/ordinal/kjv-ordinal-index.csv"));                                            // | || [B.2] SG_K      ||
    let web = file_stamp(&idx.join("web/ordinal/web-ordinal-index.csv"));                                            // | || [B.2] SG_W      ||
    let var = file_stamp(&idx.join("web/variant/web-variant-index.csv"));                                            // | || [B.2] SG_V      ||
    let par = file_stamp(&idx.join("parallel/ordinal/parallel-ordinal-index.csv"));                                  // | || [B.2] SG_P      ||
    (kjv, web, var, par)                                                                                             // | || [B.2] SG_RET    ||
}                                                                                                                    // | || [B.2] FN_SGE    ||
/**
 * Allocates an empty lazily-populated `ScriptureStoreCache` bound to `scripture_root`.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 *
 * # Returns
 * - `Arc<ScriptureStoreCache>` with empty `OnceLock` cells and verse text cache.
 *
 * # Panics & Invariants
 * - Never panics; performs zero disk I/O until individual lookup tables are requested.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Defer I/O errors to first load.
 */                                                                                                                  // | || [B.2] DOC_NC    ||
fn new_store_cache(scripture_root: &Path) -> Arc<ScriptureStoreCache> {                                              // | || [B.2] FN_NC     ||
    Arc::new(ScriptureStoreCache {                                                                                   // | || [B.2] NC_LIT    ||
        root: scripture_root.to_path_buf(),                                                                          // | || [B.2] NC_0      ||
        kjv_lookup: OnceLock::new(),                                                                                 // | || [B.2] NC_1      ||
        web_lookup: OnceLock::new(),                                                                                 // | || [B.2] NC_2      ||
        kjv_rows: OnceLock::new(),                                                                                   // | || [B.2] NC_3      ||
        web_rows: OnceLock::new(),                                                                                   // | || [B.2] NC_4      ||
        canon_web_rows: OnceLock::new(),                                                                             // | || [B.2] NC_5      ||
        variants: OnceLock::new(),                                                                                   // | || [B.2] NC_6      ||
        verse_texts: Mutex::new(BTreeMap::new()),                                                                    // | || [B.2] NC_7      ||
    })                                                                                                               // | || [B.2] NC_END    ||
}                                                                                                                    // | || [B.2] FN_NCE    ||
/**
 * Returns the mtime-validated process-wide `ScriptureStoreCache` for `scripture_root`.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 *
 * # Returns
 * - `Arc<ScriptureStoreCache>` reused while all 4 CSV stamps match, else freshly constructed.
 *
 * # Panics & Invariants
 * - Never panics; falls back to an uncached instance if the global mutex is poisoned.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Invalidates on index mutations.
 */                                                                                                                  // | || [B.2] DOC_GC    ||
pub(super) fn get_scripture_store_cache(scripture_root: &Path) -> Arc<ScriptureStoreCache> {                         // | || [B.2] FN_GC     ||
    let sig = store_cache_sig(scripture_root);                                                                       // | || [B.2] GC_SG     ||
    let lock = SCRIPTURE_STORE_CACHE.get_or_init(|| Mutex::new(BTreeMap::new()));                                    // | || [B.2] GC_LK     ||
    if let Ok(mut guard) = lock.lock() {                                                                             // | || [B.2] GC_GD     ||
        if let Some((old_sig, cached)) = guard.get(scripture_root) && *old_sig == sig {                              // | || [B.2] GC_HT     ||
            return Arc::clone(cached);                                                                               // | || [B.2] GC_RT     ||
        }                                                                                                            // | || [B.2] GC_HE     ||
        let fresh = new_store_cache(scripture_root);                                                                 // | || [B.2] GC_FR     ||
        guard.insert(scripture_root.to_path_buf(), (sig, Arc::clone(&fresh)));                                       // | || [B.2] GC_IN     ||
        return fresh;                                                                                                // | || [B.2] GC_OK     ||
    }                                                                                                                // | || [B.2] GC_GDE    ||
    new_store_cache(scripture_root)                                                                                // ==| || [B.2] GC_FL     ||
}                                                                                                                    // | || [B.2] FN_GCE    ||
impl ScriptureStoreCache {                                                                                           // | || [B.2] IMPL_SC   ||
    /**
     * Returns lazily cached `(Book, Chapter, Verse) -> KJV ordinal` lookup table.
     *
     * # Arguments
     * - `self`: Shared `ScriptureStoreCache` instance.
     *
     * # Returns
     * - `Ok(&BTreeMap<OrdinalKey, usize>)` on successful CSV load, or `Err(String)`.
     *
     * # Errors
     * - Unreadable KJV or parallel CSV index (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
     *
     * # Panics & Invariants
     * - Never panics; parses the KJV index at most once per cache generation.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing KJV CSV index.
     */                                                                                                              // | || [B.2] DOC_KL    ||
    pub(super) fn kjv_lookup(&self) -> Result<&BTreeMap<OrdinalKey, usize>, String> {                                // | || [B.2] SC_KL     ||
        self.kjv_lookup                                                                                              // | || [B.2] SC_KL0    ||
            .get_or_init(|| parse_light_ordinal_lookup(&self.root, "KJV"))                                           // | || [B.2] SC_KL1    ||
            .as_ref()                                                                                                // | || [B.2] SC_KL2    ||
            .map_err(Clone::clone)                                                                                   // | || [B.2] SC_KLB    ||
    }                                                                                                                // | || [B.2] SC_KLE    ||
    /**
     * Returns lazily cached `(Book, Chapter, Verse) -> WEB ordinal` lookup table.
     *
     * # Arguments
     * - `self`: Shared `ScriptureStoreCache` instance.
     *
     * # Returns
     * - `Ok(&BTreeMap<OrdinalKey, usize>)` on successful CSV load, or `Err(String)`.
     *
     * # Errors
     * - Unreadable WEB or parallel CSV index (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
     *
     * # Panics & Invariants
     * - Never panics; parses the WEB index at most once per cache generation.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing WEB CSV index.
     */                                                                                                              // | || [B.2] DOC_WL    ||
    pub(super) fn web_lookup(&self) -> Result<&BTreeMap<OrdinalKey, usize>, String> {                                // | || [B.2] SC_WL     ||
        self.web_lookup                                                                                              // | || [B.2] SC_WL0    ||
            .get_or_init(|| parse_light_ordinal_lookup(&self.root, "WEB"))                                           // | || [B.2] SC_WL1    ||
            .as_ref()                                                                                                // | || [B.2] SC_WL2    ||
            .map_err(Clone::clone)                                                                                   // | || [B.2] SC_WLB    ||
    }                                                                                                                // | || [B.2] SC_WLE    ||
    /**
     * Dispatches to `web_lookup` for `"WEB"` (case-insensitive) or `kjv_lookup` otherwise.
     *
     * # Arguments
     * - `self`: Shared `ScriptureStoreCache` instance.
     * - `plane`: Translation plane selector (`"WEB"` or `"KJV"`).
     *
     * # Returns
     * - `Ok(&BTreeMap<OrdinalKey, usize>)` for the selected plane, or `Err(String)`.
     *
     * # Errors
     * - Propagates CSV load errors (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
     *
     * # Panics & Invariants
     * - Never panics; defaults non-`"WEB"` selectors safely to KJV lookup.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing ordinal index.
     */                                                                                                              // | || [B.2] DOC_LF    ||
    pub(super) fn lookup_for(&self, plane: &str) -> Result<&BTreeMap<OrdinalKey, usize>, String> {                   // | || [B.2] SC_LF     ||
        match plane.trim().to_ascii_uppercase().as_str() {                                                           // | || [B.2] SC_LF0    ||
            "WEB" => self.web_lookup(),                                                                              // | || [B.2] SC_LF1    ||
            _ => self.kjv_lookup(),                                                                                  // | || [B.2] SC_LF2    ||
        }                                                                                                            // | || [B.2] SC_LFB    ||
    }                                                                                                                // | || [B.2] SC_LFE    ||
    /**
     * Returns lazily cached native sequential KJV ordinal rows (`31,102` entries).
     *
     * # Arguments
     * - `self`: Shared `ScriptureStoreCache` instance.
     *
     * # Returns
     * - `Ok(&[OrdinalRow])` sequential KJV rows, or `Err(String)` if CSV is unreadable.
     *
     * # Errors
     * - Missing or unreadable KJV ordinal CSV (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
     *
     * # Panics & Invariants
     * - Never panics; backed by `OnceLock` with zero redundant re-parses.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Unreadable KJV CSV.
     */                                                                                                              // | || [B.2] DOC_KR    ||
    pub(super) fn kjv_rows(&self) -> Result<&[OrdinalRow], String> {                                                 // | || [B.2] SC_KR     ||
        self.kjv_rows                                                                                                // | || [B.2] SC_KR0    ||
            .get_or_init(|| parse_native_ordinal_table(&self.root, "KJV"))                                           // | || [B.2] SC_KR1    ||
            .as_deref()                                                                                              // | || [B.2] SC_KR2    ||
            .map_err(Clone::clone)                                                                                   // | || [B.2] SC_KRB    ||
    }                                                                                                                // | || [B.2] SC_KRE    ||
    /**
     * Returns lazily cached native sequential WEB ordinal rows (`31,115` entries).
     *
     * # Arguments
     * - `self`: Shared `ScriptureStoreCache` instance.
     *
     * # Returns
     * - `Ok(&[OrdinalRow])` sequential WEB rows, or `Err(String)` if CSV is unreadable.
     *
     * # Errors
     * - Missing or unreadable WEB ordinal CSV (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
     *
     * # Panics & Invariants
     * - Never panics; backed by `OnceLock` with zero redundant re-parses.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Unreadable WEB CSV.
     */                                                                                                              // | || [B.2] DOC_WR    ||
    pub(super) fn web_rows(&self) -> Result<&[OrdinalRow], String> {                                                 // | || [B.2] SC_WR     ||
        self.web_rows                                                                                                // | || [B.2] SC_WR0    ||
            .get_or_init(|| parse_native_ordinal_table(&self.root, "WEB"))                                           // | || [B.2] SC_WR1    ||
            .as_deref()                                                                                              // | || [B.2] SC_WR2    ||
            .map_err(Clone::clone)                                                                                   // | || [B.2] SC_WRB    ||
    }                                                                                                                // | || [B.2] SC_WRE    ||
    /**
     * Returns native sequential ordinal rows for `"KJV"` or `"WEB"` (case-insensitive).
     *
     * # Arguments
     * - `self`: Shared `ScriptureStoreCache` instance.
     * - `translation`: Requested native plane (`"KJV"` or `"WEB"`).
     *
     * # Returns
     * - `Ok(&[OrdinalRow])` for `"KJV"` or `"WEB"`, or `Err(String)` on unsupported planes.
     *
     * # Errors
     * - Unsupported plane label (`[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc]`).
     * - Missing or unreadable CSV (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
     *
     * # Panics & Invariants
     * - Never panics; validates plane label strictly before delegating.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unsupported plane.
     * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing ordinal CSV.
     */                                                                                                              // | || [B.2] DOC_NR    ||
    pub(super) fn native_rows(&self, translation: &str) -> Result<&[OrdinalRow], String> {                           // | || [B.2] SC_NR     ||
        match translation.trim().to_ascii_uppercase().as_str() {                                                     // | || [B.2] SC_NRM    ||
            "KJV" => self.kjv_rows(),                                                                                // | || [B.2] SC_NRK    ||
            "WEB" => self.web_rows(),                                                                                // | || [B.2] SC_NRW    ||
            other => Err(format!("Unsupported native plane '{other}' (expected KJV or WEB)")),                       // | || [B.2] SC_NRE    ||
        }                                                                                                            // | || [B.2] SC_NRME   ||
    }                                                                                                                // | || [B.2] SC_NREND  ||
    /**
     * Returns cached `31,102`-verse canonical WEB rows excluding the 13 barred `243..=255` slots.
     *
     * # Arguments
     * - `self`: Shared `ScriptureStoreCache` instance.
     *
     * # Returns
     * - `Ok(&[OrdinalRow])` filtered canonical WEB table, or `Err(String)` on CSV failure.
     *
     * # Errors
     * - Unreadable WEB ordinal CSV (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
     *
     * # Panics & Invariants
     * - Never panics; excludes every verse present in `self.variants()`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing WEB ordinal CSV.
     */                                                                                                              // | || [B.2] DOC_CWR   ||
    pub(super) fn canon_web_rows(&self) -> Result<&[OrdinalRow], String> {                                           // | || [B.2] SC_CW     ||
        self.canon_web_rows                                                                                          // | || [B.2] SC_CW0    ||
            .get_or_init(|| {                                                                                        // | || [B.2] SC_CW1    ||
                let web_rows = self.web_rows()?;                                                                     // | || [B.2] SC_CW2    ||
                let variants = self.variants();                                                                      // | || [B.2] SC_CW3    ||
                let mut canon = Vec::with_capacity(KJV_CANON_COUNT);                                                 // | || [B.2] SC_CW4    ||
                for (ord, book, chap, verse) in web_rows {                                                           // | || [B.2] SC_CW5    ||
                    let is_var = variants.iter().any(|v| {                                                           // | || [B.2] SC_CW6    ||
                        v.book.eq_ignore_ascii_case(book) && v.chapter == *chap && v.verse == *verse                 // | || [B.2] SC_CW7    ||
                    });                                                                                              // | || [B.2] SC_CW8    ||
                    if !is_var { canon.push((*ord, book.clone(), *chap, *verse)); }                                  // | || [B.2] SC_CW9    ||
                }                                                                                                    // | || [B.2] SC_CWA    ||
                Ok(canon)                                                                                            // | || [B.2] SC_CWB    ||
            })                                                                                                       // | || [B.2] SC_CWC    ||
            .as_deref()                                                                                              // | || [B.2] SC_CWD    ||
            .map_err(Clone::clone)                                                                                   // | || [B.2] SC_CWE    ||
    }                                                                                                                // | || [B.2] SC_CWEND  ||
    /**
     * Returns cached 13 WEB-only textual variant sentinel records (`243..=255`).
     *
     * # Arguments
     * - `self`: Shared `ScriptureStoreCache` instance.
     *
     * # Returns
     * - `&[VariantVerse]` parsed from `web-variant-index.csv` (empty slice if file absent).
     *
     * # Panics & Invariants
     * - Never panics; lazily initialized once per cache generation.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Absent CSV yields empty slice.
     */                                                                                                              // | || [B.2] DOC_VR    ||
    pub(super) fn variants(&self) -> &[VariantVerse] {                                                               // | || [B.2] SC_VR     ||
        self.variants.get_or_init(|| parse_web_variants(&self.root)).as_slice()                                      // | || [B.2] SC_VRB    ||
    }                                                                                                                // | || [B.2] SC_VRE    ||
    /**
     * Reads and normalizes one Track 3 verse `.txt` file with per-file mtime caching.
     *
     * # Arguments
     * - `self`: Shared `ScriptureStoreCache` instance.
     * - `path`: Direct filesystem path to a `Verse_<V>.txt` file.
     *
     * # Returns
     * - `Ok(String)` normalized 7-bit ASCII verse text, or `Err(std::io::Error)` on I/O error.
     *
     * # Errors
     * - Filesystem metadata or read error (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
     *
     * # Panics & Invariants
     * - Never panics; degrades gracefully if mutex lock is poisoned without losing disk read.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing or unreadable `.txt`.
     */                                                                                                              // | || [B.2] DOC_VT    ||
    pub(super) fn read_verse_text(&self, path: &Path) -> Result<String, std::io::Error> {                            // | || [B.2] SC_VT     ||
        let meta = fs::metadata(path)?;                                                                              // | || [B.2] SC_VM     ||
        let stamp = (meta.len(), meta.modified().ok());                                                              // | || [B.2] SC_VS     ||
        if let Ok(guard) = self.verse_texts.lock()                                                                   // | || [B.2] SC_VL     ||
            && let Some((old_stamp, cached)) = guard.get(path)                                                       // | || [B.2] SC_VG     ||
            && *old_stamp == stamp                                                                                   // | || [B.2] SC_VE     ||
        {                                                                                                            // | || [B.2] SC_VH     ||
            return Ok(cached.clone());                                                                               // | || [B.2] SC_VR2    ||
        }                                                                                                            // | || [B.2] SC_VLE    ||
        let raw = fs::read_to_string(path)?;                                                                         // | || [B.2] SC_RD     ||
        let norm = normalize_verse_text(&raw);                                                                       // | || [B.2] SC_NM     ||
        if let Ok(mut guard) = self.verse_texts.lock() {                                                             // | || [B.2] SC_IN0    ||
            guard.insert(path.to_path_buf(), (stamp, norm.clone()));                                                 // | || [B.2] SC_IN1    ||
        }                                                                                                            // | || [B.2] SC_INE    ||
        Ok(norm)                                                                                                   // ==| || [B.2] SC_RET    ||
    }                                                                                                                // | || [B.2] SC_VTEND  ||
}                                                                                                                    // | || [B.2] IMPL_SCE  ||
/**
 * Loads the 13 WEB-only textual variants (`243..=255`) from `web-variant-index.csv`.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 *
 * # Returns
 * - Owned `Vec<VariantVerse>` cloned from the mtime-cached store (empty if CSV missing).
 *
 * # Panics & Invariants
 * - Never panics; relies on process-wide `ScriptureStoreCache`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing CSV yields empty `Vec`.
 */                                                                                                                  // | || [B.2] DOC_LV    ||
#[must_use]                                                                                                          // | || [B.2] MU_LV     ||
pub fn load_web_variants(scripture_root: &Path) -> Vec<VariantVerse> {                                               // | || [B.2] FN_LV     ||
    get_scripture_store_cache(scripture_root).variants().to_vec()                                                  // ==| || [B.2] LV_RET    ||
}                                                                                                                    // | || [B.2] FN_LVE    ||
/**
 * Parses `indexes/web/variant/web-variant-index.csv` into `VariantVerse` records.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 *
 * # Returns
 * - `Vec<VariantVerse>` containing all valid rows (empty vector if the CSV cannot be read).
 *
 * # Panics & Invariants
 * - Never panics; skips header or malformed CSV rows gracefully.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing CSV returns empty vector.
 */                                                                                                                  // | || [B.2] DOC_PV    ||
fn parse_web_variants(scripture_root: &Path) -> Vec<VariantVerse> {                                                  // | || [B.2] FN_PV     ||
    let var_path = scripture_root                                                                                    // | || [B.2] PV_P0     ||
        .join("indexes").join("web").join("variant").join("web-variant-index.csv");                                  // | || [B.2] PV_P      ||
    let Ok(raw) = fs::read_to_string(var_path) else { return Vec::new(); };                                          // | || [B.2] PV_RD     ||
    let mut out = Vec::with_capacity(13);                                                                            // | || [B.2] PV_OUT    ||
    for line in raw.lines() {                                                                                        // | || [B.2] PV_LP     ||
        let t = line.trim();                                                                                         // | || [B.2] PV_TR     ||
        if t.is_empty() { continue; }                                                                                // | || [B.2] PV_EM     ||
        let cols = parse_csv_row(t);                                                                                 // | || [B.2] PV_CL     ||
        if cols.len() < 4 { continue; }                                                                              // | || [B.2] PV_LN     ||
        let Ok(trite) = cols[0].trim().parse::<u8>() else { continue; };                                             // | || [B.2] PV_T      ||
        let book = canonicalize_book_name(&cols[1]);                                                                 // | || [B.2] PV_B      ||
        let Ok(chapter) = cols[2].trim().parse::<usize>() else { continue; };                                        // | || [B.2] PV_C      ||
        let Ok(verse) = cols[3].trim().parse::<usize>() else { continue; };                                          // | || [B.2] PV_V      ||
        let summary = cols.get(4).cloned().unwrap_or_default().trim().to_string();                                   // | || [B.2] PV_S      ||
        out.push(VariantVerse { trite, book, chapter, verse, summary });                                             // | || [B.2] PV_PSH    ||
    }                                                                                                                // | || [B.2] PV_LE     ||
    out                                                                                                            // ==| || [B.2] PV_RET    ||
}                                                                                                                    // | || [B.2] FN_PVE    ||
/**
 * Resolves exact verse text and hypercube coordinate for single or `+`-joined chord citation
 * (`"KJV"` or `"WEB"`) from `scripture_root` on its native ordinal plane.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `translation`: Target translation plane (`"KJV"` or `"WEB"`).
 * - `citation`: Single or `+`-joined chord reference (`"Book C:V"`).
 *
 * # Returns
 * - `Ok(LoadedWitness)` carrying canonical reference, normalized text, and 5D `CubeCoord`.
 *
 * # Errors
 * - Malformed citation (`[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc]`).
 * - Missing verse file on disk (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
 *
 * # Panics & Invariants
 * - Never panics; delegates to `load_witness_with_plane` on the native plane.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed citation.
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Verse file missing on disk.
 */                                                                                                                  // | || [B.2] DOC_LW    ||
pub fn load_witness_from_store(                                                                                      // | || [B.2] FN_LW1    ||
    scripture_root: &Path,                                                                                           // | || [B.2] FN_LW2    ||
    translation: &str,                                                                                               // | || [B.2] FN_LW3    ||
    citation: &str,                                                                                                  // | || [B.2] FN_LW4    ||
) -> Result<LoadedWitness, String> {                                                                                 // | || [B.2] FN_LW5    ||
    load_witness_with_plane(scripture_root, translation, translation, citation)                                    // ==| || [B.2] LW_RET    ||
}                                                                                                                    // | || [B.2] FN_LWE    ||
/**
 * Resolves a witness mapping coordinates onto the legacy KJV `31,102` plane for V1 verification.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `translation`: Translation directory supplying verse text (`"KJV"` or `"WEB"`).
 * - `citation`: Single or `+`-joined chord reference (`"Book C:V"`).
 *
 * # Returns
 * - `Ok(LoadedWitness)` with verse text from `translation` and V1-compatible KJV coordinates.
 *
 * # Errors
 * - Malformed citation (`[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc]`).
 * - Missing verse file on disk (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
 *
 * # Panics & Invariants
 * - Never panics; preserves backward verification for legacy `OMNI-SEAL-V1` files.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed citation.
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Verse file missing on disk.
 */                                                                                                                  // | || [B.2] DOC_V1    ||
pub fn load_witness_v1_compat(                                                                                       // | || [B.2] FN_V1_1   ||
    scripture_root: &Path,                                                                                           // | || [B.2] FN_V1_2   ||
    translation: &str,                                                                                               // | || [B.2] FN_V1_3   ||
    citation: &str,                                                                                                  // | || [B.2] FN_V1_4   ||
) -> Result<LoadedWitness, String> {                                                                                 // | || [B.2] FN_V1_5   ||
    load_witness_with_plane(scripture_root, translation, "KJV", citation)                                          // ==| || [B.2] V1_RET    ||
}                                                                                                                    // | || [B.2] FN_V1E    ||
/**
 * Internal witness loader resolving verse text from `translation` and ordinals from `index_plane`.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `translation`: Translation folder holding `Verse_<V>.txt` (`"KJV"` or `"WEB"`).
 * - `index_plane`: Ordinal table plane (`"KJV"` or `"WEB"`) for `CubeCoord` computation.
 * - `citation`: Single or `+`-joined chord Scripture reference.
 *
 * # Returns
 * - `Ok(LoadedWitness)` with normalized text, canonical ref string, and 5D cube coordinate.
 *
 * # Errors
 * - Empty or malformed citation (`[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc]`).
 * - Missing verse file in Track 3 store (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
 *
 * # Panics & Invariants
 * - Never panics; falls back to deterministic SHA-256 pseudo-ordinal if CSV index is absent.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Empty or invalid citation.
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Verse missing on disk.
 */                                                                                                                  // | || [B.2] DOC_WP    ||
fn load_witness_with_plane(                                                                                          // | || [B.2] FN_WP1    ||
    scripture_root: &Path,                                                                                           // | || [B.2] FN_WP2    ||
    translation: &str,                                                                                               // | || [B.2] FN_WP3    ||
    index_plane: &str,                                                                                               // | || [B.2] FN_WP4    ||
    citation: &str,                                                                                                  // | || [B.2] FN_WP5    ||
) -> Result<LoadedWitness, String> {                                                                                 // | || [B.2] FN_WP6    ||
    let parts: Vec<&str> = citation.split('+').map(str::trim).filter(|s| !s.is_empty()).collect();                   // | || [B.2] WP_PT     ||
    if parts.is_empty() { return Err("Empty Scripture citation".to_string()); }                                      // | || [B.2] WP_EM     ||
    let mut texts = Vec::with_capacity(parts.len());                                                                 // | || [B.2] WP_TX     ||
    let mut canon_refs = Vec::with_capacity(parts.len());                                                            // | || [B.2] WP_CR     ||
    let mut first_ord = 0usize;                                                                                      // | || [B.2] WP_FO     ||
    let trans_dir = scripture_root.join(translation);                                                                // | || [B.2] WP_TD     ||
    let cache = get_scripture_store_cache(scripture_root);                                                           // | || [B.2] WP_CC     ||
    let ord_map = cache.lookup_for(index_plane).ok();                                                                // | || [B.2] WP_OM     ||
    let variants = if translation.eq_ignore_ascii_case("WEB") { cache.variants() } else { &[] };                     // | || [B.2] WP_VR     ||
    for (idx, part) in parts.iter().enumerate() {                                                                    // | || [B.2] WP_LP     ||
        let (book, chap, verse) = parse_single_citation(part)?;                                                      // | || [B.2] WP_PR     ||
        canon_refs.push(format!("{book} {chap}:{verse}"));                                                           // | || [B.2] WP_RF     ||
        let mut loaded_text = None;                                                                                  // | || [B.2] WP_LT     ||
        for dir_name in book_to_dir_candidates(&book) {                                                              // | || [B.2] WP_DL     ||
            let vp = trans_dir                                                                                       // | || [B.2] WP_VP0    ||
                .join(&dir_name)                                                                                     // | || [B.2] WP_VP1    ||
                .join(format!("Chapter_{chap}"))                                                                     // | || [B.2] WP_VP2    ||
                .join(format!("Verse_{verse}.txt"));                                                                 // | || [B.2] WP_VP     ||
            if let Ok(norm) = cache.read_verse_text(&vp) { loaded_text = Some(norm); break; }                        // | || [B.2] WP_RD     ||
        }                                                                                                            // | || [B.2] WP_DLE    ||
        let text = loaded_text.ok_or_else(|| {                                                                       // | || [B.2] WP_ER0    ||
            format!("Verse not found in offline {translation} store: {book} {chap}:{verse}")                         // | || [B.2] WP_ER1    ||
        })?;                                                                                                         // | || [B.2] WP_ER2    ||
        texts.push(text);                                                                                            // | || [B.2] WP_TP     ||
        if idx == 0 {                                                                                                // | || [B.2] WP_I0     ||
            if let Some(map) = ord_map {                                                                             // | || [B.2] WP_O0     ||
                first_ord = lookup_ordinal_for(map, &book, chap, verse).unwrap_or(0);                                // | || [B.2] WP_O1     ||
            }                                                                                                        // | || [B.2] WP_O2     ||
            if first_ord == 0                                                                                        // | || [B.2] WP_V0     ||
                && let Some(var) = variants.iter().find(|v| {                                                        // | || [B.2] WP_V1     ||
                    v.book.eq_ignore_ascii_case(&book) && v.chapter == chap && v.verse == verse                      // | || [B.2] WP_V2     ||
                })                                                                                                   // | || [B.2] WP_V3     ||
            {                                                                                                        // | || [B.2] WP_V4     ||
                first_ord = KJV_CANON_COUNT + (var.trite as usize - 242);                                            // | || [B.2] WP_V5     ||
            }                                                                                                        // | || [B.2] WP_VE     ||
        }                                                                                                            // | || [B.2] WP_I0E    ||
    }                                                                                                                // | || [B.2] WP_LE     ||
    let coord = if first_ord > 0 {                                                                                   // | || [B.2] WP_C0     ||
        coord_from_ordinal(first_ord)                                                                                // | || [B.2] WP_C1     ||
    } else {                                                                                                         // | || [B.2] WP_C2     ||
        let digest = sha256_bytes(canon_refs.join(" + ").as_bytes());                                                // | || [B.2] WP_C3     ||
        let raw_u16 = u16::from_be_bytes([digest[0], digest[1]]) as usize;                                           // | || [B.2] WP_C4A    ||
        let pseudo_ord = (raw_u16 % KJV_CANON_COUNT) + 1;                                                            // | || [B.2] WP_C4     ||
        coord_from_ordinal(pseudo_ord)                                                                               // | || [B.2] WP_C5     ||
    };                                                                                                               // | || [B.2] WP_CE     ||
    Ok(LoadedWitness { reference: canon_refs.join(" + "), text: texts.join(" + "), coord })                        // ==| || [B.2] WP_RET    ||
}                                                                                                                    // | || [B.2] FN_WPE    ||
/**
 * Parses a lightweight `(Book, Chapter, Verse) -> ordinal` map from Track 3 ordinal CSVs.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `plane`: Target ordinal plane (`"WEB"` or `"KJV"`), falling back to parallel CSV.
 *
 * # Returns
 * - `Ok(BTreeMap<OrdinalKey, usize>)` excluding out-of-cube sentinel slots (`low >= 243`).
 *
 * # Errors
 * - Unreadable ordinal CSV file (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
 *
 * # Panics & Invariants
 * - Never panics; skips header and malformed rows while canonicalizing book keys.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Unreadable CSV index.
 */                                                                                                                  // | || [B.2] DOC_PLK   ||
fn parse_light_ordinal_lookup(                                                                                       // | || [B.2] FN_PL0    ||
    scripture_root: &Path,                                                                                           // | || [B.2] FN_PL1    ||
    plane: &str,                                                                                                     // | || [B.2] FN_PL2    ||
) -> Result<BTreeMap<OrdinalKey, usize>, String> {                                                                   // | || [B.2] FN_PL     ||
    let idx_root = scripture_root.join("indexes");                                                                   // | || [B.2] PL_IR     ||
    let native_idx = match plane.trim().to_ascii_uppercase().as_str() {                                              // | || [B.2] PL_N0     ||
        "WEB" => idx_root.join("web").join("ordinal").join("web-ordinal-index.csv"),                                 // | || [B.2] PL_NW     ||
        _ => idx_root.join("kjv").join("ordinal").join("kjv-ordinal-index.csv"),                                     // | || [B.2] PL_NK     ||
    };                                                                                                               // | || [B.2] PL_NE     ||
    let csv_path = if native_idx.is_file() {                                                                         // | || [B.2] PL_C0     ||
        native_idx                                                                                                   // | || [B.2] PL_C1     ||
    } else {                                                                                                         // | || [B.2] PL_C2     ||
        idx_root.join("parallel").join("ordinal").join("parallel-ordinal-index.csv")                                 // | || [B.2] PL_C3     ||
    };                                                                                                               // | || [B.2] PL_CE     ||
    let raw = fs::read_to_string(&csv_path)                                                                          // | || [B.2] PL_R0     ||
        .map_err(|e| format!("Failed to read CSV index {}: {e}", csv_path.display()))?;                              // | || [B.2] PL_R1     ||
    let mut map = BTreeMap::new();                                                                                   // | || [B.2] PL_MP     ||
    for (i, line) in raw.lines().enumerate() {                                                                       // | || [B.2] PL_LP     ||
        if i == 0 || line.trim().is_empty() { continue; }                                                            // | || [B.2] PL_SK     ||
        let fields = parse_csv_prefix(line, 5);                                                                      // | || [B.2] PL_FL     ||
        if fields.len() < 5 { continue; }                                                                            // | || [B.2] PL_LN     ||
        let Ok(ord) = fields[0].trim().parse::<usize>() else { continue; };                                          // | || [B.2] PL_OR     ||
        let Ok(low) = fields[4].trim().parse::<usize>() else { continue; };                                          // | || [B.2] PL_LO     ||
        if low >= 243 { continue; }                                                                                  // | || [B.2] PL_BD     ||
        let book = canonicalize_book_name(&fields[1]);                                                               // | || [B.2] PL_BK     ||
        let Ok(ch) = fields[2].trim().parse::<usize>() else { continue; };                                           // | || [B.2] PL_CH     ||
        let Ok(vs) = fields[3].trim().parse::<usize>() else { continue; };                                           // | || [B.2] PL_VS     ||
        map.insert((book, ch, vs), ord);                                                                             // | || [B.2] PL_IN     ||
    }                                                                                                                // | || [B.2] PL_LE     ||
    Ok(map)                                                                                                        // ==| || [B.2] PL_RET    ||
}                                                                                                                    // | || [B.2] FN_PLE    ||
/**
 * Loads the native KJV (`31,102`) or WEB (`31,115`) sequential verse table from Track 3 CSV.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `translation`: Native plane selector (`"KJV"` or `"WEB"`).
 *
 * # Returns
 * - `Ok(Vec<(usize, String, usize, usize)>)` cloning cached native `(ord, book, ch, v)` rows.
 *
 * # Errors
 * - Unsupported plane (`[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc]`).
 * - Unreadable native CSV (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
 *
 * # Panics & Invariants
 * - Never panics; delegates to mtime-validated `ScriptureStoreCache::native_rows`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unsupported plane.
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing CSV index.
 */                                                                                                                  // | || [B.2] DOC_NT    ||
pub fn load_native_ordinal_table(                                                                                    // | || [B.2] FN_NT1    ||
    scripture_root: &Path,                                                                                           // | || [B.2] FN_NT2    ||
    translation: &str,                                                                                               // | || [B.2] FN_NT3    ||
) -> Result<Vec<(usize, String, usize, usize)>, String> {                                                            // | || [B.2] FN_NT4    ||
    get_scripture_store_cache(scripture_root).native_rows(translation).map(<[OrdinalRow]>::to_vec)                 // ==| || [B.2] NT_RET    ||
}                                                                                                                    // | || [B.2] FN_NTE    ||
/**
 * Loads the `31,102`-verse canonical WEB ordinal table excluding the 13 barred `243..=255` rows.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 *
 * # Returns
 * - `Ok(Vec<(usize, String, usize, usize)>)` cloning cached canonical WEB rows.
 *
 * # Errors
 * - Unreadable WEB CSV index (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
 *
 * # Panics & Invariants
 * - Never panics; excludes all 13 `web-variant-index.csv` barred sentinel rows.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Unreadable WEB CSV.
 */                                                                                                                  // | || [B.2] DOC_CW    ||
pub fn load_canonical_web_table(                                                                                     // | || [B.2] FN_CW1    ||
    scripture_root: &Path,                                                                                           // | || [B.2] FN_CW2    ||
) -> Result<Vec<(usize, String, usize, usize)>, String> {                                                            // | || [B.2] FN_CW3    ||
    get_scripture_store_cache(scripture_root).canon_web_rows().map(<[OrdinalRow]>::to_vec)                         // ==| || [B.2] CW_RET    ||
}                                                                                                                    // | || [B.2] FN_CWE    ||
/**
 * Parses sequential `(ordinal, book, chapter, verse)` rows from native KJV or WEB CSV index.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `translation`: Native plane label (`"KJV"` or `"WEB"`).
 *
 * # Returns
 * - `Ok(Vec<(usize, String, usize, usize)>)` filtered to valid `ord > 0` and `low < 243` rows.
 *
 * # Errors
 * - Unsupported plane (`[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc]`).
 * - Unreadable CSV file (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
 *
 * # Panics & Invariants
 * - Never panics; canonicalizes book names during CSV parsing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Invalid native plane.
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing CSV file.
 */                                                                                                                  // | || [B.2] DOC_PN    ||
fn parse_native_ordinal_table(                                                                                       // | || [B.2] FN_PN1    ||
    scripture_root: &Path,                                                                                           // | || [B.2] FN_PN2    ||
    translation: &str,                                                                                               // | || [B.2] FN_PN3    ||
) -> Result<Vec<(usize, String, usize, usize)>, String> {                                                            // | || [B.2] FN_PN4    ||
    let idx_root = scripture_root.join("indexes");                                                                   // | || [B.2] PN_IR     ||
    let csv_path = match translation.trim().to_ascii_uppercase().as_str() {                                          // | || [B.2] PN_M      ||
        "KJV" => idx_root.join("kjv").join("ordinal").join("kjv-ordinal-index.csv"),                                 // | || [B.2] PN_K      ||
        "WEB" => idx_root.join("web").join("ordinal").join("web-ordinal-index.csv"),                                 // | || [B.2] PN_W      ||
        other => return Err(format!("Unsupported native plane '{other}' (expected KJV or WEB)")),                    // | || [B.2] PN_E      ||
    };                                                                                                               // | || [B.2] PN_ME     ||
    let raw = fs::read_to_string(&csv_path)                                                                          // | || [B.2] PN_R0     ||
        .map_err(|e| format!("Failed to read native CSV index {}: {e}", csv_path.display()))?;                       // | || [B.2] PN_R1     ||
    let mut rows = Vec::with_capacity(WEB_CANON_COUNT);                                                              // | || [B.2] PN_RW     ||
    for (i, line) in raw.lines().enumerate() {                                                                       // | || [B.2] PN_LP     ||
        if i == 0 || line.trim().is_empty() { continue; }                                                            // | || [B.2] PN_SK     ||
        let fields = parse_csv_prefix(line, 5);                                                                      // | || [B.2] PN_FL     ||
        if fields.len() < 5 { continue; }                                                                            // | || [B.2] PN_LN     ||
        let Ok(ord) = fields[0].trim().parse::<usize>() else { continue; };                                          // | || [B.2] PN_OR     ||
        let Ok(low) = fields[4].trim().parse::<usize>() else { continue; };                                          // | || [B.2] PN_LO     ||
        if low >= 243 || ord == 0 { continue; }                                                                      // | || [B.2] PN_BD     ||
        let book = canonicalize_book_name(&fields[1]);                                                               // | || [B.2] PN_BK     ||
        let Ok(ch) = fields[2].trim().parse::<usize>() else { continue; };                                           // | || [B.2] PN_CH     ||
        let Ok(vs) = fields[3].trim().parse::<usize>() else { continue; };                                           // | || [B.2] PN_VS     ||
        rows.push((ord, book, ch, vs));                                                                              // | || [B.2] PN_PS     ||
    }                                                                                                                // | || [B.2] PN_LE     ||
    Ok(rows)                                                                                                       // ==| || [B.2] PN_RET    ||
}                                                                                                                    // | || [B.2] FN_PNE    ||
/**
 * Looks up 1-based ordinal for `(book, chap, verse)` in `rows`, handling `Psalms`/`Psalm` alias.
 *
 * # Arguments
 * - `rows`: Cached `(Book, Chapter, Verse) -> ordinal` map.
 * - `book`: Book name or alias canonicalized before lookup.
 * - `chap`: 1-based canonical chapter number.
 * - `verse`: 1-based canonical verse number.
 *
 * # Returns
 * - `Some(ordinal)` when found under canonical book name or legacy `"Psalm"`, else `None`.
 *
 * # Panics & Invariants
 * - Never panics; pure `BTreeMap` lookup with single fallback for `"Psalms"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Miss triggers sentinel/hash path.
 */                                                                                                                  // | || [B.2] DOC_LO    ||
pub(super) fn lookup_ordinal_for(                                                                                    // | || [B.2] FN_LO1    ||
    rows: &BTreeMap<OrdinalKey, usize>,                                                                              // | || [B.2] FN_LO2    ||
    book: &str,                                                                                                      // | || [B.2] FN_LO3    ||
    chap: usize,                                                                                                     // | || [B.2] FN_LO4    ||
    verse: usize,                                                                                                    // | || [B.2] FN_LO5    ||
) -> Option<usize> {                                                                                                 // | || [B.2] FN_LO6    ||
    let canon = canonicalize_book_name(book);                                                                        // | || [B.2] LO_CN     ||
    rows.get(&(canon.clone(), chap, verse)).copied().or_else(|| {                                                    // | || [B.2] LO_G1     ||
        if canon == "Psalms" {                                                                                       // | || [B.2] LO_G2A    ||
            rows.get(&("Psalm".to_string(), chap, verse)).copied()                                                   // | || [B.2] LO_G2B    ||
        } else {                                                                                                     // | || [B.2] LO_G2C    ||
            None                                                                                                     // | || [B.2] LO_G2D    ||
        }                                                                                                            // | || [B.2] LO_G2     ||
    })                                                                                                             // ==| || [B.2] LO_RET    ||
}                                                                                                                    // | || [B.2] FN_LOE    ||
/**
 * Parses CSV row fields handling doubled `""` quotes inside quoted columns.
 *
 * # Arguments
 * - `line`: Single raw CSV record line (with or without trailing `\r`).
 *
 * # Returns
 * - `Vec<String>` of unquoted field values preserving commas inside quoted strings.
 *
 * # Panics & Invariants
 * - Never panics; strips `\r` outside quotes and always emits at least one field.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: CSV parsing verified in Block 4.
 */                                                                                                                  // | || [B.2] DOC_CR    ||
#[must_use]                                                                                                          // | || [B.2] MU_CR     ||
pub fn parse_csv_row(line: &str) -> Vec<String> {                                                                    // | || [B.2] FN_CR     ||
    let mut out = Vec::new();                                                                                        // | || [B.2] CR_OT     ||
    let mut cur = String::new();                                                                                     // | || [B.2] CR_CU     ||
    let bytes = line.as_bytes();                                                                                     // | || [B.2] CR_BY     ||
    let mut in_quote = false;                                                                                        // | || [B.2] CR_IQ     ||
    let mut i = 0usize;                                                                                              // | || [B.2] CR_I      ||
    while i < bytes.len() {                                                                                          // | || [B.2] CR_LP     ||
        let b = bytes[i];                                                                                            // | || [B.2] CR_B      ||
        if in_quote {                                                                                                // | || [B.2] CR_Q0     ||
            if b == b'"' {                                                                                           // | || [B.2] CR_Q1     ||
                if i + 1 < bytes.len() && bytes[i + 1] == b'"' { cur.push('"'); i += 2; continue; }                  // | || [B.2] CR_Q2     ||
                in_quote = false;                                                                                    // | || [B.2] CR_Q3     ||
            } else {                                                                                                 // | || [B.2] CR_Q4     ||
                cur.push(b as char);                                                                                 // | || [B.2] CR_Q5     ||
            }                                                                                                        // | || [B.2] CR_QE     ||
        } else if b == b'"' {                                                                                        // | || [B.2] CR_OQ     ||
            in_quote = true;                                                                                         // | || [B.2] CR_OQ1    ||
        } else if b == b',' {                                                                                        // | || [B.2] CR_CM     ||
            out.push(std::mem::take(&mut cur));                                                                      // | || [B.2] CR_CM1    ||
        } else if b != b'\r' {                                                                                       // | || [B.2] CR_CH     ||
            cur.push(b as char);                                                                                     // | || [B.2] CR_CH1    ||
        }                                                                                                            // | || [B.2] CR_IF     ||
        i += 1;                                                                                                      // | || [B.2] CR_INC    ||
    }                                                                                                                // | || [B.2] CR_LE     ||
    out.push(cur);                                                                                                   // | || [B.2] CR_FL     ||
    out                                                                                                            // ==| || [B.2] CR_RET    ||
}                                                                                                                    // | || [B.2] FN_CRE    ||
/**
 * Fast prefix CSV splitter extracting up to `max_cols` unquoted leading columns from `line`.
 *
 * # Arguments
 * - `line`: Single Track 3 ordinal CSV line whose leading columns contain no embedded commas.
 * - `max_cols`: Maximum number of comma-delimited columns to collect before stopping.
 *
 * # Returns
 * - `Vec<String>` containing at most `max_cols` parsed prefix fields.
 *
 * # Panics & Invariants
 * - Never panics; strips `"` and `\r` bytes and stops scanning immediately at `max_cols`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Accelerates CSV ordinal loads.
 */                                                                                                                  // | || [B.2] DOC_CPX   ||
fn parse_csv_prefix(line: &str, max_cols: usize) -> Vec<String> {                                                    // | || [B.2] FN_CP     ||
    let mut out = Vec::with_capacity(max_cols);                                                                      // | || [B.2] CP_OT     ||
    let mut cur = String::new();                                                                                     // | || [B.2] CP_CU     ||
    for b in line.bytes() {                                                                                          // | || [B.2] CP_LP     ||
        if b == b',' {                                                                                               // | || [B.2] CP_CM     ||
            out.push(std::mem::take(&mut cur));                                                                      // | || [B.2] CP_PS     ||
            if out.len() >= max_cols { break; }                                                                      // | || [B.2] CP_BK     ||
        } else if b != b'"' && b != b'\r' {                                                                          // | || [B.2] CP_CH     ||
            cur.push(b as char);                                                                                     // | || [B.2] CP_C1     ||
        }                                                                                                            // | || [B.2] CP_CE     ||
    }                                                                                                                // | || [B.2] CP_LE     ||
    if out.len() < max_cols { out.push(cur); }                                                                       // | || [B.2] CP_FL     ||
    out                                                                                                            // ==| || [B.2] CP_RET    ||
}                                                                                                                    // | || [B.2] FN_CPE    ||
/**
 * Normalizes a single or `+`-joined citation chord into a lowercase canonical `BTreeSet`.
 *
 * # Arguments
 * - `citation`: Raw citation or `+`-joined chord reference string.
 *
 * # Returns
 * - `BTreeSet<String>` of canonical lowercase `"book c:v"` keys for set-based comparisons.
 *
 * # Panics & Invariants
 * - Never panics; preserves unparseable segments lowercased so equality checks stay sound.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Drives distinct-ref guard.
 */                                                                                                                  // | || [B.2] DOC_NS    ||
pub(super) fn normalize_citation_set(citation: &str) -> BTreeSet<String> {                                           // | || [B.2] FN_NS     ||
    let mut set = BTreeSet::new();                                                                                   // | || [B.2] NS_ST     ||
    for part in citation.split('+').map(str::trim).filter(|s| !s.is_empty()) {                                       // | || [B.2] NS_LP     ||
        if let Ok((book, chap, verse)) = parse_single_citation(part) {                                               // | || [B.2] NS_PR     ||
            set.insert(format!("{} {}:{}", book.to_ascii_lowercase(), chap, verse));                                 // | || [B.2] NS_OK     ||
        } else {                                                                                                     // | || [B.2] NS_EL     ||
            set.insert(part.to_ascii_lowercase());                                                                   // | || [B.2] NS_FL     ||
        }                                                                                                            // | || [B.2] NS_PE     ||
    }                                                                                                                // | || [B.2] NS_LE     ||
    set                                                                                                            // ==| || [B.2] NS_RET    ||
}                                                                                                                    // | || [B.2] FN_NSE    ||
/**
 * Enforces `Numbers 35:30` / `Deuteronomy 19:15`: KJV (`0`) and WEB (`+1`) must be two strictly
 * distinct witnesses (`kjv_ref != web_ref`) to avoid an ALGO-02 hash break.
 *
 * # Arguments
 * - `kjv_ref`: KJV Anchor (`0`) citation or chord string.
 * - `web_ref`: WEB Light (`+1`) citation or chord string.
 *
 * # Returns
 * - `Ok(())` when both sets are non-empty and distinct, or `Err(String)` on collision/empty.
 *
 * # Errors
 * - Empty or identical normalized sets (`[E-SEAL-0403 | Tryte5 251/0xFB TrapParityCrc]`).
 *
 * # Panics & Invariants
 * - Never panics; normalizes aliases (`Psalm`/`Psalms`) before comparing citation sets.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Same-witness ALGO-02 break.
 */                                                                                                                  // | || [B.2] DOC_VD    ||
pub fn validate_distinct_witness_refs(kjv_ref: &str, web_ref: &str) -> Result<(), String> {                          // | || [B.2] FN_VD     ||
    let kjv_set = normalize_citation_set(kjv_ref);                                                                   // | || [B.2] VD_K      ||
    let web_set = normalize_citation_set(web_ref);                                                                   // | || [B.2] VD_W      ||
    if kjv_set.is_empty() || web_set.is_empty() || kjv_set == web_set {                                              // | || [B.2] VD_CHK    ||
        return Err(format!(                                                                                          // | || [B.2] VD_E0     ||
            concat!(                                                                                                 // | || [B.2] VD_E0A    ||
                "ALGO-02 hash break: KJV witness ('{}') and WEB witness ('{}') ",                                    // | || [B.2] VD_E1A    ||
                "must be TWO DISTINCT verses (Deuteronomy 19:15)"                                                    // | || [B.2] VD_E1     ||
            ),                                                                                                       // | || [B.2] VD_E1E    ||
            kjv_ref,                                                                                                 // | || [B.2] VD_E1K    ||
            web_ref                                                                                                  // | || [B.2] VD_E1W    ||
        ));                                                                                                          // | || [B.2] VD_E2     ||
    }                                                                                                                // | || [B.2] VD_CE     ||
    Ok(())                                                                                                         // ==| || [B.2] VD_RET    ||
}                                                                                                                    // | || [B.2] FN_VDE    ||
/**
 * Resolves an explicitly declared Block 5 third-key witness reference on `mode.plane()`.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `mode`: Active `SealMode` selecting `"WEB"` (`Open`/`CrossLock`) or `"KJV"` (`Close`).
 * - `reference`: Declared Block 5 third-key citation (`"Book C:V"`).
 *
 * # Returns
 * - `Ok(ThirdKeyWitness)` carrying ordinal, `[VAR:0xNN]`-aware cube coord, and `.txt` path.
 *
 * # Errors
 * - Malformed citation (`[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc]`).
 * - Missing verse or ordinal index (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
 *
 * # Panics & Invariants
 * - Never panics; binds Tryte5 `prelock_signal` whenever the verse is a barred WEB variant.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed reference.
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Reference absent on target plane.
 */                                                                                                                  // | || [B.2] DOC_TK    ||
#[cfg_attr(not(omni_has_local_cipher), allow(dead_code))]                                                            // | || [B.2] ATTR_TK   ||
pub(super) fn load_third_key_by_ref(                                                                                 // | || [B.2] FN_TK1    ||
    scripture_root: &Path,                                                                                           // | || [B.2] FN_TK2    ||
    mode: SealMode,                                                                                                  // | || [B.2] FN_TK3    ||
    reference: &str,                                                                                                 // | || [B.2] FN_TK4    ||
) -> Result<ThirdKeyWitness, String> {                                                                               // | || [B.2] FN_TK5    ||
    let (book, chap, verse) = parse_single_citation(reference)?;                                                     // | || [B.2] TK_PR     ||
    let canon_ref = format!("{book} {chap}:{verse}");                                                                // | || [B.2] TK_RF     ||
    let plane = mode.plane();                                                                                        // | || [B.2] TK_PL     ||
    let cache = get_scripture_store_cache(scripture_root);                                                           // | || [B.2] TK_CC     ||
    let ord_map = cache.lookup_for(plane)?;                                                                          // | || [B.2] TK_OM     ||
    let variants = if plane == "WEB" { cache.variants() } else { &[] };                                              // | || [B.2] TK_VR     ||
    let variant_sentinel = variants                                                                                  // | || [B.2] TK_VS0    ||
        .iter()                                                                                                      // | || [B.2] TK_VS1    ||
        .find(|v| v.book.eq_ignore_ascii_case(&book) && v.chapter == chap && v.verse == verse)                       // | || [B.2] TK_VS2    ||
        .map(|v| v.trite);                                                                                           // | || [B.2] TK_VS3    ||
    let ord = lookup_ordinal_for(ord_map, &book, chap, verse).unwrap_or_else(|| {                                    // | || [B.2] TK_OR0    ||
        variant_sentinel.map_or(0, |tr| KJV_CANON_COUNT + (tr as usize - 242))                                       // | || [B.2] TK_OR1    ||
    });                                                                                                              // | || [B.2] TK_OR2    ||
    if ord == 0 {                                                                                                    // | || [B.2] TK_Z      ||
        return Err(format!("3rd key reference '{canon_ref}' not found on Track 3 {plane} plane"));                   // | || [B.2] TK_ZE     ||
    }                                                                                                                // | || [B.2] TK_ZEND   ||
    let mut coord = coord_from_ordinal(ord);                                                                         // | || [B.2] TK_CD     ||
    if let Some(tr) = variant_sentinel {                                                                             // | || [B.2] TK_VL0    ||
        coord.label = format!("{}[VAR:0x{:02X}]", coord.label, tr);                                                  // | || [B.2] TK_VL     ||
    }                                                                                                                // | || [B.2] TK_VL1    ||
    let txt_path = Some(resolve_verse_txt_path(scripture_root, plane, &book, chap, verse));                          // | || [B.2] TK_TP     ||
    Ok(ThirdKeyWitness {                                                                                             // | || [B.2] TK_LIT    ||
        mode,                                                                                                        // | || [B.2] TK_L0     ||
        plane: plane.to_string(),                                                                                    // | || [B.2] TK_L1     ||
        ordinal: ord,                                                                                                // | || [B.2] TK_L2     ||
        reference: canon_ref,                                                                                        // | || [B.2] TK_L3     ||
        coord,                                                                                                       // | || [B.2] TK_L4     ||
        variant_sentinel,                                                                                            // | || [B.2] TK_L5     ||
        prelock_signal: variant_sentinel.and_then(prelock_sentinel_for_trite),                                       // | || [B.2] TK_L6     ||
        txt_path,                                                                                                    // | || [B.2] TK_L7     ||
    })                                                                                                             // ==| || [B.2] TK_RET    ||
}                                                                                                                    // | || [B.2] FN_TKE    ||
/**
 * Loads normalized pure 7-bit ASCII verse text for `third` from Track 3 disk.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `third`: Resolved `ThirdKeyWitness` carrying optional cached `.txt` path and reference.
 *
 * # Returns
 * - `Ok(String)` normalized 7-bit ASCII text for the 3rd combined witness.
 *
 * # Errors
 * - Unreadable `.txt` file or missing witness (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
 *
 * # Panics & Invariants
 * - Never panics; reads direct `txt_path` first and falls back to `load_witness_from_store`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing/unreadable 3rd-key text.
 */                                                                                                                  // | || [B.2] DOC_LT    ||
pub fn load_third_key_text(                                                                                          // | || [B.2] FN_LT0    ||
    scripture_root: &Path,                                                                                           // | || [B.2] FN_LT1    ||
    third: &ThirdKeyWitness,                                                                                         // | || [B.2] FN_LT2    ||
) -> Result<String, String> {                                                                                        // | || [B.2] FN_LT     ||
    if let Some(ref p) = third.txt_path && p.is_file() {                                                             // | || [B.2] LT_PT     ||
        let cache = get_scripture_store_cache(scripture_root);                                                       // | || [B.2] LT_CC     ||
        return cache                                                                                                 // | || [B.2] LT_R0     ||
            .read_verse_text(p)                                                                                      // | || [B.2] LT_R1     ||
            .map_err(|e| format!("Failed reading 3rd key text {}: {e}", p.display()));                               // | || [B.2] LT_R2     ||
    }                                                                                                                // | || [B.2] LT_PE     ||
    let loaded = load_witness_from_store(scripture_root, &third.plane, &third.reference)?;                           // | || [B.2] LT_FB     ||
    Ok(loaded.text)                                                                                                // ==| || [B.2] LT_RET    ||
}                                                                                                                    // | || [B.2] FN_LTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Surrounding Chapter & Passage Window Readers & Status Evaluator | Z=0 PASSAGE CONTEXT ]-------+ || [B.3] PASSAGES  ||
// || | DOC: WHAT - Loads surrounding passage windows (`load_passage_window`) & full chapters (`load_chapter_passage`). | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Word-First study grounded in full chapter context rather than isolated single-verse snippets. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Validates citations via `canon`, clamps radius `<= 25`, and reuses `ScriptureStoreCache` cleanly.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Contextual Passage Window Readers & Quad-State Evaluator ([STD]) ]--------------------------------- | || [B.3.1] PSG_FNS ||
// || | - - [ Group B.3.1.a: `load_passage_window`, `load_chapter_passage` & `eval_store_pair_status` ] - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Loads a surrounding passage window (`max(1, V - r) ..= V + r`) around `citation` (`Book C:V`).
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `translation`: Target plane (`"KJV"` or `"WEB"`, case-insensitive).
 * - `citation`: Canonical center citation (`"Book C:V"`).
 * - `radius`: Symmetric verse radius (clamped to `MAX_PASSAGE_WINDOW_RADIUS = 25`).
 *
 * # Returns
 * - `Ok(PassageWindow)` containing sequential surrounding verses with cube coordinates.
 *
 * # Errors
 * - Unsupported plane (`[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc]`).
 * - Malformed or out-of-canon ref (`[E-SEAL-0401 | Tryte5 251]` / `[E-SEAL-0405 | Tryte5 249]`).
 * - Focal verse missing on disk (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
 *
 * # Panics & Invariants
 * - Never panics; stops immediately past chapter end after `center` and verifies focal presence.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Bad citation syntax.
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Focal verse missing on disk.
 * - `[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unsupported plane.
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Out-of-canon chapter/verse.
 */                                                                                                                  // | || [B.3] DOC_PW    ||
pub fn load_passage_window(                                                                                          // | || [B.3] FN_PW1    ||
    scripture_root: &Path,                                                                                           // | || [B.3] FN_PW2    ||
    translation: &str,                                                                                               // | || [B.3] FN_PW3    ||
    citation: &str,                                                                                                  // | || [B.3] FN_PW4    ||
    radius: usize,                                                                                                   // | || [B.3] FN_PW5    ||
) -> Result<PassageWindow, String> {                                                                                 // | || [B.3] FN_PW6    ||
    let plane = translation.trim().to_ascii_uppercase();                                                             // | || [B.3] PW_PL     ||
    if plane != "KJV" && plane != "WEB" {                                                                            // | || [B.3] PW_PC     ||
        return Err(format!("Unsupported translation plane '{translation}' (expected KJV or WEB)"));                  // | || [B.3] PW_PE     ||
    }                                                                                                                // | || [B.3] PW_PCE    ||
    let (spec, chap, center) = validate_store_citation(citation)                                                     // | || [B.3] PW_VS0    ||
        .map_err(|code| format!("[{code}] Invalid canonical citation '{citation}'"))?;                               // | || [B.3] PW_VS1    ||
    let r = radius.min(MAX_PASSAGE_WINDOW_RADIUS);                                                                   // | || [B.3] PW_RD     ||
    let start_v = center.saturating_sub(r).max(1);                                                                   // | || [B.3] PW_ST     ||
    let end_cap = center.saturating_add(r);                                                                          // | || [B.3] PW_EN     ||
    let cache = get_scripture_store_cache(scripture_root);                                                           // | || [B.3] PW_CC     ||
    let ord_map = cache.lookup_for(&plane).ok();                                                                     // | || [B.3] PW_OM     ||
    let mut verses = Vec::new();                                                                                     // | || [B.3] PW_VEC    ||
    let mut found_center = false;                                                                                    // | || [B.3] PW_FC     ||
    for v in start_v..=end_cap {                                                                                     // | || [B.3] PW_LP     ||
        let vp = resolve_verse_txt_path(scripture_root, &plane, spec.name, chap, v);                                 // | || [B.3] PW_VP     ||
        if let Ok(text) = cache.read_verse_text(&vp) {                                                               // | || [B.3] PW_OK     ||
            if v == center { found_center = true; }                                                                  // | || [B.3] PW_CF     ||
            let ord = ord_map.and_then(|m| lookup_ordinal_for(m, spec.name, chap, v)).unwrap_or(0);                  // | || [B.3] PW_OR     ||
            verses.push(PassageVerse {                                                                               // | || [B.3] PW_PV0    ||
                verse: v,                                                                                            // | || [B.3] PW_PV1    ||
                reference: format!("{} {chap}:{v}", spec.name),                                                      // | || [B.3] PW_PV2    ||
                text,                                                                                                // | || [B.3] PW_PV3    ||
                coord: coord_from_ordinal(ord),                                                                      // | || [B.3] PW_PV4    ||
            });                                                                                                      // | || [B.3] PW_PVE    ||
        } else if v > center {                                                                                       // | || [B.3] PW_BK     ||
            break;                                                                                                   // | || [B.3] PW_BK1    ||
        }                                                                                                            // | || [B.3] PW_OE     ||
    }                                                                                                                // | || [B.3] PW_LE     ||
    if !found_center {                                                                                               // | || [B.3] PW_MS     ||
        let bname = spec.name;                                                                                       // | || [B.3] PW_MN     ||
        return Err(format!("Focal verse missing in {plane} store: {bname} {chap}:{center}"));                        // | || [B.3] PW_ME     ||
    }                                                                                                                // | || [B.3] PW_MSE    ||
    let first_v = verses.first().map_or(center, |x| x.verse);                                                        // | || [B.3] PW_F      ||
    let last_v = verses.last().map_or(center, |x| x.verse);                                                          // | || [B.3] PW_L      ||
    Ok(PassageWindow {                                                                                               // | || [B.3] PW_LIT    ||
        translation: plane,                                                                                          // | || [B.3] PW_L0     ||
        book: spec.name.to_string(),                                                                                 // | || [B.3] PW_L1     ||
        chapter: chap,                                                                                               // | || [B.3] PW_L2     ||
        center_verse: center,                                                                                        // | || [B.3] PW_L3     ||
        start_verse: first_v,                                                                                        // | || [B.3] PW_L4     ||
        end_verse: last_v,                                                                                           // | || [B.3] PW_L5     ||
        verses,                                                                                                      // | || [B.3] PW_L6     ||
    })                                                                                                             // ==| || [B.3] PW_RET    ||
}                                                                                                                    // | || [B.3] FN_PWE    ||
/**
 * Loads every sequential verse (`1..=N`) present in `Chapter_<chapter>` for contextual study.
 *
 * # Arguments
 * - `scripture_root`: Root directory of Track 3 Scripture on disk.
 * - `translation`: Target plane (`"KJV"` or `"WEB"`, case-insensitive).
 * - `book`: Canonical book name, directory slug, or alias.
 * - `chapter`: 1-based canonical chapter number.
 *
 * # Returns
 * - `Ok(PassageWindow)` spanning verses `1..=end_v` (bounded at `<= 200`, covering Psalm 119).
 *
 * # Errors
 * - Unsupported plane (`[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc]`).
 * - Out-of-canon book/chapter (`[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds]`).
 * - Chapter directory or verse files missing (`[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus]`).
 *
 * # Panics & Invariants
 * - Never panics; verifies book/chapter against `canon` before touching disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing chapter on disk.
 * - `[E-SEAL-0404 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unsupported plane.
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Out-of-canon book/chapter.
 */                                                                                                                  // | || [B.3] DOC_CP    ||
pub fn load_chapter_passage(                                                                                         // | || [B.3] FN_CP1    ||
    scripture_root: &Path,                                                                                           // | || [B.3] FN_CP2    ||
    translation: &str,                                                                                               // | || [B.3] FN_CP3    ||
    book: &str,                                                                                                      // | || [B.3] FN_CP4    ||
    chapter: usize,                                                                                                  // | || [B.3] FN_CP5    ||
) -> Result<PassageWindow, String> {                                                                                 // | || [B.3] FN_CP6    ||
    let plane = translation.trim().to_ascii_uppercase();                                                             // | || [B.3] CP_PL     ||
    if plane != "KJV" && plane != "WEB" {                                                                            // | || [B.3] CP_PC     ||
        return Err(format!("Unsupported translation plane '{translation}' (expected KJV or WEB)"));                  // | || [B.3] CP_PE     ||
    }                                                                                                                // | || [B.3] CP_PCE    ||
    let spec = validate_canonical_citation(book, chapter, 1)                                                         // | || [B.3] CP_CN0    ||
        .map_err(|code| format!("[{code}] Invalid canonical chapter '{book} {chapter}'"))?;                          // | || [B.3] CP_CN1    ||
    let cache = get_scripture_store_cache(scripture_root);                                                           // | || [B.3] CP_CC     ||
    let ord_map = cache.lookup_for(&plane).ok();                                                                     // | || [B.3] CP_OM     ||
    let mut verses = Vec::new();                                                                                     // | || [B.3] CP_VS     ||
    for v in 1..=200 {                                                                                               // | || [B.3] CP_LP     ||
        let vp = resolve_verse_txt_path(scripture_root, &plane, spec.name, chapter, v);                              // | || [B.3] CP_VP     ||
        let Ok(text) = cache.read_verse_text(&vp) else { break; };                                                   // | || [B.3] CP_RD     ||
        let ord = ord_map.and_then(|m| lookup_ordinal_for(m, spec.name, chapter, v)).unwrap_or(0);                   // | || [B.3] CP_OR     ||
        verses.push(PassageVerse {                                                                                   // | || [B.3] CP_PV0    ||
            verse: v,                                                                                                // | || [B.3] CP_PV1    ||
            reference: format!("{} {chapter}:{v}", spec.name),                                                       // | || [B.3] CP_PV2    ||
            text,                                                                                                    // | || [B.3] CP_PV3    ||
            coord: coord_from_ordinal(ord),                                                                          // | || [B.3] CP_PV4    ||
        });                                                                                                          // | || [B.3] CP_PVE    ||
    }                                                                                                                // | || [B.3] CP_LE     ||
    if verses.is_empty() {                                                                                           // | || [B.3] CP_EM     ||
        let bname = spec.name;                                                                                       // | || [B.3] CP_ENM    ||
        return Err(format!("Chapter missing in {plane} store: {bname} {chapter}"));                                  // | || [B.3] CP_EME    ||
    }                                                                                                                // | || [B.3] CP_EMEND  ||
    let end_v = verses.last().map_or(1, |x| x.verse);                                                                // | || [B.3] CP_EN     ||
    Ok(PassageWindow {                                                                                               // | || [B.3] CP_LIT    ||
        translation: plane,                                                                                          // | || [B.3] CP_L0     ||
        book: spec.name.to_string(),                                                                                 // | || [B.3] CP_L1     ||
        chapter,                                                                                                     // | || [B.3] CP_L2     ||
        center_verse: 1,                                                                                             // | || [B.3] CP_L3     ||
        start_verse: 1,                                                                                              // | || [B.3] CP_L4     ||
        end_verse: end_v,                                                                                            // | || [B.3] CP_L5     ||
        verses,                                                                                                      // | || [B.3] CP_L6     ||
    })                                                                                                             // ==| || [B.3] CP_RET    ||
}                                                                                                                    // | || [B.3] FN_CPE    ||
/**
 * Evaluates an optional `(kjv_ref, web_ref)` pair against canon & distinctness (`StoreStatus`).
 *
 * # Arguments
 * - `pair`: Optional witness citation tuple (`None` yields `StoreStatus::Await`).
 *
 * # Returns
 * - `Proceed` when both citations are canonical and distinct, `Await` on `None`, else `Rollback`.
 *
 * # Panics & Invariants
 * - Never panics; requires zero disk I/O by combining `validate_store_citation` and distinctness.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Bad citation -> Rollback.
 * - `[E-SEAL-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Same witness -> Rollback.
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Out of canon -> Rollback.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_store_pair_status(pair: Option<(&str, &str)>) -> StoreStatus {                                           // | || [B.3] FN_EV     ||
    let Some((k, w)) = pair else { return StoreStatus::Await; };                                                     // | || [B.3] EV_N      ||
    if validate_store_citation(k).is_ok()                                                                            // | || [B.3] EV_C1     ||
        && validate_store_citation(w).is_ok()                                                                        // | || [B.3] EV_C2     ||
        && validate_distinct_witness_refs(k, w).is_ok()                                                              // | || [B.3] EV_C3     ||
    {                                                                                                                // | || [B.3] EV_OK     ||
        StoreStatus::Proceed                                                                                       // ==| || [B.3] EV_P      ||
    } else {                                                                                                         // | || [B.3] EV_EL     ||
        StoreStatus::Rollback                                                                                        // | || [B.3] EV_R      ||
    }                                                                                                                // | || [B.3] EV_CE     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Reads clean Bible verses and full surrounding passages offline with zero network calls.: || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Unifies `Tryte5Trunk`-backed `prelock_sentinel_for_trite`, mtime-cached CSV/txt  : || [B.4] INTERMED  ||
// ||   :   lookups, `validate_distinct_witness_refs`, `load_passage_window`, and `load_chapter_passage` in one leaf.   : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-5D (`0x08`) Track 3 I/O engine preserving every Mode-A    : || [B.4] ENGINE    ||
// ||   :   `pub(super)` cache symbol while dogfooding Rung-1 `Tryte5Trunk` and Rung-5B `canon` boundary checks.        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Store 4x4 DAR Bench     | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-5D Store 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-5D Track 3 store, 13 Tryte5 sentinels & passage context 4x4 DAR proof bench.    | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, 31,102/31,115, 13 slots & POD sizes.  | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `store_self_audit` verifying 13 Tryte5 sentinels, citations & normalization. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `store_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.        | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite over sentinels, CSV & Proof Sheets.    | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `store_proof_sheet` (16B POD, 1x eval, `0x08` baton relay).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=ledger`, `AUDIT --> CLOSING`). | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (standby) | -1:ROLLBACK (E-SEAL-0401..0405) | NULL:HALT (E-SEAL-0406).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Rung-5D Calipers) | Z=0 CALIBERS ]--------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time `const _: () = assert!` calipers across Rev 5, `0x08`, canon totals & PODs.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if lower seals, 13-sentinel count, or 20B/16B POD layouts drift.      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc`; summarized in `store_static_proof()` for `A.5`.          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Corpus Totals & POD Size Calipers ([MIN/REQ]) ]----------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Rung-5D Store Calipers ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(STORE_INTERFACE_REV == 5 && STORE_BATON_BIT == 0x08);                                        // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] SL_OPEN   ||
    ERROR_SEALED == 1 && CRYPTO_SEALED == 1 && CANON_SEALED == 1 && CUBE_SEALED == 1                                 // | || [A.1] SL_ALL    ||
);                                                                                                                 // ==| || [A.1] SL_PIN    ||
const _: () = assert!(                                                                                               // | || [A.1] CT_OPEN   ||
    CANONICAL_BOOK_COUNT == 66 && KJV_CANON_COUNT == 31_102 && WEB_CANON_COUNT == 31_115                             // | || [A.1] CT_NUM    ||
        && PRELOCK_SENTINEL_COUNT == 13 && BARRED_VARIANT_REFS.len() == 13                                           // | || [A.1] CT_SNT    ||
        && MAX_PASSAGE_WINDOW_RADIUS == 25                                                                           // | || [A.1] CT_RAD    ||
);                                                                                                                 // ==| || [A.1] CT_PIN    ||
const _: () = assert!(core::mem::size_of::<StoreFlightCard>() == 20);                                              // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<StoreProofSheet>() == 16);                                              // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (StoreStatus::Proceed as i8) == 1 && (StoreStatus::Await as i8) == 0                                             // | || [A.1] T4_POS    ||
        && (StoreStatus::Rollback as i8) == -1 && (StoreStatus::Halt as i8) == -2                                    // | || [A.1] T4_NEG    ||
        && DIAG_SEAL_STORE_BAD_REF.subcode == 401 && DIAG_SEAL_STORE_HALT.subcode == 406                             // | || [A.1] T4_DIAG   ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
/**
 * Static proof latch certifying Rung-5D store calipers and downward seals (`true`).
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when revision `5`, baton `0x08`, lower seals (`error`, `crypto`, `canon`, `cube`), and
 * 20-byte / 16-byte POD sizes all verify cleanly.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and mirrors compile-time assertions for Block 4 Proof Sheets.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: All Rung-5D calipers hold.
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Caliper drift blocks store commit.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn store_static_proof() -> bool {                                                                          // | || [A.1] FN_SP     ||
    STORE_INTERFACE_REV == 5                                                                                         // | || [A.1] SP_1      ||
        && STORE_BATON_BIT == 0x08                                                                                   // | || [A.1] SP_2      ||
        && ERROR_SEALED == 1                                                                                         // | || [A.1] SP_3      ||
        && CRYPTO_SEALED == 1                                                                                        // | || [A.1] SP_4      ||
        && CANON_SEALED == 1                                                                                         // | || [A.1] SP_5      ||
        && CUBE_SEALED == 1                                                                                          // | || [A.1] SP_6      ||
        && core::mem::size_of::<StoreFlightCard>() == 20                                                             // | || [A.1] SP_7      ||
        && core::mem::size_of::<StoreProofSheet>() == 16                                                           // ==| || [A.1] SP_8      ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Store & Tryte5 Self-Audit) | Z=0 PROBE ]------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies 13 Tryte5 sentinels, book normalization, citation guards, distinct check & CSV parsing.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `store_self_audit` 100% deterministic in memory even in isolated Mode B builds without disk.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Checks every slot `243..=255` against `Tryte5Trunk` + Deuteronomy 19:15 witness distinctness.       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive In-Memory Sentinel, Citation & Normalization Audit ([MIN/REQ]) ]------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Tryte5 243..=255 Parity, Citation Validation & CSV Parser Self-Audit ] - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes O(1) in-memory preflight checks over all 13 `Tryte5Trunk`-aligned sentinels
 * (`243..=255`), book canonicalization, citation boundary validation, `Deuteronomy 19:15` witness
 * distinctness, ASCII text normalization, and quoted CSV parsing (zero filesystem dependency).
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `Ok(())` when all 13 Tryte5 sentinel rows, canonical aliases, citation guards, distinctness
 * checks, text normalizer, and CSV parser pass cleanly in memory.
 *
 * # Errors
 * Returns `Err("[E-SEAL-0406] ...")` if any static caliper, Tryte5 parity slot, citation rule,
 * normalizer check, or CSV guard drifts.
 *
 * # Panics & Invariants
 * Never panics and performs zero disk I/O so Mode B builds audit identically offline.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Store self-audit passed clean.
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Store self-audit tripwire triggered.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn store_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] SELF      ||
    if !store_static_proof() {                                                                                       // | || [A.2] SA_SP     ||
        return Err("[E-SEAL-0406] store self-audit failed: static calipers invalid");                                // | || [A.2] SA_SPE    ||
    }                                                                                                                // | || [A.2] SA_SPEND  ||
    if prelock_sentinel_for_trite(242).is_some() {                                                                   // | || [A.2] SA_242    ||
        return Err("[E-SEAL-0406] store self-audit failed: in-band tryte 242 flagged as sentinel");                  // | || [A.2] SA_242E   ||
    }                                                                                                                // | || [A.2] SA_242D   ||
    for trite in 243u8..=255u8 {                                                                                     // | || [A.2] SA_LP     ||
        let Some(sig) = prelock_sentinel_for_trite(trite) else {                                                     // | || [A.2] SA_SG     ||
            return Err("[E-SEAL-0406] store self-audit failed: missing Tryte5 sentinel slot");                       // | || [A.2] SA_SGE    ||
        };                                                                                                           // | || [A.2] SA_SGD    ||
        let Some(trunk) = Tryte5Trunk::from_u8(trite) else {                                                         // | || [A.2] SA_TK     ||
            return Err("[E-SEAL-0406] store self-audit failed: Tryte5Trunk slot lookup failed");                     // | || [A.2] SA_TKE    ||
        };                                                                                                           // | || [A.2] SA_TKD    ||
        if sig.symbol != trunk.short_symbol()                                                                        // | || [A.2] SA_P1     ||
            || sig.t4_state != trunk.t4_state_token()                                                                // | || [A.2] SA_P2     ||
            || sig.recoverable != trunk.is_recoverable()                                                             // | || [A.2] SA_P3     ||
        {                                                                                                            // | || [A.2] SA_PC     ||
            return Err("[E-SEAL-0406] store self-audit failed: Tryte5Trunk parity drifted");                         // | || [A.2] SA_PE     ||
        }                                                                                                            // | || [A.2] SA_PCE    ||
    }                                                                                                                // | || [A.2] SA_LPE    ||
    let bar243 = barred_variant_signal_for_ref("1 Corinthians 16:27");                                               // | || [A.2] SA_BR     ||
    if bar243.as_ref().map(|s| s.trite) != Some(243)                                                                 // | || [A.2] SA_C1     ||
        || canonicalize_book_name("Psalm") != "Psalms"                                                               // | || [A.2] SA_C2     ||
        || canonicalize_book_name("Song_of_Solomon") != "Song of Solomon"                                            // | || [A.2] SA_C3     ||
        || parse_single_citation("2 Chronicles 17:12") != Ok(("2 Chronicles".to_string(), 17, 12))                   // | || [A.2] SA_C4     ||
        || validate_store_citation("Jude 2:1") != Err(DIAG_SEAL_STORE_OUT_OF_CANON)                                  // | || [A.2] SA_C5     ||
        || validate_distinct_witness_refs("John 6:35", "John 6:35").is_ok()                                          // | || [A.2] SA_C6     ||
        || validate_distinct_witness_refs("Matthew 4:4", "John 6:51").is_err()                                       // | || [A.2] SA_C7     ||
        || normalize_verse_text("\u{feff}Bread {1} of\r\nlife") != "Bread of life"                                   // | || [A.2] SA_C8     ||
        || parse_csv_row("1,\"a, \"\"b\"\"\",3").len() != 3                                                          // | || [A.2] SA_C9     ||
    {                                                                                                                // | || [A.2] SA_CC     ||
        return Err("[E-SEAL-0406] store self-audit failed: citation, norm, or CSV guard drifted");                   // | || [A.2] SA_CE     ||
    }                                                                                                                // | || [A.2] SA_CCE    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `store_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on sentinel drift and screens KJV/WEB witness pairs before disk reads.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `store_self_audit()` with `eval_store_pair_status(pair)` cleanly in memory.                | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for Rung-5D `scripture::store` returning [`StoreStatus`].
 *
 * # Arguments
 * - `pair`: Optional `(kjv_ref, web_ref)` witness reference pair screened after self-audit.
 *
 * # Returns
 * [`StoreStatus::Proceed`] for a valid distinct pair, [`StoreStatus::Await`] when `pair` is
 * `None`, [`StoreStatus::Rollback`] on citation/same-verse faults, or [`StoreStatus::Halt`] if
 * [`store_self_audit`] fails.
 *
 * # Panics & Invariants
 * Never panics and performs zero disk I/O; fails closed to `Halt` when self-audit breaks.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Valid distinct witness pair.
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Standby `None` pair probe.
 * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed citation syntax.
 * - `[E-SEAL-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Duplicate KJV/WEB witness.
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Out-of-canon chapter/verse.
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Store self-audit failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn store_triad_gate(pair: Option<(&str, &str)>) -> StoreStatus {                                                 // | || [A.3] FN_TG     ||
    if !store_static_proof() || store_self_audit().is_err() {                                                        // | || [A.3] TG_WIRE   ||
        return StoreStatus::Halt;                                                                                    // | || [A.3] TG_HALT   ||
    }                                                                                                                // | || [A.3] TG_WE     ||
    eval_store_pair_status(pair)                                                                                   // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_store_pins@R20 | A.2=store_self_audit@R10 | A.3=store_triad_gate@R15 | A.4=unit_suite@R5     | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Inline Unit Suite | Z=0 UNIT_TESTS ]---------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants, Emergence).                | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves Tryte5 sentinels, citation guards, passage windows & 16B/20B PODs hold cleanly.              | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test code leaks into Blocks 2, 3, or 5.                | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Store Unit Tests ([STD]) ]----------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 Always-Pass unit test covering book bounds, citations, aliases, and verse cleaning.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` on green assertion pass.
     *
     * # Panics & Invariants
     * Panics via `assert!` if canonical book bounds, citation parsing, or text folding drifts.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Valid store inputs pass clean.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_store_sec1_always_pass() {                                                                               // | || [A.4] SEC1_PASS ||
        assert!(is_canonical_book_number(1) && is_canonical_book_number(66));                                        // | || [A.4] T1_BN     ||
        let (spec, c, v) = validate_store_citation("2 Chronicles 17:12").expect("valid ref");                        // | || [A.4] T1_VC     ||
        assert_eq!((spec.number, c, v), (14, 17, 12));                                                               // | || [A.4] T1_EQ     ||
        assert_eq!(canonicalize_book_name("1_Corinthians"), "1 Corinthians");                                        // | || [A.4] T1_CN     ||
        let norm = normalize_verse_text("  He said, \u{201c}Amen\u{201d} {2} \u{2014} truly  ");                     // | || [A.4] T1_NM     ||
        assert_eq!(norm, "He said, \"Amen\" - truly");                                                               // | || [A.4] T1_NME    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 Never-Fail unit test verifying rejection of invalid books, citations, and duplicates.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` on green assertion pass.
     *
     * # Panics & Invariants
     * Panics via `assert!` if malformed refs, out-of-canon chapters, same-verse aliases, or
     * in-band trytes (`0`, `242`) bypass store guards.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed ref caught.
     * - `[E-SEAL-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Duplicate pair caught.
     * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Out-of-canon ref caught.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_store_sec2_never_fail() {                                                                                // | || [A.4] SEC2_FAIL ||
        assert!(!is_canonical_book_number(0) && !is_canonical_book_number(67));                                      // | || [A.4] T2_BN     ||
        assert_eq!(validate_store_citation("NotARef"), Err(DIAG_SEAL_STORE_BAD_REF));                                // | || [A.4] T2_BR     ||
        assert_eq!(validate_store_citation("Psalms 151:1"), Err(DIAG_SEAL_STORE_OUT_OF_CANON));                      // | || [A.4] T2_OC     ||
        assert!(validate_distinct_witness_refs("Psalm 40:7", "Psalms 40:7").is_err());                               // | || [A.4] T2_SM     ||
        assert_eq!(prelock_sentinel_for_trite(0), None);                                                             // | || [A.4] T2_S0     ||
        assert_eq!(prelock_sentinel_for_trite(242), None);                                                           // | || [A.4] T2_S2     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 Invariant unit test verifying Tryte5 sentinel slots and live passage window loading.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` on green assertion pass (live corpus checks skip cleanly if Track 3 root is absent).
     *
     * # Panics & Invariants
     * Panics via `assert!` if Tryte5 sentinel states (`248`, `252`, `254`), `Await` standby, or
     * `John 6:35` / `Psalms 117` passage windows drift.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Standby `None` probe and `254` slot.
     * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Slot `248` TRAP_BUS parity.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_store_sec3_invariants_and_assertions() {                                                                 // | || [A.4] SEC3_INV  ||
        let s248 = prelock_sentinel_for_trite(248).expect("TRAP_BUS");                                               // | || [A.4] T3_S8     ||
        let s252 = prelock_sentinel_for_trite(252).expect("TRAP_WATCHDOG");                                          // | || [A.4] T3_S2     ||
        let s254 = prelock_sentinel_for_trite(254).expect("TRAP_RESERVED");                                          // | || [A.4] T3_S4     ||
        assert_eq!((s248.t4_state, s248.recoverable), ("-1:ROLLBACK", true));                                        // | || [A.4] T3_C8     ||
        assert_eq!((s252.t4_state, s252.recoverable), ("NULL:HALT", false));                                         // | || [A.4] T3_C2     ||
        assert_eq!((s254.t4_state, s254.recoverable), ("0:AWAIT", true));                                            // | || [A.4] T3_C4     ||
        assert_eq!(eval_store_pair_status(None), StoreStatus::Await);                                                // | || [A.4] T3_AW     ||
        if let Some(root) = discover_scripture_root() {                                                              // | || [A.4] T3_RT     ||
            let win = load_passage_window(&root, "KJV", "John 6:35", 1).expect("John 6 window");                     // | || [A.4] T3_PW     ||
            assert_eq!(win.start_verse, 34);                                                                         // | || [A.4] T3_PS     ||
            assert_eq!(win.end_verse, 36);                                                                           // | || [A.4] T3_PE     ||
            assert_eq!(win.verses.len(), 3);                                                                         // | || [A.4] T3_PL     ||
            let ch = load_chapter_passage(&root, "WEB", "Psalms", 117).expect("Psalms 117");                         // | || [A.4] T3_CH     ||
            assert_eq!(ch.verses.len(), 2);                                                                          // | || [A.4] T3_CL     ||
        }                                                                                                            // | || [A.4] T3_RE     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 Emergence unit test verifying Proof Sheet, Flight Card, rails, and `0x08` baton gate.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` on green assertion pass.
     *
     * # Panics & Invariants
     * Panics via `assert!` if valid/same-verse Proof Sheets, Double-Rail labels, Tryte5 byte,
     * `STORE_MODULE_ID`, or `commit_store_baton` drift.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Valid witness pair commits `0x08`.
     * - `[E-SEAL-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Same-verse escalates `403`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_store_sec4_emergence_readiness() {                                                                       // | || [A.4] SEC4_EMER ||
        let ps_ok = store_proof_sheet(Some(("2 Chronicles 17:12", "Leviticus 26:10")));                              // | || [A.4] T4_PO     ||
        let ps_same = store_proof_sheet(Some(("John 6:35", "John 6:35")));                                           // | || [A.4] T4_PB     ||
        let card = store_flight_card(Some(("2 Chronicles 17:12", "Leviticus 26:10")));                               // | || [A.4] T4_CD     ||
        assert!(store_self_audit().is_ok() && is_store_ready() && store_status() == "READY");                        // | || [A.4] T4_RDY    ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PV     ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PM     ||
        assert_ne!(ps_ok.earned_baton, 0);                                                                           // | || [A.4] T4_PBN    ||
        assert_eq!(ps_same.validity, -1);                                                                            // | || [A.4] T4_BV     ||
        assert_eq!(ps_same.earned_baton, 0);                                                                         // | || [A.4] T4_BBN    ||
        assert_eq!(ps_same.escalation_code, DIAG_SEAL_STORE_SAME_WITNESS.subcode);                                   // | || [A.4] T4_BEC    ||
        assert_eq!(project_store_rail_label(&card), "CLEAR:PROCEED");                                                // | || [A.4] T4_RL     ||
        assert_eq!(project_store_tryte5(&card), Tryte5Trunk::Proceed.as_u8());                                       // | || [A.4] T4_T5     ||
        assert_eq!(commit_store_baton(&card), Ok(STORE_BATON_BIT));                                                  // | || [A.4] T4_CMT    ||
        assert_eq!(STORE_MODULE_ID, "omnicode.track7.validator.omnicheck.scripture.store");                          // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Rung-5D Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `StoreProofSheet` checking Rung 1/5A..5C in O(1) and Sec 1..Sec 4 once (`1x`).      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-5D `0x08` baton strictly when valid/sound and withholds `0` on citation/pair faults.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`store_flight_card`) & `C.4` (`can_commit_store`).                    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Rung-5D Proof Sheet Synthesizer ([STD]) ]-------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `store_proof_sheet` & `0x08` Baton ] - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`StoreProofSheet`].
 *
 * # Arguments
 * - `pair`: Optional `(kjv_ref, web_ref)` witness pair evaluated for citation and distinctness
 *   soundness alongside static calipers and self-audit.
 *
 * # Returns
 * A 16-byte [`StoreProofSheet`] packing `earned_baton` (`STORE_BATON_BIT << 16` when valid),
 * `criteria_mask`, exact `escalation_code` (`0` or `401..=406`), section verdicts, and T4 state.
 *
 * # Panics & Invariants
 * Never panics and performs zero disk I/O; interlocks downward on sealed `error`, `crypto`,
 * `canon`, and `cube` leaves.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Releases baton `0x08`.
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Standby `None` releases baton at `0`.
 * - `[E-SEAL-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Escalates `401` on bad ref.
 * - `[E-SEAL-0403 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Escalates `403` on clash.
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Escalates `405` out of canon.
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Escalates `406` on self-audit halt.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn store_proof_sheet(pair: Option<(&str, &str)>) -> StoreProofSheet {                                            // | || [A.5] FN_PS     ||
    let sec1: i8 = if store_static_proof() { 1 } else { -2 };                                                        // | || [A.5] PS_S1     ||
    let sec2: i8 = if sec1 > 0 && store_self_audit().is_ok() { 1 } else { -2 };                                      // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_store_pair_status(pair) as i8                                                                           // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        StoreStatus::Halt as i8                                                                                      // | || [A.5] PS_S3D    ||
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
        DIAG_SEAL_STORE_HALT.subcode                                                                                 // | || [A.5] PS_E3     ||
    } else if let Some((k, w)) = pair {                                                                              // | || [A.5] PS_E4     ||
        if let Err(code) = validate_store_citation(k) {                                                              // | || [A.5] PS_E5     ||
            code.subcode                                                                                             // | || [A.5] PS_E6     ||
        } else if let Err(code) = validate_store_citation(w) {                                                       // | || [A.5] PS_E7     ||
            code.subcode                                                                                             // | || [A.5] PS_E8     ||
        } else if validate_distinct_witness_refs(k, w).is_err() {                                                    // | || [A.5] PS_E9     ||
            DIAG_SEAL_STORE_SAME_WITNESS.subcode                                                                     // | || [A.5] PS_EA     ||
        } else {                                                                                                     // | || [A.5] PS_EB     ||
            DIAG_SEAL_STORE_BAD_REF.subcode                                                                          // | || [A.5] PS_EC     ||
        }                                                                                                            // | || [A.5] PS_ED     ||
    } else {                                                                                                         // | || [A.5] PS_EF     ||
        DIAG_SEAL_STORE_BAD_REF.subcode                                                                              // | || [A.5] PS_EG     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (STORE_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                      // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    StoreProofSheet {                                                                                                // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms Bible book lookups, text cleaning, and pair rules work offline automatically. : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 6 const calipers, Tryte5-aligned `store_self_audit`, Signal Triad, 4-sec   : || [A.6] INTERMED  ||
// ||   :   unit tests (incl. live passage windows), and `store_proof_sheet` with `E-SEAL-0401..0406` routing.          : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5D (`0x08`) Track 3 store DAR airlock locking O(1) lower-leaf      : || [A.6] ENGINE    ||
// ||   :   seals and 16B Proof Sheet synthesis ahead of Block 5 Sandwich-Effect closing.                               : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=ledger | subsystems=3                   : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=6 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `store_flight_card`, `is_store_ready` & `store_status`.          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop exits.        | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `STORE_MODULE_ID`, `STORE_SEALED` (`1`) & A.5 proof ref.         | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_store`, `commit_store_baton` (`0x08`) & contract.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Store Flight Card & Readiness Probes | Z=0 EXEC ]------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs `store_proof_sheet` once (`1x`), populates 20B `StoreFlightCard` & exposes readiness ports.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees Rung-5D baton `0x08` releases only when 13 Tryte5 sentinels hold clear.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `store_flight_card`, `is_store_ready` & `store_status` consume `store_proof_sheet` once.            | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Store Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Preflight Card & Non-Panicking Status Port ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`StoreFlightCard`] from Block 4 [`store_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `pair`: Optional `(kjv_ref, web_ref)` witness pair evaluated alongside Track 3 store guards.
 *
 * # Returns
 * A 20-byte [`StoreFlightCard`] carrying revision, baton bit `0x08`, `31,102` KJV count, `66`
 * books, `13` Tryte5 sentinels, max passage radius (`25`), DAR subcode, and Tryte5 trunk byte.
 *
 * # Panics & Invariants
 * Never panics and performs zero disk I/O; invokes [`store_proof_sheet`] exactly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Sentinels and distinct pair clear.
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Standby `None` probe held calmly.
 * - `[E-SEAL-0401/0403/0404 | Tryte5 251/0xFB TrapParityCrc]`: Bad ref, clash, or bad plane.
 * - `[E-SEAL-0402 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: Missing Track 3 verse file.
 * - `[E-SEAL-0405 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Out-of-canon chapter/verse.
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Store self-audit or caliper failure.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn store_flight_card(pair: Option<(&str, &str)>) -> StoreFlightCard {                                            // | || [C.1] FN_FC     ||
    let ps = store_proof_sheet(pair);                                                                                // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    let trunk = if ready && ps.t4_verdict == 1 {                                                                     // | || [C.1] FC_T1     ||
        Tryte5Trunk::Proceed.as_u8()                                                                                 // | || [C.1] FC_T2     ||
    } else if ready {                                                                                                // | || [C.1] FC_T3     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.1] FC_T4     ||
    } else if ps.t4_verdict == (StoreStatus::Rollback as i8) {                                                       // | || [C.1] FC_T5     ||
        if ps.escalation_code == DIAG_SEAL_STORE_OUT_OF_CANON.subcode {                                              // | || [C.1] FC_T5A    ||
            Tryte5Trunk::TrapBounds.as_u8()                                                                          // | || [C.1] FC_T5B    ||
        } else if ps.escalation_code == DIAG_SEAL_STORE_MISSING_VERSE.subcode {                                      // | || [C.1] FC_T5C    ||
            Tryte5Trunk::TrapBus.as_u8()                                                                             // | || [C.1] FC_T5D    ||
        } else {                                                                                                     // | || [C.1] FC_T5E    ||
            Tryte5Trunk::TrapParityCrc.as_u8()                                                                       // | || [C.1] FC_T5F    ||
        }                                                                                                            // | || [C.1] FC_T5G    ||
    } else {                                                                                                         // | || [C.1] FC_T7     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.1] FC_T8     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    StoreFlightCard {                                                                                                // | || [C.1] FC_LIT    ||
        rev: STORE_INTERFACE_REV,                                                                                    // | || [C.1] FC_RV     ||
        baton_mask: if ready { STORE_BATON_BIT } else { 0 },                                                         // | || [C.1] FC_BM     ||
        kjv_count: KJV_CANON_COUNT as u16,                                                                           // | || [C.1] FC_KJV    ||
        dar_code: ps.escalation_code,                                                                                // | || [C.1] FC_DC     ||
        book_count: CANONICAL_BOOK_COUNT as u8,                                                                      // | || [C.1] FC_BK     ||
        sentinel_count: PRELOCK_SENTINEL_COUNT as u8,                                                                // | || [C.1] FC_SNT    ||
        max_radius: MAX_PASSAGE_WINDOW_RADIUS as u8,                                                                 // | || [C.1] FC_RAD    ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_T5FL   ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MSF    ||
        reserved0: 0,                                                                                                // | || [C.1] FC_P0     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PD     ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `scripture::store` earns a non-zero baton via [`store_proof_sheet`].
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` if `store_proof_sheet(None).earned_baton != 0`; `false` on store self-audit halt.
 *
 * # Panics & Invariants
 * Never panics and performs zero disk I/O; checks all 13 Tryte5 sentinels in memory.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Rung-5D store leaf stands ready.
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit failed (`false`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_store_ready() -> bool {                                                                                    // | || [C.1] FN_RDY    ||
    store_proof_sheet(None).earned_baton != 0                                                                        // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns a lightweight static readiness string (`"READY"` or `"UNAVAILABLE"`) for Rung-5D.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_store_ready`] succeeds; `"UNAVAILABLE"` otherwise.
 *
 * # Panics & Invariants
 * Never panics and never allocates; delegates directly to [`is_store_ready`].
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Reports `"READY"`.
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Reports `"UNAVAILABLE"`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn store_status() -> &'static str {                                                                              // | || [C.1] FN_STS    ||
    if is_store_ready() { "READY" } else { "UNAVAILABLE" }                                                           // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `StoreFlightCard` onto 4 safe-stop exits, Double-Rail posture & Tryte5 sentinel bytes.     | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping routes bad citations, out-of-canon chapters & same-verse clashes cleanly to DAR.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto rails and Tryte5 sentinel bytes.            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( 13 Tryte5 sentinels, canon guard & distinct witness pair hold; baton 0x08 )         | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Standby None witness pair probe resting calmly at Tryte5 245 )                      | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Bad syntax, out-of-canon ref, or same-verse clash caught via E-SEAL-0401..0405 )    | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken Tryte5 parity or caliper halt E-SEAL-0406 locks store leaf closed )          | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`StoreFlightCard`] onto its CPI-SI Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`StoreFlightCard`] produced by [`store_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and fails closed to `"TRIP:HALT"` when `macro_cpi <= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Projects `"TRIP:HALT"`.
 * - `[E-SEAL-0401..0405 | Tryte5 251/249/248 | -1:ROLLBACK]`: Projects `"THROW:ROLLBACK"`.
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Projects `"CLEAR:AWAIT"`.
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Projects `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_store_rail_label(card: &StoreFlightCard) -> &'static str {                                      // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (StoreStatus::Halt as i8) {                                           // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (StoreStatus::Rollback as i8) {                                                       // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (StoreStatus::Await as i8) {                                                          // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`StoreFlightCard`] onto its in-band Track 0 Tryte5 sentinel byte (`243..=255`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`StoreFlightCard`] produced by [`store_flight_card`].
 *
 * # Returns
 * In-band Tryte5 sentinel byte (`243..=255`), defaulting to `243` on halt or `255` if out of band.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and guarantees the returned byte lies inside `243..=255`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Forced when `card.macro_cpi <= 0`.
 * - `[I-SEAL-0000 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: Guard for out-of-band trunk.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_store_tryte5(card: &StoreFlightCard) -> u8 {                                                    // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.tryte5_trunk >= 243 {                                                                             // | || [C.2] PT5_OK    ||
        card.tryte5_trunk                                                                                          // ==| || [C.2] PT5_RET   ||
    } else {                                                                                                         // | || [C.2] PT5_BAD   ||
        Tryte5Trunk::NullSentinel.as_u8()                                                                            // | || [C.2] PT5_NL    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Store Leaf Seal & Earned Rung-5D Baton | Z=0 RECORD ]-------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `STORE_MODULE_ID` matching Block 1 `@id` and `STORE_SEALED` earned joint baton (`1`).     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives sibling leaves `ledger`, `study`, `cipher_seam` & `mod.rs` an O(1) compile-time store seal.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `scripture::store` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Pinned to `"omnicode.track7.validator.omnicheck.scripture.store"` and checked non-empty inside
 * [`can_commit_store`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty identity blocks Rung-5D commit.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const STORE_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.scripture.store";                             // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for Rung-5D `store` (`1`).
 *
 * # Value & Invariants
 * Fixed to `1` once Tryte5 sentinel parity, witness distinctness, passage loaders, and closing
 * ports verify cleanly; checked by `ledger_toml`, `ledger`, `study`, `cipher`, and `mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing seal (`!= 1`) halts commit gates.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const STORE_SEALED: u32 = 1;                                                                                   // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Rung-5D Baton Commit Gate & @closing_contract | Z=0 COMMIT ]---------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` releasing Rung-5D baton `0x08` + verified closing contract.  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents ledger or study leaves from committing over broken Tryte5 sentinel or citation contracts.  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_store` checks 20B POD pins; `commit_store_baton` returns `Ok(0x08)`.                    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Rung-5D Baton Release Gate ([STD]) ]---------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Commit Predicate & `0x08` Baton Emitter ] - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Rung-5D baton `0x08`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`StoreFlightCard`] evaluated by [`store_flight_card`].
 *
 * # Returns
 * `true` when sealed, static calipers hold, `book_count == 66`, `sentinel_count == 13`, padding is
 * zero, `dar_code == 0`, and `micro_si >= 0:AWAIT`; `false` otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and fails closed on non-zero padding or any DAR fault code.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Returns `true` for clear cards.
 * - `[E-SEAL-0401..0406 | Tryte5 251/249/248/243 | -1/NULL]`: Returns `false` on fault cards.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_store(card: &StoreFlightCard) -> bool {                                                      // | || [C.4] FN_CAN    ||
    STORE_SEALED == 1                                                                                                // | || [C.4] CAN_SLD   ||
        && store_static_proof()                                                                                      // | || [C.4] CAN_SP    ||
        && !STORE_MODULE_ID.is_empty()                                                                               // | || [C.4] CAN_ID    ||
        && card.rev == STORE_INTERFACE_REV                                                                           // | || [C.4] CAN_REV   ||
        && card.baton_mask == STORE_BATON_BIT                                                                        // | || [C.4] CAN_BTN   ||
        && card.book_count == 66                                                                                     // | || [C.4] CAN_BK    ||
        && card.sentinel_count == 13                                                                                 // | || [C.4] CAN_SNT   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (StoreStatus::Await as i8)                                                               // | || [C.4] CAN_MS    ||
        && card.dar_code == 0                                                                                        // | || [C.4] CAN_DAR   ||
        && card.reserved0 == 0                                                                                       // | || [C.4] CAN_P0    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_store`] and releases Rung-5D baton (`0x08`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`StoreFlightCard`] awaiting atomic baton commit.
 *
 * # Returns
 * `Ok(STORE_BATON_BIT)` (`0x08`) when [`can_commit_store`] holds.
 *
 * # Errors
 * - `Err(StoreStatus::Halt)`: Returned when `macro_cpi <= 0` or `micro_si <= Halt` (`0406`).
 * - `Err(StoreStatus::Rollback)`: Returned on recoverable citation/pair faults (`0401..0405`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and never emits `0x08` when `can_commit_store(card)` is `false`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Commits `Ok(0x08)`.
 * - `[E-SEAL-0401..0405 | Tryte5 251/249/248 | -1:ROLLBACK]`: `Err(Rollback)`.
 * - `[E-SEAL-0406 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `Err(Halt)`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_store_baton(card: &StoreFlightCard) -> Result<u32, StoreStatus> {                                // | || [C.4] FN_CMT    ||
    if !can_commit_store(card) {                                                                                     // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (StoreStatus::Halt as i8) {                                       // | || [C.4] CMT_H     ||
            return Err(StoreStatus::Halt);                                                                           // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(StoreStatus::Rollback);                                                                           // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(STORE_BATON_BIT)                                                                                            // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Releases Rung-5D baton `0x08` ONLY on verified >= 0:AWAIT; refuses faults with E-SEAL-0401..0406.   | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Finds offline KJV/WEB verse files and loads full surrounding chapter context reliably. : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes mtime-cached Track 3 I/O, `Tryte5Trunk`-aligned sentinels, witness     : || [C.5] INTERMED  ||
// ||   :   distinctness checks, `load_passage_window`, and `load_chapter_passage` preserving Mode-A `cipher.rs` seams. : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-5D (`0x08`) Track 3 I/O leaf locking lower seals and      : || [C.5] ENGINE    ||
// ||   :   releasing verified 20B/16B PODs under Option A `143+1` ALGO-02 V2 closure.                                  : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : 13 sentinels, canon guard & distinct pair hold; `commit_store_baton` 0x08. : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Standby `None` witness pair probe holds cleanly at `CLEAR:AWAIT`.          : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Bad ref, out-of-canon chapter, or duplicate pair fails (`E-SEAL-0401..5`). : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken Tryte5 parity or caliper (`E-SEAL-0406`) locks store leaf closed.   : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Psalms 108:7 (open:WEB) [C64.201[+000-]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "God has spoken from his sanctuary: "In triumph, I will divide Shechem, and measure out the valley          : || [C.5] 3RD_TXT   ||
// ||   :    of Succoth."                                                                                               : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
