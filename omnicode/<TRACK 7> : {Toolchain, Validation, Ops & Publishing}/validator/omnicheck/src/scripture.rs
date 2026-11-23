// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 ALGO-02: Zero-Dep SHA-256, KJV/WEB Cipher & Growing Hash Ledger )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/scripture.rs
// @id            omnicode.track7.validator.omnicheck.scripture
// @layer         Track 7: Automated Toolchain - Scripture Cipher & Ledger Engine
// @archetype     operational | dual_witness_crypto_ledger
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-11-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          FIPS 180-4 SHA-256, OMNI-SEAL-V1 (TESTING), Hash Ledger & Study Loop
// @maturity      Rev 5 5-Block Hardened | Zero-Dep ALGO-02 Cryptographic Core
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) SHA-256 CTR+MAC + O(S) offline CSV & verse study scan
// @seams         in: Track 3 scripture + ledger TOML | out: metadata + cli seal
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external crates; FIPS 180-4 test vector verified.
//                3. Unique (KJV, WEB) pair enforcement across ledger entries.
//                4. Pure 7-bit printable ASCII normalization over all verses.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements ALGO-02 cleanly inside zero-dep Rust: FIPS 180-4 SHA-256,
//   Track 3 offline KJV (Anchor 0) and WEB (Light +1) verse loading with
//   243-stride hypercube coordinates, reversible OMNI-SEAL-V1 (TESTING) CTR+MAC
//   sealing and decryption, an append-only growing hash ledger with automatic
//   code-group clustering, and interactive offline Scripture study search.
//
//   ### For Everyday Builders & Non-Programmers:
//   Turns Block 1 Bible grounding verses from static quotes into living,
//   tamper-evident seals paired with Track 3's offline KJV and WEB Bibles,
//   while helping you search and read Scripture right inside your build loop.
//
//   ### For Systems Programmers & Cryptographers:
//   Provides constant-time MAC verification over a 24-byte structured capsule
//   (48-hex ciphertext -> 78-char OMNI-SEAL-V1 token), deterministic Merkle
//   chaining across ledger rows, and zero-allocation SHA-256 state rounds.
// =============================================================================

//! Pure zero-dep ALGO-02 Scripture cipher (OMNI-SEAL-V1 TESTING) and study engine.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Constants, Domain Prefixes & Data Structures )
// =============================================================================

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Canonical module identifier emitted by Track 7 telemetry.
pub const SCRIPTURE_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.scripture";

/// Canonical prefix for authenticated metadata seals (`OMNI-SEAL-V1:<tag16>:<ct48>`).
pub const SEAL_PREFIX: &str = "OMNI-SEAL-V1";

/// Expected character length of a sealed `OMNI-SEAL-V1:<16hex>:<48hex>` token.
pub const SEAL_TOKEN_LEN: usize = 78;

/// Lifecycle maturity label for the V1 cipher while V2 is in alignment.
pub const SEAL_MATURITY: &str = "V1-TESTING";

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
    0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
    0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
    0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
    0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
    0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

const SHA256_H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
    0x5be0cd19,
];

/// Balanced-ternary 243-stride hypercube address resolved for a verse or chord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CubeCoord {
    /// 1-based canonical Scripture ordinal (`1..=31102`, or `0` for custom/synth).
    pub ordinal: usize,
    /// Stride cell `low = (ordinal - 1) % 243` inside the 243 hypercube.
    pub low: usize,
    /// High plane `high = (ordinal - 1) / 243`.
    pub high: usize,
    /// Compact coordinate tag (`C<high>.<low>[<trits>]`).
    pub label: String,
}

/// Loaded offline verse (or multi-verse chord) containing ASCII text and coords.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedWitness {
    /// Canonical citation string (`Book C:V` or `+`-joined chord).
    pub reference: String,
    /// Normalized pure 7-bit ASCII verse text (BOM/CRLF/footnote cleaned).
    pub text: String,
    /// Resolved hypercube coordinate tag (`C<high>.<low>...`).
    pub coord: CubeCoord,
}

/// Complete seal output returned by [`seal_metadata_payload`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedToken {
    /// Authenticated ASCII seal token (`OMNI-SEAL-V1:<16hex>:<48hex>`).
    pub token: String,
    /// 64-hex SHA-256 pair commitment digest (`H_pair`).
    pub pair_hash: String,
    /// Resolved KJV hypercube label (`C<high>.<low>...`).
    pub kjv_coord: String,
    /// Resolved WEB hypercube label (`C<high>.<low>...`).
    pub web_coord: String,
}

/// Single append-only seal record persisted inside `scripture_hash_ledger.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerEntry {
    /// 1-based monotonic sequence index.
    pub seq: usize,
    /// Canonical file ID (`omnicode.trackN...`).
    pub file_id: String,
    /// Workspace-relative file path.
    pub file_path: String,
    /// Architectural grouping tag (`track0.root.contract`, etc.).
    pub group_tag: String,
    /// KJV Anchor (`0`) citation or chord.
    pub kjv_ref: String,
    /// WEB Light (`+1`) citation or chord.
    pub web_ref: String,
    /// KJV hypercube label.
    pub kjv_coord: String,
    /// WEB hypercube label.
    pub web_coord: String,
    /// Governing engineering principle bridging both witnesses.
    pub principle: String,
    /// 64-hex `H_pair` digest.
    pub pair_hash: String,
    /// 64-hex running Merkle `chain_hash = SHA256(prev_chain || "|" || pair_hash)`.
    pub chain_hash: String,
    /// Authenticated `OMNI-SEAL-V1:...` capsule token.
    pub seal: String,
}

/// Learned architectural group summary aggregated across [`LedgerEntry`] rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LearnedGroup {
    /// Group tag name.
    pub name: String,
    /// Number of sealed member files in this cluster.
    pub member_count: usize,
    /// Cumulative SHA-256 chain across group members.
    pub group_chain_hash: String,
    /// Comma/list of distinct Bible books anchoring this code group.
    pub books: Vec<String>,
    /// Comma/list of member `file_id` values.
    pub files: Vec<String>,
    /// Minimum/maximum hypercube index span across group witnesses.
    pub cube_span: String,
}

/// Persistent ALGO-02 hash ledger and code-group affinity state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScriptureLedger {
    /// Schema/algorithm revision (`ALGO-02`).
    pub algorithm: String,
    /// Latest chain digest (all-zero genesis when empty).
    pub chain_head: String,
    /// Ordered append-only seal records.
    pub entries: Vec<LedgerEntry>,
    /// Derived learned group clusters sorted deterministically by group name.
    pub groups: Vec<LearnedGroup>,
}

/// Matching verse pair returned by offline [`study_scripture`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudyHit {
    /// Global ordinal (`1..=31102`).
    pub ordinal: usize,
    /// Canonical `Book C:V` reference.
    pub reference: String,
    /// Normalized ASCII KJV verse text.
    pub kjv_text: String,
    /// Normalized ASCII WEB verse text.
    pub web_text: String,
    /// Hypercube coordinate summary (`C<high>.<low>`).
    pub coord: String,
    /// True if already cited inside the active ledger.
    pub already_claimed: bool,
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( FIPS 180-4 SHA-256, Track 3 Loader, OMNI-SEAL-V1 TESTING & Ledger Engine )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Zero-Dependency FIPS 180-4 SHA-256 Core
// -----------------------------------------------------------------------------

/// Computes raw 32-byte FIPS 180-4 SHA-256 digest of `input`.
pub fn sha256_bytes(input: &[u8]) -> [u8; 32] {
    let mut state = SHA256_H0;
    let bit_len = (input.len() as u64).wrapping_mul(8);

    let full_blocks = input.len() / 64;
    for blk_idx in 0..full_blocks {
        let off = blk_idx * 64;
        compress_block(&mut state, &input[off..off + 64]);
    }

    let rem = &input[full_blocks * 64..];
    let mut tail = [0u8; 128];
    tail[..rem.len()].copy_from_slice(rem);
    tail[rem.len()] = 0x80;

    let total_tail_blocks = if rem.len() < 56 { 1 } else { 2 };
    let len_off = total_tail_blocks * 64 - 8;
    tail[len_off..len_off + 8].copy_from_slice(&bit_len.to_be_bytes());

    compress_block(&mut state, &tail[..64]);
    if total_tail_blocks == 2 {
        compress_block(&mut state, &tail[64..128]);
    }

    let mut out = [0u8; 32];
    for (i, word) in state.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Computes lowercase 64-character hexadecimal SHA-256 digest of `input`.
pub fn sha256_hex(input: &[u8]) -> String {
    encode_hex(&sha256_bytes(input))
}

/// Compresses one 512-bit message block into `state`.
fn compress_block(state: &mut [u32; 8], block: &[u8]) {
    let mut w = [0u32; 64];
    for (i, word) in w.iter_mut().take(16).enumerate() {
        let j = i * 4;
        *word = u32::from_be_bytes([block[j], block[j + 1], block[j + 2], block[j + 3]]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
    }

    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ ((!e) & g);
        let t1 = h
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(SHA256_K[i])
            .wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let t2 = s0.wrapping_add(maj);

        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }

    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
    state[5] = state[5].wrapping_add(f);
    state[6] = state[6].wrapping_add(g);
    state[7] = state[7].wrapping_add(h);
}

/// Encodes `bytes` as lowercase hex ASCII.
pub fn encode_hex(bytes: &[u8]) -> String {
    const LUT: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(LUT[(b >> 4) as usize] as char);
        out.push(LUT[(b & 0x0f) as usize] as char);
    }
    out
}

/// Decodes even-length hex ASCII string into byte vector.
pub fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    let bytes = hex.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return Err("Hex payload has odd character count".to_string());
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for &pair in bytes.as_chunks::<2>().0 {
        let hi = hex_nibble(pair[0])?;
        let lo = hex_nibble(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(format!("Invalid hex character 0x{b:02X}")),
    }
}

/// Constant-time equal-length slice equality check preventing timing leakage.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Track 3/4 Scripture Discovery, Verse Loader & Hypercube
// -----------------------------------------------------------------------------

/// Discovers the offline Track 3 (or legacy Track 4) Scripture store on disk.
///
/// Checks `OMNICODE_SCRIPTURE_DIR` (if set and existing), then runs two passes
/// over ancestors of CWD and `CARGO_MANIFEST_DIR`: first preferring clean-room
/// `<TRACK 3> : {Storage, VFS & Grounded Memory}/bedrock/scripture`, then
/// falling back to legacy `<TRACK 4> : {Variable Storage & Episodic Memory}/scripture`.
pub fn discover_scripture_root() -> Option<PathBuf> {
    if let Ok(explicit) = env::var("OMNICODE_SCRIPTURE_DIR") {
        let p = PathBuf::from(explicit);
        if p.join("KJV").is_dir() && p.join("WEB").is_dir() {
            return Some(p);
        }
    }

    let t3_rel = "<TRACK 3> : {Storage, VFS & Grounded Memory}/bedrock/scripture";
    let t4_rel = "<TRACK 4> : {Variable Storage & Episodic Memory}/scripture";
    let mut seeds = Vec::new();
    if let Ok(cwd) = env::current_dir() {
        seeds.push(cwd);
    }
    seeds.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));

    for rel in [t3_rel, t4_rel] {
        for start in &seeds {
            for anc in start.ancestors() {
                for candidate in [anc.join(rel), anc.join("omnicode").join(rel)] {
                    if candidate.join("KJV").is_dir() && candidate.join("WEB").is_dir() {
                        return Some(candidate);
                    }
                }
            }
        }
    }
    None
}

/// Discovers default Track 7 ledger path `validator/ledger/scripture_hash_ledger.toml`.
pub fn discover_default_ledger_path() -> Option<PathBuf> {
    let rel = "validator/ledger/scripture_hash_ledger.toml";
    let mut seeds = Vec::new();
    if let Ok(cwd) = env::current_dir() {
        seeds.push(cwd);
    }
    seeds.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));

    for start in seeds {
        for anc in start.ancestors() {
            for cand in [
                anc.join(rel),
                anc.join(
                    "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}",
                )
                .join(rel),
                anc.join(
                    "omnicode/<TRACK 7> : {Toolchain, Validation, Ops & Publishing}",
                )
                .join(rel),
            ] {
                if cand.is_file() {
                    return Some(cand);
                }
            }
        }
    }
    None
}

/// Computes canonical 243-stride balanced ternary coordinate metadata from `ordinal`.
pub fn coord_from_ordinal(ordinal: usize) -> CubeCoord {
    if ordinal == 0 {
        return CubeCoord {
            ordinal: 0,
            low: 0,
            high: 0,
            label: "C0.0[00000]".to_string(),
        };
    }
    let idx0 = ordinal - 1;
    let high = idx0 / 243;
    let low = idx0 % 243;

    let mut n = low;
    let mut trits = ['0'; 5];
    for pos in (0..5).rev() {
        let r = n % 3;
        n /= 3;
        trits[pos] = match r {
            0 => '-',
            1 => '0',
            _ => '+',
        };
    }
    let trit_str: String = trits.iter().collect();
    CubeCoord {
        ordinal,
        low,
        high,
        label: format!("C{high}.{low}[{trit_str}]"),
    }
}

/// Strips BOM, `\r`, `{...}` WEB marginal notes, smart punctuation, and multi-spaces
/// to produce a deterministic 7-bit printable ASCII comparison string.
pub fn normalize_verse_text(raw: &str) -> String {
    let cleaned = raw
        .trim_start_matches('\u{feff}')
        .replace("\r\n", " ")
        .replace(['\r', '\n'], " ");

    let mut no_notes = String::with_capacity(cleaned.len());
    let mut depth = 0usize;
    for ch in cleaned.chars() {
        match ch {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ if depth == 0 => {
                let ascii = match ch {
                    '\u{2018}' | '\u{2019}' => '\'',
                    '\u{201C}' | '\u{201D}' => '"',
                    '\u{2013}' | '\u{2014}' => '-',
                    c if c.is_ascii() => c,
                    _ => ' ',
                };
                no_notes.push(ascii);
            }
            _ => {}
        }
    }

    let mut collapsed = String::with_capacity(no_notes.len());
    let mut prev_space = true;
    for ch in no_notes.chars() {
        let is_sp = ch.is_ascii_whitespace();
        if is_sp {
            if !prev_space {
                collapsed.push(' ');
            }
            prev_space = true;
        } else {
            collapsed.push(ch);
            prev_space = false;
        }
    }
    collapsed.trim().to_string()
}

/// Parses one citation string (`"Proverbs 22:28"`, `"1 Thessalonians 5:21"`) into
/// normalized `(book, chapter, verse)`.
pub fn parse_single_citation(citation: &str) -> Result<(String, usize, usize), String> {
    let trimmed = citation.trim();
    let (book_raw, cv) = trimmed
        .rsplit_once(' ')
        .ok_or_else(|| format!("Invalid Scripture reference '{citation}' (expected Book C:V)"))?;
    let (chap_s, verse_s) = cv
        .split_once(':')
        .ok_or_else(|| format!("Invalid chapter:verse '{cv}' in '{citation}'"))?;
    let chap: usize = chap_s
        .trim()
        .parse()
        .map_err(|_| format!("Invalid chapter number '{chap_s}'"))?;
    let verse: usize = verse_s
        .trim()
        .parse()
        .map_err(|_| format!("Invalid verse number '{verse_s}'"))?;
    let book = canonicalize_book_name(book_raw);
    Ok((book, chap, verse))
}

fn canonicalize_book_name(raw: &str) -> String {
    let norm = raw.trim().replace('_', " ");
    match norm.as_str() {
        "Psalm" => "Psalms".to_string(),
        _ => norm,
    }
}

fn book_to_dir_candidates(canonical_book: &str) -> Vec<String> {
    let mut out = vec![canonical_book.replace(' ', "_")];
    if canonical_book == "Psalms" {
        out.push("Psalm".to_string());
    }
    out
}

/// Resolves exact verse text + hypercube coordinate for single or `+`-joined chord
/// citation (`"KJV"` or `"WEB"`) from `scripture_root`.
pub fn load_witness_from_store(
    scripture_root: &Path,
    translation: &str,
    citation: &str,
) -> Result<LoadedWitness, String> {
    let parts: Vec<&str> = citation
        .split('+')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return Err("Empty Scripture citation".to_string());
    }

    let mut texts = Vec::with_capacity(parts.len());
    let mut canon_refs = Vec::with_capacity(parts.len());
    let mut first_ord = 0usize;

    let trans_dir = scripture_root.join(translation);
    let idx_path = scripture_root
        .join("indexes")
        .join("parallel")
        .join("ordinal")
        .join("parallel-ordinal-index.csv");
    let ord_map = if idx_path.is_file() {
        load_ordinal_lookup(&idx_path).ok()
    } else {
        None
    };

    for (idx, part) in parts.iter().enumerate() {
        let (book, chap, verse) = parse_single_citation(part)?;
        canon_refs.push(format!("{book} {chap}:{verse}"));

        let mut loaded_text = None;
        for dir_name in book_to_dir_candidates(&book) {
            let vp = trans_dir
                .join(&dir_name)
                .join(format!("Chapter_{chap}"))
                .join(format!("Verse_{verse}.txt"));
            if let Ok(raw) = fs::read_to_string(&vp) {
                loaded_text = Some(normalize_verse_text(&raw));
                break;
            }
        }
        let text = loaded_text.ok_or_else(|| {
            format!(
                "Verse not found in offline {translation} store: {book} {chap}:{verse}"
            )
        })?;
        texts.push(text);

        if idx == 0
            && let Some(ref map) = ord_map
        {
            first_ord = lookup_ordinal_for(map, &book, chap, verse).unwrap_or(0);
        }
    }

    let coord = if first_ord > 0 {
        coord_from_ordinal(first_ord)
    } else {
        let digest = sha256_bytes(canon_refs.join(" + ").as_bytes());
        let pseudo_ord =
            (u16::from_be_bytes([digest[0], digest[1]]) as usize % 31102) + 1;
        coord_from_ordinal(pseudo_ord)
    };

    Ok(LoadedWitness {
        reference: canon_refs.join(" + "),
        text: texts.join(" + "),
        coord,
    })
}

type OrdinalKey = (String, usize, usize);

fn load_ordinal_lookup(csv_path: &Path) -> Result<Vec<(OrdinalKey, usize)>, String> {
    let raw = fs::read_to_string(csv_path)
        .map_err(|e| format!("Failed to read CSV index {}: {e}", csv_path.display()))?;
    let mut rows = Vec::with_capacity(31105);
    for (i, line) in raw.lines().enumerate() {
        if i == 0 || line.trim().is_empty() {
            continue;
        }
        let fields = parse_csv_prefix(line, 4);
        if fields.len() < 4 {
            continue;
        }
        let Ok(ord) = fields[0].trim().parse::<usize>() else {
            continue;
        };
        let book = canonicalize_book_name(&fields[1]);
        let Ok(ch) = fields[2].trim().parse::<usize>() else {
            continue;
        };
        let Ok(vs) = fields[3].trim().parse::<usize>() else {
            continue;
        };
        rows.push(((book, ch, vs), ord));
    }
    Ok(rows)
}

fn lookup_ordinal_for(
    rows: &[(OrdinalKey, usize)],
    book: &str,
    chap: usize,
    verse: usize,
) -> Option<usize> {
    rows.iter().find_map(|((b, c, v), ord)| {
        let match_book = b == book
            || (book == "Psalms" && b == "Psalm")
            || (book == "Psalm" && b == "Psalms");
        (match_book && *c == chap && *v == verse).then_some(*ord)
    })
}

/// Parses CSV row fields handling doubled `""` quotes inside quoted columns.
pub fn parse_csv_row(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let bytes = line.as_bytes();
    let mut in_quote = false;
    let mut i = 0usize;

    while i < bytes.len() {
        let b = bytes[i];
        if in_quote {
            if b == b'"' {
                if i + 1 < bytes.len() && bytes[i + 1] == b'"' {
                    cur.push('"');
                    i += 2;
                    continue;
                }
                in_quote = false;
            } else {
                cur.push(b as char);
            }
        } else if b == b'"' {
            in_quote = true;
        } else if b == b',' {
            out.push(std::mem::take(&mut cur));
        } else if b != b'\r' {
            cur.push(b as char);
        }
        i += 1;
    }
    out.push(cur);
    out
}

fn parse_csv_prefix(line: &str, max_cols: usize) -> Vec<String> {
    let mut out = Vec::with_capacity(max_cols);
    let mut cur = String::new();
    for b in line.bytes() {
        if b == b',' {
            out.push(std::mem::take(&mut cur));
            if out.len() >= max_cols {
                break;
            }
        } else if b != b'"' && b != b'\r' {
            cur.push(b as char);
        }
    }
    if out.len() < max_cols {
        out.push(cur);
    }
    out
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: OMNI-SEAL-V1 Key Derivation, Encryption & Decryption
// -----------------------------------------------------------------------------

fn derive_witness_keys(
    kjv: &LoadedWitness,
    web: &LoadedWitness,
    file_id: &str,
    group_tag: &str,
    principle: &str,
) -> ([u8; 32], [u8; 32], [u8; 32]) {
    let mut enc_in = Vec::new();
    enc_in.extend_from_slice(b"OMNI:KJV:ANCHOR:0:");
    enc_in.extend_from_slice(kjv.reference.as_bytes());
    enc_in.push(b'|');
    enc_in.extend_from_slice(kjv.text.as_bytes());
    enc_in.push(b'|');
    enc_in.extend_from_slice(kjv.coord.label.as_bytes());
    let k_enc = sha256_bytes(&enc_in);

    let mut dec_in = Vec::new();
    dec_in.extend_from_slice(b"OMNI:WEB:LIGHT:+1:");
    dec_in.extend_from_slice(web.reference.as_bytes());
    dec_in.push(b'|');
    dec_in.extend_from_slice(web.text.as_bytes());
    dec_in.push(b'|');
    dec_in.extend_from_slice(web.coord.label.as_bytes());
    let k_dec = sha256_bytes(&dec_in);

    let mut pair_in = Vec::new();
    pair_in.extend_from_slice(&k_enc);
    pair_in.extend_from_slice(&k_dec);
    pair_in.extend_from_slice(file_id.as_bytes());
    pair_in.push(b'|');
    pair_in.extend_from_slice(group_tag.as_bytes());
    pair_in.push(b'|');
    pair_in.extend_from_slice(principle.trim().as_bytes());
    let h_pair = sha256_bytes(&pair_in);

    (k_enc, k_dec, h_pair)
}

fn build_24byte_capsule(
    file_id: &str,
    group_tag: &str,
    kjv_ref: &str,
    web_ref: &str,
    principle: &str,
) -> [u8; 24] {
    let h_id = sha256_bytes(format!("id:{}", file_id.trim()).as_bytes());
    let h_grp = sha256_bytes(format!("grp:{}", group_tag.trim()).as_bytes());
    let h_kjv = sha256_bytes(format!("kjv:{}", kjv_ref.trim()).as_bytes());
    let h_web = sha256_bytes(format!("web:{}", web_ref.trim()).as_bytes());
    let h_prn = sha256_bytes(format!("prn:{}", principle.trim()).as_bytes());

    let mut cap = [0u8; 24];
    cap[0..6].copy_from_slice(&h_id[0..6]);
    cap[6..12].copy_from_slice(&h_grp[0..6]);
    cap[12..16].copy_from_slice(&h_kjv[0..4]);
    cap[16..20].copy_from_slice(&h_web[0..4]);
    cap[20..24].copy_from_slice(&h_prn[0..4]);
    cap
}

fn derive_stream_block(k_enc: &[u8; 32], k_dec: &[u8; 32], h_pair: &[u8; 32]) -> [u8; 24] {
    let mut s_in = Vec::with_capacity(84);
    s_in.extend_from_slice(k_enc);
    s_in.extend_from_slice(k_dec);
    s_in.extend_from_slice(&h_pair[0..16]);
    s_in.extend_from_slice(&0u32.to_be_bytes());
    let full = sha256_bytes(&s_in);
    let mut out = [0u8; 24];
    out.copy_from_slice(&full[0..24]);
    out
}

fn compute_mac_tag8(
    k_dec: &[u8; 32],
    k_enc: &[u8; 32],
    cipher: &[u8],
    file_id: &str,
) -> [u8; 8] {
    let mut m_in = Vec::new();
    m_in.extend_from_slice(k_dec);
    m_in.extend_from_slice(k_enc);
    m_in.extend_from_slice(cipher);
    m_in.extend_from_slice(file_id.as_bytes());
    let full = sha256_bytes(&m_in);
    let mut tag = [0u8; 8];
    tag.copy_from_slice(&full[0..8]);
    tag
}

/// Encrypts and authenticates a 24-byte metadata binding capsule under `(kjv, web)`
/// keys, returning [`SealedToken`] (`OMNI-SEAL-V1:<16hex>:<48hex>`).
pub fn seal_metadata_payload(
    kjv: &LoadedWitness,
    web: &LoadedWitness,
    file_id: &str,
    group_tag: &str,
    principle: &str,
) -> SealedToken {
    let (k_enc, k_dec, h_pair) = derive_witness_keys(kjv, web, file_id, group_tag, principle);
    let plain = build_24byte_capsule(
        file_id,
        group_tag,
        &kjv.reference,
        &web.reference,
        principle,
    );
    let stream = derive_stream_block(&k_enc, &k_dec, &h_pair);
    let mut cipher = [0u8; 24];
    for i in 0..24 {
        cipher[i] = plain[i] ^ stream[i];
    }
    let tag = compute_mac_tag8(&k_dec, &k_enc, &cipher, file_id);
    let token = format!("{SEAL_PREFIX}:{}:{}", encode_hex(&tag), encode_hex(&cipher));
    SealedToken {
        token,
        pair_hash: encode_hex(&h_pair),
        kjv_coord: kjv.coord.label.clone(),
        web_coord: web.coord.label.clone(),
    }
}

/// Validates syntax and decrypts/verifies an `OMNI-SEAL-V1` token in constant time
/// using live KJV + WEB witness texts and expected metadata fields.
pub fn unseal_metadata_payload(
    token: &str,
    kjv: &LoadedWitness,
    web: &LoadedWitness,
    file_id: &str,
    group_tag: &str,
    principle: &str,
) -> Result<[u8; 24], String> {
    let parts: Vec<&str> = token.trim().split(':').collect();
    if parts.len() != 3 || parts[0] != SEAL_PREFIX {
        return Err(format!(
            "Malformed seal token '{token}' (expected {SEAL_PREFIX}:<16hex>:<48hex>)"
        ));
    }
    let tag_bytes = decode_hex(parts[1])?;
    let cipher_bytes = decode_hex(parts[2])?;
    if tag_bytes.len() != 8 || cipher_bytes.len() != 24 {
        return Err(format!(
            "Invalid seal token field sizes (tag={}, cipher={})",
            tag_bytes.len(),
            cipher_bytes.len()
        ));
    }

    let (k_enc, k_dec, h_pair) = derive_witness_keys(kjv, web, file_id, group_tag, principle);
    let expected_tag = compute_mac_tag8(&k_dec, &k_enc, &cipher_bytes, file_id);
    if !constant_time_eq(&tag_bytes, &expected_tag) {
        return Err("OMNI-SEAL-V1 MAC authentication failed (verse/id/principle drift)".into());
    }

    let stream = derive_stream_block(&k_enc, &k_dec, &h_pair);
    let mut plain = [0u8; 24];
    for i in 0..24 {
        plain[i] = cipher_bytes[i] ^ stream[i];
    }

    let expected_plain = build_24byte_capsule(
        file_id,
        group_tag,
        &kjv.reference,
        &web.reference,
        principle,
    );
    if !constant_time_eq(&plain, &expected_plain) {
        return Err("OMNI-SEAL-V1 decrypted capsule does not match metadata fields".into());
    }

    Ok(plain)
}

/// Fast format check confirming `token` follows exact `OMNI-SEAL-V1:<16hex>:<48hex>`.
pub fn is_valid_seal_syntax(token: &str) -> bool {
    let t = token.trim();
    if t.len() != SEAL_TOKEN_LEN {
        return false;
    }
    let parts: Vec<&str> = t.split(':').collect();
    parts.len() == 3
        && parts[0] == SEAL_PREFIX
        && parts[1].len() == 16
        && parts[2].len() == 48
        && parts[1].bytes().all(|b| b.is_ascii_hexdigit())
        && parts[2].bytes().all(|b| b.is_ascii_hexdigit())
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.4: Growing Hash Ledger & Group Affinity Clustering
// -----------------------------------------------------------------------------

impl ScriptureLedger {
    /// Creates an empty ledger initialized with zero genesis `chain_head`.
    pub fn empty() -> Self {
        Self {
            algorithm: "ALGO-02".to_string(),
            chain_head: "0".repeat(64),
            entries: Vec::new(),
            groups: Vec::new(),
        }
    }

    /// Resolves known `group_tag` for `file_id` from ledger entries, if present.
    pub fn group_for_file_id(&self, file_id: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|e| e.file_id == file_id)
            .map(|e| e.group_tag.as_str())
    }

    /// Appends or idempotently updates a seal record while blocking any `(kjv, web)`
    /// pair collision across distinct `file_id`s, then recomputes Merkle chain + groups.
    pub fn mint_or_update(
        &mut self,
        file_id: &str,
        file_path: &str,
        group_tag: &str,
        kjv: &LoadedWitness,
        web: &LoadedWitness,
        principle: &str,
    ) -> Result<LedgerEntry, String> {
        for existing in &self.entries {
            if existing.kjv_ref == kjv.reference
                && existing.web_ref == web.reference
                && existing.file_id != file_id
            {
                return Err(format!(
                    "Duplicate (KJV={}, WEB={}) pair already claimed by '{}'",
                    kjv.reference, web.reference, existing.file_id
                ));
            }
        }

        let sealed = seal_metadata_payload(kjv, web, file_id, group_tag, principle);
        let new_entry = LedgerEntry {
            seq: 0,
            file_id: file_id.to_string(),
            file_path: file_path.to_string(),
            group_tag: group_tag.to_string(),
            kjv_ref: kjv.reference.clone(),
            web_ref: web.reference.clone(),
            kjv_coord: sealed.kjv_coord,
            web_coord: sealed.web_coord,
            principle: principle.to_string(),
            pair_hash: sealed.pair_hash,
            chain_hash: String::new(),
            seal: sealed.token,
        };

        if let Some(slot) = self.entries.iter_mut().find(|e| e.file_id == file_id) {
            *slot = new_entry;
        } else {
            self.entries.push(new_entry);
        }

        self.recompute_chains_and_groups();
        self.entries
            .iter()
            .find(|e| e.file_id == file_id)
            .cloned()
            .ok_or_else(|| "Internal ledger state lost entry after mint".to_string())
    }

    /// Recomputes monotonic `seq`, running SHA-256 `chain_hash`, and learned
    /// `[groups.*]` clusters deterministically across all entries.
    pub fn recompute_chains_and_groups(&mut self) {
        self.algorithm = "ALGO-02".to_string();
        let mut prev = "0".repeat(64);
        for (idx, entry) in self.entries.iter_mut().enumerate() {
            entry.seq = idx + 1;
            let next_chain = sha256_hex(format!("{prev}|{}", entry.pair_hash).as_bytes());
            entry.chain_hash = next_chain.clone();
            prev = next_chain;
        }
        self.chain_head = prev;

        let mut group_names: Vec<String> = self
            .entries
            .iter()
            .map(|e| e.group_tag.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        group_names.sort();

        let mut learned = Vec::with_capacity(group_names.len());
        for gname in group_names {
            let members: Vec<&LedgerEntry> = self
                .entries
                .iter()
                .filter(|e| e.group_tag == gname)
                .collect();
            let mut g_chain = "0".repeat(64);
            let mut books = BTreeSet::new();
            let mut files = Vec::with_capacity(members.len());
            let mut cubes = Vec::new();

            for m in &members {
                g_chain = sha256_hex(format!("{g_chain}|{}", m.pair_hash).as_bytes());
                files.push(m.file_id.clone());
                for r in [&m.kjv_ref, &m.web_ref] {
                    for part in r.split('+') {
                        if let Ok((bk, _, _)) = parse_single_citation(part) {
                            books.insert(bk);
                        }
                    }
                }
                for clab in [&m.kjv_coord, &m.web_coord] {
                    if let Some(cnum) = parse_cube_index(clab) {
                        cubes.push(cnum);
                    }
                }
            }

            let span = if let (Some(&lo), Some(&hi)) = (cubes.iter().min(), cubes.iter().max()) {
                format!("C{lo}..C{hi}")
            } else {
                "C0..C0".to_string()
            };

            learned.push(LearnedGroup {
                name: gname,
                member_count: members.len(),
                group_chain_hash: g_chain,
                books: books.into_iter().collect(),
                files,
                cube_span: span,
            });
        }
        self.groups = learned;
    }

    /// Parses passive Rev 5 TOML `scripture_hash_ledger.toml` bytes.
    pub fn from_toml_bytes(raw: &[u8]) -> Result<Self, String> {
        let text = std::str::from_utf8(raw).map_err(|e| format!("Invalid UTF-8 ledger: {e}"))?;
        let mut ledger = Self::empty();
        let mut cur_seal: Option<LedgerEntry> = None;
        let mut in_seals = false;

        for line in text.lines() {
            let t = line.trim();
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            if t == "[[seals]]" {
                if let Some(done) = cur_seal.take() {
                    ledger.entries.push(done);
                }
                in_seals = true;
                cur_seal = Some(LedgerEntry {
                    seq: 0,
                    file_id: String::new(),
                    file_path: String::new(),
                    group_tag: String::new(),
                    kjv_ref: String::new(),
                    web_ref: String::new(),
                    kjv_coord: String::new(),
                    web_coord: String::new(),
                    principle: String::new(),
                    pair_hash: String::new(),
                    chain_hash: String::new(),
                    seal: String::new(),
                });
                continue;
            }
            if t.starts_with('[') {
                if let Some(done) = cur_seal.take() {
                    ledger.entries.push(done);
                }
                in_seals = false;
                continue;
            }
            if !in_seals {
                continue;
            }
            let Some((k, v_raw)) = t.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = unquote_toml_str(v_raw.trim());
            if let Some(ref mut e) = cur_seal {
                match key {
                    "seq" => e.seq = val.parse().unwrap_or(0),
                    "file_id" => e.file_id = val,
                    "file_path" => e.file_path = val,
                    "group_tag" => e.group_tag = val,
                    "kjv_ref" => e.kjv_ref = val,
                    "web_ref" => e.web_ref = val,
                    "kjv_coord" => e.kjv_coord = val,
                    "web_coord" => e.web_coord = val,
                    "principle" => e.principle = val,
                    "pair_hash" => e.pair_hash = val,
                    "chain_hash" => e.chain_hash = val,
                    "seal" => e.seal = val,
                    _ => {}
                }
            }
        }
        if let Some(done) = cur_seal.take() {
            ledger.entries.push(done);
        }
        ledger.recompute_chains_and_groups();
        Ok(ledger)
    }

    /// Serializes ledger into a valid Rev 5 `<= 100`-col passive TOML artifact.
    pub fn to_toml_string(&self) -> String {
        let mut out = String::new();
        out.push_str(
            "# ==============================================================================\n",
        );
        out.push_str("# BLOCK 1: METADATA BLOCK\n");
        out.push_str(
            "# ( ALGO-02 Growing KJV/WEB Dual-Witness Hash & Code-Grouping Ledger )\n",
        );
        out.push_str(
            "# ==============================================================================\n",
        );
        out.push_str("# @project       OmniCode Framework / MillenniumOS\n");
        out.push_str("# @id            omnicode.track7.validator.ledger.scripture_hashes\n");
        out.push_str("# @interface_rev Rev 5\n");
        out.push_str("# @passivity     wx_safe\n");
        out.push_str(
            "# @maturity      OMNI-SEAL-V1 (TESTING -- V2 stability-aware hash in alignment)\n\n",
        );
        out.push_str(
            "# ==============================================================================\n",
        );
        out.push_str("# BLOCK 2: OPENING BLOCK\n");
        out.push_str(
            "# ==============================================================================\n",
        );
        out.push_str("[ledger]\n");
        out.push_str(&format!("algorithm = \"{}\"\n", escape_toml(&self.algorithm)));
        out.push_str("seal_maturity = \"V1_TESTING\"\n");
        out.push_str(&format!("entry_count = {}\n", self.entries.len()));
        out.push_str(&format!("group_count = {}\n", self.groups.len()));
        out.push_str(&format!(
            "chain_head = \"{}\"\n\n",
            escape_toml(&self.chain_head)
        ));
        out.push_str(
            "# ==============================================================================\n",
        );
        out.push_str("# BLOCK 3: BODY BLOCK\n");
        out.push_str(
            "# ==============================================================================\n",
        );
        for e in &self.entries {
            out.push_str("[[seals]]\n");
            out.push_str(&format!("seq = {}\n", e.seq));
            out.push_str(&format!("file_id = \"{}\"\n", escape_toml(&e.file_id)));
            out.push_str(&format!("file_path = \"{}\"\n", escape_toml(&e.file_path)));
            out.push_str(&format!("group_tag = \"{}\"\n", escape_toml(&e.group_tag)));
            out.push_str(&format!("kjv_ref = \"{}\"\n", escape_toml(&e.kjv_ref)));
            out.push_str(&format!("web_ref = \"{}\"\n", escape_toml(&e.web_ref)));
            out.push_str(&format!("kjv_coord = \"{}\"\n", escape_toml(&e.kjv_coord)));
            out.push_str(&format!("web_coord = \"{}\"\n", escape_toml(&e.web_coord)));
            out.push_str(&format!("principle = \"{}\"\n", escape_toml(&e.principle)));
            out.push_str(&format!("pair_hash = \"{}\"\n", escape_toml(&e.pair_hash)));
            out.push_str(&format!("chain_hash = \"{}\"\n", escape_toml(&e.chain_hash)));
            out.push_str(&format!("seal = \"{}\"\n\n", escape_toml(&e.seal)));
        }
        for g in &self.groups {
            let sec = g.name.replace(|c: char| !c.is_ascii_alphanumeric() && c != '_', "_");
            out.push_str(&format!("[groups.{sec}]\n"));
            out.push_str(&format!("member_count = {}\n", g.member_count));
            out.push_str(&format!("cube_span = \"{}\"\n", escape_toml(&g.cube_span)));
            out.push_str(&format!(
                "group_chain_hash = \"{}\"\n",
                escape_toml(&g.group_chain_hash)
            ));
            out.push_str(&format!(
                "books = [\n{}\n]\n",
                g.books
                    .iter()
                    .map(|b| format!("  \"{}\",", escape_toml(b)))
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
            out.push_str(&format!(
                "files = [\n{}\n]\n\n",
                g.files
                    .iter()
                    .map(|f| format!("  \"{}\",", escape_toml(f)))
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
        }
        out.push_str(
            "# ==============================================================================\n",
        );
        out.push_str("# BLOCK 4: AUDIT PROCEDURES BLOCK\n");
        out.push_str(
            "# ==============================================================================\n",
        );
        out.push_str("[audit.ledger]\n");
        out.push_str(&format!("expected_entries = {}\n", self.entries.len()));
        out.push_str(&format!("expected_groups = {}\n\n", self.groups.len()));
        out.push_str(
            "# ==============================================================================\n",
        );
        out.push_str("# BLOCK 5: CLOSING BLOCK\n");
        out.push_str(
            "# ==============================================================================\n",
        );
        out.push_str("[closing.seal]\n");
        out.push_str("t4_state = \"+1:PROCEED\"\n");
        out.push_str("status = \"ALGO02_V1_TESTING_ACTIVE\"\n");
        out
    }
}

fn parse_cube_index(label: &str) -> Option<usize> {
    let rest = label.strip_prefix('C')?;
    let (high_s, _) = rest.split_once('.')?;
    high_s.parse().ok()
}

fn unquote_toml_str(s: &str) -> String {
    if let Some(inner) = s.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        inner.replace("\\\"", "\"")
    } else {
        s.to_string()
    }
}

fn escape_toml(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.5: Offline Scripture Study & Reflection Query Engine
// -----------------------------------------------------------------------------

/// Searches offline `parallel-ordinal-index.csv` (Track 3 bedrock or fallback)
/// for `query` matches in citation, KJV text, or WEB text, flagging ledger claims.
pub fn study_scripture(
    scripture_root: &Path,
    query: &str,
    limit: usize,
    ledger: Option<&ScriptureLedger>,
) -> Result<Vec<StudyHit>, String> {
    let csv_path = scripture_root
        .join("indexes")
        .join("parallel")
        .join("ordinal")
        .join("parallel-ordinal-index.csv");
    let raw = fs::read_to_string(&csv_path)
        .map_err(|e| format!("Failed to read CSV index {}: {e}", csv_path.display()))?;

    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return Err("Study query cannot be empty".to_string());
    }

    let mut claimed = BTreeSet::new();
    if let Some(ldg) = ledger {
        for e in &ldg.entries {
            for r in [&e.kjv_ref, &e.web_ref] {
                for part in r.split('+') {
                    claimed.insert(part.trim().to_string());
                }
            }
        }
    }

    let cap = limit.clamp(1, 50);
    let mut hits = Vec::new();
    for (idx, line) in raw.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols = parse_csv_row(line);
        if cols.len() < 9 {
            continue;
        }
        let ord: usize = cols[0].trim().parse().unwrap_or(0);
        let book = canonicalize_book_name(&cols[1]);
        let ch = cols[2].trim();
        let vs = cols[3].trim();
        let reference = format!("{book} {ch}:{vs}");
        let kjv_text = normalize_verse_text(&cols[7]);
        let web_text = normalize_verse_text(&cols[8]);

        if reference.to_ascii_lowercase().contains(&needle)
            || kjv_text.to_ascii_lowercase().contains(&needle)
            || web_text.to_ascii_lowercase().contains(&needle)
        {
            let coord = coord_from_ordinal(ord).label;
            let already_claimed = claimed.contains(&reference);
            hits.push(StudyHit {
                ordinal: ord,
                reference,
                kjv_text,
                web_text,
                coord,
                already_claimed,
            });
            if hits.len() >= cap {
                break;
            }
        }
    }
    Ok(hits)
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Cryptographic Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

/// Verifies NIST FIPS 180-4 SHA-256 vector, `OMNI-SEAL-V1` encrypt/decrypt,
/// tamper rejection, and ledger collision rejection cleanly in memory.
pub fn scripture_self_audit() -> Result<(), &'static str> {
    let abc = sha256_hex(b"abc");
    if abc != "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" {
        return Err("scripture self-audit failed: NIST SHA-256('abc') drifted");
    }

    let kjv = LoadedWitness {
        reference: "Proverbs 22:28".to_string(),
        text: "Remove not the ancient landmark, which thy fathers have set.".to_string(),
        coord: coord_from_ordinal(17034),
    };
    let web = LoadedWitness {
        reference: "Proverbs 24:3".to_string(),
        text: "Through wisdom a house is built; by understanding it is established;"
            .to_string(),
        coord: coord_from_ordinal(17080),
    };

    let sealed = seal_metadata_payload(
        &kjv,
        &web,
        "omnicode.probe.root",
        "probe.group",
        "Ancient bounds establish living wisdom",
    );
    if !is_valid_seal_syntax(&sealed.token) {
        return Err("scripture self-audit failed: sealed token syntax invalid");
    }
    if unseal_metadata_payload(
        &sealed.token,
        &kjv,
        &web,
        "omnicode.probe.root",
        "probe.group",
        "Ancient bounds establish living wisdom",
    )
    .is_err()
    {
        return Err("scripture self-audit failed: valid seal decryption failed");
    }

    let mut wrong_web = web.clone();
    wrong_web.reference = "Proverbs 1:7".to_string();
    if unseal_metadata_payload(
        &sealed.token,
        &kjv,
        &wrong_web,
        "omnicode.probe.root",
        "probe.group",
        "Ancient bounds establish living wisdom",
    )
    .is_ok()
    {
        return Err("scripture self-audit failed: wrong WEB reference accepted");
    }

    let mut ldg = ScriptureLedger::empty();
    if ldg
        .mint_or_update(
            "omnicode.probe.a",
            "a.toml",
            "probe.group",
            &kjv,
            &web,
            "principle",
        )
        .is_err()
    {
        return Err("scripture self-audit failed: first mint rejected");
    }
    if ldg
        .mint_or_update(
            "omnicode.probe.b",
            "b.toml",
            "probe.group",
            &kjv,
            &web,
            "principle",
        )
        .is_ok()
    {
        return Err("scripture self-audit failed: duplicate pair collision allowed");
    }

    Ok(())
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;

    fn fixture_pair() -> (LoadedWitness, LoadedWitness) {
        let kjv = LoadedWitness {
            reference: "Proverbs 16:11".to_string(),
            text: "A just weight and balance are the LORD's: all the weights of the bag are his \
                   work."
                .to_string(),
            coord: coord_from_ordinal(16856),
        };
        let web = LoadedWitness {
            reference: "1 Thessalonians 5:21".to_string(),
            text: "Test all things, and hold firmly that which is good.".to_string(),
            coord: coord_from_ordinal(29612),
        };
        (kjv, web)
    }

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (NIST Vectors, Round-Trip & Ledger Learning)
    // -------------------------------------------------------------------------

    #[test]
    fn test_scripture_sec1_always_pass_sha256_and_seal_round_trip() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let (kjv, web) = fixture_pair();
        let sealed = seal_metadata_payload(
            &kjv,
            &web,
            "omnicode.track0.cargo",
            "track0.root.build_rust",
            "Zero external weights calibrated against truth",
        );
        assert!(is_valid_seal_syntax(&sealed.token));
        let plain = unseal_metadata_payload(
            &sealed.token,
            &kjv,
            &web,
            "omnicode.track0.cargo",
            "track0.root.build_rust",
            "Zero external weights calibrated against truth",
        )
        .expect("decrypt must succeed");
        assert_eq!(plain.len(), 24);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Tamper Rejection & Collision Trap)
    // -------------------------------------------------------------------------

    #[test]
    fn test_scripture_sec2_never_fail_rejects_tamper_and_duplicate_pairs() {
        let (kjv, web) = fixture_pair();
        let sealed = seal_metadata_payload(&kjv, &web, "id.one", "grp.a", "law");
        let mut flipped = sealed.token.as_bytes().to_vec();
        let last = flipped.len() - 1;
        flipped[last] = if flipped[last] == b'0' { b'1' } else { b'0' };
        let bad_tok = String::from_utf8(flipped).unwrap();
        assert!(unseal_metadata_payload(&bad_tok, &kjv, &web, "id.one", "grp.a", "law").is_err());

        let mut ldg = ScriptureLedger::empty();
        ldg.mint_or_update("id.one", "a.toml", "grp.a", &kjv, &web, "law")
            .unwrap();
        assert!(
            ldg.mint_or_update("id.two", "b.toml", "grp.a", &kjv, &web, "law")
                .is_err()
        );
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (243-Stride Cube, Normalization & TOML Round-Trip)
    // -------------------------------------------------------------------------

    #[test]
    fn test_scripture_sec3_invariants_cube_coords_and_toml_persistence() {
        let c1 = coord_from_ordinal(1);
        assert_eq!(c1.low, 0);
        assert_eq!(c1.high, 0);
        assert_eq!(c1.label, "C0.0[-----]");

        let c244 = coord_from_ordinal(244);
        assert_eq!(c244.high, 1);
        assert_eq!(c244.low, 0);

        let cleaned = normalize_verse_text("\u{feff}In the beginning God{note}  created.\r\n");
        assert_eq!(cleaned, "In the beginning God created.");

        let (kjv, web) = fixture_pair();
        let mut ldg = ScriptureLedger::empty();
        ldg.mint_or_update("id.one", "a.toml", "grp.one", &kjv, &web, "law")
            .unwrap();
        let serialized = ldg.to_toml_string();
        assert!(serialized.is_ascii());
        assert!(serialized.contains("seal_maturity = \"V1_TESTING\""));
        assert!(serialized.contains("ALGO02_V1_TESTING_ACTIVE"));
        let reparsed = ScriptureLedger::from_toml_bytes(serialized.as_bytes()).unwrap();
        assert_eq!(reparsed.entries.len(), 1);
        assert_eq!(reparsed.groups.len(), 1);
        assert_eq!(reparsed.groups[0].books, vec!["1 Thessalonians", "Proverbs"]);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit & Track 3 Store Discovery Check)
    // -------------------------------------------------------------------------

    #[test]
    fn test_scripture_sec4_emergence_self_audit_and_track3_live_probe() {
        assert_eq!(SEAL_MATURITY, "V1-TESTING");
        assert!(scripture_self_audit().is_ok());
        assert!(is_scripture_ready());
        if let Some(root) = discover_scripture_root() {
            if env::var_os("OMNICODE_SCRIPTURE_DIR").is_none() {
                assert!(
                    root.to_string_lossy().contains("<TRACK 3>"),
                    "expected clean-room Track 3 scripture root, got {}",
                    root.display()
                );
                assert!(root.ends_with(Path::new("bedrock").join("scripture")));
            }
            let kjv = load_witness_from_store(&root, "KJV", "Proverbs 22:28").unwrap();
            let web = load_witness_from_store(&root, "WEB", "Proverbs 24:3").unwrap();
            let tok = seal_metadata_payload(&kjv, &web, "live.probe", "live.grp", "truth");
            assert!(
                unseal_metadata_payload(&tok.token, &kjv, &web, "live.probe", "live.grp", "truth")
                    .is_ok()
            );
        }
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe & Scripture Cipher Seal )
// =============================================================================

/// Returns `true` when [`scripture_self_audit`] succeeds cleanly.
pub fn is_scripture_ready() -> bool {
    scripture_self_audit().is_ok()
}
