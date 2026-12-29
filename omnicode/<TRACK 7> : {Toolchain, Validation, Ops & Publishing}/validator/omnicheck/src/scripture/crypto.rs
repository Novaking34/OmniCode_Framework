// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 5A Scripture Crypto Leaf   | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/scripture/crypto.rs                                                      | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.scripture.crypto                                             | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 5A - Public FIPS 180-4 SHA-256, RFC 2104 HMAC & V2 Seal Syntax Leaf                 | || [M.2] LAYER     ||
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
// || | @role          Supply Zero-Dep SHA-256, HMAC-SHA256, Hex Codec, Constant-Time Eq & V1/V2 Seal Token Grammar     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-5A Public Crypto Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) bytes per digest; O(1) stack hex encoding, V2 token parser & 16B Proof Sheet relay          | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=32B SHA-256 | IDEAL=78/88B Seal Token | MAX=16B ProofSheet                  | || [EXT] ENVELOPE  ||
// || | @tags          domain:ledger class:rust_metadata.lib schema_tier:standard                                       | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         below: error (0x0002) | peers: cube, store, ledger, study | parent: scripture/mod.rs             | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strictly standard public FIPS 180-4 / RFC 2104 primitives: zero private ALGO-02 key secrets.  | || [M.6] INVAR 2   ||
// || |                3. Zero upward imports into `rules/`, `auditors/`, or `cli/`; re-exported identically by ledger. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Daniel 12:4                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "But thou, O Daniel, shut up the words, and seal the book, even to the time of the end: many shall run to   : || [Z:-1] KJV_TXT  ||
// ||   :    and fro, and knowledge shall be increased."                                                                : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Revelation 22:10                                                                               : || [Z:-1] WEB (+1) ||
// ||   :   "He said to me, \"Don't seal up the words of the prophecy of this book, for the time is at hand."           : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C90.215[+0+++]] (Daniel 12:4) | [C127.229[++000]] (Revelation 22:10) dual-witness coords      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Deterministic cryptographic hashes and V2 token syntax verify sealed truth honestly offline    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:0609f25d9fd83ace2df33f00:6622787feeea709ea361c9a95ccc6f338e5eb9316c06d02f      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Provides offline fingerprint hashing and seal format checks so any computer can      : || [M.8] HUMAN     ||
// ||   :     verify that Scripture witnesses and ledger chains remain intact without external dependencies.            : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Extracts standard FIPS 180-4 SHA-256, RFC 2104 HMAC-SHA256, hex codecs,        : || [M.8] INTERMED  ||
// ||   :     constant-time comparison, `SealMode`, `SealVersion`, `SealedToken` & `parse_v2_seal_parts` from ledger.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-5A (`0x01`) public crypto foundation carrying `E-SEAL-0101..0105`: || [M.8] ENGINE    ||
// ||   :     codes, 16B `CryptoProofSheet` & 20B `CryptoFlightCard` while leaving private keys strictly in cipher.rs.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Public SHA-256, HMAC & Seal Pins  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-5A Crypto Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep public FIPS 180-4 SHA-256, HMAC-SHA256 & seal syntax ontology.           | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs mapping `E-SEAL-0101..0105` DAR codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly Rung-1 `crate::error` imports (zero upward edges).         | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Seal Pins  : Rev 5, baton `0x01`, FIPS SHA-256 tables, lengths & DAR presets.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types & Proof PODs   : `SealVersion`, `SealMode`, `SealedToken`, 20B Card & 16B Proof.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Public Crypto Charter | Z=0 THRESHOLD ]-----------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Rung-5A standard SHA-256, HMAC-SHA256, hex codecs & `OMNI-SEAL-V1/V2` syntax grammar.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps public cryptography and token syntax transparent across Mode A and Mode B with zero secrets.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line rustdoc window (`<= 96` cols, zero rail pollution in `cargo doc`).       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-5A Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Zero-dependency public FIPS 180-4 SHA-256, RFC 2104 HMAC-SHA256, hex codecs, constant-time
 * equality, and structural `OMNI-SEAL-V1`/`V2` token grammar for `omnicheck::scripture`.
 *
 * ### For Everyday Builders & Non-Programmers
 * Computes standard digital fingerprints and checks seal label formatting offline on any machine
 * without needing private workstation keys or third-party crypto crates.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands as Rung `5A` (`CRYPTO_BATON_BIT = 0x01`) inside `src/scripture/`, re-exported 1:1 by
 * `scripture::ledger` and `scripture` so Mode A `cipher.rs` and Mode B builds share one clean ABI.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-SEAL-0101 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Odd-length hex payload.
 * - `[E-SEAL-0102 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Invalid hex nibble byte.
 * - `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Unrecognized ALGO-02 mode.
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed V1/V2 seal token.
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt          | NULL:HALT  ]`: Rung-5A self-audit tripwire.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Minimal Downward-Only Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly Rung-1 `crate::error` diagnostic types and `ERROR_SEALED` compile-time baton.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Places `scripture::crypto` at the absolute bottom of Rung 5 so every sibling leaf may import it.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports confined cleanly inside `O.2.1` with zero upward or external crate dependencies.      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Rung-1 Error & Sealed Interlock Imports ([MIN/REQ]) ]---------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Structured DAR Code & Tryte5 Trunk Bindings ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use crate::error::{ERROR_SEALED, OmniDiagCode, Tryte5Trunk};                                                       // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable FIPS 180-4 Tables, Seal Token Lengths & DAR Code Pins | Z=0 PINS ]---------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x01`, FIPS 180-4 SHA-256 constants, seal prefixes/lengths & `E-SEAL-0101..5`.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates hardcoded digest lengths or magic strings across cube, store, ledger, and metadata.      | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` const calipers before any Block 3 hash or parser runs.       | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Pin, Seal Syntax Constants, FIPS Tables & DAR Presets ([MIN/REQ]) ]---------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Baton Bit, Prefix/Length Pins & E-SEAL-0101..0105 ] - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface ABI revision pin for Rung-5A `scripture::crypto` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified compile-time in Block 4 `[A.1]` and stamped into [`CryptoFlightCard`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt]`: Revision mismatch fails Rung-5A commit gates closed.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CRYPTO_INTERFACE_REV: u32 = 5;                                                                           // ==| || [PIN] REV=5     ||
/**
 * Earned intra-folder baton bit assigned to Rung-5A `crypto` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0x01u32` inside Rung-5 `SCRIPTURE_FULL_MASK` (`0x00FF`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt]`: Withheld (`0`) whenever Proof Sheet checks fail.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const CRYPTO_BATON_BIT: u32 = 0x01;                                                                            // ==| || [PIN] BATON=01  ||
/**
 * Raw byte width of a FIPS 180-4 SHA-256 digest (`32`).
 *
 * # Value & Invariants
 * Fixed to `32usize` (`256 / 8` bytes); matches `[u8; 32]` returned by `sha256_bytes`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt]`: Locked compile-time against digest drift.
 */                                                                                                                  // | || [O.3] DOC_DB    ||
pub const SHA256_DIGEST_BYTES: usize = 32;                                                                           // | || [PIN] DIG=32    ||
/**
 * Lowercase hexadecimal ASCII character width of a SHA-256 digest (`64`).
 *
 * # Value & Invariants
 * Fixed to `64usize` (`2 * SHA256_DIGEST_BYTES`); returned length of `sha256_hex`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0101 | Tryte5 251/0xFB TrapParityCrc]`: Odd-length hex strings fail decode cleanly.
 */                                                                                                                  // | || [O.3] DOC_DH    ||
pub const SHA256_HEX_LEN: usize = 64;                                                                                // | || [PIN] HEX=64    ||
/**
 * Canonical public token prefix for ALGO-02 V2 dual-witness seals (with trailing colon).
 *
 * # Value & Invariants
 * Fixed to `"OMNI-SEAL-V2:"`; used by metadata scanners and V2 token parsers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc]`: Tokens lacking valid prefix are rejected.
 */                                                                                                                  // | || [O.3] DOC_PUB   ||
pub const PUBLIC_SEAL_V2_PREFIX: &str = "OMNI-SEAL-V2:";                                                             // | || [PIN] PUB_V2    ||
/**
 * Canonical legacy prefix for V1 metadata seals (`OMNI-SEAL-V1:<16hex>:<48hex>`).
 *
 * # Value & Invariants
 * Fixed to `"OMNI-SEAL-V1"`; recognized strictly for honest `-1:OUTDATED` V1 audit grading.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc]`: Malformed V1 prefix rejected cleanly.
 */                                                                                                                  // | || [O.3] DOC_PV1   ||
pub const SEAL_PREFIX_V1: &str = "OMNI-SEAL-V1";                                                                     // | || [PIN] PFX_V1    ||
/**
 * Canonical triadic prefix for V2 metadata seals (`OMNI-SEAL-V2:<O|C|X>:<24hex>:<48hex>`).
 *
 * # Value & Invariants
 * Fixed to `"OMNI-SEAL-V2"`; active generation prefix required on `+1:STANDARD` vaulted files.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc]`: Malformed V2 prefix rejected cleanly.
 */                                                                                                                  // | || [O.3] DOC_PV2   ||
pub const SEAL_PREFIX_V2: &str = "OMNI-SEAL-V2";                                                                     // | || [PIN] PFX_V2    ||
/**
 * Active default seal prefix expected on `+1:STANDARD` vaulted files.
 *
 * # Value & Invariants
 * Aliased to [`SEAL_PREFIX_V2`] (`"OMNI-SEAL-V2"`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc]`: Checked during V2 seal syntax validation.
 */                                                                                                                  // | || [O.3] DOC_PFX   ||
pub const SEAL_PREFIX: &str = SEAL_PREFIX_V2;                                                                        // | || [PIN] PFX_DEF   ||
/**
 * Expected character length of a legacy V1 `OMNI-SEAL-V1:<16hex>:<48hex>` token (`78`).
 *
 * # Value & Invariants
 * Fixed to `78usize` (`12 + 1 + 16 + 1 + 48` ASCII bytes).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc]`: V1 tokens with length != `78` fail syntax.
 */                                                                                                                  // | || [O.3] DOC_LV1   ||
pub const SEAL_TOKEN_LEN_V1: usize = 78;                                                                             // | || [PIN] LEN_V1    ||
/**
 * Expected character length of a V2 `OMNI-SEAL-V2:<O|C|X>:<24hex>:<48hex>` token (`88`).
 *
 * # Value & Invariants
 * Fixed to `88usize` (`12 + 1 + 1 + 1 + 24 + 1 + 48` ASCII bytes).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc]`: V2 tokens with length != `88` fail syntax.
 */                                                                                                                  // | || [O.3] DOC_LV2   ||
pub const SEAL_TOKEN_LEN_V2: usize = 88;                                                                             // | || [PIN] LEN_V2    ||
/**
 * Canonical length of the active `OMNI-SEAL-V2` token (`88`).
 *
 * # Value & Invariants
 * Aliased to [`SEAL_TOKEN_LEN_V2`] (`88usize`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc]`: Checked by V2 token syntax validators.
 */                                                                                                                  // | || [O.3] DOC_LEN   ||
pub const SEAL_TOKEN_LEN: usize = SEAL_TOKEN_LEN_V2;                                                                 // | || [PIN] LEN_DEF   ||
/**
 * Lifecycle maturity label for the hardened V2 triadic HMAC-96 cipher.
 *
 * # Value & Invariants
 * Fixed to `"V2-TRIADIC-HMAC96"`; non-empty 7-bit ASCII maturity identifier.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt]`: Surfaced in ALGO-02 diagnostic banners.
 */                                                                                                                  // | || [O.3] DOC_MAT   ||
pub const SEAL_MATURITY: &str = "V2-TRIADIC-HMAC96";                                                                 // | || [PIN] MATURITY  ||
pub use crate::error::{                                                                                              // | || [O.3] REX_D0    ||
    DIAG_SEAL_CRYPTO_BAD_HEX, DIAG_SEAL_CRYPTO_BAD_MODE, DIAG_SEAL_CRYPTO_BAD_TOKEN,                                 // | || [O.3] REX_D1    ||
    DIAG_SEAL_CRYPTO_HALT, DIAG_SEAL_CRYPTO_ODD_HEX,                                                                 // | || [O.3] REX_D2    ||
};                                                                                                                 // ==| || [PIN] E_0105    ||
// || | - - [ Group O.3.1.b: Standard Public FIPS 180-4 SHA-256 Round Constants & Initial State ] - - - - - - - - - -   | || [GRP] O.3.1.b   ||
/**
 * Standard FIPS 180-4 SHA-256 64-round cube-root prime constants (`K[0..64]`).
 *
 * # Value & Invariants
 * Exact first 32 bits of the fractional parts of the cube roots of the first 64 primes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt]`: Verified indirectly via NIST SHA-256 self-audit.
 */                                                                                                                  // | || [O.3] DOC_SK    ||
const SHA256_K: [u32; 64] = [                                                                                        // | || [O.3] SK_0      ||
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,                  // | || [O.3] SK_1      ||
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,                  // | || [O.3] SK_2      ||
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,                  // | || [O.3] SK_3      ||
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,                  // | || [O.3] SK_4      ||
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,                  // | || [O.3] SK_5      ||
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,                  // | || [O.3] SK_6      ||
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,                  // | || [O.3] SK_7      ||
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,                  // | || [O.3] SK_8      ||
];                                                                                                                   // | || [O.3] SK_E      ||
/**
 * Standard FIPS 180-4 SHA-256 initial 8-word hash vector (`H0[0..8]`).
 *
 * # Value & Invariants
 * Exact first 32 bits of the fractional parts of the square roots of the first 8 primes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt]`: Verified indirectly via NIST SHA-256 self-audit.
 */                                                                                                                  // | || [O.3] DOC_H0    ||
const SHA256_H0: [u32; 8] = [                                                                                        // | || [O.3] H0_0      ||
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,                  // | || [O.3] H0_1      ||
];                                                                                                                 // ==| || [O.3] H0_E      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: SealVersion, SealMode, SealedToken & C-ABI Proof PODs | Z=0 ONTOLOGY ]---------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `SealVersion`, `SealMode`, `SealedToken`, `CryptoStatus`, 20B Card & 16B ProofSheet.        | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact 8-field `SealedToken` ABI for Mode A `cipher.rs` while adding typed DAR PODs.       | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` FlightCard (`20B`) and ProofSheet (`16B`) are verified compile-time in Block 4 `A.1`.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Seal Generation Types & Zero-Padding Proof PODs ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: SealVersion, SealMode, SealedToken, CryptoStatus & 20B/16B PODs ] - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Cryptographic generation version detected on `@scripture_seal`.
 *
 * # Variants
 * - `V1Legacy`: Legacy `OMNI-SEAL-V1:<16hex>:<48hex>` seal, graded `-1:OUTDATED`.
 * - `V2Triadic`: Hardened `OMNI-SEAL-V2:<O|C|X>:<24hex>:<48hex>` triadic HMAC-96 seal.
 *
 * # Invariants
 * Every syntactically valid seal token resolves unambiguously to `V1Legacy` or `V2Triadic`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc]`: Unrecognized tokens return `None`.
 */                                                                                                                  // | || [O.4] DOC_SV    ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] SV_DRV    ||
pub enum SealVersion {                                                                                               // | || [O.4] SV_DEF    ||
    /**
     * Legacy V1 dual-witness seal (`OMNI-SEAL-V1:<16hex>:<48hex>`), graded `-1:OUTDATED`.
     */                                                                                                              // | || [O.4] SV_D1     ||
    V1Legacy,                                                                                                        // | || [O.4] SV_V1     ||
    /**
     * Hardened V2 triadic HMAC-96 seal (`OMNI-SEAL-V2:<O|C|X>:<24hex>:<48hex>`).
     */                                                                                                              // | || [O.4] SV_D2     ||
    V2Triadic,                                                                                                       // | || [O.4] SV_V2     ||
}                                                                                                                    // | || [O.4] SV_END    ||
/**
 * Minting posture determining which plane receives the deterministic 3rd combined key.
 *
 * # Variants
 * - `Open`: Split 2 open lock (`O`) resolving 3rd key onto canonical WEB (`31,102`, barring 13).
 * - `Close`: Split 1 closed lock (`C`) resolving 3rd key onto canonical KJV (`31,102`).
 * - `CrossLock`: Split 3 sentinel lock (`X`) resolving 3rd key onto barred `243..=255` WEB.
 *
 * # Invariants
 * Defaults to `SealMode::Open`; maps 1:1 to single-letter codes `O`, `C`, and `X`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc]`: Unrecognized mode tokens fail parsing.
 */                                                                                                                  // | || [O.4] DOC_SM    ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]                                                                // | || [O.4] SM_DRV    ||
pub enum SealMode {                                                                                                  // | || [O.4] SM_DEF    ||
    /**
     * Split 2 Decrypted/Open lock: 3rd key resolves onto canonical WEB (`31,102`, barring 13).
     */                                                                                                              // | || [O.4] SM_D1     ||
    #[default]                                                                                                       // | || [O.4] SM_DF     ||
    Open,                                                                                                            // | || [O.4] SM_V1     ||
    /**
     * Split 1 Encrypted/Closed lock: 3rd key resolves onto canonical KJV (`31,102`).
     */                                                                                                              // | || [O.4] SM_D2     ||
    Close,                                                                                                           // | || [O.4] SM_V2     ||
    /**
     * Split 3 Sentinel Cross-Lock: 3rd key resolves exclusively onto barred `243..=255` WEB.
     */                                                                                                              // | || [O.4] SM_D3     ||
    CrossLock,                                                                                                       // | || [O.4] SM_V3     ||
}                                                                                                                    // | || [O.4] SM_END    ||
/**
 * Complete seal output returned by ALGO-02 sealing functions (1:1 `cipher.rs` ABI).
 *
 * # Fields
 * - `token`: Authenticated ASCII seal token (`OMNI-SEAL-V2:...` or legacy `OMNI-SEAL-V1:...`).
 * - `pair_hash`: 64-hex SHA-256 pair commitment digest (`H_pair`).
 * - `kjv_coord`: Resolved KJV hypercube label (`C<high>.<low>...`).
 * - `web_coord`: Resolved WEB hypercube label (`C<high>.<low>...`).
 * - `seal_mode`: Mode string (`"open"`, `"close"`, or `"cross"`) for V2 seals.
 * - `third_ref`: Resolved 3rd combined key citation on WEB (`--open`) or KJV (`--close`).
 * - `third_coord`: Resolved 3rd combined key hypercube coordinate label.
 * - `shape_digest`: Short 16-hex structural shape commitment digest.
 *
 * # Invariants
 * Preserves exact 8-field public ABI shared across Mode A `cipher.rs` and Mode B `cipher_seam`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc]`: Emitted `token` obeys `is_valid_seal_syntax`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] ST_DRV    ||
pub struct SealedToken {                                                                                             // | || [O.4] ST_DEF    ||
    /**
     * Authenticated ASCII seal token (`OMNI-SEAL-V2:...` or legacy `OMNI-SEAL-V1:...`).
     */                                                                                                              // | || [O.4] ST_F1     ||
    pub token: String,                                                                                               // | || [O.4] ST_TK     ||
    /**
     * 64-hex SHA-256 pair commitment digest (`H_pair`).
     */                                                                                                              // | || [O.4] ST_F2     ||
    pub pair_hash: String,                                                                                           // | || [O.4] ST_PH     ||
    /**
     * Resolved KJV hypercube label (`C<high>.<low>...`).
     */                                                                                                              // | || [O.4] ST_F3     ||
    pub kjv_coord: String,                                                                                           // | || [O.4] ST_KC     ||
    /**
     * Resolved WEB hypercube label (`C<high>.<low>...`).
     */                                                                                                              // | || [O.4] ST_F4     ||
    pub web_coord: String,                                                                                           // | || [O.4] ST_WC     ||
    /**
     * Mode string (`"open"`, `"close"`, or `"cross"`) when sealed with V2 triadic posture.
     */                                                                                                              // | || [O.4] ST_F5     ||
    pub seal_mode: String,                                                                                           // | || [O.4] ST_MD     ||
    /**
     * Resolved 3rd combined key citation on WEB (`--open`) or KJV (`--close`).
     */                                                                                                              // | || [O.4] ST_F6     ||
    pub third_ref: String,                                                                                           // | || [O.4] ST_TR     ||
    /**
     * Resolved 3rd combined key hypercube coordinate label.
     */                                                                                                              // | || [O.4] ST_F7     ||
    pub third_coord: String,                                                                                         // | || [O.4] ST_TC     ||
    /**
     * Short 16-hex structural shape commitment digest.
     */                                                                                                              // | || [O.4] ST_F8     ||
    pub shape_digest: String,                                                                                        // | || [O.4] ST_SD     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Quad-state T4 outcome for Rung-5A `scripture::crypto` validation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (1)`: Valid `OMNI-SEAL-V2` token syntax and FIPS vectors verified.
 * - `Await (0)`: Valid legacy `OMNI-SEAL-V1` token or optional standby slot.
 * - `Rollback (-1)`: Malformed hex, mode, or token syntax rejected.
 * - `Halt (-2)`: Static caliper or FIPS self-audit tripwire failed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte discriminant (`size = 1`, `align = 1`).
 *
 * # Invariants
 * Ordered for monotone meet (`min`) across Proof Sheet sections (`-2 < -1 < 0 < +1`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0101..0104 | Tryte5 251/0xFB TrapParityCrc]`: Mapped to `Rollback`.
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt]`: Mapped to `Halt`.
 */                                                                                                                  // | || [O.4] DOC_CS    ||
#[repr(i8)]                                                                                                          // | || [O.4] CS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] CS_DRV    ||
pub enum CryptoStatus {                                                                                              // | || [O.4] CS_DEF    ||
    /**
     * Valid `OMNI-SEAL-V2` token syntax and FIPS vectors verified (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] CS_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Valid legacy `OMNI-SEAL-V1` token or optional standby slot (`0:AWAIT`).
     */                                                                                                              // | || [O.4] CS_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Malformed hex, mode, or token syntax rejected (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] CS_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Static caliper or FIPS self-audit tripwire failed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] CS_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] CS_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Crypto Flight Card POD emitted in Block 5 `[C.1]`.
 *
 * # Fields
 * - `rev`: Interface revision pin (`CRYPTO_INTERFACE_REV == 5`).
 * - `baton_mask`: Earned Rung-5A baton bit (`0x01`, else `0`).
 * - `token_len`: Inspected token byte length (`88` V2, `78` V1, or `0`).
 * - `dar_code`: Zero when clean, else DAR subcode (`101..=105`).
 * - `tryte5_trunk`: Track 0 aligned Tryte5 sentinel trunk byte (`243..=255`).
 * - `macro_cpi`: Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
 * - `micro_si`: Micro -SI rail verdict (`+1/0/-1/-2`).
 * - `mode_byte`: Detected V2 mode ASCII byte (`b'O'`, `b'C'`, `b'X'`, or `0`).
 * - `digest_bytes`: Raw SHA-256 digest width pin (`32`).
 * - `version_tag`: Detected seal generation (`2` V2, `1` V1, or `0` none/fault).
 * - `reserved0`, `reserved`: Explicit zero padding bytes locking `20`-byte size.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes (`4 + 4 + 2 + 2 + 8 * 1`), alignment `4`, zero padding.
 *
 * # Invariants
 * Size pinned by Block 4 `[A.1]` compile-time assert; `reserved0 == 0` and `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0101..0105 | Tryte5 243/251]`: Encoded in `dar_code` and `tryte5_trunk`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CryptoFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /**
     * Interface revision pin (`CRYPTO_INTERFACE_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /**
     * Earned Rung-5A baton bit (`CRYPTO_BATON_BIT = 0x01`, else `0`).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * Inspected token byte length (`88` V2, `78` V1, or `0` on `None`).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub token_len: u16,                                                                                              // | || [POD] TLEN      ||
    /**
     * Zero when clean, else DAR subcode (`101..=105`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub dar_code: u16,                                                                                               // | || [POD] DAR       ||
    /**
     * Track 0 aligned Tryte5 sentinel trunk byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRUNK     ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Detected V2 mode ASCII byte (`b'O'`, `b'C'`, `b'X'`, or `0`).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub mode_byte: u8,                                                                                               // | || [POD] MODE      ||
    /**
     * Raw SHA-256 digest width pin (`32`).
     */                                                                                                              // | || [O.4] FC_F9     ||
    pub digest_bytes: u8,                                                                                            // | || [POD] DIG       ||
    /**
     * Detected seal generation (`2` V2, `1` V1, or `0` none/fault).
     */                                                                                                              // | || [O.4] FC_F10    ||
    pub version_tag: u8,                                                                                             // | || [POD] VER       ||
    /**
     * Explicit zero pad byte `0` locking exact 20-byte ABI size.
     */                                                                                                              // | || [O.4] FC_F11    ||
    pub reserved0: u8,                                                                                               // | || [POD] PAD0      ||
    /**
     * Explicit zero pad byte `1` locking exact 20-byte ABI size.
     */                                                                                                              // | || [O.4] FC_F12    ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Crypto Proof Sheet POD synthesized in Block 4 `[A.5]`.
 *
 * # Fields
 * - `earned_baton`: Earned Rung-5A baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 hold).
 * - `escalation_code`: Zero when clean, else DAR subcode (`101..=105`).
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
 * - `[E-SEAL-0101..0105 | Tryte5 243/251]`: Encoded in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CryptoProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-5A baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR subcode (`101..=105`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers and `ERROR_SEALED` verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 NIST/RFC self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 live token syntax probe verdict (`+1`, `0`, `-1`, or `-2`).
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
// ||   : For Everyday Builders: Locks standard hash lengths and seal token prefixes so checks never rely on guesswork. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes FIPS 180-4 SHA-256 constants, `SealMode`, `SealVersion`, `SealedToken`,: || [O.5] INTERMED  ||
// ||   :   and `E-SEAL-0101..0105` DAR presets cleanly ahead of Block 3 hash engines and token parsers.                : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5A (`0x01`) public cryptographic leaf with zero private secrets,   : || [O.5] ENGINE    ||
// ||   :   20B `CryptoFlightCard`, and 16B `CryptoProofSheet` PODs interlocking downward strictly on `ERROR_SEALED`.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=5                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | SHA-256, HMAC, Hex & V2 Seal Grammar      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] SHA-256/HMAC | [B.2] Hex/Mode | [B.3] Seal Grammar | [B.4] WHY & Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] SHA-256 & HMAC  : `sha256_bytes`, `sha256_hex`, `hmac_sha256` & `compress_block`.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Hex, Eq & Mode  : `encode_hex`, `write_hex_lower`, `decode_hex`, `constant_time`.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Seal Grammar    : `detect_seal_version`, V1/V2 syntax, `parse_v2_seal_parts`.      | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate: Pure public Y-Space crypto free of private ALGO-02 key secrets.  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Standard FIPS 180-4 SHA-256 & RFC 2104 HMAC-SHA256 | Z=0 HASH CORE ]--------------------------+ || [B.1] HASH_CORE ||
// || | DOC: WHAT - Computes raw 32B SHA-256, 64-hex SHA-256 & RFC 2104 HMAC-SHA256 with zero external crates.          | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Grounds every ledger chain hash, witness pair hash & file digest in deterministic standard math.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-allocated 64B compression state with explicit bit-length padding and RFC 2104 ipad/opad XOR.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: FIPS 180-4 Compression & RFC 2104 MAC Engines ([MIN/REQ]) ]---------------------------------------- | || [B.1.1] SHA_FNS ||
// || | - - [ Group B.1.1.a: `sha256_bytes`, `sha256_hex`, `hmac_sha256` & `compress_block` ] - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Computes the raw 32-byte FIPS 180-4 SHA-256 digest of `input`.
 *
 * # Arguments
 * - `input`: Arbitrary byte slice to hash in deterministic 64-byte message blocks.
 *
 * # Returns
 * - `[u8; 32]` big-endian SHA-256 digest matching FIPS 180-4 test vectors.
 *
 * # Panics & Invariants
 * - Never panics; uses stack-only state with wrapping 64-bit bit-length padding and zero heap.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit halts if NIST vector drifts.
 */                                                                                                                  // | || [B.1] DOC_SHB   ||
#[must_use]                                                                                                          // | || [B.1] MU_SHB    ||
pub fn sha256_bytes(input: &[u8]) -> [u8; 32] {                                                                      // | || [B.1] FN_SHB    ||
    let mut state = SHA256_H0;                                                                                       // | || [B.1] SHB_ST    ||
    let bit_len = (input.len() as u64).wrapping_mul(8);                                                              // | || [B.1] SHB_BL    ||
    let full_blocks = input.len() / 64;                                                                              // | || [B.1] SHB_FB    ||
    for blk_idx in 0..full_blocks {                                                                                  // | || [B.1] SHB_LP    ||
        let off = blk_idx * 64;                                                                                      // | || [B.1] SHB_OF    ||
        compress_block(&mut state, &input[off..off + 64]);                                                           // | || [B.1] SHB_CP    ||
    }                                                                                                                // | || [B.1] SHB_LE    ||
    let rem = &input[full_blocks * 64..];                                                                            // | || [B.1] SHB_RM    ||
    let mut tail = [0u8; 128];                                                                                       // | || [B.1] SHB_TL    ||
    tail[..rem.len()].copy_from_slice(rem);                                                                          // | || [B.1] SHB_TC    ||
    tail[rem.len()] = 0x80;                                                                                          // | || [B.1] SHB_80    ||
    let total_tail_blocks = if rem.len() < 56 { 1 } else { 2 };                                                      // | || [B.1] SHB_TB    ||
    let len_off = total_tail_blocks * 64 - 8;                                                                        // | || [B.1] SHB_LO    ||
    tail[len_off..len_off + 8].copy_from_slice(&bit_len.to_be_bytes());                                              // | || [B.1] SHB_LP8   ||
    compress_block(&mut state, &tail[..64]);                                                                         // | || [B.1] SHB_C1    ||
    if total_tail_blocks == 2 {                                                                                      // | || [B.1] SHB_I2    ||
        compress_block(&mut state, &tail[64..128]);                                                                  // | || [B.1] SHB_C2    ||
    }                                                                                                                // | || [B.1] SHB_I2E   ||
    let mut out = [0u8; 32];                                                                                         // | || [B.1] SHB_OT    ||
    for (i, word) in state.iter().enumerate() {                                                                      // | || [B.1] SHB_OL    ||
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());                                                  // | || [B.1] SHB_OW    ||
    }                                                                                                                // | || [B.1] SHB_OLE   ||
    out                                                                                                            // ==| || [B.1] SHB_RET   ||
}                                                                                                                    // | || [B.1] FN_SHBE   ||
/**
 * Computes the lowercase 64-character hexadecimal SHA-256 digest of `input`.
 *
 * # Arguments
 * - `input`: Arbitrary byte slice to digest and hex-encode.
 *
 * # Returns
 * - Owned `String` of exactly `SHA256_HEX_LEN` (`64`) lowercase ASCII hex characters.
 *
 * # Panics & Invariants
 * - Never panics; delegates strictly to `sha256_bytes` and `encode_hex`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit pins NIST `"abc"` digest.
 */                                                                                                                  // | || [B.1] DOC_SHX   ||
#[must_use]                                                                                                          // | || [B.1] MU_SHX    ||
pub fn sha256_hex(input: &[u8]) -> String {                                                                          // | || [B.1] FN_SHX    ||
    encode_hex(&sha256_bytes(input))                                                                               // ==| || [B.1] SHX_RET   ||
}                                                                                                                    // | || [B.1] FN_SHXE   ||
/**
 * Computes zero-dependency RFC 2104 HMAC-SHA256 authentication digest.
 *
 * # Arguments
 * - `key`: Secret or public MAC key bytes (hashed first when longer than 64 bytes).
 * - `msg`: Message byte slice authenticated under `key`.
 *
 * # Returns
 * - `[u8; 32]` RFC 2104 HMAC-SHA256 tag over `ipad`/`opad` padded key blocks.
 *
 * # Panics & Invariants
 * - Never panics; zero external crates and exact RFC 4231 test-vector compliance.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit checks RFC 4231 Case 1/2.
 */                                                                                                                  // | || [B.1] DOC_HM    ||
#[must_use]                                                                                                          // | || [B.1] MU_HM     ||
pub fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {                                                             // | || [B.1] FN_HM     ||
    let mut key_block = [0u8; 64];                                                                                   // | || [B.1] HM_KB     ||
    if key.len() > 64 {                                                                                              // | || [B.1] HM_GT     ||
        let hashed = sha256_bytes(key);                                                                              // | || [B.1] HM_HS     ||
        key_block[..32].copy_from_slice(&hashed);                                                                    // | || [B.1] HM_HC     ||
    } else {                                                                                                         // | || [B.1] HM_EL     ||
        key_block[..key.len()].copy_from_slice(key);                                                                 // | || [B.1] HM_KC     ||
    }                                                                                                                // | || [B.1] HM_GTE    ||
    let mut ipad = [0x36u8; 64];                                                                                     // | || [B.1] HM_IP     ||
    let mut opad = [0x5cu8; 64];                                                                                     // | || [B.1] HM_OP     ||
    for i in 0..64 {                                                                                                 // | || [B.1] HM_XL     ||
        ipad[i] ^= key_block[i];                                                                                     // | || [B.1] HM_XI     ||
        opad[i] ^= key_block[i];                                                                                     // | || [B.1] HM_XO     ||
    }                                                                                                                // | || [B.1] HM_XLE    ||
    let mut inner = Vec::with_capacity(64 + msg.len());                                                              // | || [B.1] HM_IN     ||
    inner.extend_from_slice(&ipad);                                                                                  // | || [B.1] HM_II     ||
    inner.extend_from_slice(msg);                                                                                    // | || [B.1] HM_IM     ||
    let inner_digest = sha256_bytes(&inner);                                                                         // | || [B.1] HM_ID     ||
    let mut outer = [0u8; 96];                                                                                       // | || [B.1] HM_OU     ||
    outer[..64].copy_from_slice(&opad);                                                                              // | || [B.1] HM_OO     ||
    outer[64..96].copy_from_slice(&inner_digest);                                                                    // | || [B.1] HM_OD     ||
    sha256_bytes(&outer)                                                                                           // ==| || [B.1] HM_RET    ||
}                                                                                                                    // | || [B.1] FN_HME    ||
/**
 * Executes one 64-byte FIPS 180-4 SHA-256 message-schedule compression round over `state`.
 *
 * # Arguments
 * - `state`: Mutable 8-word (`[u32; 8]`) running SHA-256 hash register block.
 * - `block`: Exact 64-byte slice supplying the 16 initial big-endian message words.
 *
 * # Returns
 * - `()` after folding all 64 compression rounds into `state` with wrapping additions.
 *
 * # Panics & Invariants
 * - Caller must pass `block.len() >= 64`; guaranteed by `sha256_bytes` full/tail chunking.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Verified via Block 4 NIST vectors.
 */                                                                                                                  // | || [B.1] DOC_CB    ||
fn compress_block(state: &mut [u32; 8], block: &[u8]) {                                                              // | || [B.1] FN_CB     ||
    let mut w = [0u32; 64];                                                                                          // | || [B.1] CB_W      ||
    for (i, word) in w.iter_mut().take(16).enumerate() {                                                             // | || [B.1] CB_L1     ||
        let j = i * 4;                                                                                               // | || [B.1] CB_J      ||
        *word = u32::from_be_bytes([block[j], block[j + 1], block[j + 2], block[j + 3]]);                            // | || [B.1] CB_LD     ||
    }                                                                                                                // | || [B.1] CB_L1E    ||
    for i in 16..64 {                                                                                                // | || [B.1] CB_L2     ||
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);                          // | || [B.1] CB_S0     ||
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);                           // | || [B.1] CB_S1     ||
        w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);                                   // | || [B.1] CB_EX     ||
    }                                                                                                                // | || [B.1] CB_L2E    ||
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;                                           // | || [B.1] CB_UNP    ||
    for i in 0..64 {                                                                                                 // | || [B.1] CB_L3     ||
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);                                        // | || [B.1] CB_R1     ||
        let ch = (e & f) ^ ((!e) & g);                                                                               // | || [B.1] CB_CH     ||
        let t1 = h                                                                                                   // | || [B.1] CB_T1A    ||
            .wrapping_add(s1)                                                                                        // | || [B.1] CB_T1B    ||
            .wrapping_add(ch)                                                                                        // | || [B.1] CB_T1C    ||
            .wrapping_add(SHA256_K[i])                                                                               // | || [B.1] CB_T1D    ||
            .wrapping_add(w[i]);                                                                                     // | || [B.1] CB_T1E    ||
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);                                        // | || [B.1] CB_R0     ||
        let maj = (a & b) ^ (a & c) ^ (b & c);                                                                       // | || [B.1] CB_MJ     ||
        let t2 = s0.wrapping_add(maj);                                                                               // | || [B.1] CB_T2     ||
        h = g;                                                                                                       // | || [B.1] CB_H      ||
        g = f;                                                                                                       // | || [B.1] CB_G      ||
        f = e;                                                                                                       // | || [B.1] CB_F      ||
        e = d.wrapping_add(t1);                                                                                      // | || [B.1] CB_E      ||
        d = c;                                                                                                       // | || [B.1] CB_D      ||
        c = b;                                                                                                       // | || [B.1] CB_C      ||
        b = a;                                                                                                       // | || [B.1] CB_B      ||
        a = t1.wrapping_add(t2);                                                                                     // | || [B.1] CB_A      ||
    }                                                                                                                // | || [B.1] CB_L3E    ||
    state[0] = state[0].wrapping_add(a);                                                                             // | || [B.1] CB_O0     ||
    state[1] = state[1].wrapping_add(b);                                                                             // | || [B.1] CB_O1     ||
    state[2] = state[2].wrapping_add(c);                                                                             // | || [B.1] CB_O2     ||
    state[3] = state[3].wrapping_add(d);                                                                             // | || [B.1] CB_O3     ||
    state[4] = state[4].wrapping_add(e);                                                                             // | || [B.1] CB_O4     ||
    state[5] = state[5].wrapping_add(f);                                                                             // | || [B.1] CB_O5     ||
    state[6] = state[6].wrapping_add(g);                                                                             // | || [B.1] CB_O6     ||
    state[7] = state[7].wrapping_add(h);                                                                             // | || [B.1] CB_O7     ||
}                                                                                                                    // | || [B.1] FN_CBE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Hex Codec, Constant-Time Equality & SealMode Accessors | Z=0 CODEC ]------------------------+ || [B.2] CODEC     ||
// || | DOC: WHAT - Encodes/decodes lowercase hex, checks constant-time slice eq & implements `SealMode` parsers.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents timing leaks on MAC checks and removes duplicate nibble parsing across ledger/cipher.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Adds zero-heap `write_hex_lower` alongside `encode_hex`, `decode_hex` & `constant_time_eq`.         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack/Heap Hex Codecs, Timing-Safe Eq & SealMode Methods ([MIN/REQ]) ]----------------------------- | || [B.2.1] HEX_FNS ||
// || | - - [ Group B.2.1.a: `write_hex_lower`, `encode_hex`, `decode_hex`, `constant_time_eq` & `SealMode` ] - - - -   | || [GRP] B.2.1.a   ||
/**
 * Writes lowercase hex ASCII for `bytes` into caller buffer `out` with zero heap allocation.
 *
 * # Arguments
 * - `bytes`: Source byte slice to encode as lowercase ASCII hex pairs.
 * - `out`: Caller-owned destination buffer requiring at least `bytes.len() * 2` bytes.
 *
 * # Returns
 * - `Some(bytes.len() * 2)` on success, or `None` if `out` is too small or length overflows.
 *
 * # Panics & Invariants
 * - Never panics; performs checked multiplication and explicit capacity guard before writing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0102 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Round-trips with `decode_hex`.
 */                                                                                                                  // | || [B.2] DOC_WHL   ||
#[must_use]                                                                                                          // | || [B.2] MU_WHL    ||
pub fn write_hex_lower(bytes: &[u8], out: &mut [u8]) -> Option<usize> {                                              // | || [B.2] FN_WHL    ||
    const LUT: &[u8; 16] = b"0123456789abcdef";                                                                      // | || [B.2] WHL_LUT   ||
    let need = bytes.len().checked_mul(2)?;                                                                          // | || [B.2] WHL_ND    ||
    if out.len() < need {                                                                                            // | || [B.2] WHL_CHK   ||
        return None;                                                                                                 // | || [B.2] WHL_NO    ||
    }                                                                                                                // | || [B.2] WHL_CE    ||
    for (i, &b) in bytes.iter().enumerate() {                                                                        // | || [B.2] WHL_LP    ||
        out[i * 2] = LUT[(b >> 4) as usize];                                                                         // | || [B.2] WHL_HI    ||
        out[i * 2 + 1] = LUT[(b & 0x0f) as usize];                                                                   // | || [B.2] WHL_LO    ||
    }                                                                                                                // | || [B.2] WHL_LE    ||
    Some(need)                                                                                                     // ==| || [B.2] WHL_RET   ||
}                                                                                                                    // | || [B.2] FN_WHLE   ||
/**
 * Encodes `bytes` as a lowercase hexadecimal ASCII `String`.
 *
 * # Arguments
 * - `bytes`: Source byte slice to format as lowercase ASCII hex.
 *
 * # Returns
 * - `String` of length `bytes.len() * 2` containing only `0..=9` and `a..=f`.
 *
 * # Panics & Invariants
 * - Never panics for practical slice lengths; allocates exact `bytes.len() * 2` capacity.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0102 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Inverse of `decode_hex`.
 */                                                                                                                  // | || [B.2] DOC_EH    ||
#[must_use]                                                                                                          // | || [B.2] MU_EH     ||
pub fn encode_hex(bytes: &[u8]) -> String {                                                                          // | || [B.2] FN_EH     ||
    const LUT: &[u8; 16] = b"0123456789abcdef";                                                                      // | || [B.2] EH_LUT    ||
    let mut out = String::with_capacity(bytes.len() * 2);                                                            // | || [B.2] EH_OUT    ||
    for &b in bytes {                                                                                                // | || [B.2] EH_LP     ||
        out.push(LUT[(b >> 4) as usize] as char);                                                                    // | || [B.2] EH_HI     ||
        out.push(LUT[(b & 0x0f) as usize] as char);                                                                  // | || [B.2] EH_LO     ||
    }                                                                                                                // | || [B.2] EH_LE     ||
    out                                                                                                            // ==| || [B.2] EH_RET    ||
}                                                                                                                    // | || [B.2] FN_EHE    ||
/**
 * Decodes an even-length ASCII hex string into a byte vector.
 *
 * # Arguments
 * - `hex`: Even-length ASCII hexadecimal slice (`0..9`, `a..f`, `A..F`).
 *
 * # Returns
 * - `Ok(Vec<u8>)` with `hex.len() / 2` decoded bytes, or `Err(String)` on syntax errors.
 *
 * # Errors
 * - Odd character count (`[E-SEAL-0101 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`).
 * - Non-hex ASCII byte (`[E-SEAL-0102 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`).
 *
 * # Panics & Invariants
 * - Never panics; checks parity before pairing bytes via `as_chunks::<2>()`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0101 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Odd hex payload length.
 * - `[E-SEAL-0102 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Invalid hex character.
 */                                                                                                                  // | || [B.2] DOC_DH    ||
pub fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {                                                            // | || [B.2] FN_DH     ||
    let bytes = hex.as_bytes();                                                                                      // | || [B.2] DH_B      ||
    if !bytes.len().is_multiple_of(2) {                                                                              // | || [B.2] DH_ODD    ||
        return Err("Hex payload has odd character count".to_string());                                               // | || [B.2] DH_OERR   ||
    }                                                                                                                // | || [B.2] DH_OE     ||
    let mut out = Vec::with_capacity(bytes.len() / 2);                                                               // | || [B.2] DH_OUT    ||
    for &pair in bytes.as_chunks::<2>().0 {                                                                          // | || [B.2] DH_LP     ||
        let hi = hex_nibble(pair[0])?;                                                                               // | || [B.2] DH_HI     ||
        let lo = hex_nibble(pair[1])?;                                                                               // | || [B.2] DH_LO     ||
        out.push((hi << 4) | lo);                                                                                    // | || [B.2] DH_PSH    ||
    }                                                                                                                // | || [B.2] DH_LE     ||
    Ok(out)                                                                                                        // ==| || [B.2] DH_RET    ||
}                                                                                                                    // | || [B.2] FN_DHE    ||
/**
 * Decodes one ASCII hex digit byte (`0..9`, `a..f`, `A..F`) into a 4-bit nibble (`0..=15`).
 *
 * # Arguments
 * - `b`: Raw ASCII byte expected to represent a single hexadecimal digit.
 *
 * # Returns
 * - `Ok(u8)` nibble in `0..=15`, or `Err(String)` naming the offending hex byte value.
 *
 * # Errors
 * - Non-hex byte (`[E-SEAL-0102 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`).
 *
 * # Panics & Invariants
 * - Never panics; pure branchless ASCII range decode.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0102 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Non-hex byte rejected.
 */                                                                                                                  // | || [B.2] DOC_HN    ||
fn hex_nibble(b: u8) -> Result<u8, String> {                                                                         // | || [B.2] FN_HN     ||
    match b {                                                                                                        // | || [B.2] HN_M      ||
        b'0'..=b'9' => Ok(b - b'0'),                                                                                 // | || [B.2] HN_09     ||
        b'a'..=b'f' => Ok(b - b'a' + 10),                                                                            // | || [B.2] HN_AF     ||
        b'A'..=b'F' => Ok(b - b'A' + 10),                                                                            // | || [B.2] HN_UAF    ||
        _ => Err(format!("Invalid hex character 0x{b:02X}")),                                                        // | || [B.2] HN_ERR    ||
    }                                                                                                                // | || [B.2] HN_ME     ||
}                                                                                                                    // | || [B.2] FN_HNE    ||
/**
 * Constant-time equal-length slice equality check preventing MAC timing leakage.
 *
 * # Arguments
 * - `a`: First byte slice to compare.
 * - `b`: Second byte slice to compare.
 *
 * # Returns
 * - `true` iff `a.len() == b.len()` and every byte XOR accumulates to `0`.
 *
 * # Panics & Invariants
 * - Never panics; accumulates XOR differences across all bytes without early return.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Verified by Block 4 self-audit.
 */                                                                                                                  // | || [B.2] DOC_CT    ||
#[must_use]                                                                                                          // | || [B.2] MU_CT     ||
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {                                                                // | || [B.2] FN_CT     ||
    if a.len() != b.len() {                                                                                          // | || [B.2] CT_LEN    ||
        return false;                                                                                                // | || [B.2] CT_NO     ||
    }                                                                                                                // | || [B.2] CT_LE     ||
    let mut diff = 0u8;                                                                                              // | || [B.2] CT_DF     ||
    for (&x, &y) in a.iter().zip(b.iter()) {                                                                         // | || [B.2] CT_LP     ||
        diff |= x ^ y;                                                                                               // | || [B.2] CT_XR     ||
    }                                                                                                                // | || [B.2] CT_LPE    ||
    diff == 0                                                                                                      // ==| || [B.2] CT_RET    ||
}                                                                                                                    // | || [B.2] FN_CTE    ||
impl SealMode {                                                                                                      // | || [B.2] IMPL_SM   ||
    /**
     * Returns canonical lowercase mode label (`"open"`, `"close"`, or `"cross"`).
     *
     * # Arguments
     * - `self`: `SealMode` variant to serialize.
     *
     * # Returns
     * - Static lowercase ASCII label accepted by `SealMode::parse`.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn` exhaustive match.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Round-trips with `parse`.
     */                                                                                                              // | || [B.2] DOC_AS    ||
    #[must_use]                                                                                                      // | || [B.2] MU_AS     ||
    pub const fn as_str(self) -> &'static str {                                                                      // | || [B.2] FN_AS     ||
        match self {                                                                                                 // | || [B.2] AS_M      ||
            Self::Open => "open",                                                                                    // | || [B.2] AS_O      ||
            Self::Close => "close",                                                                                  // | || [B.2] AS_C      ||
            Self::CrossLock => "cross",                                                                              // | || [B.2] AS_X      ||
        }                                                                                                            // | || [B.2] AS_ME     ||
    }                                                                                                                // | || [B.2] FN_ASE    ||
    /**
     * Returns target Bible plane (`"WEB"` for Open/CrossLock, `"KJV"` for Close).
     *
     * # Arguments
     * - `self`: `SealMode` variant selecting the 3rd combined key witness plane.
     *
     * # Returns
     * - `"WEB"` or `"KJV"` static ASCII plane tag matching Track 3 store selectors.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn` exhaustive match.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Governs mode plane.
     */                                                                                                              // | || [B.2] DOC_PL    ||
    #[must_use]                                                                                                      // | || [B.2] MU_PL     ||
    pub const fn plane(self) -> &'static str {                                                                       // | || [B.2] FN_PL     ||
        match self {                                                                                                 // | || [B.2] PL_M      ||
            Self::Open | Self::CrossLock => "WEB",                                                                   // | || [B.2] PL_W      ||
            Self::Close => "KJV",                                                                                    // | || [B.2] PL_K      ||
        }                                                                                                            // | || [B.2] PL_ME     ||
    }                                                                                                                // | || [B.2] FN_PLE    ||
    /**
     * Returns fixed 1-byte token mode discriminant (`'O'`, `'C'`, or `'X'`).
     *
     * # Arguments
     * - `self`: `SealMode` variant to encode inside `OMNI-SEAL-V2:<M>:...`.
     *
     * # Returns
     * - `'O'`, `'C'`, or `'X'` ASCII character embedded in V2 seal tokens.
     *
     * # Panics & Invariants
     * - Never panics; matches `parse_v2_seal_parts` mode decoding 1:1.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Matches V2 token grammar.
     */                                                                                                              // | || [B.2] DOC_TC    ||
    #[must_use]                                                                                                      // | || [B.2] MU_TC     ||
    pub const fn token_char(self) -> char {                                                                          // | || [B.2] FN_TC     ||
        match self {                                                                                                 // | || [B.2] TC_M      ||
            Self::Open => 'O',                                                                                       // | || [B.2] TC_O      ||
            Self::Close => 'C',                                                                                      // | || [B.2] TC_C      ||
            Self::CrossLock => 'X',                                                                                  // | || [B.2] TC_X      ||
        }                                                                                                            // | || [B.2] TC_ME     ||
    }                                                                                                                // | || [B.2] FN_TCE    ||
    /**
     * Parses `"open"`, `"close"`, or `"cross"` (and short aliases) case-insensitively.
     *
     * # Arguments
     * - `s`: Mode token string (`open`/`o`, `close`/`closed`/`c`, `cross`/`cross-lock`/`x`).
     *
     * # Returns
     * - `Ok(SealMode)` on valid mode token, or `Err(String)` naming the invalid input.
     *
     * # Errors
     * - Unrecognized mode label (`[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`).
     *
     * # Panics & Invariants
     * - Never panics; trims outer whitespace and ASCII-lowercases before matching.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Invalid seal mode token.
     */                                                                                                              // | || [B.2] DOC_PR    ||
    pub fn parse(s: &str) -> Result<Self, String> {                                                                  // | || [B.2] FN_PR     ||
        match s.trim().to_ascii_lowercase().as_str() {                                                               // | || [B.2] PR_M      ||
            "open" | "o" => Ok(Self::Open),                                                                          // | || [B.2] PR_O      ||
            "close" | "closed" | "c" => Ok(Self::Close),                                                             // | || [B.2] PR_C      ||
            "cross" | "cross-lock" | "cross_lock" | "x" => Ok(Self::CrossLock),                                      // | || [B.2] PR_X      ||
            other => Err(format!(                                                                                    // | || [B.2] PR_E0     ||
                "Invalid ALGO-02 seal mode '{other}' (expected 'open', 'close', or 'cross')"                         // | || [B.2] PR_E1     ||
            )),                                                                                                      // | || [B.2] PR_E2     ||
        }                                                                                                            // | || [B.2] PR_ME     ||
    }                                                                                                                // | || [B.2] FN_PRE    ||
}                                                                                                                    // | || [B.2] IMPL_SME  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} OMNI-SEAL-V1/V2 Structural Grammar & Quad-State Evaluator | Z=0 SEAL GRAMMAR ]----------------+ || [B.3] GRAMMAR   ||
// || | DOC: WHAT - Detects V1/V2 seal versions, parses V2 parts (`parse_v2_seal_parts`) & evaluates `CryptoStatus`.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets Mode B public tools validate exact V1/V2 token grammar without private key material.           | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap slice parsing returning `OmniDiagCode` (`E-SEAL-0103`/`0104`) on malformed seal tokens.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Token Version Detection, Strict Syntax Checks & Status Evaluator ([STD]) ]------------------------- | || [B.3.1] TOK_FNS ||
// || | - - [ Group B.3.1.a: `detect_seal_version`, V1/V2 Validators, `parse_v2_seal_parts` & Evaluator ] - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Detects whether `token` carries a V1 legacy or V2 triadic seal prefix.
 *
 * # Arguments
 * - `token`: Candidate seal token string (outer whitespace is trimmed).
 *
 * # Returns
 * - `Some(SealVersion::V2Triadic)`, `Some(SealVersion::V1Legacy)`, or `None` if unrecognized.
 *
 * # Panics & Invariants
 * - Never panics; inspects prefix only without validating hex payload length or digits.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `None` signals bad token.
 */                                                                                                                  // | || [B.3] DOC_DV    ||
#[must_use]                                                                                                          // | || [B.3] MU_DV     ||
pub fn detect_seal_version(token: &str) -> Option<SealVersion> {                                                     // | || [B.3] FN_DV     ||
    let t = token.trim();                                                                                            // | || [B.3] DV_TR     ||
    if t.starts_with(PUBLIC_SEAL_V2_PREFIX) {                                                                        // | || [B.3] DV_V2     ||
        Some(SealVersion::V2Triadic)                                                                                 // | || [B.3] DV_R2     ||
    } else if t.starts_with("OMNI-SEAL-V1:") {                                                                       // | || [B.3] DV_V1     ||
        Some(SealVersion::V1Legacy)                                                                                  // | || [B.3] DV_R1     ||
    } else {                                                                                                         // | || [B.3] DV_EL     ||
        None                                                                                                         // | || [B.3] DV_RN     ||
    }                                                                                                                // | || [B.3] DV_END    ||
}                                                                                                                    // | || [B.3] FN_DVE    ||
/**
 * Checks exact legacy V1 token shape `OMNI-SEAL-V1:<16hex>:<48hex>` (`78` chars).
 *
 * # Arguments
 * - `token`: Candidate V1 seal token string (outer whitespace is trimmed).
 *
 * # Returns
 * - `true` iff `token` has exact length `78`, prefix `OMNI-SEAL-V1`, and valid hex fields.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation over `str::split(':')`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `false` on malformed V1.
 */                                                                                                                  // | || [B.3] DOC_V1    ||
#[must_use]                                                                                                          // | || [B.3] MU_V1     ||
pub fn is_valid_seal_v1_syntax(token: &str) -> bool {                                                                // | || [B.3] FN_V1     ||
    let t = token.trim();                                                                                            // | || [B.3] V1_TR     ||
    if t.len() != SEAL_TOKEN_LEN_V1 {                                                                                // | || [B.3] V1_LN     ||
        return false;                                                                                                // | || [B.3] V1_NO     ||
    }                                                                                                                // | || [B.3] V1_LE     ||
    let mut parts = t.split(':');                                                                                    // | || [B.3] V1_SP     ||
    let (Some(p0), Some(p1), Some(p2), None) =                                                                       // | || [B.3] V1_P0     ||
        (parts.next(), parts.next(), parts.next(), parts.next())                                                     // | || [B.3] V1_P1     ||
    else {                                                                                                           // | || [B.3] V1_EL     ||
        return false;                                                                                                // | || [B.3] V1_RN     ||
    };                                                                                                               // | || [B.3] V1_PE     ||
    p0 == SEAL_PREFIX_V1                                                                                             // | || [B.3] V1_C0     ||
        && p1.len() == 16                                                                                            // | || [B.3] V1_C1     ||
        && p2.len() == 48                                                                                            // | || [B.3] V1_C2     ||
        && p1.bytes().all(|b| b.is_ascii_hexdigit())                                                                 // | || [B.3] V1_C3     ||
        && p2.bytes().all(|b| b.is_ascii_hexdigit())                                                               // ==| || [B.3] V1_C4     ||
}                                                                                                                    // | || [B.3] FN_V1E    ||
/**
 * Parses a V2 token `OMNI-SEAL-V2:<O|C|X>:<24hex>:<48hex>` into `(mode, mac_hex, cap_hex)`.
 *
 * # Arguments
 * - `token`: Candidate hardened V2 seal token string (outer whitespace is trimmed).
 *
 * # Returns
 * - `Ok((SealMode, &str, &str))` borrowing the 24-hex MAC and 48-hex capsule slices.
 *
 * # Errors
 * - `DIAG_SEAL_CRYPTO_BAD_MODE` (`[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc]`): bad mode.
 * - `DIAG_SEAL_CRYPTO_BAD_TOKEN` (`[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc]`): bad shape.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation and exact `SEAL_TOKEN_LEN_V2` (`88`) length guard.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Mode is not `O`/`C`/`X`.
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Bad prefix/length/hex.
 */                                                                                                                  // | || [B.3] DOC_P2    ||
pub fn parse_v2_seal_parts(token: &str) -> Result<(SealMode, &str, &str), OmniDiagCode> {                            // | || [B.3] FN_P2     ||
    let t = token.trim();                                                                                            // | || [B.3] P2_TR     ||
    if t.len() != SEAL_TOKEN_LEN_V2 {                                                                                // | || [B.3] P2_LN     ||
        return Err(DIAG_SEAL_CRYPTO_BAD_TOKEN);                                                                      // | || [B.3] P2_LE     ||
    }                                                                                                                // | || [B.3] P2_LNE    ||
    let mut parts = t.split(':');                                                                                    // | || [B.3] P2_SP     ||
    let (Some(p0), Some(p1), Some(p2), Some(p3), None) =                                                             // | || [B.3] P2_P0     ||
        (parts.next(), parts.next(), parts.next(), parts.next(), parts.next())                                       // | || [B.3] P2_P1     ||
    else {                                                                                                           // | || [B.3] P2_EL     ||
        return Err(DIAG_SEAL_CRYPTO_BAD_TOKEN);                                                                      // | || [B.3] P2_PE     ||
    };                                                                                                               // | || [B.3] P2_PEND   ||
    if p0 != SEAL_PREFIX_V2 {                                                                                        // | || [B.3] P2_PFX    ||
        return Err(DIAG_SEAL_CRYPTO_BAD_TOKEN);                                                                      // | || [B.3] P2_PFE    ||
    }                                                                                                                // | || [B.3] P2_PFEE   ||
    let mode = match p1 {                                                                                            // | || [B.3] P2_MD     ||
        "O" => SealMode::Open,                                                                                       // | || [B.3] P2_O      ||
        "C" => SealMode::Close,                                                                                      // | || [B.3] P2_C      ||
        "X" => SealMode::CrossLock,                                                                                  // | || [B.3] P2_X      ||
        _ => return Err(DIAG_SEAL_CRYPTO_BAD_MODE),                                                                  // | || [B.3] P2_ME     ||
    };                                                                                                               // | || [B.3] P2_MDE    ||
    if p2.len() != 24                                                                                                // | || [B.3] P2_H0     ||
        || p3.len() != 48                                                                                            // | || [B.3] P2_H1     ||
        || !p2.bytes().all(|b| b.is_ascii_hexdigit())                                                                // | || [B.3] P2_H2     ||
        || !p3.bytes().all(|b| b.is_ascii_hexdigit())                                                                // | || [B.3] P2_H3     ||
    {                                                                                                                // | || [B.3] P2_HB     ||
        return Err(DIAG_SEAL_CRYPTO_BAD_TOKEN);                                                                      // | || [B.3] P2_HE     ||
    }                                                                                                                // | || [B.3] P2_HEND   ||
    Ok((mode, p2, p3))                                                                                             // ==| || [B.3] P2_RET    ||
}                                                                                                                    // | || [B.3] FN_P2E    ||
/**
 * Checks exact hardened V2 token shape `OMNI-SEAL-V2:<O|C|X>:<24hex>:<48hex>` (`88` chars).
 *
 * # Arguments
 * - `token`: Candidate V2 seal token string.
 *
 * # Returns
 * - `true` iff `parse_v2_seal_parts(token)` returns `Ok(_)`.
 *
 * # Panics & Invariants
 * - Never panics; zero-heap wrapper around `parse_v2_seal_parts`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Bad V2 mode returns `false`.
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Bad V2 shape returns `false`.
 */                                                                                                                  // | || [B.3] DOC_V2    ||
#[must_use]                                                                                                          // | || [B.3] MU_V2     ||
pub fn is_valid_seal_v2_syntax(token: &str) -> bool {                                                                // | || [B.3] FN_V2     ||
    parse_v2_seal_parts(token).is_ok()                                                                             // ==| || [B.3] V2_RET    ||
}                                                                                                                    // | || [B.3] FN_V2E    ||
/**
 * Alias for `is_valid_seal_v2_syntax` matching legacy external callers.
 *
 * # Arguments
 * - `token`: Candidate V2 seal token string.
 *
 * # Returns
 * - `true` iff `token` satisfies strict `OMNI-SEAL-V2` grammar (`88` ASCII chars).
 *
 * # Panics & Invariants
 * - Never panics; delegates directly to `is_valid_seal_v2_syntax`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed token is `false`.
 */                                                                                                                  // | || [B.3] DOC_V2A   ||
#[must_use]                                                                                                          // | || [B.3] MU_V2A    ||
pub fn is_valid_v2_seal_syntax(token: &str) -> bool {                                                                // | || [B.3] FN_V2A    ||
    is_valid_seal_v2_syntax(token)                                                                                 // ==| || [B.3] V2A_RET   ||
}                                                                                                                    // | || [B.3] FN_V2AE   ||
/**
 * Returns `true` when `token` matches either V2 (`OMNI-SEAL-V2`) or legacy V1 syntax.
 *
 * # Arguments
 * - `token`: Candidate seal token string.
 *
 * # Returns
 * - `true` if `is_valid_seal_v2_syntax(token)` or `is_valid_seal_v1_syntax(token)` holds.
 *
 * # Panics & Invariants
 * - Never panics; pure syntactic grammar check requiring zero private key material.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Rejects malformed tokens.
 */                                                                                                                  // | || [B.3] DOC_VS    ||
#[must_use]                                                                                                          // | || [B.3] MU_VS     ||
pub fn is_valid_seal_syntax(token: &str) -> bool {                                                                   // | || [B.3] FN_VS     ||
    is_valid_seal_v2_syntax(token) || is_valid_seal_v1_syntax(token)                                               // ==| || [B.3] VS_RET    ||
}                                                                                                                    // | || [B.3] FN_VSE    ||
/**
 * Classifies an optional seal token string into quad-state `CryptoStatus`.
 *
 * # Arguments
 * - `token`: Optional seal token (`None` when absent, `Some(s)` when present on disk).
 *
 * # Returns
 * - `Proceed` for valid V2, `Await` for `None` or legacy V1, `Rollback` for malformed text.
 *
 * # Panics & Invariants
 * - Never panics; deterministic pure classification without I/O or secret keys.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed token -> Rollback.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_crypto_token_status(token: Option<&str>) -> CryptoStatus {                                               // | || [B.3] FN_EV     ||
    match token {                                                                                                    // | || [B.3] EV_M      ||
        None => CryptoStatus::Await,                                                                                 // | || [B.3] EV_N      ||
        Some(t) if is_valid_seal_v2_syntax(t) => CryptoStatus::Proceed,                                              // | || [B.3] EV_V2     ||
        Some(t) if is_valid_seal_v1_syntax(t) => CryptoStatus::Await,                                                // | || [B.3] EV_V1     ||
        Some(_) => CryptoStatus::Rollback,                                                                           // | || [B.3] EV_RB     ||
    }                                                                                                                // | || [B.3] EV_ME     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Computes exact digital fingerprints and checks seal label structure completely offline.: || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates standard SHA-256, HMAC-SHA256, stack/heap hex codecs, constant-time    : || [B.4] INTERMED  ||
// ||   :   comparison, `SealMode` parsing, and `parse_v2_seal_parts` cleanly out of the `ledger.rs` monolith.          : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-5A (`0x01`) pure Y-Space crypto substrate containing zero : || [B.4] ENGINE    ||
// ||   :   private ALGO-02 keys, zero `unsafe`, and strict `no_leak=true` separation ahead of Block 4 NIST vectors.    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Crypto 4x4 DAR Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-5A Crypto 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-5A FIPS 180-4 SHA-256, RFC 2104 HMAC & V2 token grammar 4x4 proof bench.        | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, ERROR_SEALED, lengths & 20B/16B PODs. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `crypto_self_audit` testing FIPS SHA-256, RFC 2104 HMAC & V2 token parser.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `crypto_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.       | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite over FIPS vectors, hex & seal tokens.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `crypto_proof_sheet` (16B POD, 1x eval, `0x01` baton relay).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=ledger`, `AUDIT --> CLOSING`). | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (V1/standby) | -1:ROLLBACK (E-SEAL-0101..0104) | NULL:HALT (E-SEAL-0105).    | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Rung-5A Calipers) | Z=0 CALIBERS ]--------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time `const _: () = assert!` calipers across Rev 5, `0x01`, lengths & POD layouts.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if `ERROR_SEALED`, digest widths, or `CryptoProofSheet` size drifts.  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc`; summarized in `crypto_static_proof()` for `A.5`.         | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Digest Length & POD Size Calipers ([MIN/REQ]) ]----------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Rung-5A Crypto Calipers ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(CRYPTO_INTERFACE_REV == 5 && CRYPTO_BATON_BIT == 0x01);                                      // ==| || [A.1] REV_PIN   ||
const _: () = assert!(ERROR_SEALED == 1);                                                                          // ==| || [A.1] R1_SEAL   ||
const _: () = assert!(                                                                                               // | || [A.1] LEN_OPEN  ||
    SHA256_DIGEST_BYTES == 32 && SHA256_HEX_LEN == 64                                                                // | || [A.1] LEN_SHA   ||
        && SEAL_TOKEN_LEN_V1 == 78 && SEAL_TOKEN_LEN_V2 == 88                                                        // | || [A.1] LEN_TOK   ||
);                                                                                                                 // ==| || [A.1] LEN_PIN   ||
const _: () = assert!(core::mem::size_of::<CryptoFlightCard>() == 20);                                             // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CryptoProofSheet>() == 16);                                             // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (CryptoStatus::Proceed as i8) == 1 && (CryptoStatus::Await as i8) == 0                                           // | || [A.1] T4_POS    ||
        && (CryptoStatus::Rollback as i8) == -1 && (CryptoStatus::Halt as i8) == -2                                  // | || [A.1] T4_NEG    ||
        && DIAG_SEAL_CRYPTO_ODD_HEX.subcode == 101 && DIAG_SEAL_CRYPTO_HALT.subcode == 105                           // | || [A.1] T4_DIAG   ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
/**
 * Static proof latch certifying Rung-5A crypto calipers and `ERROR_SEALED` (`true`).
 *
 * # Arguments
 * - None.
 *
 * # Returns
 * - `true` iff Rev 5, baton `0x01`, `ERROR_SEALED == 1`, digest/token lengths, and POD sizes hold.
 *
 * # Panics & Invariants
 * - Never panics; pure zero-heap `const fn` summarizing the six static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `false` trips `crypto_self_audit`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn crypto_static_proof() -> bool {                                                                         // | || [A.1] FN_SP     ||
    CRYPTO_INTERFACE_REV == 5                                                                                        // | || [A.1] SP_1      ||
        && CRYPTO_BATON_BIT == 0x01                                                                                  // | || [A.1] SP_2      ||
        && ERROR_SEALED == 1                                                                                         // | || [A.1] SP_3      ||
        && SHA256_DIGEST_BYTES == 32                                                                                 // | || [A.1] SP_4      ||
        && SEAL_TOKEN_LEN_V2 == 88                                                                                   // | || [A.1] SP_5      ||
        && core::mem::size_of::<CryptoFlightCard>() == 20                                                            // | || [A.1] SP_6      ||
        && core::mem::size_of::<CryptoProofSheet>() == 16                                                          // ==| || [A.1] SP_7      ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive NIST/RFC Crypto Self-Audit) | Z=0 RUNTIME PROBE ]---+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies FIPS 180-4 SHA-256, RFC 2104 HMAC-SHA256, hex codecs, constant-time eq & V2 grammar.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees pure-Rust hash and token engines match published cryptographic vectors before sealing.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Zero disk I/O and zero private keys; returns `Err("[E-SEAL-0105] ...")` on any vector deviation.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive In-Memory NIST/RFC Vector Self-Audit ([MIN/REQ]) ]--------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: SHA-256, HMAC-SHA256, Hex Codec & Seal Syntax Self-Audit ] - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes O(1) in-memory preflight checks over FIPS 180-4 SHA-256, RFC 2104 HMAC-SHA256 Test
 * Case 1, stack/heap hex codecs, constant-time equality, `SealMode`, and V1/V2 token grammar.
 *
 * # Arguments
 * - None.
 *
 * # Returns
 * - `Ok(())` when every NIST/RFC vector, hex round-trip, and seal grammar check passes.
 *
 * # Errors
 * - Static `&'static str` tagged `[E-SEAL-0105 | Tryte5 243/0xF3 Halt]` on any vector drift.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive, zero disk I/O, and zero private key material.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Returned on any self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn crypto_self_audit() -> Result<(), &'static str> {                                                             // | || [A.2] SELF      ||
    if !crypto_static_proof() {                                                                                      // | || [A.2] SA_SP     ||
        return Err("[E-SEAL-0105] crypto self-audit failed: static calipers invalid");                               // | || [A.2] SA_SPE    ||
    }                                                                                                                // | || [A.2] SA_SPEND  ||
    let empty_sha = sha256_hex(b"");                                                                                 // | || [A.2] SA_E0     ||
    let abc_sha = sha256_hex(b"abc");                                                                                // | || [A.2] SA_A0     ||
    if empty_sha != "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"                               // | || [A.2] SA_E1     ||
        || abc_sha != "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"                             // | || [A.2] SA_A1     ||
    {                                                                                                                // | || [A.2] SA_SC     ||
        return Err("[E-SEAL-0105] crypto self-audit failed: FIPS 180-4 SHA-256 vector drifted");                     // | || [A.2] SA_SE     ||
    }                                                                                                                // | || [A.2] SA_SCE    ||
    let rfc_mac = encode_hex(&hmac_sha256(&[0x0bu8; 20], b"Hi There"));                                              // | || [A.2] SA_HM     ||
    if rfc_mac != "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7" {                               // | || [A.2] SA_HC     ||
        return Err("[E-SEAL-0105] crypto self-audit failed: RFC 2104 HMAC-SHA256 drifted");                          // | || [A.2] SA_HE     ||
    }                                                                                                                // | || [A.2] SA_HCE    ||
    let mut stack_hex = [0u8; 6];                                                                                    // | || [A.2] SA_HX     ||
    let wrote = write_hex_lower(&[0x0a, 0xbc, 0xf0], &mut stack_hex);                                                // | || [A.2] SA_HW     ||
    let decoded = decode_hex("0abcf0").ok();                                                                         // | || [A.2] SA_HD     ||
    if wrote != Some(6)                                                                                              // | || [A.2] SA_C1     ||
        || &stack_hex != b"0abcf0"                                                                                   // | || [A.2] SA_C2     ||
        || decoded.as_deref() != Some(&[0x0a, 0xbc, 0xf0][..])                                                       // | || [A.2] SA_C3     ||
        || decode_hex("abc").is_ok()                                                                                 // | || [A.2] SA_C4     ||
        || decode_hex("zz").is_ok()                                                                                  // | || [A.2] SA_C5     ||
        || !constant_time_eq(b"omni", b"omni")                                                                       // | || [A.2] SA_C6     ||
        || constant_time_eq(b"omni", b"omnj")                                                                        // | || [A.2] SA_C7     ||
    {                                                                                                                // | || [A.2] SA_CE     ||
        return Err("[E-SEAL-0105] crypto self-audit failed: hex codec or ct-eq drifted");                            // | || [A.2] SA_CER    ||
    }                                                                                                                // | || [A.2] SA_CEND   ||
    let sample_v2 = concat!(                                                                                         // | || [A.2] SA_V20    ||
        "OMNI-SEAL-V2:O:0123456789abcdef01234567:",                                                                  // | || [A.2] SA_V21    ||
        "0123456789abcdef0123456789abcdef0123456789abcdef"                                                           // | || [A.2] SA_V22    ||
    );                                                                                                               // | || [A.2] SA_V2E    ||
    let sample_v1 = concat!(                                                                                         // | || [A.2] SA_V10    ||
        "OMNI-SEAL-V1:0123456789abcdef:",                                                                            // | || [A.2] SA_V11    ||
        "0123456789abcdef0123456789abcdef0123456789abcdef"                                                           // | || [A.2] SA_V12    ||
    );                                                                                                               // | || [A.2] SA_V1E    ||
    if !is_valid_seal_v2_syntax(sample_v2)                                                                           // | || [A.2] SA_G1     ||
        || !is_valid_seal_v1_syntax(sample_v1)                                                                       // | || [A.2] SA_G2     ||
        || detect_seal_version(sample_v2) != Some(SealVersion::V2Triadic)                                            // | || [A.2] SA_G3     ||
        || detect_seal_version(sample_v1) != Some(SealVersion::V1Legacy)                                             // | || [A.2] SA_G4     ||
        || parse_v2_seal_parts("OMNI-SEAL-V2:Z:0123456789abcdef01234567:00").is_ok()                                 // | || [A.2] SA_G5     ||
        || SealMode::parse("open") != Ok(SealMode::Open)                                                             // | || [A.2] SA_G6     ||
        || SealMode::parse("invalid").is_ok()                                                                        // | || [A.2] SA_G7     ||
    {                                                                                                                // | || [A.2] SA_GC     ||
        return Err("[E-SEAL-0105] crypto self-audit failed: V1/V2 seal grammar drifted");                            // | || [A.2] SA_GE     ||
    }                                                                                                                // | || [A.2] SA_GEND   ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `crypto_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on FIPS vector drift and classifies caller tokens into quad-state verdicts.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `crypto_self_audit()` with `eval_crypto_token_status(token)` cleanly in O(1).              | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for Rung-5A `scripture::crypto` returning `CryptoStatus`.
 *
 * # Arguments
 * - `token`: Optional seal token string to classify after self-audit clears.
 *
 * # Returns
 * - `Halt` if static calipers or self-audit fail; else `eval_crypto_token_status(token)`.
 *
 * # Panics & Invariants
 * - Never panics; fails closed before classifying untrusted caller tokens.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Bad V2 mode -> Rollback.
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Bad token -> Rollback.
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit failure -> Halt.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn crypto_triad_gate(token: Option<&str>) -> CryptoStatus {                                                      // | || [A.3] FN_TG     ||
    if !crypto_static_proof() || crypto_self_audit().is_err() {                                                      // | || [A.3] TG_WIRE   ||
        return CryptoStatus::Halt;                                                                                   // | || [A.3] TG_HALT   ||
    }                                                                                                                // | || [A.3] TG_WE     ||
    eval_crypto_token_status(token)                                                                                // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_crypto_pins@R20 | A.2=crypto_self_audit@R10 | A.3=crypto_triad_gate@R15 | A.4=unit_suite@R5  | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Inline Unit Suite | Z=0 UNIT_TESTS ]---------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants, Emergence).                | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves SHA-256, HMAC, hex, constant-time eq, V2 grammar & 16B/20B PODs work standalone.             | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test code leaks into Blocks 2, 3, or 5.                | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Crypto Unit Tests ([STD]) ]---------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Synthesizes a syntactically valid 88-char `OMNI-SEAL-V2:O:...` test fixture token.
     *
     * # Arguments
     * - None.
     *
     * # Returns
     * - Owned 88-character ASCII `OMNI-SEAL-V2` test token string.
     *
     * # Panics & Invariants
     * - Never panics; uses non-secret synthetic hex filler for grammar tests only.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Positive grammar fixture.
     */                                                                                                              // | || [A.4] DOC_HV2   ||
    fn valid_v2() -> String {                                                                                        // | || [A.4] HLP_V2    ||
        format!("OMNI-SEAL-V2:O:{}:{}", "a".repeat(24), "b".repeat(48))                                              // | || [A.4] HLP_V2B   ||
    }                                                                                                                // | || [A.4] HLP_V2E   ||
    /**
     * Sec 1 Always Pass: verifies multi-block SHA-256, RFC 4231 Case 2 HMAC & V2 token parsing.
     *
     * # Arguments
     * - None (inline `#[test]` entrypoint).
     *
     * # Returns
     * - `()` when NIST 2-block SHA-256, RFC 4231 HMAC, and `parse_v2_seal_parts` all match.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!` if FIPS 180-4, RFC 2104, or V2 grammar outputs deviate.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Guards core crypto correctness.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_crypto_sec1_always_pass() {                                                                              // | || [A.4] SEC1_PASS ||
        assert_eq!(                                                                                                  // | || [A.4] T1_S0     ||
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),                                 // | || [A.4] T1_S1     ||
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"                                       // | || [A.4] T1_S2     ||
        );                                                                                                           // | || [A.4] T1_SE     ||
        assert_eq!(                                                                                                  // | || [A.4] T1_H0     ||
            encode_hex(&hmac_sha256(b"Jefe", b"what do ya want for nothing?")),                                      // | || [A.4] T1_H1     ||
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"                                       // | || [A.4] T1_H2     ||
        );                                                                                                           // | || [A.4] T1_HE     ||
        let tok = valid_v2();                                                                                        // | || [A.4] T1_TK     ||
        let parsed = parse_v2_seal_parts(&tok).expect("valid v2 token");                                             // | || [A.4] T1_PR     ||
        assert_eq!(parsed.0, SealMode::Open);                                                                        // | || [A.4] T1_MD     ||
        assert_eq!(parsed.1.len(), 24);                                                                              // | || [A.4] T1_P1     ||
        assert_eq!(parsed.2.len(), 48);                                                                              // | || [A.4] T1_P2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 Never Fail: verifies odd/non-hex rejection, bad mode/token codes & buffer guards.
     *
     * # Arguments
     * - None (inline `#[test]` entrypoint).
     *
     * # Returns
     * - `()` when every hostile hex, seal token, unequal-length eq, and short-buffer check holds.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!` if any invalid input is accepted or returns the wrong diag code.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0101 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Odd hex length rejected.
     * - `[E-SEAL-0102 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Non-hex byte rejected.
     * - `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Bad V2 mode rejected.
     * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Bad V2 shape rejected.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_crypto_sec2_never_fail() {                                                                               // | || [A.4] SEC2_FAIL ||
        assert!(decode_hex("abc").is_err());                                                                         // | || [A.4] T2_ODD    ||
        assert!(decode_hex("0g").is_err());                                                                          // | || [A.4] T2_HEX    ||
        let bad_mode = format!("OMNI-SEAL-V2:Q:{}:{}", "a".repeat(24), "b".repeat(48));                              // | || [A.4] T2_BM     ||
        assert_eq!(parse_v2_seal_parts(&bad_mode), Err(DIAG_SEAL_CRYPTO_BAD_MODE));                                  // | || [A.4] T2_BMC    ||
        assert_eq!(                                                                                                  // | || [A.4] T2_BT0    ||
            parse_v2_seal_parts("OMNI-SEAL-V2:O:short:short"),                                                       // | || [A.4] T2_BT1    ||
            Err(DIAG_SEAL_CRYPTO_BAD_TOKEN),                                                                         // | || [A.4] T2_BT2    ||
        );                                                                                                           // | || [A.4] T2_BT     ||
        assert!(!constant_time_eq(b"abc", b"abcd"));                                                                 // | || [A.4] T2_CT     ||
        let mut tiny = [0u8; 1];                                                                                     // | || [A.4] T2_TY     ||
        assert_eq!(write_hex_lower(&[0xaa], &mut tiny), None);                                                       // | || [A.4] T2_WH     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 Invariants: verifies RFC 4231 long-key HMAC (>64B), `SealMode` planes & Await state.
     *
     * # Arguments
     * - None (inline `#[test]` entrypoint).
     *
     * # Returns
     * - `()` when RFC 4231 Case 6 long-key hashing, mode plane accessors, and standby state hold.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!` if long-key pre-hashing or `SealMode` invariants drift.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Pins `SealMode` invariants.
     * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Verifies RFC 4231 Case 6 vector.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_crypto_sec3_invariants_and_assertions() {                                                                // | || [A.4] SEC3_INV  ||
        let long_key = [0xAAu8; 131];                                                                                // | || [A.4] T3_LK     ||
        let mac = encode_hex(&hmac_sha256(                                                                           // | || [A.4] T3_M0     ||
            &long_key,                                                                                               // | || [A.4] T3_M1     ||
            b"Test Using Larger Than Block-Size Key - Hash Key First",                                               // | || [A.4] T3_M2     ||
        ));                                                                                                          // | || [A.4] T3_ME     ||
        assert_eq!(mac, "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54");                         // | || [A.4] T3_MC     ||
        assert_eq!(SealMode::Open.plane(), "WEB");                                                                   // | || [A.4] T3_PO     ||
        assert_eq!(SealMode::Close.plane(), "KJV");                                                                  // | || [A.4] T3_PC     ||
        assert_eq!(SealMode::CrossLock.token_char(), 'X');                                                           // | || [A.4] T3_PX     ||
        assert_eq!(eval_crypto_token_status(None), CryptoStatus::Await);                                             // | || [A.4] T3_AW     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 Emergence: verifies proof sheet synthesis, baton `0x01` commit & Block 5 projectors.
     *
     * # Arguments
     * - None (inline `#[test]` entrypoint).
     *
     * # Returns
     * - `()` when healthy tokens commit `0x01`, bad tokens escalate `104`, and labels match.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!` if Proof Sheet, Flight Card, Tryte5, or baton contracts drift.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Escalates bad token `104`.
     * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Confirms self-audit and readiness.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_crypto_sec4_emergence_readiness() {                                                                      // | || [A.4] SEC4_EMER ||
        let tok = valid_v2();                                                                                        // | || [A.4] T4_TK     ||
        let ps_ok = crypto_proof_sheet(Some(&tok));                                                                  // | || [A.4] T4_PO     ||
        let ps_bad = crypto_proof_sheet(Some("bad-token"));                                                          // | || [A.4] T4_PB     ||
        let card = crypto_flight_card(Some(&tok));                                                                   // | || [A.4] T4_CD     ||
        assert!(crypto_self_audit().is_ok() && is_crypto_ready() && crypto_status() == "READY");                     // | || [A.4] T4_RDY    ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PV     ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PM     ||
        assert_ne!(ps_ok.earned_baton, 0);                                                                           // | || [A.4] T4_PBN    ||
        assert_eq!(ps_bad.validity, -1);                                                                             // | || [A.4] T4_BV     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BBN    ||
        assert_eq!(ps_bad.escalation_code, DIAG_SEAL_CRYPTO_BAD_TOKEN.subcode);                                      // | || [A.4] T4_BEC    ||
        assert_eq!(project_crypto_rail_label(&card), "CLEAR:PROCEED");                                               // | || [A.4] T4_RL     ||
        assert_eq!(project_crypto_tryte5(&card), Tryte5Trunk::Proceed.as_u8());                                      // | || [A.4] T4_T5     ||
        assert_eq!(commit_crypto_baton(&card), Ok(CRYPTO_BATON_BIT));                                                // | || [A.4] T4_CMT    ||
        assert_eq!(CRYPTO_MODULE_ID, "omnicode.track7.validator.omnicheck.scripture.crypto");                        // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Rung-5A Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CryptoProofSheet` checking `ERROR_SEALED` in O(1) and Sec 1..Sec 4 once (`1x`).    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-5A `0x01` baton strictly when valid/sound and withholds `0` on any malformed token.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`crypto_flight_card`) & `C.4` (`can_commit_crypto`).                  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Rung-5A Proof Sheet Synthesizer ([STD]) ]-------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `crypto_proof_sheet` & `0x01` Baton ] - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte `CryptoProofSheet`.
 *
 * # Arguments
 * - `token`: Optional seal token string evaluated in Sec 3 (`None` yields valid `0:AWAIT`).
 *
 * # Returns
 * - 16-byte `CryptoProofSheet` carrying `earned_baton` (`0x01 << 16 | ...`) or `0` on failure.
 *
 * # Panics & Invariants
 * - Never panics; interlocks on `ERROR_SEALED == 1` and zeroes `earned_baton` on any error.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Escalates `103` on bad mode.
 * - `[E-SEAL-0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Escalates `104` on bad tok.
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Escalates `105` on self-audit halt.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn crypto_proof_sheet(token: Option<&str>) -> CryptoProofSheet {                                                 // | || [A.5] FN_PS     ||
    let sec1: i8 = if crypto_static_proof() { 1 } else { -2 };                                                       // | || [A.5] PS_S1     ||
    let sec2: i8 = if sec1 > 0 && crypto_self_audit().is_ok() { 1 } else { -2 };                                     // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_crypto_token_status(token) as i8                                                                        // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        CryptoStatus::Halt as i8                                                                                     // | || [A.5] PS_S3D    ||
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
        DIAG_SEAL_CRYPTO_HALT.subcode                                                                                // | || [A.5] PS_E3     ||
    } else if let Some(tok) = token {                                                                                // | || [A.5] PS_E4     ||
        match parse_v2_seal_parts(tok) {                                                                             // | || [A.5] PS_E5     ||
            Err(code) => code.subcode,                                                                               // | || [A.5] PS_E6     ||
            Ok(_) => 0,                                                                                              // | || [A.5] PS_E7     ||
        }                                                                                                            // | || [A.5] PS_E8     ||
    } else {                                                                                                         // | || [A.5] PS_E9     ||
        DIAG_SEAL_CRYPTO_BAD_TOKEN.subcode                                                                           // | || [A.5] PS_EA     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CRYPTO_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                     // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    CryptoProofSheet {                                                                                               // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms offline hashing and seal token checks match NIST/RFC vectors automatically.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 6 const calipers, FIPS 180-4 / RFC 2104 `crypto_self_audit`, Signal Triad, : || [A.6] INTERMED  ||
// ||   :   4-section inline tests, and executable `crypto_proof_sheet` cleanly inside Block 4.                         : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5A (`0x01`) DAR airlock locking O(1) `ERROR_SEALED` interlock and  : || [A.6] ENGINE    ||
// ||   :   16B Proof Sheet synthesis ahead of Block 5 Sandwich-Effect closing with zero private key material.          : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `crypto_flight_card`, `is_crypto_ready` & `crypto_status`.       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop exits.        | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CRYPTO_MODULE_ID`, `CRYPTO_SEALED` (`1`) & A.5 proof ref.       | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_crypto`, `commit_crypto_baton` (`0x01`) & contract.  | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Crypto Flight Card & Readiness Probes | Z=0 EXEC ]-----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs `crypto_proof_sheet` once (`1x`), populates 20B `CryptoFlightCard` & exposes readiness ports.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees Rung-5A baton `0x01` releases only when Block 4 FIPS checks hold clear.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `crypto_flight_card`, `is_crypto_ready` & `crypto_status` consume `crypto_proof_sheet` once.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Crypto Flight Card & Readiness Handshake ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Preflight Card & Non-Panicking Status Port ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`CryptoFlightCard`] from Block 4 [`crypto_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `token`: Optional seal token string probed alongside FIPS SHA-256 and RFC 2104 HMAC checks.
 *
 * # Returns
 * A 20-byte [`CryptoFlightCard`] encoding revision, baton bit `0x01`, token telemetry, DAR code,
 * and Tryte5 sentinel trunk byte (`243..=255`).
 *
 * # Panics & Invariants
 * Never panics; invokes [`crypto_proof_sheet`] once and clamps `token_len` at `u16::MAX`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: FIPS vectors and V2 token valid.
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Standby `None` or legacy V1 syntax.
 * - `[E-SEAL-0101..0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Malformed hex/mode/token.
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: FIPS self-audit or caliper failure.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn crypto_flight_card(token: Option<&str>) -> CryptoFlightCard {                                                 // | || [C.1] FN_FC     ||
    let ps = crypto_proof_sheet(token);                                                                              // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    let trunk = if ready && ps.t4_verdict == 1 {                                                                     // | || [C.1] FC_T1     ||
        Tryte5Trunk::Proceed.as_u8()                                                                                 // | || [C.1] FC_T2     ||
    } else if ready {                                                                                                // | || [C.1] FC_T3     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.1] FC_T4     ||
    } else if ps.t4_verdict == (CryptoStatus::Rollback as i8) {                                                      // | || [C.1] FC_T5     ||
        Tryte5Trunk::TrapParityCrc.as_u8()                                                                           // | || [C.1] FC_T6     ||
    } else {                                                                                                         // | || [C.1] FC_T7     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.1] FC_T8     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    let (token_len, mode_byte, version_tag) = match token {                                                          // | || [C.1] FC_MD     ||
        Some(t) => {                                                                                                 // | || [C.1] FC_MS     ||
            let trimmed = t.trim();                                                                                  // | || [C.1] FC_MT     ||
            let len = trimmed.len().min(u16::MAX as usize) as u16;                                                   // | || [C.1] FC_ML     ||
            if let Ok((mode, _, _)) = parse_v2_seal_parts(trimmed) {                                                 // | || [C.1] FC_M2     ||
                (len, mode.token_char() as u8, 2u8)                                                                  // | || [C.1] FC_M2R    ||
            } else if is_valid_seal_v1_syntax(trimmed) {                                                             // | || [C.1] FC_M1     ||
                (len, 0u8, 1u8)                                                                                      // | || [C.1] FC_M1R    ||
            } else {                                                                                                 // | || [C.1] FC_M0     ||
                (len, 0u8, 0u8)                                                                                      // | || [C.1] FC_M0R    ||
            }                                                                                                        // | || [C.1] FC_MI     ||
        }                                                                                                            // | || [C.1] FC_MSE    ||
        None => (0u16, 0u8, 0u8),                                                                                    // | || [C.1] FC_MN     ||
    };                                                                                                               // | || [C.1] FC_MDE    ||
    CryptoFlightCard {                                                                                               // | || [C.1] FC_LIT    ||
        rev: CRYPTO_INTERFACE_REV,                                                                                   // | || [C.1] FC_RV     ||
        baton_mask: if ready { CRYPTO_BATON_BIT } else { 0 },                                                        // | || [C.1] FC_BM     ||
        token_len,                                                                                                   // | || [C.1] FC_TL     ||
        dar_code: ps.escalation_code,                                                                                // | || [C.1] FC_DC     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_T5F    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MSF    ||
        mode_byte,                                                                                                   // | || [C.1] FC_MB     ||
        digest_bytes: SHA256_DIGEST_BYTES as u8,                                                                     // | || [C.1] FC_DB     ||
        version_tag,                                                                                                 // | || [C.1] FC_VT     ||
        reserved0: 0,                                                                                                // | || [C.1] FC_P0     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PD     ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `scripture::crypto` earns a non-zero baton via [`crypto_proof_sheet`].
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` if `crypto_proof_sheet(None).earned_baton != 0`; `false` on self-audit halt.
 *
 * # Panics & Invariants
 * Never panics; performs pure in-memory FIPS SHA-256 and HMAC readiness verification.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Rung-5A crypto leaf stands ready.
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit failed (`false`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_crypto_ready() -> bool {                                                                                   // | || [C.1] FN_RDY    ||
    crypto_proof_sheet(None).earned_baton != 0                                                                       // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns a lightweight static readiness string (`"READY"` or `"UNAVAILABLE"`) for Rung-5A.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_crypto_ready`] succeeds; `"UNAVAILABLE"` otherwise.
 *
 * # Panics & Invariants
 * Never panics and never allocates; delegates directly to [`is_crypto_ready`].
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Reports `"READY"`.
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Reports `"UNAVAILABLE"`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn crypto_status() -> &'static str {                                                                             // | || [C.1] FN_STS    ||
    if is_crypto_ready() { "READY" } else { "UNAVAILABLE" }                                                          // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CryptoFlightCard` onto 4 safe-stop exits, Double-Rail posture & Tryte5 sentinel bytes.    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping routes malformed hex/mode/seal tokens cleanly to exact `E-SEAL-0101..0105` tags.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto rails and Tryte5 sentinel bytes.            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( FIPS SHA-256 / RFC 2104 HMAC & V2 token valid; baton 0x01 released )                | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Legacy V1 syntax or standby None resting calmly at Tryte5 245 )                     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Malformed hex, mode, or token caught with E-SEAL-0101..0104 -> Closing <-- Audit )  | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken FIPS vector or caliper halt E-SEAL-0105 locks crypto closed )                | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`CryptoFlightCard`] onto its CPI-SI Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CryptoFlightCard`] produced by [`crypto_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics, never allocates, and fails closed to `"TRIP:HALT"` on `<= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Projects `"TRIP:HALT"`.
 * - `[E-SEAL-0101..0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `"THROW:ROLLBACK"`.
 * - `[I-SEAL-0000 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Projects `"CLEAR:AWAIT"`.
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Projects `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_crypto_rail_label(card: &CryptoFlightCard) -> &'static str {                                    // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CryptoStatus::Halt as i8) {                                          // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (CryptoStatus::Rollback as i8) {                                                      // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (CryptoStatus::Await as i8) {                                                         // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`CryptoFlightCard`] onto its in-band Track 0 Tryte5 sentinel byte (`243..=255`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CryptoFlightCard`] produced by [`crypto_flight_card`].
 *
 * # Returns
 * In-band Tryte5 sentinel byte (`243..=255`), defaulting to `243` on halt or `255` if out of band.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and guarantees the returned byte lies inside `243..=255`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Forced when `card.macro_cpi <= 0`.
 * - `[I-SEAL-0000 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: Guard for out-of-band trunk.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_crypto_tryte5(card: &CryptoFlightCard) -> u8 {                                                  // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.tryte5_trunk >= 243 {                                                                             // | || [C.2] PT5_OK    ||
        card.tryte5_trunk                                                                                          // ==| || [C.2] PT5_RET   ||
    } else {                                                                                                         // | || [C.2] PT5_BAD   ||
        Tryte5Trunk::NullSentinel.as_u8()                                                                            // | || [C.2] PT5_NL    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Crypto Leaf Seal & Earned Rung-5A Baton | Z=0 RECORD ]------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CRYPTO_MODULE_ID` matching Block 1 `@id` and `CRYPTO_SEALED` earned joint baton (`1`).   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives sibling leaves `canon..cipher_seam` and `mod.rs` an O(1) compile-time seal without re-climbs. | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `scripture::crypto` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Pinned to `"omnicode.track7.validator.omnicheck.scripture.crypto"` and checked non-empty inside
 * [`can_commit_crypto`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty identity blocks Rung-5A commit.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CRYPTO_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.scripture.crypto";                           // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for Rung-5A `crypto` (`1`).
 *
 * # Value & Invariants
 * Fixed to `1` once static calipers, self-audit, unit suite, and closing ports align; verified at
 * compile time by sibling Rung-5 leaves (`canon`..`cipher_seam`) and `scripture/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing seal (`!= 1`) halts commit gates.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CRYPTO_SEALED: u32 = 1;                                                                                  // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Rung-5A Baton Commit Gate & @closing_contract | Z=0 COMMIT ]---------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` releasing Rung-5A baton `0x01` + verified closing contract.  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents upper scripture leaves from committing over broken FIPS vectors or malformed seal syntax.  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_crypto` checks 20B POD pins; `commit_crypto_baton` returns `Ok(0x01)`.                  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Rung-5A Baton Release Gate ([STD]) ]---------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Commit Predicate & `0x01` Baton Emitter ] - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Rung-5A baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CryptoFlightCard`] evaluated by [`crypto_flight_card`].
 *
 * # Returns
 * `true` when sealed, static calipers hold, revision/baton/padding pins match, `dar_code == 0`,
 * and `micro_si >= 0:AWAIT`; `false` otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and fails closed on any non-zero reserved byte or DAR fault.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Returns `true` for clear cards.
 * - `[E-SEAL-0101..0105 | Tryte5 251/0xFB..243/0xF3 | -1/NULL]`: Returns `false` on fault cards.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_crypto(card: &CryptoFlightCard) -> bool {                                                    // | || [C.4] FN_CAN    ||
    CRYPTO_SEALED == 1                                                                                               // | || [C.4] CAN_SLD   ||
        && crypto_static_proof()                                                                                     // | || [C.4] CAN_SP    ||
        && !CRYPTO_MODULE_ID.is_empty()                                                                              // | || [C.4] CAN_ID    ||
        && card.rev == CRYPTO_INTERFACE_REV                                                                          // | || [C.4] CAN_REV   ||
        && card.baton_mask == CRYPTO_BATON_BIT                                                                       // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (CryptoStatus::Await as i8)                                                              // | || [C.4] CAN_MS    ||
        && card.dar_code == 0                                                                                        // | || [C.4] CAN_DAR   ||
        && card.reserved0 == 0                                                                                       // | || [C.4] CAN_P0    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_crypto`] and releases Rung-5A baton (`0x01`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`CryptoFlightCard`] awaiting atomic baton commit.
 *
 * # Returns
 * `Ok(CRYPTO_BATON_BIT)` (`0x01`) when [`can_commit_crypto`] holds.
 *
 * # Errors
 * - `Err(CryptoStatus::Halt)`: Returned when `macro_cpi <= 0` or `micro_si <= Halt` (`0105`).
 * - `Err(CryptoStatus::Rollback)`: Returned when `card` carries a recoverable fault (`0101..0104`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and never emits `0x01` when `can_commit_crypto(card)` is `false`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Commits `Ok(0x01)`.
 * - `[E-SEAL-0101..0104 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `Err(Rollback)`.
 * - `[E-SEAL-0105 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `Err(Halt)`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_crypto_baton(card: &CryptoFlightCard) -> Result<u32, CryptoStatus> {                             // | || [C.4] FN_CMT    ||
    if !can_commit_crypto(card) {                                                                                    // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (CryptoStatus::Halt as i8) {                                      // | || [C.4] CMT_H     ||
            return Err(CryptoStatus::Halt);                                                                          // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(CryptoStatus::Rollback);                                                                          // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(CRYPTO_BATON_BIT)                                                                                           // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Releases Rung-5A baton `0x01` ONLY on verified >= 0:AWAIT; refuses faults with E-SEAL-0101..0105.   | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Keeps offline SHA-256 hashing and seal syntax checks clear with zero secret keys here. : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes FIPS 180-4 SHA-256, RFC 2104 HMAC, stack/heap hex, constant-time eq,   : || [C.5] INTERMED  ||
// ||   :   and `parse_v2_seal_parts` re-exported seamlessly by `ledger.rs` for Mode A `cipher.rs` and Mode B builds.   : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-5A (`0x01`) public crypto leaf locking `ERROR_SEALED` and : || [C.5] ENGINE    ||
// ||   :   releasing verified 20B/16B PODs under Option A `143+1` ALGO-02 V2 closure.                                  : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : FIPS vectors & V2 token grammar hold; `commit_crypto_baton` yields `0x01`. : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Legacy V1 seal token or standby `None` holds cleanly at `CLEAR:AWAIT`.     : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Odd/bad hex, mode, or token fails deterministically with `E-SEAL-0101..4`. : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken FIPS vector or caliper (`E-SEAL-0105`) locks crypto leaf closed.    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Joshua 6:23 (open:WEB) [C24.141[0+-+-]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "The young men who were spies went in, and brought out Rahab with her father, her mother, her brothers,     : || [C.5] 3RD_TXT   ||
// ||   :    and all that she had. They also brought out all her relatives, and they set them outside of the camp       : || [C.5] 3RD_TXT2  ||
// ||   :    of Israel."                                                                                                : || [C.5] 3RD_TXT3  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
