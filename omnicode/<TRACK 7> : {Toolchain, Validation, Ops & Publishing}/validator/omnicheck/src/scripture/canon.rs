// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 5B 66-Book Canon Atlas     | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, zero-heap zero_deps chassis, seams & laws.| || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/scripture/canon.rs                                                       | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.scripture.canon                                              | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 5B - Zero-Heap 66-Book Protestant Canon Atlas & Citation Boundary Validator         | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-25                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck::scripture`)                                   | || [M.4] SYSTEM    ||
// || | @role          Encode 66-Book Canon (39 OT + 27 NT = 1,189 Chapters) & Zero-Heap Citation Boundary Guard        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-5B Zero-Heap Canon Leaf)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | zero-heap | Rust 2024 | zero_unsafe | repr_c                                         | || [M.5] PROFILE   ||
// || | @scale         O(66) static table lookup, alias normalization & O(1) chapter-bound validation with zero I/O     | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 Book | IDEAL=66 Books (1,189 Chapters) | MAX=16B ProofSheet               | || [EXT] ENVELOPE  ||
// || | @tags          domain:ledger class:rust_metadata.lib schema_tier:standard                                       | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         below: error (0x0002), crypto (0x01) | above: store, study | parent: scripture/mod.rs            | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strictly zero heap allocation (`zero_heap=true`) and zero filesystem I/O inside `canon.rs`.   | || [M.6] INVAR 2   ||
// || |                3. Exact 39 OT (929 ch) + 27 NT (260 ch) == 66 books (1,189 ch) verified in Block 4 self-audit.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 40:7                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "Then said I, Lo, I come: in the volume of the book it is written of me,"                                   : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Hebrews 10:7                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Then I said, 'Behold, I have come (in the scroll of the book it is written of me) to do your will, O       : || [Z:-1] WEB_TXT  ||
// ||   :    God.'\""                                                                                                   : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C59.195[+0-+-]] (Psalms 40:7) | [C124.8[---++]] (Hebrews 10:7) dual-witness coordinates       : || [Z:-1] ANCHOR   ||
// ||   : @principle     The closed 66-book Protestant Canon bounds every citation in O(1) without invented books       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:1e34040fb76893110152a4b8:d1b5b950cde647c9834c0cb7e5be2022929f4a6fe4d97324      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Maps every Bible book from Genesis to Revelation with its testament, division, and   : || [M.8] HUMAN     ||
// ||   :     chapter count so mistyped or hallucinated citations like `Jude 4:1` are caught immediately offline.       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Exposes `CANONICAL_BOOKS: [CanonicalBookSpec; 66]`, `Testament`,               : || [M.8] INTERMED  ||
// ||   :     `CanonDivision`, `lookup_canonical_book` (names/dirs/abbrevs) & `validate_canonical_citation` zero-heap.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-heap Rung-5B (`0x02`) anti-hallucination guardrail pinned to     : || [M.8] ENGINE    ||
// ||   :     `E-SEAL-0201..0204`, 16B `CanonProofSheet` & 20B `CanonFlightCard` ahead of Track 3 store & study leaves. : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 66-Book Canon Atlas & Bounds      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Canon Table | O.5 Model | O.6 Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-5B Canon Atlas Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-heap 66-book Protestant Canon (`39` OT + `27` NT = `1,189` chapters) atlas.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs mapping `E-SEAL-0201..0204` DAR codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly Rung-1 `error` + Rung-5A `crypto::CRYPTO_SEALED` imports.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Canon Pins : Rev 5, `66` books (`39`/`27`), `1,189` chapters (`929`/`260`), 0x02.| || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Canon Table & PODs   : `Testament`, `CanonDivision`, `CANONICAL_BOOKS[66]`, 20B/16B PODs.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Anti-Hallucination Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents the zero-heap 66-book Protestant Canon atlas and citation bounds (`E-SEAL-0201..0204`).   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets any agent or validator reject bogus books or out-of-range chapters in O(1) with zero disk I/O. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed multi-line `/*! ... */` docstring window (`<= 96` cols, zero rail pollution in `cargo doc`). | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-5B Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Zero-heap 66-book Protestant Canon atlas (`39` OT + `27` NT = `1,189` chapters) and citation
 * boundary validator for `omnicheck::scripture`.
 *
 * ### For Everyday Builders & Non-Programmers
 * Holds the complete, verified list of Bible books from Genesis to Revelation with their exact
 * chapter counts and divisions so mistyped or non-existent references like `Jude 4:1` or
 * `Psalms 151:1` are caught immediately without touching the filesystem.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands as Rung `5B` (`CANON_BATON_BIT = 0x02`, strictly `zero_heap=true`) above `error` and
 * `scripture::crypto`, providing zero-allocation alias normalization and citation checks.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unrecognized Bible book name.
 * - `[E-SEAL-0202 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: Chapter `0` or `> book_max`.
 * - `[E-SEAL-0203 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: Verse number is zero (`0`).
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt          | NULL:HALT  ]`: Canon table self-audit halt.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Minimal Zero-Heap Import Firewall | Z=0 FIREWALL ]-----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly Rung-1 `crate::error` diagnostic types and Rung-5A `CRYPTO_SEALED` baton.           | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `canon.rs` 100% allocation-free (`zero_heap=true`) and strictly downward in the Rung-5 DAG.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to `O.2.1` with zero filesystem or heap-collection imports.         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Rung-1 Error & Rung-5A Seal Imports ([MIN/REQ]) ]-------------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Structured DAR Code & Downward Baton Bindings ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use super::crypto::CRYPTO_SEALED;                                                                                    // | || [O.2] USE_CRY   ||
use crate::error::{ERROR_SEALED, OmniDiagCode, Tryte5Trunk};                                                       // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable 66-Book Canon Totals, Baton & DAR Code Pins | Z=0 PINS ]-------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x02`, `66` books (`39`/`27`), `1,189` chapters (`929`/`260`) & `E-SEAL-0201..4`| || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Compile-time pins and Block 4 self-audit verify exact Protestant Canon arithmetic on every build.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Zero magic book/chapter counts leak into Block 3 lookups or downstream `store`/`study` callers.     | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Canon Totals, Baton Bit & E-SEAL-0201..0204 ([MIN/REQ]) ]-------------------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Canon Totals & Diagnostic Code Presets ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface ABI revision pin for Rung-5B `scripture::canon` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified compile-time in Block 4 `[A.1]` and stamped into [`CanonFlightCard`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Revision mismatch fails Rung-5B commit gates closed.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CANON_INTERFACE_REV: u32 = 5;                                                                            // ==| || [PIN] REV=5     ||
/**
 * Earned intra-folder baton bit assigned to Rung-5B `canon` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02u32` inside Rung-5 `SCRIPTURE_FULL_MASK` (`0x00FF`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Withheld (`0`) whenever Proof Sheet checks fail.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const CANON_BATON_BIT: u32 = 0x02;                                                                             // ==| || [PIN] BATON=02  ||
/**
 * Total canonical books in the Protestant Bible (`66`).
 *
 * # Value & Invariants
 * Fixed to `66usize` (`CANON_OT_BOOKS + CANON_NT_BOOKS`); equals `CANONICAL_BOOKS.len()`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Locked compile-time and verified by self-audit.
 */                                                                                                                  // | || [O.3] DOC_TBK   ||
pub const CANON_TOTAL_BOOKS: usize = 66;                                                                             // | || [PIN] BKS=66    ||
/**
 * Canonical Old Testament book count (`39`).
 *
 * # Value & Invariants
 * Fixed to `39usize` covering `Genesis` (`1`) through `Malachi` (`39`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Verified exhaustively in [`canon_self_audit`].
 */                                                                                                                  // | || [O.3] DOC_OTB   ||
pub const CANON_OT_BOOKS: usize = 39;                                                                                // | || [PIN] OT=39     ||
/**
 * Canonical New Testament book count (`27`).
 *
 * # Value & Invariants
 * Fixed to `27usize` covering `Matthew` (`40`) through `Revelation` (`66`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Verified exhaustively in [`canon_self_audit`].
 */                                                                                                                  // | || [O.3] DOC_NTB   ||
pub const CANON_NT_BOOKS: usize = 27;                                                                                // | || [PIN] NT=27     ||
/**
 * Total chapters across all 66 canonical books (`1,189`).
 *
 * # Value & Invariants
 * Fixed to `1189u16` (`CANON_OT_CHAPTERS + CANON_NT_CHAPTERS`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Summed across all 66 books during self-audit.
 */                                                                                                                  // | || [O.3] DOC_TCH   ||
pub const CANON_TOTAL_CHAPTERS: u16 = 1189;                                                                          // | || [PIN] CH=1189   ||
/**
 * Total chapters across the 39 Old Testament books (`929`).
 *
 * # Value & Invariants
 * Fixed to `929u16`; verified by summing OT chapter caps in [`CANONICAL_BOOKS`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Verified exhaustively in [`canon_self_audit`].
 */                                                                                                                  // | || [O.3] DOC_OTC   ||
pub const CANON_OT_CHAPTERS: u16 = 929;                                                                              // | || [PIN] OTCH=929  ||
/**
 * Total chapters across the 27 New Testament books (`260`).
 *
 * # Value & Invariants
 * Fixed to `260u16`; verified by summing NT chapter caps in [`CANONICAL_BOOKS`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Verified exhaustively in [`canon_self_audit`].
 */                                                                                                                  // | || [O.3] DOC_NTC   ||
pub const CANON_NT_CHAPTERS: u16 = 260;                                                                              // | || [PIN] NTCH=260  ||
pub use crate::error::{                                                                                              // | || [O.3] REX_D0    ||
    DIAG_SEAL_CANON_BAD_CHAPTER, DIAG_SEAL_CANON_HALT, DIAG_SEAL_CANON_UNKNOWN_BOOK,                                 // | || [O.3] REX_D1    ||
    DIAG_SEAL_CANON_ZERO_VERSE,                                                                                      // | || [O.3] REX_D2    ||
};                                                                                                                 // ==| || [PIN] E_0204    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Testament, CanonDivision, 66-Book Static Atlas & Proof PODs | Z=0 ONTOLOGY ]---------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `Testament`, `CanonDivision`, `CanonicalBookSpec`, `CANONICAL_BOOKS[66]` & 20B/16B PODs.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors all 66 canonical books and chapter counts in static read-only memory with zero heap cost.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `O.4.1` defines types & PODs; `O.4.2` publishes the complete static `CANONICAL_BOOKS` array.        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Canon Taxonomy Types, Status Enum & Proof PODs ([STD]) ]------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Testament, CanonDivision, CanonicalBookSpec & 20B/16B PODs ] - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Canonical Biblical testament (`OldTestament` = OT, `NewTestament` = NT).
 *
 * # Variants
 * - `OldTestament (0)`: Old Testament (`39` books, `929` chapters, Genesis..Malachi).
 * - `NewTestament (1)`: New Testament (`27` books, `260` chapters, Matthew..Revelation).
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]` unsigned 1-byte discriminant (`size = 1`, `align = 1`).
 *
 * # Invariants
 * Partitions all 66 entries in [`CANONICAL_BOOKS`] into exactly `39` OT and `27` NT books.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Verified exhaustively in [`canon_self_audit`].
 */                                                                                                                  // | || [O.4] DOC_TS    ||
#[repr(u8)]                                                                                                          // | || [O.4] TS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]                                                  // | || [O.4] TS_DRV    ||
pub enum Testament {                                                                                                 // | || [O.4] TS_DEF    ||
    /**
     * Old Testament (`39` books, `929` chapters, Genesis..Malachi).
     */                                                                                                              // | || [O.4] TS_D1     ||
    OldTestament = 0,                                                                                                // | || [O.4] TS_OT     ||
    /**
     * New Testament (`27` books, `260` chapters, Matthew..Revelation).
     */                                                                                                              // | || [O.4] TS_D2     ||
    NewTestament = 1,                                                                                                // | || [O.4] TS_NT     ||
}                                                                                                                    // | || [O.4] TS_END    ||
/**
 * Traditional literary/covenant division of a canonical Bible book (`9` divisions).
 *
 * # Variants
 * - `Pentateuch (0)`: Genesis..Deuteronomy (`5` books).
 * - `Historical (1)`: Joshua..Esther (`12` books).
 * - `WisdomPoetry (2)`: Job..Song of Solomon (`5` books).
 * - `MajorProphets (3)`: Isaiah..Daniel (`5` books).
 * - `MinorProphets (4)`: Hosea..Malachi (`12` books).
 * - `GospelsActs (5)`: Matthew..Acts (`5` books).
 * - `PaulineEpistles (6)`: Romans..Philemon (`13` books).
 * - `GeneralEpistles (7)`: Hebrews..Jude (`8` books).
 * - `Apocalyptic (8)`: Revelation (`1` book).
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]` unsigned 1-byte discriminant (`size = 1`, `align = 1`).
 *
 * # Invariants
 * Every entry in [`CANONICAL_BOOKS`] carries exactly one of these nine canonical divisions.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Covers all 66 books (`5+12+5+5+12+5+13+8+1 == 66`).
 */                                                                                                                  // | || [O.4] DOC_DV    ||
#[repr(u8)]                                                                                                          // | || [O.4] DV_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]                                                  // | || [O.4] DV_DRV    ||
pub enum CanonDivision {                                                                                             // | || [O.4] DV_DEF    ||
    /**
     * Books of Moses / Law (`Genesis..Deuteronomy`, 5 books).
     */                                                                                                              // | || [O.4] DV_D0     ||
    Pentateuch = 0,                                                                                                  // | || [O.4] DV_0      ||
    /**
     * Old Testament History (`Joshua..Esther`, 12 books).
     */                                                                                                              // | || [O.4] DV_D1     ||
    Historical = 1,                                                                                                  // | || [O.4] DV_1      ||
    /**
     * Wisdom and Poetry (`Job..Song of Solomon`, 5 books).
     */                                                                                                              // | || [O.4] DV_D2     ||
    WisdomPoetry = 2,                                                                                                // | || [O.4] DV_2      ||
    /**
     * Major Prophets (`Isaiah..Daniel`, 5 books).
     */                                                                                                              // | || [O.4] DV_D3     ||
    MajorProphets = 3,                                                                                               // | || [O.4] DV_3      ||
    /**
     * Minor Prophets (`Hosea..Malachi`, 12 books).
     */                                                                                                              // | || [O.4] DV_D4     ||
    MinorProphets = 4,                                                                                               // | || [O.4] DV_4      ||
    /**
     * Gospels and Acts (`Matthew..Acts`, 5 books).
     */                                                                                                              // | || [O.4] DV_D5     ||
    GospelsActs = 5,                                                                                                 // | || [O.4] DV_5      ||
    /**
     * Pauline Epistles (`Romans..Philemon`, 13 books).
     */                                                                                                              // | || [O.4] DV_D6     ||
    PaulineEpistles = 6,                                                                                             // | || [O.4] DV_6      ||
    /**
     * General Epistles (`Hebrews..Jude`, 8 books).
     */                                                                                                              // | || [O.4] DV_D7     ||
    GeneralEpistles = 7,                                                                                             // | || [O.4] DV_7      ||
    /**
     * Apocalyptic Prophecy (`Revelation`, 1 book).
     */                                                                                                              // | || [O.4] DV_D8     ||
    Apocalyptic = 8,                                                                                                 // | || [O.4] DV_8      ||
}                                                                                                                    // | || [O.4] DV_END    ||
/**
 * Static descriptor for one canonical book in the 66-book Protestant Canon (`Copy`, zero-heap).
 *
 * # Fields
 * - `number`: 1-based canonical book index (`1..=66`).
 * - `name`: Canonical display name (`"Psalms"`, `"Song of Solomon"`, `"1 Corinthians"`).
 * - `dir_name`: Track 3 filesystem directory name (`"Psalms"`, `"Song_of_Solomon"`).
 * - `abbrev`: Standard short abbreviation (`"Gen"`, `"Ps"`, `"Prov"`, `"Matt"`, `"Rev"`).
 * - `testament`: Testament affiliation (`OldTestament` or `NewTestament`).
 * - `division`: Literary/covenant division (`Pentateuch`..`Apocalyptic`).
 * - `chapters`: Exact chapter count inside this canonical book (`1..=150`).
 *
 * # Invariants
 * Every entry in [`CANONICAL_BOOKS`] has monotonic `number == idx + 1` and `chapters >= 1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc]`: Unknown book lookup returns `None`.
 * - `[E-SEAL-0202 | Tryte5 249/0xF9 TrapBounds]`: Chapter outside `1..=chapters` fails bounds.
 */                                                                                                                  // | || [O.4] DOC_BS    ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] BS_DRV    ||
pub struct CanonicalBookSpec {                                                                                       // | || [O.4] BS_DEF    ||
    /**
     * 1-based canonical book index (`1..=66`).
     */                                                                                                              // | || [O.4] BS_F1     ||
    pub number: u8,                                                                                                  // | || [O.4] BS_NUM    ||
    /**
     * Canonical display name (`"Psalms"`, `"Song of Solomon"`, `"1 Corinthians"`).
     */                                                                                                              // | || [O.4] BS_F2     ||
    pub name: &'static str,                                                                                          // | || [O.4] BS_NM     ||
    /**
     * Track 3 filesystem directory name (`"Psalms"`, `"Song_of_Solomon"`, `"1_Corinthians"`).
     */                                                                                                              // | || [O.4] BS_F3     ||
    pub dir_name: &'static str,                                                                                      // | || [O.4] BS_DIR    ||
    /**
     * Standard short abbreviation (`"Gen"`, `"Ps"`, `"Prov"`, `"Matt"`, `"Rev"`).
     */                                                                                                              // | || [O.4] BS_F4     ||
    pub abbrev: &'static str,                                                                                        // | || [O.4] BS_AB     ||
    /**
     * Testament affiliation (`OldTestament` or `NewTestament`).
     */                                                                                                              // | || [O.4] BS_F5     ||
    pub testament: Testament,                                                                                        // | || [O.4] BS_TS     ||
    /**
     * Literary/covenant division (`Pentateuch`..`Apocalyptic`).
     */                                                                                                              // | || [O.4] BS_F6     ||
    pub division: CanonDivision,                                                                                     // | || [O.4] BS_DV     ||
    /**
     * Exact chapter count inside this canonical book (`1..=150`).
     */                                                                                                              // | || [O.4] BS_F7     ||
    pub chapters: u16,                                                                                               // | || [O.4] BS_CH     ||
}                                                                                                                    // | || [O.4] BS_END    ||
/**
 * Quad-state T4 outcome for Rung-5B `scripture::canon` validation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (1)`: Valid canonical book, chapter, and non-zero verse.
 * - `Await (0)`: Optional citation omitted cleanly at standby.
 * - `Rollback (-1)`: Unknown book, chapter out of range, or verse zero.
 * - `Halt (-2)`: Canon table caliper or self-audit tripwire failed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte discriminant (`size = 1`, `align = 1`).
 *
 * # Invariants
 * Monotone T4 ordering (`-2 < -1 < 0 < +1`) for Proof Sheet aggregation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0201..0203 | Tryte5 249/251]`: Mapped to `Rollback`.
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Mapped to `Halt`.
 */                                                                                                                  // | || [O.4] DOC_CS    ||
#[repr(i8)]                                                                                                          // | || [O.4] CS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] CS_DRV    ||
pub enum CanonStatus {                                                                                               // | || [O.4] CS_DEF    ||
    /**
     * Valid canonical book, chapter, and non-zero verse (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] CS_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Optional citation omitted cleanly at standby (`0:AWAIT`).
     */                                                                                                              // | || [O.4] CS_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Unknown book, chapter out of range, or verse zero (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] CS_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Canon table caliper or self-audit tripwire failed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] CS_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] CS_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Canon Flight Card POD emitted in Block 5 `[C.1]`.
 *
 * # Fields
 * - `rev`: Interface revision pin (`CANON_INTERFACE_REV == 5`).
 * - `baton_mask`: Earned Rung-5B baton bit (`0x02`, else `0`).
 * - `total_chapters`: Total verified chapter sum (`1,189`).
 * - `dar_code`: Zero when clean, else DAR subcode (`201..=204`).
 * - `book_count`, `ot_books`, `nt_books`: Canonical book totals (`66`, `39`, `27`).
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
 * - `[E-SEAL-0201..0204 | Tryte5 243/249/251]`: Encoded in `dar_code` and `tryte5_trunk`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CanonFlightCard {                                                                                         // | || [O.4] FC_DEF    ||
    /**
     * Interface revision pin (`CANON_INTERFACE_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /**
     * Earned Rung-5B baton bit (`CANON_BATON_BIT = 0x02`, else `0`).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * Total verified chapter sum (`CANON_TOTAL_CHAPTERS == 1189`).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub total_chapters: u16,                                                                                         // | || [POD] CHAPS     ||
    /**
     * Zero when clean, else DAR subcode (`201..=204`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub dar_code: u16,                                                                                               // | || [POD] DAR       ||
    /**
     * Total verified canonical books (`66`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub book_count: u8,                                                                                              // | || [POD] BOOKS     ||
    /**
     * Old Testament book count (`39`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub ot_books: u8,                                                                                                // | || [POD] OT        ||
    /**
     * New Testament book count (`27`).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub nt_books: u8,                                                                                                // | || [POD] NT        ||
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
 * Fixed 16-byte `#[repr(C)]` zero-padding Canon Proof Sheet POD synthesized in Block 4 `[A.5]`.
 *
 * # Fields
 * - `earned_baton`: Earned Rung-5B baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 hold).
 * - `escalation_code`: Zero when clean, else DAR subcode (`201..=204`).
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
 * - `[E-SEAL-0201..0204 | Tryte5 243/249/251]`: Encoded in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CanonProofSheet {                                                                                         // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-5B baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR subcode (`201..=204`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers and downward seals verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 66-book / 1,189-chapter self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 live citation boundary probe verdict (`+1`, `0`, `-1`, or `-2`).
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
// || | ---[ O.4.2: Static 66-Book Protestant Canon Atlas ([MIN/REQ]) ]------------------------------------------------ | || [O.4.2] ATLAS   ||
// || | - - [ Group O.4.2.a: Complete 39 OT + 27 NT Canonical Book Table (`CANONICAL_BOOKS`) ] - - - - - - - - - - - -  | || [GRP] O.4.2.a   ||
/**
 * Constructs one static [`CanonicalBookSpec`] row inside [`CANONICAL_BOOKS`].
 *
 * # Arguments
 * - `number`: 1-based canonical book index (`1..=66`).
 * - `name`: Canonical display title (`"Genesis"`..`"Revelation"`).
 * - `dir_name`: Track 3 folder name using underscores for spaces.
 * - `abbrev`: Canonical short abbreviation (`"Gen"`, `"Ps"`, etc.).
 * - `testament`: [`Testament`] classification (`OldTestament` or `NewTestament`).
 * - `division`: [`CanonDivision`] literary classification.
 * - `chapters`: Exact canonical chapter count (`1..=150`).
 *
 * # Returns
 * A copyable [`CanonicalBookSpec`] evaluated at compile time.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Row consistency is checked exhaustively in [`canon_self_audit`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Table drift caught by Block 4 self-audit.
 */                                                                                                                  // | || [O.4] DOC_MK    ||
const fn book_spec(                                                                                                  // | || [O.4] MK_0      ||
    number: u8,                                                                                                      // | || [O.4] MK_1      ||
    name: &'static str,                                                                                              // | || [O.4] MK_2      ||
    dir_name: &'static str,                                                                                          // | || [O.4] MK_3      ||
    abbrev: &'static str,                                                                                            // | || [O.4] MK_4      ||
    testament: Testament,                                                                                            // | || [O.4] MK_5      ||
    division: CanonDivision,                                                                                         // | || [O.4] MK_6      ||
    chapters: u16,                                                                                                   // | || [O.4] MK_7      ||
) -> CanonicalBookSpec {                                                                                             // | || [O.4] MK_8      ||
    CanonicalBookSpec { number, name, dir_name, abbrev, testament, division, chapters }                              // | || [O.4] MK_9      ||
}                                                                                                                    // | || [O.4] MK_E      ||
/**
 * Private shorthand alias for [`Testament::OldTestament`] inside [`CANONICAL_BOOKS`].
 *
 * # Value & Invariants
 * Equals `Testament::OldTestament`; keeps table rows within Option A active-code bounds.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Used strictly to populate static OT rows (`39`).
 */                                                                                                                  // | || [O.4] DOC_OT    ||
const OT: Testament = Testament::OldTestament;                                                                       // | || [O.4] SH_OT     ||
/**
 * Private shorthand alias for [`Testament::NewTestament`] inside [`CANONICAL_BOOKS`].
 *
 * # Value & Invariants
 * Equals `Testament::NewTestament`; keeps table rows within Option A active-code bounds.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Used strictly to populate static NT rows (`27`).
 */                                                                                                                  // | || [O.4] DOC_NT    ||
const NT: Testament = Testament::NewTestament;                                                                       // | || [O.4] SH_NT     ||
/**
 * Complete static 66-book Protestant Canon table (`39` OT = `929` ch; `27` NT = `260` ch).
 *
 * # Value & Invariants
 * Indexed `0..66` matching canonical book numbers `1..=66` (`Genesis`..`Revelation`). Zero-heap
 * static slice verified exhaustively at runtime in [`canon_self_audit`] (`1,189` chapters).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0201..0203 | Tryte5 249/251]`: Ground truth for book/chapter/verse validation.
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]`: Any count or ordering mismatch fails self-audit.
 */                                                                                                                  // | || [O.4] DOC_CB    ||
pub const CANONICAL_BOOKS: [CanonicalBookSpec; 66] = {                                                               // | || [O.4] CB_00     ||
    use CanonDivision::{                                                                                             // | || [O.4] CB_U0     ||
        Apocalyptic as Ap, GeneralEpistles as Ge, GospelsActs as Ga, Historical as Hi,                               // | || [O.4] CB_U1     ||
        MajorProphets as Mj, MinorProphets as Mn, PaulineEpistles as Pa, Pentateuch as Pe,                           // | || [O.4] CB_U2     ||
        WisdomPoetry as Wi,                                                                                          // | || [O.4] CB_U3     ||
    };                                                                                                               // | || [O.4] CB_UE     ||
    [                                                                                                                // | || [O.4] CB_A0     ||
        book_spec(1, "Genesis", "Genesis", "Gen", OT, Pe, 50),                                                       // | || [O.4] BK_01     ||
        book_spec(2, "Exodus", "Exodus", "Exod", OT, Pe, 40),                                                        // | || [O.4] BK_02     ||
        book_spec(3, "Leviticus", "Leviticus", "Lev", OT, Pe, 27),                                                   // | || [O.4] BK_03     ||
        book_spec(4, "Numbers", "Numbers", "Num", OT, Pe, 36),                                                       // | || [O.4] BK_04     ||
        book_spec(5, "Deuteronomy", "Deuteronomy", "Deut", OT, Pe, 34),                                              // | || [O.4] BK_05     ||
        book_spec(6, "Joshua", "Joshua", "Josh", OT, Hi, 24),                                                        // | || [O.4] BK_06     ||
        book_spec(7, "Judges", "Judges", "Judg", OT, Hi, 21),                                                        // | || [O.4] BK_07     ||
        book_spec(8, "Ruth", "Ruth", "Ruth", OT, Hi, 4),                                                             // | || [O.4] BK_08     ||
        book_spec(9, "1 Samuel", "1_Samuel", "1 Sam", OT, Hi, 31),                                                   // | || [O.4] BK_09     ||
        book_spec(10, "2 Samuel", "2_Samuel", "2 Sam", OT, Hi, 24),                                                  // | || [O.4] BK_10     ||
        book_spec(11, "1 Kings", "1_Kings", "1 Kgs", OT, Hi, 22),                                                    // | || [O.4] BK_11     ||
        book_spec(12, "2 Kings", "2_Kings", "2 Kgs", OT, Hi, 25),                                                    // | || [O.4] BK_12     ||
        book_spec(13, "1 Chronicles", "1_Chronicles", "1 Chr", OT, Hi, 29),                                          // | || [O.4] BK_13     ||
        book_spec(14, "2 Chronicles", "2_Chronicles", "2 Chr", OT, Hi, 36),                                          // | || [O.4] BK_14     ||
        book_spec(15, "Ezra", "Ezra", "Ezra", OT, Hi, 10),                                                           // | || [O.4] BK_15     ||
        book_spec(16, "Nehemiah", "Nehemiah", "Neh", OT, Hi, 13),                                                    // | || [O.4] BK_16     ||
        book_spec(17, "Esther", "Esther", "Esth", OT, Hi, 10),                                                       // | || [O.4] BK_17     ||
        book_spec(18, "Job", "Job", "Job", OT, Wi, 42),                                                              // | || [O.4] BK_18     ||
        book_spec(19, "Psalms", "Psalms", "Ps", OT, Wi, 150),                                                        // | || [O.4] BK_19     ||
        book_spec(20, "Proverbs", "Proverbs", "Prov", OT, Wi, 31),                                                   // | || [O.4] BK_20     ||
        book_spec(21, "Ecclesiastes", "Ecclesiastes", "Eccl", OT, Wi, 12),                                           // | || [O.4] BK_21     ||
        book_spec(22, "Song of Solomon", "Song_of_Solomon", "Song", OT, Wi, 8),                                      // | || [O.4] BK_22     ||
        book_spec(23, "Isaiah", "Isaiah", "Isa", OT, Mj, 66),                                                        // | || [O.4] BK_23     ||
        book_spec(24, "Jeremiah", "Jeremiah", "Jer", OT, Mj, 52),                                                    // | || [O.4] BK_24     ||
        book_spec(25, "Lamentations", "Lamentations", "Lam", OT, Mj, 5),                                             // | || [O.4] BK_25     ||
        book_spec(26, "Ezekiel", "Ezekiel", "Ezek", OT, Mj, 48),                                                     // | || [O.4] BK_26     ||
        book_spec(27, "Daniel", "Daniel", "Dan", OT, Mj, 12),                                                        // | || [O.4] BK_27     ||
        book_spec(28, "Hosea", "Hosea", "Hos", OT, Mn, 14),                                                          // | || [O.4] BK_28     ||
        book_spec(29, "Joel", "Joel", "Joel", OT, Mn, 3),                                                            // | || [O.4] BK_29     ||
        book_spec(30, "Amos", "Amos", "Amos", OT, Mn, 9),                                                            // | || [O.4] BK_30     ||
        book_spec(31, "Obadiah", "Obadiah", "Obad", OT, Mn, 1),                                                      // | || [O.4] BK_31     ||
        book_spec(32, "Jonah", "Jonah", "Jonah", OT, Mn, 4),                                                         // | || [O.4] BK_32     ||
        book_spec(33, "Micah", "Micah", "Mic", OT, Mn, 7),                                                           // | || [O.4] BK_33     ||
        book_spec(34, "Nahum", "Nahum", "Nah", OT, Mn, 3),                                                           // | || [O.4] BK_34     ||
        book_spec(35, "Habakkuk", "Habakkuk", "Hab", OT, Mn, 3),                                                     // | || [O.4] BK_35     ||
        book_spec(36, "Zephaniah", "Zephaniah", "Zeph", OT, Mn, 3),                                                  // | || [O.4] BK_36     ||
        book_spec(37, "Haggai", "Haggai", "Hag", OT, Mn, 2),                                                         // | || [O.4] BK_37     ||
        book_spec(38, "Zechariah", "Zechariah", "Zech", OT, Mn, 14),                                                 // | || [O.4] BK_38     ||
        book_spec(39, "Malachi", "Malachi", "Mal", OT, Mn, 4),                                                       // | || [O.4] BK_39     ||
        book_spec(40, "Matthew", "Matthew", "Matt", NT, Ga, 28),                                                     // | || [O.4] BK_40     ||
        book_spec(41, "Mark", "Mark", "Mark", NT, Ga, 16),                                                           // | || [O.4] BK_41     ||
        book_spec(42, "Luke", "Luke", "Luke", NT, Ga, 24),                                                           // | || [O.4] BK_42     ||
        book_spec(43, "John", "John", "John", NT, Ga, 21),                                                           // | || [O.4] BK_43     ||
        book_spec(44, "Acts", "Acts", "Acts", NT, Ga, 28),                                                           // | || [O.4] BK_44     ||
        book_spec(45, "Romans", "Romans", "Rom", NT, Pa, 16),                                                        // | || [O.4] BK_45     ||
        book_spec(46, "1 Corinthians", "1_Corinthians", "1 Cor", NT, Pa, 16),                                        // | || [O.4] BK_46     ||
        book_spec(47, "2 Corinthians", "2_Corinthians", "2 Cor", NT, Pa, 13),                                        // | || [O.4] BK_47     ||
        book_spec(48, "Galatians", "Galatians", "Gal", NT, Pa, 6),                                                   // | || [O.4] BK_48     ||
        book_spec(49, "Ephesians", "Ephesians", "Eph", NT, Pa, 6),                                                   // | || [O.4] BK_49     ||
        book_spec(50, "Philippians", "Philippians", "Phil", NT, Pa, 4),                                              // | || [O.4] BK_50     ||
        book_spec(51, "Colossians", "Colossians", "Col", NT, Pa, 4),                                                 // | || [O.4] BK_51     ||
        book_spec(52, "1 Thessalonians", "1_Thessalonians", "1 Thess", NT, Pa, 5),                                   // | || [O.4] BK_52     ||
        book_spec(53, "2 Thessalonians", "2_Thessalonians", "2 Thess", NT, Pa, 3),                                   // | || [O.4] BK_53     ||
        book_spec(54, "1 Timothy", "1_Timothy", "1 Tim", NT, Pa, 6),                                                 // | || [O.4] BK_54     ||
        book_spec(55, "2 Timothy", "2_Timothy", "2 Tim", NT, Pa, 4),                                                 // | || [O.4] BK_55     ||
        book_spec(56, "Titus", "Titus", "Titus", NT, Pa, 3),                                                         // | || [O.4] BK_56     ||
        book_spec(57, "Philemon", "Philemon", "Phlm", NT, Pa, 1),                                                    // | || [O.4] BK_57     ||
        book_spec(58, "Hebrews", "Hebrews", "Heb", NT, Ge, 13),                                                      // | || [O.4] BK_58     ||
        book_spec(59, "James", "James", "Jas", NT, Ge, 5),                                                           // | || [O.4] BK_59     ||
        book_spec(60, "1 Peter", "1_Peter", "1 Pet", NT, Ge, 5),                                                     // | || [O.4] BK_60     ||
        book_spec(61, "2 Peter", "2_Peter", "2 Pet", NT, Ge, 3),                                                     // | || [O.4] BK_61     ||
        book_spec(62, "1 John", "1_John", "1 John", NT, Ge, 5),                                                      // | || [O.4] BK_62     ||
        book_spec(63, "2 John", "2_John", "2 John", NT, Ge, 1),                                                      // | || [O.4] BK_63     ||
        book_spec(64, "3 John", "3_John", "3 John", NT, Ge, 1),                                                      // | || [O.4] BK_64     ||
        book_spec(65, "Jude", "Jude", "Jude", NT, Ge, 1),                                                            // | || [O.4] BK_65     ||
        book_spec(66, "Revelation", "Revelation", "Rev", NT, Ap, 22),                                                // | || [O.4] BK_66     ||
    ]                                                                                                                // | || [O.4] CB_AE     ||
};                                                                                                                 // ==| || [O.4] CB_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps the full 66-book Bible table of contents ready in memory with exact chapter caps.: || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs `Testament`, `CanonDivision`, `CanonicalBookSpec`, and `E-SEAL-0201..0204` : || [O.5] INTERMED  ||
// ||   :   codes before Block 3 resolves names/abbreviations and checks chapter/verse bounds with zero allocation.     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `zero_heap=true` Rung-5B (`0x02`) static canon atlas interlocking  : || [O.5] ENGINE    ||
// ||   :   downward on `ERROR_SEALED` and `CRYPTO_SEALED` with 20B FlightCard and 16B ProofSheet POD layouts.          : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_heap=true | repr_c=true | zero_unsafe=true     : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Zero-Heap Canon Lookups & Bounds Guard    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Book Lookup | [B.2] Alias Match | [B.3] Citation Guard | [B.4] WHY/Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Book Accessors  : `Testament::as_code`, `CanonDivision::as_label`, `by_number`.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Alias Resolver  : Zero-heap ASCII `lookup_canonical_book` (`Psalm`..`Rev`).        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Citation Guard  : `validate_canonical_citation` (`E-SEAL-0201..0203`) & status.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate: Strictly `zero_heap=true`, zero disk I/O, zero upward edges.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Testament, Division & 1-Based Book Accessors | Z=0 INDEX ACCESS ]-----------------------------+ || [B.1] ACCESS    ||
// || | DOC: WHAT - Exposes `Testament::as_code`, `CanonDivision::as_label` and `canonical_book_by_number(1..=66)`.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Provides O(1) `const fn` access to canonical book metadata with zero allocation or branching bloat. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Direct array indexing over `CANONICAL_BOOKS` guarded strictly by `1..=66`.                          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Const Taxonomy Accessors & Ordinal Book Lookup ([MIN/REQ]) ]--------------------------------------- | || [B.1.1] ACC_FNS ||
// || | - - [ Group B.1.1.a: `Testament`, `CanonDivision` & `canonical_book_by_number` ] - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
impl Testament {                                                                                                     // | || [B.1] IMPL_TS   ||
    /**
     * Returns the two-letter testament code (`"OT"` or `"NT"`).
     *
     * # Arguments
     * - `self`: `Testament` variant to format.
     *
     * # Returns
     * - `"OT"` for `OldTestament`, `"NT"` for `NewTestament`.
     *
     * # Panics & Invariants
     * - Never panics; pure zero-heap `const fn`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Canon self-audit checks OT/NT split.
     */                                                                                                              // | || [B.1] DOC_TSC   ||
    #[must_use]                                                                                                      // | || [B.1] MU_TSC    ||
    pub const fn as_code(self) -> &'static str {                                                                     // | || [B.1] FN_TSC    ||
        match self {                                                                                                 // | || [B.1] TSC_M     ||
            Self::OldTestament => "OT",                                                                              // | || [B.1] TSC_OT    ||
            Self::NewTestament => "NT",                                                                              // | || [B.1] TSC_NT    ||
        }                                                                                                            // | || [B.1] TSC_ME    ||
    }                                                                                                                // | || [B.1] FN_TSCE   ||
}                                                                                                                    // | || [B.1] IMPL_TSE  ||
impl CanonDivision {                                                                                                 // | || [B.1] IMPL_DV   ||
    /**
     * Returns the human-readable canonical division label (`"Pentateuch"`..`"Apocalyptic"`).
     *
     * # Arguments
     * - `self`: `CanonDivision` variant to label.
     *
     * # Returns
     * - Static ASCII label matching one of the 9 Protestant literary divisions.
     *
     * # Panics & Invariants
     * - Never panics; pure zero-heap `const fn`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Verified across all 66 books.
     */                                                                                                              // | || [B.1] DOC_DVL   ||
    #[must_use]                                                                                                      // | || [B.1] MU_DVL    ||
    pub const fn as_label(self) -> &'static str {                                                                    // | || [B.1] FN_DVL    ||
        match self {                                                                                                 // | || [B.1] DVL_M     ||
            Self::Pentateuch => "Pentateuch",                                                                        // | || [B.1] DVL_0     ||
            Self::Historical => "Historical",                                                                        // | || [B.1] DVL_1     ||
            Self::WisdomPoetry => "Wisdom & Poetry",                                                                 // | || [B.1] DVL_2     ||
            Self::MajorProphets => "Major Prophets",                                                                 // | || [B.1] DVL_3     ||
            Self::MinorProphets => "Minor Prophets",                                                                 // | || [B.1] DVL_4     ||
            Self::GospelsActs => "Gospels & Acts",                                                                   // | || [B.1] DVL_5     ||
            Self::PaulineEpistles => "Pauline Epistles",                                                             // | || [B.1] DVL_6     ||
            Self::GeneralEpistles => "General Epistles",                                                             // | || [B.1] DVL_7     ||
            Self::Apocalyptic => "Apocalyptic",                                                                      // | || [B.1] DVL_8     ||
        }                                                                                                            // | || [B.1] DVL_ME    ||
    }                                                                                                                // | || [B.1] FN_DVLE   ||
}                                                                                                                    // | || [B.1] IMPL_DVE  ||
/**
 * Returns the `CanonicalBookSpec` for 1-based canonical book number `1..=66`, else `None`.
 *
 * # Arguments
 * - `number`: 1-based canonical book ordinal (`1` = Genesis, `66` = Revelation).
 *
 * # Returns
 * - `Some(CanonicalBookSpec)` for `1..=66`, or `None` for `0` or `> 66`.
 *
 * # Panics & Invariants
 * - Never panics; guards array index strictly inside `1..=CANON_TOTAL_BOOKS` (`66`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Out-of-canon yields `None`.
 */                                                                                                                  // | || [B.1] DOC_BN    ||
#[must_use]                                                                                                          // | || [B.1] MU_BN     ||
pub const fn canonical_book_by_number(number: u8) -> Option<CanonicalBookSpec> {                                     // | || [B.1] FN_BN     ||
    if number < 1 || (number as usize) > CANON_TOTAL_BOOKS {                                                         // | || [B.1] BN_CHK    ||
        return None;                                                                                                 // | || [B.1] BN_NO     ||
    }                                                                                                                // | || [B.1] BN_CE     ||
    Some(CANONICAL_BOOKS[(number - 1) as usize])                                                                   // ==| || [B.1] BN_RET    ||
}                                                                                                                    // | || [B.1] FN_BNE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Zero-Heap Case-Insensitive Canonical Book & Alias Resolver | Z=0 RESOLVER ]-----------------+ || [B.2] RESOLVER  ||
// || | DOC: WHAT - Resolves book names, underscore dirs & standard abbreviations cleanly with zero heap allocation.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Normalizes `"Psalm"`, `"Song_of_Solomon"`, `"1 Cor."` & `"Rev"` identically across store & study.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Byte-by-byte ASCII fold treating `'_'` and `' '` equivalently and trimming outer spaces/periods.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Zero-Heap Name Matcher & Canonical Book Lookup ([MIN/REQ]) ]--------------------------------------- | || [B.2.1] LKP_FNS ||
// || | - - [ Group B.2.1.a: `canon_name_eq` & `lookup_canonical_book` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Compares two ASCII book tokens case-insensitively (`'_'` == `' '`, trimming trailing `.`).
 *
 * # Arguments
 * - `input`: Caller-supplied book name, folder slug, or abbreviation token.
 * - `target`: Canonical reference token from `CANONICAL_BOOKS` or the alias table.
 *
 * # Returns
 * - `true` iff both trimmed tokens match byte-for-byte after ASCII lowercase and `_` fold.
 *
 * # Panics & Invariants
 * - Never panics; strictly zero-heap byte loop with early length check.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Drives `lookup_canonical_book`.
 */                                                                                                                  // | || [B.2] DOC_EQ    ||
fn canon_name_eq(input: &str, target: &str) -> bool {                                                                // | || [B.2] FN_EQ     ||
    let a = input.trim().trim_end_matches('.').as_bytes();                                                           // | || [B.2] EQ_A      ||
    let b = target.trim().trim_end_matches('.').as_bytes();                                                          // | || [B.2] EQ_B      ||
    if a.len() != b.len() {                                                                                          // | || [B.2] EQ_LN     ||
        return false;                                                                                                // | || [B.2] EQ_NO     ||
    }                                                                                                                // | || [B.2] EQ_LE     ||
    let mut i = 0usize;                                                                                              // | || [B.2] EQ_I      ||
    while i < a.len() {                                                                                              // | || [B.2] EQ_LP     ||
        let ca = if a[i] == b'_' { b' ' } else { a[i].to_ascii_lowercase() };                                        // | || [B.2] EQ_CA     ||
        let cb = if b[i] == b'_' { b' ' } else { b[i].to_ascii_lowercase() };                                        // | || [B.2] EQ_CB     ||
        if ca != cb {                                                                                                // | || [B.2] EQ_DF     ||
            return false;                                                                                            // | || [B.2] EQ_NO2    ||
        }                                                                                                            // | || [B.2] EQ_DE     ||
        i += 1;                                                                                                      // | || [B.2] EQ_INC    ||
    }                                                                                                                // | || [B.2] EQ_LPE    ||
    true                                                                                                           // ==| || [B.2] EQ_RET    ||
}                                                                                                                    // | || [B.2] FN_EQE    ||
/**
 * Looks up a canonical Bible book by full name, directory slug, abbreviation, or common alias.
 *
 * # Arguments
 * - `query`: Book name, Track 3 folder slug (`Song_of_Solomon`), abbreviation, or alias.
 *
 * # Returns
 * - `Some(CanonicalBookSpec)` on match across the 66-book canon, or `None` if unknown.
 *
 * # Panics & Invariants
 * - Never panics; strictly zero-heap scan across `CANONICAL_BOOKS` and 32 static aliases.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unknown book returns `None`.
 */                                                                                                                  // | || [B.2] DOC_LKP   ||
#[must_use]                                                                                                          // | || [B.2] MU_LKP    ||
pub fn lookup_canonical_book(query: &str) -> Option<CanonicalBookSpec> {                                             // | || [B.2] FN_LKP    ||
    let q = query.trim().trim_end_matches('.');                                                                      // | || [B.2] LKP_Q     ||
    if q.is_empty() {                                                                                                // | || [B.2] LKP_EMP   ||
        return None;                                                                                                 // | || [B.2] LKP_NO    ||
    }                                                                                                                // | || [B.2] LKP_EE    ||
    for &spec in &CANONICAL_BOOKS {                                                                                  // | || [B.2] LKP_LP    ||
        if canon_name_eq(q, spec.name)                                                                               // | || [B.2] LKP_C1    ||
            || canon_name_eq(q, spec.dir_name)                                                                       // | || [B.2] LKP_C2    ||
            || canon_name_eq(q, spec.abbrev)                                                                         // | || [B.2] LKP_C3    ||
        {                                                                                                            // | || [B.2] LKP_HIT   ||
            return Some(spec);                                                                                       // | || [B.2] LKP_OK    ||
        }                                                                                                            // | || [B.2] LKP_HE    ||
    }                                                                                                                // | || [B.2] LKP_LE    ||
    const ALIASES: &[(&str, u8)] = &[                                                                                // | || [B.2] AL_0      ||
        ("Psalm", 19), ("Psa", 19), ("Pss", 19), ("Pro", 20), ("Prv", 20), ("Ecc", 21),                              // | || [B.2] AL_1      ||
        ("Song of Songs", 22), ("Canticles", 22), ("Sos", 22), ("Eze", 26), ("Ezk", 26),                             // | || [B.2] AL_2      ||
        ("Mat", 40), ("Mt", 40), ("Mk", 41), ("Lk", 42), ("Jn", 43), ("Jhn", 43),                                    // | || [B.2] AL_3      ||
        ("1Cor", 46), ("2Cor", 47), ("Php", 50), ("1Th", 52), ("2Th", 53), ("1Ti", 54),                              // | || [B.2] AL_4      ||
        ("2Ti", 55), ("Phm", 57), ("Jam", 59), ("1Pt", 60), ("2Pt", 61), ("1Jn", 62),                                // | || [B.2] AL_5      ||
        ("2Jn", 63), ("3Jn", 64), ("Apocalypse", 66), ("Re", 66),                                                    // | || [B.2] AL_6      ||
    ];                                                                                                               // | || [B.2] AL_E      ||
    for &(alias, num) in ALIASES {                                                                                   // | || [B.2] AL_LP     ||
        if canon_name_eq(q, alias) {                                                                                 // | || [B.2] AL_CHK    ||
            return canonical_book_by_number(num);                                                                    // | || [B.2] AL_OK     ||
        }                                                                                                            // | || [B.2] AL_CE     ||
    }                                                                                                                // | || [B.2] AL_LE     ||
    None                                                                                                           // ==| || [B.2] LKP_END   ||
}                                                                                                                    // | || [B.2] FN_LKPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Anti-Hallucination Citation Validator & Quad-State Evaluator | Z=0 CANON GUARD ]--------------+ || [B.3] GUARD     ||
// || | DOC: WHAT - Validates `(book, chapter, verse)` against the 66-book canon and returns exact `OmniDiagCode`.      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Catches fabricated books or out-of-range chapters (`Jude 4:1`, `Psalms 151:1`) in O(1) zero-heap.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Emits `E-SEAL-0201` (book), `E-SEAL-0202` (chapter) or `E-SEAL-0203` (verse 0) cleanly.             | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Canonical Citation Boundary Guard & Status Evaluator ([STD]) ]------------------------------------- | || [B.3.1] VLD_FNS ||
// || | - - [ Group B.3.1.a: `validate_canonical_citation` & `eval_canon_citation_status` ] - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Validates `(book_query, chapter, verse)` against the closed 66-book Protestant Canon.
 *
 * # Arguments
 * - `book_query`: Book name, Track 3 directory slug, abbreviation, or standard alias.
 * - `chapter`: 1-based canonical chapter number checked against `1..=spec.chapters`.
 * - `verse`: 1-based canonical verse number checked against `verse >= 1`.
 *
 * # Returns
 * - `Ok(CanonicalBookSpec)` when `(book, chapter, verse)` falls within canonical bounds.
 *
 * # Errors
 * - `DIAG_SEAL_CANON_UNKNOWN_BOOK` (`[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc]`): bad book.
 * - `DIAG_SEAL_CANON_BAD_CHAPTER` (`[E-SEAL-0202 | Tryte5 249/0xF9 TrapBounds]`): bad chapter.
 * - `DIAG_SEAL_CANON_ZERO_VERSE` (`[E-SEAL-0203 | Tryte5 249/0xF9 TrapBounds]`): `verse == 0`.
 *
 * # Panics & Invariants
 * - Never panics; strictly zero-heap anti-hallucination guard ahead of Track 3 disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unknown book name/alias.
 * - `[E-SEAL-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Chapter zero or exceeds canon.
 * - `[E-SEAL-0203 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Zero verse index rejected.
 */                                                                                                                  // | || [B.3] DOC_VLD   ||
pub fn validate_canonical_citation(                                                                                  // | || [B.3] FN_VLD1   ||
    book_query: &str,                                                                                                // | || [B.3] FN_VLD2   ||
    chapter: usize,                                                                                                  // | || [B.3] FN_VLD3   ||
    verse: usize,                                                                                                    // | || [B.3] FN_VLD4   ||
) -> Result<CanonicalBookSpec, OmniDiagCode> {                                                                       // | || [B.3] FN_VLD5   ||
    let Some(spec) = lookup_canonical_book(book_query) else {                                                        // | || [B.3] VLD_BK    ||
        return Err(DIAG_SEAL_CANON_UNKNOWN_BOOK);                                                                    // | || [B.3] VLD_BKE   ||
    };                                                                                                               // | || [B.3] VLD_BKD   ||
    if chapter == 0 || chapter > usize::from(spec.chapters) {                                                        // | || [B.3] VLD_CH    ||
        return Err(DIAG_SEAL_CANON_BAD_CHAPTER);                                                                     // | || [B.3] VLD_CHE   ||
    }                                                                                                                // | || [B.3] VLD_CHD   ||
    if verse == 0 {                                                                                                  // | || [B.3] VLD_VS    ||
        return Err(DIAG_SEAL_CANON_ZERO_VERSE);                                                                      // | || [B.3] VLD_VSE   ||
    }                                                                                                                // | || [B.3] VLD_VSD   ||
    Ok(spec)                                                                                                       // ==| || [B.3] VLD_OK    ||
}                                                                                                                    // | || [B.3] FN_VLDE   ||
/**
 * Evaluates an optional `(book, chapter, verse)` probe into quad-state `CanonStatus`.
 *
 * # Arguments
 * - `probe`: Optional citation tuple (`None` yields `Await`, `Some` validates via canon).
 *
 * # Returns
 * - `CanonStatus::Proceed` when valid, `Await` when `None`, `Rollback` when out of canon.
 *
 * # Panics & Invariants
 * - Never panics; strictly zero-heap wrapper over `validate_canonical_citation`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unknown book -> Rollback.
 * - `[E-SEAL-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Bad chapter -> Rollback.
 * - `[E-SEAL-0203 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Zero verse -> Rollback.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_canon_citation_status(probe: Option<(&str, usize, usize)>) -> CanonStatus {                              // | || [B.3] FN_EV     ||
    match probe {                                                                                                    // | || [B.3] EV_M      ||
        None => CanonStatus::Await,                                                                                  // | || [B.3] EV_N      ||
        Some((b, c, v)) if validate_canonical_citation(b, c, v).is_ok() => CanonStatus::Proceed,                     // | || [B.3] EV_OK     ||
        Some(_) => CanonStatus::Rollback,                                                                            // | || [B.3] EV_RB     ||
    }                                                                                                                // | || [B.3] EV_ME     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Confirms every Bible book and chapter number against the closed 66-book Canon fast.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Resolves canonical names, Track 3 folder slugs, abbreviations, and aliases       : || [B.4] INTERMED  ||
// ||   :   without allocating a single byte on the heap, returning typed `E-SEAL-0201..0203` codes on bad citations.   : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Rung-5B (`0x02`) anti-hallucination guardrail guarding `store`: || [B.4] ENGINE    ||
// ||   :   and `study` with strict `zero_heap=true` and `no_leak=true` discipline ahead of Block 4 canon calipers.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_heap=true   : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Canon 4x4 DAR Bench     | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-5B Canon 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Zero-heap Rung-5B 66-book Canon (`1,189` chapters) 4x4 proof bench & DAR airlock.    | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, 66 books, 1,189 ch & 20B/16B PODs.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `canon_self_audit` summing 39 OT (929) + 27 NT (260) & hostile citations.    | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `canon_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.        | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite over aliases, bounds & Proof Sheets.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `canon_proof_sheet` (16B POD, zero-heap 1x eval, `0x02` baton).   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=ledger`, `zero_heap=true`).    | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (standby) | -1:ROLLBACK (E-SEAL-0201..0203) | NULL:HALT (E-SEAL-0204).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Rung-5B Calipers) | Z=0 CALIBERS ]--------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time `const _: () = assert!` calipers across Rev 5, `0x02`, 66 books & POD sizes.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if `ERROR_SEALED`, `CRYPTO_SEALED`, canon totals, or POD sizes drift. | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc`; summarized in `canon_static_proof()` for `A.5`.          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Canon Totals & POD Size Calipers ([MIN/REQ]) ]------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Rung-5B Canon Calipers ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(CANON_INTERFACE_REV == 5 && CANON_BATON_BIT == 0x02);                                        // ==| || [A.1] REV_PIN   ||
const _: () = assert!(ERROR_SEALED == 1 && CRYPTO_SEALED == 1);                                                    // ==| || [A.1] R1A_SEAL  ||
const _: () = assert!(                                                                                               // | || [A.1] TOT_OPEN  ||
    CANON_TOTAL_BOOKS == 66 && CANON_OT_BOOKS == 39 && CANON_NT_BOOKS == 27                                          // | || [A.1] TOT_BK    ||
        && CANON_TOTAL_CHAPTERS == 1189 && CANON_OT_CHAPTERS + CANON_NT_CHAPTERS == 1189                             // | || [A.1] TOT_CH    ||
        && CANONICAL_BOOKS.len() == CANON_TOTAL_BOOKS                                                                // | || [A.1] TOT_ARR   ||
);                                                                                                                 // ==| || [A.1] TOT_PIN   ||
const _: () = assert!(core::mem::size_of::<CanonFlightCard>() == 20);                                              // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CanonProofSheet>() == 16);                                              // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (CanonStatus::Proceed as i8) == 1 && (CanonStatus::Await as i8) == 0                                             // | || [A.1] T4_POS    ||
        && (CanonStatus::Rollback as i8) == -1 && (CanonStatus::Halt as i8) == -2                                    // | || [A.1] T4_NEG    ||
        && DIAG_SEAL_CANON_UNKNOWN_BOOK.subcode == 201 && DIAG_SEAL_CANON_HALT.subcode == 204                        // | || [A.1] T4_DIAG   ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
/**
 * Static proof latch certifying Rung-5B canon calipers and downward seals (`true`).
 *
 * # Arguments
 * - None.
 *
 * # Returns
 * - `true` iff Rev 5, baton `0x02`, `ERROR_SEALED`/`CRYPTO_SEALED`, 66 books & POD sizes hold.
 *
 * # Panics & Invariants
 * - Never panics; pure zero-heap `const fn` summarizing the six compile-time calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `false` trips `canon_self_audit`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn canon_static_proof() -> bool {                                                                          // | || [A.1] FN_SP     ||
    CANON_INTERFACE_REV == 5                                                                                         // | || [A.1] SP_1      ||
        && CANON_BATON_BIT == 0x02                                                                                   // | || [A.1] SP_2      ||
        && ERROR_SEALED == 1                                                                                         // | || [A.1] SP_3      ||
        && CRYPTO_SEALED == 1                                                                                        // | || [A.1] SP_4      ||
        && CANONICAL_BOOKS.len() == 66                                                                               // | || [A.1] SP_5      ||
        && core::mem::size_of::<CanonFlightCard>() == 20                                                             // | || [A.1] SP_6      ||
        && core::mem::size_of::<CanonProofSheet>() == 16                                                           // ==| || [A.1] SP_7      ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Zero-Heap 66-Book & 1,189-Chapter Self-Audit) | Z=0 PROBE ]---------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies all 66 book entries sum to 39 OT (929 ch) + 27 NT (260 ch) = 1,189 ch & rejects bad refs.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Catches any typographical error in `CANONICAL_BOOKS` or citation validation before callers run.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Strictly zero-heap loop over `CANONICAL_BOOKS` plus positive/negative alias and boundary checks.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Zero-Heap Protestant Canon Arithmetic & Boundary Self-Audit ([MIN/REQ]) ]-------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: 66-Book Monotonicity, Chapter Sum & Alias/Boundary Self-Audit ] - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes O(66) zero-heap preflight checks verifying exact Protestant Canon book numbering
 * (`1..=66`), testament totals (`39` OT = `929` ch; `27` NT = `260` ch; `1,189` total), alias
 * lookup, and hostile citation rejection (`E-SEAL-0201..0203`).
 *
 * # Arguments
 * - None.
 *
 * # Returns
 * - `Ok(())` when all 66 books, chapter sums, aliases, and hostile citation guards verify.
 *
 * # Errors
 * - Static `&'static str` tagged `[E-SEAL-0204 | Tryte5 243/0xF3 Halt]` on any canon drift.
 *
 * # Panics & Invariants
 * - Never panics; strictly zero-heap and zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Returned on any canon audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn canon_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] SELF      ||
    if !canon_static_proof() {                                                                                       // | || [A.2] SA_SP     ||
        return Err("[E-SEAL-0204] canon self-audit failed: static calipers invalid");                                // | || [A.2] SA_SPE    ||
    }                                                                                                                // | || [A.2] SA_SPEND  ||
    let mut ot_books: usize = 0;                                                                                     // | || [A.2] SA_OB     ||
    let mut nt_books: usize = 0;                                                                                     // | || [A.2] SA_NB     ||
    let mut ot_ch: u16 = 0;                                                                                          // | || [A.2] SA_OC     ||
    let mut nt_ch: u16 = 0;                                                                                          // | || [A.2] SA_NC     ||
    for (idx, spec) in CANONICAL_BOOKS.iter().enumerate() {                                                          // | || [A.2] SA_LP     ||
        if usize::from(spec.number) != idx + 1 || spec.chapters == 0 || spec.name.is_empty() {                       // | || [A.2] SA_MC     ||
            return Err("[E-SEAL-0204] canon self-audit failed: book index or chapter pin invalid");                  // | || [A.2] SA_ME     ||
        }                                                                                                            // | || [A.2] SA_MCE    ||
        match spec.testament {                                                                                       // | || [A.2] SA_TS     ||
            Testament::OldTestament => {                                                                             // | || [A.2] SA_OT0    ||
                ot_books += 1;                                                                                       // | || [A.2] SA_OT1    ||
                ot_ch = ot_ch.saturating_add(spec.chapters);                                                         // | || [A.2] SA_OT2    ||
            }                                                                                                        // | || [A.2] SA_OTE    ||
            Testament::NewTestament => {                                                                             // | || [A.2] SA_NT0    ||
                nt_books += 1;                                                                                       // | || [A.2] SA_NT1    ||
                nt_ch = nt_ch.saturating_add(spec.chapters);                                                         // | || [A.2] SA_NT2    ||
            }                                                                                                        // | || [A.2] SA_NTE    ||
        }                                                                                                            // | || [A.2] SA_TSE    ||
    }                                                                                                                // | || [A.2] SA_LPE    ||
    if ot_books != CANON_OT_BOOKS                                                                                    // | || [A.2] SA_T1     ||
        || nt_books != CANON_NT_BOOKS                                                                                // | || [A.2] SA_T2     ||
        || ot_ch != CANON_OT_CHAPTERS                                                                                // | || [A.2] SA_T3     ||
        || nt_ch != CANON_NT_CHAPTERS                                                                                // | || [A.2] SA_T4     ||
        || ot_ch + nt_ch != CANON_TOTAL_CHAPTERS                                                                     // | || [A.2] SA_T5     ||
    {                                                                                                                // | || [A.2] SA_TC     ||
        return Err("[E-SEAL-0204] canon self-audit failed: OT/NT book or chapter sum drifted");                      // | || [A.2] SA_TE     ||
    }                                                                                                                // | || [A.2] SA_TCE    ||
    if lookup_canonical_book("Psalm").map(|b| b.number) != Some(19)                                                  // | || [A.2] SA_L1     ||
        || lookup_canonical_book("Song_of_Solomon").map(|b| b.number) != Some(22)                                    // | || [A.2] SA_L2     ||
        || lookup_canonical_book("1 Cor.").map(|b| b.number) != Some(46)                                             // | || [A.2] SA_L3     ||
        || lookup_canonical_book("Rev").map(|b| b.number) != Some(66)                                                // | || [A.2] SA_L4     ||
        || validate_canonical_citation("Psalms", 150, 6).is_err()                                                    // | || [A.2] SA_L5     ||
        || validate_canonical_citation("Hezekiah", 1, 1) != Err(DIAG_SEAL_CANON_UNKNOWN_BOOK)                        // | || [A.2] SA_L6     ||
        || validate_canonical_citation("Jude", 2, 1) != Err(DIAG_SEAL_CANON_BAD_CHAPTER)                             // | || [A.2] SA_L7     ||
        || validate_canonical_citation("Genesis", 1, 0) != Err(DIAG_SEAL_CANON_ZERO_VERSE)                           // | || [A.2] SA_L8     ||
    {                                                                                                                // | || [A.2] SA_LC     ||
        return Err("[E-SEAL-0204] canon self-audit failed: alias or citation guard drifted");                        // | || [A.2] SA_LE     ||
    }                                                                                                                // | || [A.2] SA_LCE    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `canon_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on canon table drift and screens live citations zero-heap before I/O.         | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `canon_self_audit()` with `eval_canon_citation_status(probe)` in O(66) zero-heap.          | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for Rung-5B `scripture::canon` returning `CanonStatus`.
 *
 * # Arguments
 * - `probe`: Optional `(book, chapter, verse)` citation tuple to classify after self-audit.
 *
 * # Returns
 * - `Halt` if static calipers or self-audit fail; else `eval_canon_citation_status(probe)`.
 *
 * # Panics & Invariants
 * - Never panics; strictly zero-heap fail-closed gate ahead of Track 3 store lookups.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unknown book -> Rollback.
 * - `[E-SEAL-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Bad chapter -> Rollback.
 * - `[E-SEAL-0203 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Zero verse -> Rollback.
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit failure -> Halt.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn canon_triad_gate(probe: Option<(&str, usize, usize)>) -> CanonStatus {                                        // | || [A.3] FN_TG     ||
    if !canon_static_proof() || canon_self_audit().is_err() {                                                        // | || [A.3] TG_WIRE   ||
        return CanonStatus::Halt;                                                                                    // | || [A.3] TG_HALT   ||
    }                                                                                                                // | || [A.3] TG_WE     ||
    eval_canon_citation_status(probe)                                                                              // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_canon_pins@R20 | A.2=canon_self_audit@R10 | A.3=canon_triad_gate@R15 | A.4=unit_suite@R5     | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Inline Unit Suite | Z=0 UNIT_TESTS ]---------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants, Emergence).                | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves all 66 books, aliases, chapter ceilings, and 16B/20B PODs hold zero-heap standalone.         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test code leaks into Blocks 2, 3, or 5.                | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Canon Unit Tests ([STD]) ]----------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 Always Pass: verifies Genesis/Revelation lookups, divisions, aliases & valid citation.
     *
     * # Arguments
     * - None (inline `#[test]` entrypoint).
     *
     * # Returns
     * - `()` when boundary books, testament codes, aliases, and `John 6:35` validate cleanly.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!` if canonical book table entries or alias lookups drift.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Pins core 66-book table accuracy.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_canon_sec1_always_pass() {                                                                               // | || [A.4] SEC1_PASS ||
        let genesis = canonical_book_by_number(1).expect("Genesis");                                                 // | || [A.4] T1_GN     ||
        let rev = canonical_book_by_number(66).expect("Revelation");                                                 // | || [A.4] T1_RV     ||
        assert_eq!(genesis.name, "Genesis");                                                                         // | || [A.4] T1_GNM    ||
        assert_eq!(genesis.testament.as_code(), "OT");                                                               // | || [A.4] T1_GTS    ||
        assert_eq!(genesis.division.as_label(), "Pentateuch");                                                       // | || [A.4] T1_GDV    ||
        assert_eq!(rev.name, "Revelation");                                                                          // | || [A.4] T1_RNM    ||
        assert_eq!(rev.testament.as_code(), "NT");                                                                   // | || [A.4] T1_RTS    ||
        assert_eq!(rev.division.as_label(), "Apocalyptic");                                                          // | || [A.4] T1_RDV    ||
        assert_eq!(lookup_canonical_book("Song of Songs").map(|b| b.number), Some(22));                              // | || [A.4] T1_SG     ||
        assert_eq!(lookup_canonical_book("Apocalypse").map(|b| b.number), Some(66));                                 // | || [A.4] T1_AP     ||
        assert!(validate_canonical_citation("John", 6, 35).is_ok());                                                 // | || [A.4] T1_JN     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 Never Fail: verifies out-of-range ordinals, unknown books, bad chapters & verse zero.
     *
     * # Arguments
     * - None (inline `#[test]` entrypoint).
     *
     * # Returns
     * - `()` when every hostile book/chapter/verse probe returns its exact `DIAG_SEAL_CANON_*`.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!` if any invalid citation passes or emits the wrong diag code.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Rejects `"Enoch"`.
     * - `[E-SEAL-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Rejects `Psalms 0/151`.
     * - `[E-SEAL-0203 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Rejects `Jude 1:0`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_canon_sec2_never_fail() {                                                                                // | || [A.4] SEC2_FAIL ||
        assert_eq!(canonical_book_by_number(0), None);                                                               // | || [A.4] T2_B0     ||
        assert_eq!(canonical_book_by_number(67), None);                                                              // | || [A.4] T2_B67    ||
        assert_eq!(lookup_canonical_book(""), None);                                                                 // | || [A.4] T2_EMP    ||
        assert_eq!(validate_canonical_citation("Enoch", 1, 1), Err(DIAG_SEAL_CANON_UNKNOWN_BOOK));                   // | || [A.4] T2_UK     ||
        assert_eq!(validate_canonical_citation("Psalms", 0, 1), Err(DIAG_SEAL_CANON_BAD_CHAPTER));                   // | || [A.4] T2_C0     ||
        assert_eq!(validate_canonical_citation("Psalms", 151, 1), Err(DIAG_SEAL_CANON_BAD_CHAPTER));                 // | || [A.4] T2_C151   ||
        assert_eq!(validate_canonical_citation("Jude", 1, 0), Err(DIAG_SEAL_CANON_ZERO_VERSE));                      // | || [A.4] T2_V0     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 Invariants: verifies 1,189 total chapters and 66/66 name/dir/abbrev round-trips.
     *
     * # Arguments
     * - None (inline `#[test]` entrypoint).
     *
     * # Returns
     * - `()` when every book's name, directory slug, and abbreviation resolve back to `*spec`.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!` if chapter total or zero-heap resolver round-trips drift.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Guards exhaustive 66-book parity.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_canon_sec3_invariants_and_assertions() {                                                                 // | || [A.4] SEC3_INV  ||
        let total: u16 = CANONICAL_BOOKS.iter().map(|b| b.chapters).sum();                                           // | || [A.4] T3_SM     ||
        assert_eq!(total, 1189);                                                                                     // | || [A.4] T3_CHK    ||
        for spec in &CANONICAL_BOOKS {                                                                               // | || [A.4] T3_LP     ||
            assert_eq!(lookup_canonical_book(spec.name), Some(*spec));                                               // | || [A.4] T3_NM     ||
            assert_eq!(lookup_canonical_book(spec.dir_name), Some(*spec));                                           // | || [A.4] T3_DR     ||
            assert_eq!(lookup_canonical_book(spec.abbrev), Some(*spec));                                             // | || [A.4] T3_AB     ||
        }                                                                                                            // | || [A.4] T3_LE     ||
        assert_eq!(eval_canon_citation_status(None), CanonStatus::Await);                                            // | || [A.4] T3_AW     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 Emergence: verifies proof sheet synthesis, baton `0x02` commit & Block 5 projectors.
     *
     * # Arguments
     * - None (inline `#[test]` entrypoint).
     *
     * # Returns
     * - `()` when `Matthew 4:4` commits `0x02`, `Jude 4:1` escalates `202`, and labels match.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!` if Proof Sheet, Flight Card, Tryte5, or baton contracts drift.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Escalates `Jude 4:1` (`202`).
     * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Confirms self-audit and readiness.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_canon_sec4_emergence_readiness() {                                                                       // | || [A.4] SEC4_EMER ||
        let ps_ok = canon_proof_sheet(Some(("Matthew", 4, 4)));                                                      // | || [A.4] T4_PO     ||
        let ps_bad = canon_proof_sheet(Some(("Jude", 4, 1)));                                                        // | || [A.4] T4_PB     ||
        let card = canon_flight_card(Some(("Matthew", 4, 4)));                                                       // | || [A.4] T4_CD     ||
        assert!(canon_self_audit().is_ok() && is_canon_ready() && canon_status() == "READY");                        // | || [A.4] T4_RDY    ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PV     ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PM     ||
        assert_ne!(ps_ok.earned_baton, 0);                                                                           // | || [A.4] T4_PBN    ||
        assert_eq!(ps_bad.validity, -1);                                                                             // | || [A.4] T4_BV     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BBN    ||
        assert_eq!(ps_bad.escalation_code, DIAG_SEAL_CANON_BAD_CHAPTER.subcode);                                     // | || [A.4] T4_BEC    ||
        assert_eq!(project_canon_rail_label(&card), "CLEAR:PROCEED");                                                // | || [A.4] T4_RL     ||
        assert_eq!(project_canon_tryte5(&card), Tryte5Trunk::Proceed.as_u8());                                       // | || [A.4] T4_T5     ||
        assert_eq!(commit_canon_baton(&card), Ok(CANON_BATON_BIT));                                                  // | || [A.4] T4_CMT    ||
        assert_eq!(CANON_MODULE_ID, "omnicode.track7.validator.omnicheck.scripture.canon");                          // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Rung-5B Proof Sheet Synthesizer (Zero-Heap 1x Eval) | Z=0 PROOF SYNTHESIS ]---------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CanonProofSheet` checking Rung 1 & 5A in O(1) and Sec 1..Sec 4 once zero-heap.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-5B `0x02` baton strictly when valid/sound and withholds `0` on out-of-canon faults.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`canon_flight_card`) & `C.4` (`can_commit_canon`).                    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Zero-Heap Rung-5B Proof Sheet Synthesizer ([STD]) ]---------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `canon_proof_sheet` & `0x02` Baton ] - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 criteria once (`1x`, strictly zero-heap) into a 16-byte `CanonProofSheet`.
 *
 * # Arguments
 * - `probe`: Optional `(book, chapter, verse)` citation evaluated in Sec 3 (`None` -> `Await`).
 *
 * # Returns
 * - 16-byte `CanonProofSheet` carrying `earned_baton` (`0x02 << 16 | ...`) or `0` on failure.
 *
 * # Panics & Invariants
 * - Never panics; strictly zero-heap and interlocks on `ERROR_SEALED` and `CRYPTO_SEALED`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Escalates `201` bad book.
 * - `[E-SEAL-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Escalates `202` bad chapter.
 * - `[E-SEAL-0203 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Escalates `203` zero verse.
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Escalates `204` on self-audit halt.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn canon_proof_sheet(probe: Option<(&str, usize, usize)>) -> CanonProofSheet {                                   // | || [A.5] FN_PS     ||
    let sec1: i8 = if canon_static_proof() { 1 } else { -2 };                                                        // | || [A.5] PS_S1     ||
    let sec2: i8 = if sec1 > 0 && canon_self_audit().is_ok() { 1 } else { -2 };                                      // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_canon_citation_status(probe) as i8                                                                      // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        CanonStatus::Halt as i8                                                                                      // | || [A.5] PS_S3D    ||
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
        DIAG_SEAL_CANON_HALT.subcode                                                                                 // | || [A.5] PS_E3     ||
    } else if let Some((b, c, v)) = probe {                                                                          // | || [A.5] PS_E4     ||
        match validate_canonical_citation(b, c, v) {                                                                 // | || [A.5] PS_E5     ||
            Err(code) => code.subcode,                                                                               // | || [A.5] PS_E6     ||
            Ok(_) => 0,                                                                                              // | || [A.5] PS_E7     ||
        }                                                                                                            // | || [A.5] PS_E8     ||
    } else {                                                                                                         // | || [A.5] PS_E9     ||
        DIAG_SEAL_CANON_UNKNOWN_BOOK.subcode                                                                         // | || [A.5] PS_EA     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CANON_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                      // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    CanonProofSheet {                                                                                                // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms all 66 Bible books and 1,189 chapters add up before any lookup runs.          : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 6 const calipers, zero-heap `canon_self_audit`, Signal Triad, 4-sec tests, : || [A.6] INTERMED  ||
// ||   :   and `canon_proof_sheet` inside Block 4 with exact `E-SEAL-0201..0204` escalation routing.                   : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `zero_heap=true` Rung-5B (`0x02`) DAR airlock locking O(1)         : || [A.6] ENGINE    ||
// ||   :   `ERROR_SEALED`/`CRYPTO_SEALED` interlocks and 16B Proof Sheet synthesis ahead of Block 5 closing.           : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=ledger | subsystems=3 | zero_heap=true  : || [A.6] CONTRACT  ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `canon_flight_card`, `is_canon_ready` & `canon_status`.          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop exits.        | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CANON_MODULE_ID`, `CANON_SEALED` (`1`) & A.5 proof ref.         | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_canon`, `commit_canon_baton` (`0x02`) & contract.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Zero-Heap Canon Flight Card & Readiness | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs `canon_proof_sheet` once (`1x`), populates 20B `CanonFlightCard` & exposes readiness ports.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees Rung-5B baton `0x02` releases only when all 66 books / 1,189 ch hold.    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `canon_flight_card`, `is_canon_ready` & `canon_status` consume `canon_proof_sheet` zero-heap.       | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Zero-Heap Canon Flight Card & Readiness Handshake ([MIN/REQ]) ]------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Preflight Card & Non-Panicking Status Port ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte zero-heap [`CanonFlightCard`] from Block 4 [`canon_proof_sheet`] (`1x`).
 *
 * # Arguments
 * - `probe`: Optional `(book, chapter, verse)` citation tuple verified alongside the 66-book atlas.
 *
 * # Returns
 * A 20-byte [`CanonFlightCard`] carrying revision, baton bit `0x02`, `1,189` chapters, `66` books,
 * DAR escalation subcode, and Tryte5 sentinel trunk byte (`243..=255`).
 *
 * # Panics & Invariants
 * Zero heap allocation and never panics; invokes [`canon_proof_sheet`] exactly once.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: 66-book atlas and probe valid.
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Standby `None` probe held calmly.
 * - `[E-SEAL-0201 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unknown book name.
 * - `[E-SEAL-0202..0203 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Chapter/verse bounds fault.
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Canon self-audit or caliper failure.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn canon_flight_card(probe: Option<(&str, usize, usize)>) -> CanonFlightCard {                                   // | || [C.1] FN_FC     ||
    let ps = canon_proof_sheet(probe);                                                                               // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    let trunk = if ready && ps.t4_verdict == 1 {                                                                     // | || [C.1] FC_T1     ||
        Tryte5Trunk::Proceed.as_u8()                                                                                 // | || [C.1] FC_T2     ||
    } else if ready {                                                                                                // | || [C.1] FC_T3     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.1] FC_T4     ||
    } else if ps.t4_verdict == (CanonStatus::Rollback as i8) {                                                       // | || [C.1] FC_T5     ||
        if ps.escalation_code == DIAG_SEAL_CANON_UNKNOWN_BOOK.subcode {                                              // | || [C.1] FC_T5A    ||
            Tryte5Trunk::TrapParityCrc.as_u8()                                                                       // | || [C.1] FC_T5B    ||
        } else {                                                                                                     // | || [C.1] FC_T5C    ||
            Tryte5Trunk::TrapBounds.as_u8()                                                                          // | || [C.1] FC_T5D    ||
        }                                                                                                            // | || [C.1] FC_T5E    ||
    } else {                                                                                                         // | || [C.1] FC_T7     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.1] FC_T8     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    CanonFlightCard {                                                                                                // | || [C.1] FC_LIT    ||
        rev: CANON_INTERFACE_REV,                                                                                    // | || [C.1] FC_RV     ||
        baton_mask: if ready { CANON_BATON_BIT } else { 0 },                                                         // | || [C.1] FC_BM     ||
        total_chapters: CANON_TOTAL_CHAPTERS,                                                                        // | || [C.1] FC_CH     ||
        dar_code: ps.escalation_code,                                                                                // | || [C.1] FC_DC     ||
        book_count: CANON_TOTAL_BOOKS as u8,                                                                         // | || [C.1] FC_BK     ||
        ot_books: CANON_OT_BOOKS as u8,                                                                              // | || [C.1] FC_OT     ||
        nt_books: CANON_NT_BOOKS as u8,                                                                              // | || [C.1] FC_NT     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_T5F    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MSF    ||
        reserved0: 0,                                                                                                // | || [C.1] FC_P0     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PD     ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `scripture::canon` earns a non-zero baton via [`canon_proof_sheet`].
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` if `canon_proof_sheet(None).earned_baton != 0`; `false` on canon self-audit halt.
 *
 * # Panics & Invariants
 * Zero heap allocation and never panics; verifies all 66 books and 1,189 chapters in memory.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Rung-5B canon atlas stands ready.
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit failed (`false`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_canon_ready() -> bool {                                                                                    // | || [C.1] FN_RDY    ||
    canon_proof_sheet(None).earned_baton != 0                                                                        // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns a lightweight static readiness string (`"READY"` or `"UNAVAILABLE"`) for Rung-5B.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_canon_ready`] succeeds; `"UNAVAILABLE"` otherwise.
 *
 * # Panics & Invariants
 * Zero heap allocation and never panics; delegates directly to [`is_canon_ready`].
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Reports `"READY"`.
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Reports `"UNAVAILABLE"`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn canon_status() -> &'static str {                                                                              // | || [C.1] FN_STS    ||
    if is_canon_ready() { "READY" } else { "UNAVAILABLE" }                                                           // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CanonFlightCard` onto 4 safe-stop exits, Double-Rail posture & Tryte5 sentinel bytes.     | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping catches non-canonical books or chapter overflows before disk reads waste I/O.         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const zero-heap projectors walk `Closing <-- Audit <-- Body` onto rails and Tryte5 sentinel bytes.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 66 books / 1,189 chapters verified & citation in bounds; baton 0x02 released )  | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Optional citation probe omitted calmly at Tryte5 245 )                              | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Unknown book, bad chapter, or verse 0 caught with E-SEAL-0201..0203 )               | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Corrupted canon sum or caliper halt E-SEAL-0204 locks canon closed )                | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`CanonFlightCard`] onto its CPI-SI Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CanonFlightCard`] produced by [`canon_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero heap allocation; fails closed to `"TRIP:HALT"` when `macro_cpi <= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Projects `"TRIP:HALT"`.
 * - `[E-SEAL-0201..0203 | Tryte5 251/249 | -1:ROLLBACK]`: Projects `"THROW:ROLLBACK"`.
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Projects `"CLEAR:AWAIT"`.
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Projects `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_canon_rail_label(card: &CanonFlightCard) -> &'static str {                                      // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CanonStatus::Halt as i8) {                                           // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (CanonStatus::Rollback as i8) {                                                       // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (CanonStatus::Await as i8) {                                                          // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`CanonFlightCard`] onto its in-band Track 0 Tryte5 sentinel byte (`243..=255`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CanonFlightCard`] produced by [`canon_flight_card`].
 *
 * # Returns
 * In-band Tryte5 sentinel byte (`243..=255`), defaulting to `243` on halt or `255` if out of band.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and guarantees the returned byte lies inside `243..=255`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Forced when `card.macro_cpi <= 0`.
 * - `[I-SEAL-0000 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: Guard for out-of-band trunk.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_canon_tryte5(card: &CanonFlightCard) -> u8 {                                                    // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.tryte5_trunk >= 243 {                                                                             // | || [C.2] PT5_OK    ||
        card.tryte5_trunk                                                                                          // ==| || [C.2] PT5_RET   ||
    } else {                                                                                                         // | || [C.2] PT5_BAD   ||
        Tryte5Trunk::NullSentinel.as_u8()                                                                            // | || [C.2] PT5_NL    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Canon Leaf Seal & Earned Rung-5B Baton | Z=0 RECORD ]-------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CANON_MODULE_ID` matching Block 1 `@id` and `CANON_SEALED` earned joint baton (`1`).     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives sibling leaves `cube`, `store`, `study` and `mod.rs` an O(1) compile-time canon seal.         | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `scripture::canon` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Pinned to `"omnicode.track7.validator.omnicheck.scripture.canon"` and verified non-empty inside
 * [`can_commit_canon`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty identity blocks Rung-5B commit.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CANON_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.scripture.canon";                             // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for Rung-5B `canon` (`1`).
 *
 * # Value & Invariants
 * Fixed to `1` once the 66-book / 1,189-chapter atlas and closing ports verify cleanly; checked at
 * compile time by `cube`, `store`, `ledger_toml`, `ledger`, `study`, and `scripture/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing seal (`!= 1`) halts commit gates.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CANON_SEALED: u32 = 1;                                                                                   // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Rung-5B Baton Commit Gate & @closing_contract | Z=0 COMMIT ]---------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` releasing Rung-5B baton `0x02` + verified closing contract.  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents store or study leaves from committing over broken canon totals or out-of-canon citations.  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_canon` checks 20B POD pins; `commit_canon_baton` returns `Ok(0x02)`.                    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Rung-5B Baton Release Gate ([STD]) ]---------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Commit Predicate & `0x02` Baton Emitter ] - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Rung-5B baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CanonFlightCard`] evaluated by [`canon_flight_card`].
 *
 * # Returns
 * `true` when sealed, static calipers hold, `book_count == 66`, `total_chapters == 1,189`, padding
 * is zero, `dar_code == 0`, and `micro_si >= 0:AWAIT`; `false` otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero heap allocation; fails closed on any non-zero padding or DAR fault.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Returns `true` for clear cards.
 * - `[E-SEAL-0201..0204 | Tryte5 251/249/243 | -1/NULL]`: Returns `false` on fault cards.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_canon(card: &CanonFlightCard) -> bool {                                                      // | || [C.4] FN_CAN    ||
    CANON_SEALED == 1                                                                                                // | || [C.4] CAN_SLD   ||
        && canon_static_proof()                                                                                      // | || [C.4] CAN_SP    ||
        && !CANON_MODULE_ID.is_empty()                                                                               // | || [C.4] CAN_ID    ||
        && card.rev == CANON_INTERFACE_REV                                                                           // | || [C.4] CAN_REV   ||
        && card.baton_mask == CANON_BATON_BIT                                                                        // | || [C.4] CAN_BTN   ||
        && card.book_count == 66                                                                                     // | || [C.4] CAN_BK    ||
        && card.total_chapters == CANON_TOTAL_CHAPTERS                                                               // | || [C.4] CAN_CH    ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (CanonStatus::Await as i8)                                                               // | || [C.4] CAN_MS    ||
        && card.dar_code == 0                                                                                        // | || [C.4] CAN_DAR   ||
        && card.reserved0 == 0                                                                                       // | || [C.4] CAN_P0    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_canon`] and releases Rung-5B baton (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CanonFlightCard`] awaiting atomic baton commit.
 *
 * # Returns
 * `Ok(CANON_BATON_BIT)` (`0x02`) when [`can_commit_canon`] holds.
 *
 * # Errors
 * - `Err(CanonStatus::Halt)`: Returned when `macro_cpi <= 0` or `micro_si <= Halt` (`0204`).
 * - `Err(CanonStatus::Rollback)`: Returned on recoverable citation faults (`0201..0203`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and never emits `0x02` when `can_commit_canon(card)` is `false`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Commits `Ok(0x02)`.
 * - `[E-SEAL-0201..0203 | Tryte5 251/249 | -1:ROLLBACK]`: `Err(Rollback)`.
 * - `[E-SEAL-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `Err(Halt)`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_canon_baton(card: &CanonFlightCard) -> Result<u32, CanonStatus> {                                // | || [C.4] FN_CMT    ||
    if !can_commit_canon(card) {                                                                                     // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (CanonStatus::Halt as i8) {                                       // | || [C.4] CMT_H     ||
            return Err(CanonStatus::Halt);                                                                           // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(CanonStatus::Rollback);                                                                           // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(CANON_BATON_BIT)                                                                                            // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Releases Rung-5B baton `0x02` ONLY on verified >= 0:AWAIT; refuses faults with E-SEAL-0201..0204.   | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module | zero_heap=true   | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Guards every Bible reference against typos or invented books in zero-allocation time.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes the complete 66-book / 1,189-chapter static atlas, zero-heap alias     : || [C.5] INTERMED  ||
// ||   :   resolver, and `validate_canonical_citation` boundary checks for `store` and `study`.                        : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `zero_heap=true` Rung-5B (`0x02`) anti-hallucination guardrail     : || [C.5] ENGINE    ||
// ||   :   locking `ERROR_SEALED`/`CRYPTO_SEALED` and emitting verified 20B/16B PODs under Option A ALGO-02 V2.        : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 66 books & 1,189 chapters verified; `commit_canon_baton` yields `0x02`.: || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Standby `None` citation probe holds calmly at `CLEAR:AWAIT`.               : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Unknown book, out-of-range chapter, or verse 0 fails (`E-SEAL-0201..0203`).: || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken canon sum or caliper (`E-SEAL-0204`) locks canon atlas closed.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Exodus 20:1 (open:WEB) [C8.108[00---]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "God spoke all these words, saying,"                                                                        : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
