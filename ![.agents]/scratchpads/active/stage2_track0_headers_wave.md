# Stage 2 Working Bench: Track 0 Include House Rev 5 & State-Machine Alignment

- **Coordinate:** `v0.1.3-dev` (`13% of Cycle 0 toward 1.0.0`)
- **Progress Status (`2026-12-16`):** `38/43` active Rev-5 Floor `0..4A` `.h` (`Floor 0` `9/9`
  `0xFF`, `Floor 1` `5/5`, `Floor 2A` `4/4`, `Floor 2B` `6/6` `0x1F` `+path.h`, `Floor 2C` `5/5`
  `0x0F` `+cube.h`, `Floor 3A` `4/4`, `Floor 4A` `5/5`) + `7/9` `.c` probes
  (`c_{prelude,chassis,sentinels,scan,trit,registers,capabilities}_test.c`; `45/45` aligned C files
  `5/5` `+1:STANDARD`, `V2-TRIADIC-HMAC96`); per-header Error ABI (`8` Rank-0 shard twins in
  `data/abi/error_codes/<floor>.{toml,tablet}` = `42` `[B.1..B.N]`<->`ROOM 3.1..3.N` sections,
  `258` exact C-branch-derived codes, strict `T4` weight bijection, `0` codes on `0xF6`/`0xFE` +
  pure Rank-1 `include/error_codes.toml` register & live `[watchman_policy]` in
  `verify/registry.toml`); `159` config valves + `82` axiom clamps across `10` tables; `60` ASM
  consts (`38/38` Floor `0..4A` + `5` + `6` coverage); `20/20` `.toml <-> .tablet` pairs (`40`
  files `5/5`, all `< 131,071 B`); `9/9` `make cmake-audit` (`5/5`); `57/57` CTest x3 (`171/171`
  GCC Debug, Clang Debug & GCC Release; `ninja -C target/cmake_track0 -n` no-op; `gen_config`
  `38/38` hdrs + `7/7` Twin-Rail `0:CATCH` hubs) + hardened Option A `143`-col Makefiles
  (`omnicode/Makefile` `521` lines & root `Makefile` `273` lines, `43` synced verbs, live
  `makefile-audit` `2/2` `0` err) + `make bare-metal` OK + `make playtest` (`38 hdr`, `13` trunks,
  `8` shards, `42` rooms, `258` codes, `checked=20`, all 5 Floor 2..4A hubs witnessed) +
  `make watchman-sync` (`42 hdrs`, `hash=0xAB0FA9D7`, `CLEAR` Ring 3) + `make gate-t0` &
  `make gate-t7` (`+1:PROCEED`); `9/9` Pass-2 `0` B (`4` Flr 4B `landmarks/` + `5` Flr 5
  `readers/`). **Wave A (`Floors 0..4A` Consolidation & Missing-Primitive Upgrade) COMPLETE
  (`2026-12-16`). Next up: Wave B (`Wave B.1: include/bedrock/integrity/`) per
  `./2026-12-15_pre_readers_bedrock_expansion_and_vaultfs_plan.md`.**
- **Scope:** Align all `38` active Floor `0..4A` C/C++/ASM headers (`include/bedrock/**/*.h`) and
  standalone C/C++ polyglot probes (`tests/unit/bedrock/*/*.c`) block by block (`1 -> 2 -> 3 -> 4
  -> 5`) against `<TRACK 7>/validator/templates/c/`, grow `include/error_codes.toml`, and upgrade
  tests into a proper quad-state `T4` + Tryte5 (`0xF3..0xFF`) finite state machine.
- **Relocated (`2026-12-10`):** Moved from `<TRACK 0>/include/STAGE2_WAVE_SCRATCH.md` into
  `.agents/scratchpads/active/stage2_track0_headers_wave.md` (disposable working bench).
- **Bedrock Board (`52` total = `43` active after Wave A `+scan/path.h` & `+trit/cube.h` + `9` `0`-byte):**
  - Floor 0 `prelude/` (`9/9` `0xFF`) + Floor 1 `chassis/` (`5/5` `0x0F`) + Floor 2A `sentinels/`
    (`4/4` `0x07`) + Floor 2B `scan/` (`6/6` `0x1F`) + Floor 2C `trit/` (`5/5` `0x0F`) + Floor 3A
    `registers/` (`4/4` `0x07`) + Floor 4A `capabilities/` (`5/5` `0x0F`) -- ALL Wave A COMPLETE
  - **Master Pre-Readers Expansion Blueprint (`./2026-12-15_pre_readers_bedrock_expansion_and_vaultfs_plan.md`):**
    - **Wave A (COMPLETE `2026-12-16`):** Floors `0..4A` consolidation & missing-primitive upgrade
      (`prelude/` endian hoist + `OMNI_EFIAPI` + `>4KB` copy + `u64` phys align + atomics/RISC-V
      `pause`, `chassis/` `512B` ladder + `16b` real-mode ID, `sentinels/` `0xF7` framing, `scan/`
      `+path.h`, `trit/` `+cube.h` + `6-trit` byte bridge, `registers/` callee/caller masks,
      `capabilities/` `ext_ready_mask64` + `@-10 dma`, cross-floor helper dedups).
    - **Wave B (Next):** 5 core passive top-level limbs (`integrity/`, `time/`, `vault/`
      [`+covenant.h`, `+scripture.h`, *Flip-the-Stone* `signet.h`], `isa/` [`+dar.h` +
      `ACADEMY_TRIAL`], `fs/` [`VaultFS`]) + 4 lean upper-perimeter limbs closing Bits `12..15`
      (`0x1000 std/` CS `stdlib`, `0x2000 embodiment/` Humanese body-in-house, `0x4000 sabbath/`
      zero-brick on/off rest, `0x8000 quarantine/` MSB negative-space catch + uncoerced
      choice/rejection & redemption).
    - **Wave C:** Floor 4B `landmarks/` (`8` headers `0x00..0x7F`: `types.h -> addresses.h ->
      firmware.h -> topology.h -> modules.h -> flight_recorder.h -> handoff.h -> landmarks.h`) +
      all 6 locked Pre-Wave traps & 4 Landmark CSRs (`@-1/-2/-4/-5`).
    - **Wave D:** Floor 5 `readers/` full domain hydration (`TOML` + `.tablet` + `.ofd`, `uint16_t`)
      + Floor 6 `bedrock.h` widened to `uint16_t` (`0xFFFF`, `16/16` accounted `DualRail16` limbs,
      zero unguarded bits, single consolidated `OMNI_BEDROCK_BIT_READERS` `0x0800`).
  - Current Disk Baseline (`52` total = `43` active + `9` `0`-byte `0:AWAIT` placeholders;
    `headers.cmake` `[A.2]`, `bedrock.h`, `readers.h`, `bedrock.rs`, and `omnicheck` keep
    `OMNI_BEDROCK_MASK_PASS1 == 0x3F` until Wave D closure).
- **Note:** Disposable Stage 2 working sheet in `.agents/scratchpads/active/`. Keep pure 7-bit
  ASCII (`<= 100` cols) and keep all `9` remaining Pass-2 headers `0`-byte until their wave opens.

---

## 1. Seven-Wave Bottom-Up Execution Order (Floor `0 -> 6`)

### Wave 2.0 -- Floor 0 Foundation (`floor0_prelude` | `7` headers + `1` C suite)

- [x] `bedrock/prelude/dialect.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`: `align=100%`, `20B` Flight
  Card + `Macro CPI- : Micro -SI` Twin-Rail Sandwich-Effect gate; ready for next leaf `attrs.h`)
- [x] `bedrock/prelude/attrs.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`: `align=100%`, `15` attrs +
  `20B` Flight Card + `0x03` cumulative baton relay; ready for next leaf `triad.h`)
- [x] `bedrock/prelude/triad.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`: `align=100%`, 4-Signal Quad +
  `20B` Flight Card + `0x07` cumulative Floor 0 baton; ready for next leaf `width.h`)
- [x] `bedrock/prelude/width.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,279` lines: `20B` Flight
  Card + scalar `{16,32,64}`b word / `{2,4,8,16}`B ptr rungs + `2:1` `{4,8,16,32,64,128}`-bit
  `<->` `{2,4,8,16,32,64}`-trit lane classifier `omni_width_{is_lane_bits,is_lane_trits,`
  `lane_trits_for_bits,bits_for_lane_trits}` + `0x0F` baton + single-rung corridor fix)
- [x] `bedrock/prelude/bytes.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,274` lines: `20B` Flight
  Card + `0x57` baton + `0x08` scrub lock + `OMNI_BEDROCK_HAS_GEN_CONFIG` parity + promoted 8
  zero-`<string.h>` primitives `copy_span_fixed`, `cstr_len`/`nlen`, `span_find_byte`/`span`,
  `is_ascii_hspace`, `trim_ascii_span`, `zero_bytes`)
- [x] `bedrock/prelude/trit_lift.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`: `align=100%`, `20B`
  Flight Card + `0x2F` bytes-free DAG baton + `0x08` `NULL_TRAP` lock + `EC_19..EC_20` + `0.5`
  B2/B3/B4/B5 look-backs; all `6/6` atomic Floor 0 leaves complete!)
- [x] `bedrock/prelude.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,625` lines: re-entrant
  `0x00..0x3F` split-guard hub, `9/64` coherent diamond DAG, `20B` Hub Flight Card, Sandwich-Effect
  `omni_prelude_execute()`, frontier-tip audit pruning cutting `-O0` per-test time from
  `2.57s-3.61s` to `1.64s-2.02s`, `EC_21..EC_22` in `include/error_codes.toml`)
- [x] `tests/unit/bedrock/prelude/c_prelude_test.c` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `843`
  lines: diamond progression `0x00->0xFF`, `SEALED` `0->1` latch, all `8` leaves + Hub `20B` Flight
  Card canaries, 8 promoted `bytes.h` primitives, `order.h` nospec & `width.h` `4..128b` lanes)
- [x] Gate: `Ring 3 (major)` `omnicheck fmt/c/rust/toml/seal` + `clangd` + `43/43` CTest + Cargo
  `--bins`/`unit`/`functional`/`integrated`/`system` + `verify/tripwires/{playtest_abi,watchman}.rs`
  (`5/5` `+1:STANDARD`: `10` schemas, `7` Floor 0 headers, `22`-card ledger, `7` Floor hubs=Ring 2)

### Wave 2.1 -- Floor 1 Silicon Chassis (`floor1_chassis` | `5` headers + `1` C suite)

- [x] `bedrock/chassis/target.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,351` lines: fixed 32/64b
  ptr + big-endian + ARMv8.2+ AES + `O(1)` packed `OMNI_ISA_CAP_MASK`, `8B`/`20B` Target PODs,
  quad-state `T4` + Twin-Rail `Macro CPI- : Micro -SI` Sandwich-Effect gate, `0x01` baton,
  `EC_23..EC_24` in `include/error_codes.toml`)
- [x] `bedrock/chassis/view.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,367` lines: `8B`/`20B`
  View PODs, `0xFFFF` poison traps preserving `0..65534` clamp compat, `VGA_TEXT >= 80` col guard,
  `omni_view_ideal_rows = 40` across `chassis` & `bedrock_config` twins, quad-state `T4` + Twin-Rail
  Sandwich-Effect gate, `0x02` baton, `EC_25..EC_26`; Stage 3 Rust parity queued for
  `bedrock/chassis/view.rs`)
- [x] `bedrock/chassis/cells.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,427` lines: `8B`/`20B`
  Cells PODs, discrete `{32,64,128}`B CL & `{8,16,32,64}`B SIMD clamps, zero-magic 9-line slab,
  `224`/`256`B RegBank stride & 6T SRAM math, quad-state `T4` + Twin-Rail Sandwich-Effect gate,
  `0x04` baton, `EC_27..EC_28`; Stage 3 Rust parity queued for `bedrock/chassis/cells.rs`)
- [x] `bedrock/chassis/probe.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,281` lines: `12B`
  `ChassisProbe` + `8B`/`20B` Probe PODs, `boot_tier` & `require_64bit` config valves, `0x08`
  baton over `0x07` leaves + `0x3F` prelude, deduplicated `edge_probe` & single-pass `flight_card`,
  `EC_29..EC_30`; Stage 3 Rust parity queued for `bedrock/chassis/probe.rs`)
- [x] `bedrock/chassis/chassis.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,437` lines: re-entrant
  `0x00..0x0F` split-guard hub, `9/16` coherent DAG, `8B`/`20B` Hub PODs, Frontier-Tip Audit
  Pruning at `0x08` tip, Sandwich-Effect `omni_chassis_execute()`, `EC_31..EC_32`)
- [x] `tests/unit/bedrock/chassis/c_chassis_test.c` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `707`
  lines: `6`-stage progression `0x00->0x01->0x05->0x07->0x0F->0x0F`, `SEALED` `0->1` latch, all `4`
  leaves + Hub `20B` Flight Card `+1/0/-1/-2` canary non-mutation, zero `bedrock.h` umbrella)
- [x] Append Floor 1 `MIN/IDEAL/MAX/TIER_NULL (0xFF)` & Hub fault cards (`EC_23..EC_32`, `32` total)
  to `include/error_codes.toml`
- [x] Gate: `Ring 3 (major)` `omnicheck fmt/c/rust/toml/seal` + `43/43` CTest + Cargo 4-tier &
  `verify/tripwires/{playtest_abi,watchman}.rs` (`12` Floor `0+1` C headers, `32`-card ledger)
- [x] Floor `0+1` Soundness Harmonization (`A+B+C+D`): Frontier-tip pruning & `macro_from_ground()`
  across all `7` Floor 0 headers (`O(14^5)` -> `O(6)`), `probe.h` `1x` prelude dedup + `O(1)`
  `sec1`, `12/12` `validate_cfg(NULL)->-1` / `SRC_CONFIG` / `SRC_DATA` / `CPI_TRIP` /
  `OMNI_BEDROCK_HAS_GEN_CONFIG` parity, and `include/registry.toml` `(80/100/121/143)` fix.

### Wave 2.2A -- Floor 2A Tryte5 Sentinels (`floor2_sentinels` | `4` headers + `1` C suite)

- [x] `bedrock/sentinels/codes.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,299` lines: `8B`/`20B`
  Codes PODs, `0x08` `NULL_LOCK` + `escape_policy` + `strict_null_trap` clamps, `13`-slot bijection,
  `O(1)` `sec1_always_pass`, `256`-octet sweep `edge_probe`, `macro_from_ground()`, Sandwich-Effect
  `omni_codes_execute()`, `0x01` baton, `EC_33..EC_34`; 2nd-look opt: `eval_byte_valid_` &
  `triad_gate_core_` cutting 255x validate + 7x->1x `sec2_never_fail`)
- [x] `bedrock/sentinels/dispatch.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,476` lines: `4B`
  `band_spec_t` + `8B`/`20B` Dispatch PODs, `0x08` `NULL_LOCK` + `trap_recovery_policy` +
  `strict_payload_halt` clamps, `13`-row zero-magic ROM LUT, `10` rec / `3` fatal, `ROOM 3.x` +
  token roundtrips, `eval_byte_valid_` + `triad_gate_core_`, Sandwich-Effect `execute`, `0x02`
  baton, `EC_35..EC_36`; dogfoods Floor 0 `omni_fixed_matches_lit` & `omni_trim_ascii_span`)
- [x] `bedrock/sentinels/table.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,548` lines: preserved
  `62B`/`834B` `SentinelSpec`/`SentinelTable` PODs + `8B`/`20B` Table PODs, `0x08` `NULL_LOCK` +
  `strict_seed_parity` + `scrub_on_zero` clamps, Floor 0 `bytes.h` (`omni_zero_bytes`) + Leaf 1
  `band_spec_at`/`seed_at` delegation, `O(1)` `entry_for_byte`, `0xFF` `-2:HALT` vs drift `-1`,
  Frontier-Tip `omni_table_flight_card_resolved_`, `omni_table_execute`, `0x04`/`0x07`, `EC_37..38`)
- [x] Pre-`sentinels.h` Cross-Folder Harmonization, Optimization & Sync:
  - `prelude.h`, `chassis/probe.h`, `chassis/chassis.h`: `triad_gate_core_` (`2x -> 1x` `sec2`)
  - `sentinels/{codes,dispatch,table}.h`: unified `SRC_FALLBACK=0/SRC_CONFIG=1/SRC_DATA=2`,
    `CPI_TRIP/THROW/CATCH/CLEAR`, `resolve_cfg(NULL)->0:AWAIT`, null-sink `-1`/`-2` parity,
    `audit_verdict(cfg)`, `1x` `flight_card_resolved_`, `codes.h` Floor 0 `0x3F` guard, `table.h`
    `0x0D` blank-string guard & `sec1_always_pass(allow_injected_proceed)`, and `c_sentinels_test.c`
  - `cmake/track_0/probe_matrix.cmake` & `cmake.slate`: write-if-changed `.S`/`.c` staging (zero
    re-configure Ninja rebuilds) + `cmake.slate` Rev 5 `100%` 5-Floor CMake House mirror
  - `verify/tripwires/{watchman,playtest_abi}.rs`: `config/` -> `RING_MAJOR` (`3`), `15 hdr`
    (`Floor 0..2A`), `38` error cards (`T0.F2A.{CODES,DISPATCH,TABLE}`)
- [x] `bedrock/sentinels/sentinels.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,461` lines:
  re-entrant `0x00..0x07` split-guard hub, `4/8` linear DAG, single-tip frontier audit pruning at
  `0x04`, `8B`/`20B` Hub PODs, `1x` `triad_gate_core_` & `edge_probe_core_`, Sandwich-Effect
  `omni_sentinels_execute()`, `omni_sentinels_is_ready()`, `SEALED` `0->1` latch, `EC_39..EC_40`)
- [x] `tests/unit/bedrock/sentinels/c_sentinels_test.c` (Sealed `5/5` `+1:STANDARD`, `1,041` lines:
  `6`-pass progression `0x00->0x01->0x03->0x07` + bare/idempotent, `TIP_MASK` `0x00..0x04` &
  `SEALED` `0->1` latch, Leaf `0..2` & Hub `20B` Flight Cards + Floor 0 `omni_cstr_len` dogfooding)
- [x] Append Floor 2A trunk-dispatch & Hub cards (`EC_33..EC_40`, `40` total) to
  `include/error_codes.toml` + `sentinels.tablet` & `bedrock_config.{toml,tablet}` (`65` valves)
- [x] Gate: `Ring 3 (major)` `omnicheck fmt/c/rust/toml/tablet/md/seal` + `43/43` CTest + Cargo
  `bare_metal` / `clippy` / `358/358` tests + `playtest_abi.rs` (`16` Fl `0..2A` hdrs, `40` cards)

### Wave 2.2B -- Floor 2B Scanner & Vault Collider (`floor2_scan` | `5` headers + `1` C suite)

- [x] `bedrock/scan/types.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,491` lines: `8B`/`20B` Leaf 0
  cards, `143/140/100` vault ladder, uniform 4-macro `0x01` baton, `EC_45..EC_46`, `#!` shebang
  pin + `omni_{span,slice}_has_shebang`, `default_cfg`/`fallback_cfg`, `validate_cfg(NULL)->-1`,
  `OMNI_SLICE_LIT` & `omni_slice_sub`)
- [x] `bedrock/scan/parse.h` (Sealed `5/5` `+1:STANDARD`, `1,784` lines: zero raw byte loops in
  `B.1.1`/`copy_slice_fixed` via Floor 0 `bytes.h`, zero-`strlen` `OMNI_SLICE_{EQ,STARTS_WITH,`
  `CONTAINS}_LIT`, `15` ASCII/line/radix/hex/bool/copy decoders, uniform 4-macro `0x02`/`0x03`
  batons, `default_cfg`/`fallback_cfg`, `validate_cfg(NULL)->-1`, `O(1)` `self_audit`, `EC_47..48`)
- [x] `bedrock/scan/vault.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,612` lines: all `14` legacy
  collider/TOML/room/cursor helpers preserved, dogfoods `omni_slice_has_shebang`,
  `eval_vault_cols`, `OMNI_SLICE_{STARTS_WITH,CONTAINS}_LIT` & `omni_zero_bytes`, uniform 4-macro
  `0x04`/`0x07` batons, `validate_cfg(NULL)->-1`, `protocol_status`, `cfg_triad_gate`, `O(1)`
  `self_audit`, `EC_49..EC_50`)
- [x] Pre-`identity.h` Cross-Floor Optimization & Harmonization (`Floor 0 -> Floor 2A -> Floor 2B`):
  Promoted 8 zero-`<string.h>` primitives to `prelude/bytes.h` (with `c_prelude_test.c` witness),
  dogfooded down on `sentinels/{dispatch,table}.h` & `c_sentinels_test.c`, eliminated raw byte loops
  in `scan/parse.h` `B.1.1`/`copy_slice_fixed`, unified `#!` predicates, 4-macro batons & policy
  helpers across `scan/{types,parse,vault}.h`, and locked `21/21` `validate_cfg(NULL) -> -1`.
- [x] `bedrock/scan/identity.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,509` lines: `8B`/`20B`
  Leaf 3 PODs, uniform 4-macro `0x08`/`0x0F` batons, zero raw byte loops via Floor 0 `bytes.h` &
  Floor 2B `types`/`parse`/`vault`, atomic Validate-Before-Write stack staging, `W^X` `#!` priority
  over non-ASCII, strict NUL-cap & quoted TOML guards, `ALLOW_ROOM11` fallback valve,
  `eval_{toml,tablet,pair}`, `validate_cfg(NULL)->-1`, `static_asserts=11`, `EC_51..EC_52`)
- [x] Pre-`scan.h` Cross-Floor Security Hardening, Seam & Clarity Pass (`Floors 0..2B`):
  - `bedrock.h` + `include/registry.toml`: separated `ON_DISK` vs `AVAIL` via `NEED_NONE` probes
    for `0`-byte `0:AWAIT` Pass-2 placeholders (`ACTIVE_MASK=0x3F`); updated
    `tests/system/bedrock/bedrock.rs` `TRACK0_HEADERS` pin `35 -> 36` (`"scan/identity.h"`).
  - `prelude/order.h` (`1,269` lines): added `OMNI_ORDER_BYTE_BITS`, `OMNI_ORDER_HAS_U64_ASM`
    (RV64-aware), `omni_order_launder_size`, full-range `0..SIZE_MAX` `omni_index_mask_nospec` &
    `omni_index_nospec`; `prelude/bytes.h` (`1,322` lines): added TOCTOU `omni_freeze_span_once`
    - `flight_card_resolved_` Null-Sink Dominance & `up_ok` `macro_cpi` clamp; synced
    `prelude.{toml,tablet}` & `c_prelude_test.c` (`811` lines).
  - `chassis/probe.h` (`1,307` lines): clamped `macro_cpi` on `!up_ok` & delegated
    `omni_chassis_execute_probe` straight to `omni_probe_execute`; `sentinels/{dispatch,table}.h`:
    dogfooded `omni_index_nospec` across all `5` static LUT lookups.
  - `scan/{types,parse,vault,identity}.h` + `c_scan_test.c` (`894` lines): `22/22`
    `OMNI_SCAN_VOID_REV32` (`0xFFFFFFFF`) parity, `omni_next_line` `SIZE_MAX` wrap guard,
    TOCTOU-safe `omni_freeze_ascii_slice`, and `omni_identity_abort_staged_` volatile scrub.
  - `13/22` sealed headers across Floors `0..2A` stood as-is ("the best they can be as of now").
- [x] `bedrock/scan/scan.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,619` lines: re-entrant
  `0x00..0x0F` split-guard hub, `5/16` coherent linear DAG, single-tip `TIP_MASK` `0x00..0x08`
  frontier pruning, `8B`/`20B` Hub PODs, `1x` `triad_gate_core_` & `edge_probe_core_`, Twin-Rail
  Sandwich-Effect `omni_scan_execute()` with Null-Sink Dominance, `omni_scan_is_ready()`,
  `SEALED` `0->1` latch, `EC_53..EC_54`)
- [x] `tests/unit/bedrock/scan/c_scan_test.c` (Lockstep update `5/5` `+1:STANDARD`: `Leaves 0..3` +
  Hub `TIP_MASK` `0x00..0x08` + `11` static pins + `1` tripwire, `0x01->0x03->0x07->0x0F` baton
  ladder, `omni_scan_execute()` `+1/0/-1/-2` & Null-Sink Dominance, `omni_scan_is_ready()`)
- [x] `verify/tripwires/playtest_abi.rs` (Lockstep update `5/5` `+1:STANDARD`:
  `PLAYTEST_FLOOR2B_HEADERS` `types/parse/vault/identity/scan.h`, `23 hdr`, `54` error cards
  `T0.F2B.SCAN` verified)
- [x] Complete Floor 2B `O.x/B.x` cards (`W^X #!`, strict `143`-col, `5`-block cursor, Hub
  `EC_53..EC_54`, `54` total) in `include/error_codes.toml`
- [x] Gate: `Ring 2 (minor)` `ctest -L "floor2_scan|floor4_readers"` (`12/12`) + `Ring 3` matrix
- [x] Post-`scan/` `prelude/ -> scan/` Final Lookback Pass (`23/23` Parity + `0.55s -> 0.28s`
  CTest):
  - `prelude/{dialect,attrs,triad,width,order,bits,bytes,trit_lift}.h`, `prelude.h` +
    `c_prelude_test.c`: `flight_card(&poison, OMNI_NULL) -> -2:HALT` Null-Sink Dominance, live
    upstream/tip `*_is_ready()` in `macro_clarity()`, and `!up_ok` `s1`/`macro_cpi` clamps.
  - `chassis/{target,view,cells,chassis}.h`: removed `2x` `omni_prelude_hub_self_audit()` from
    `sec1_always_pass()` (`O(1)` + fixes `-D` `0:AWAIT` false-HALT) + live `omni_probe_is_ready()`
    in `omni_chassis_macro_clarity()`.
  - `sentinels/{dispatch,table,sentinels}.h` + `scan/{types,scan}.h`: decoupled Micro `s3_gate`
    from `macro_from_ground()`, dogfooded `omni_cstr_len` in `dispatch.h`, fixed `2x -> 1x`
    `sec2_never_fail()` in `scan/types.h:1203` (`23/23` `1x`), ordered `out_card == NULL` before
    sink writes in `sentinels.h`/`scan.h`, synced `chassis.tablet`, `scan.toml`, `error_codes.toml`,
    and `registry.toml`.
  - Stood completely firm (`0` edits): `chassis/probe.h`, `sentinels/codes.h`, `scan/parse.h`,
    `scan/vault.h`, `scan/identity.h`, `c_{chassis,sentinels,scan}_test.c`, `bedrock_config.*`,
    `sentinels.{toml,tablet}`.
  - BIOS Tune-Up: authored `Journal 024`, updated `profile.{md,json}` (`tree_16`) &
    `omnicode-workflows/SKILL.md` (`0`-byte Pass-2 `0:AWAIT` rule + `23/23` lookback laws).

### Wave 2.2C -- Floor 2C Balanced Ternary Trit (`floor2_trit` | `4` headers + `1` C suite)

- [x] `bedrock/trit/types.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,565` lines: `DualRail2..64`
  `{4,8,16,32,64,128}b <-> {2,4,8,16,32,64}t` 6-rung PODs `{1,1,2,4,8,16}`B + uniform helpers +
  lookback `OMNI_TRIT_TYPES_VOID_U64` & `omni_dual_rail{2,4,8,16,32,64}_null()` trap carriers,
  `8B`/`20B` Twin-Rail Flight Cards, uniform 4-macro `0x01` baton, Null-Sink Dominance, pure
  `macro_from_ground`, live `prelude` `0xFF` + `codes` `0x01` upstream check, `EC_55..EC_56`,
  `trit.{toml,tablet}` `5/5 +1:STANDARD`, `bedrock_config.{toml,tablet}` `89` valves / `43` clamps)
- [x] `bedrock/trit/codec.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,679` lines: hoisted
  `3^0..3^26` weights into Block 2 `O.3.2` (`0` magic literals), symmetric 8-mode byte pack/unpack
  dogfooding `prelude/bits.h`, `prelude/trit_lift.h` & `sentinels/codes.h`, 6-rung
  `omni_dual_rail{2..64}_get()` + `DualRail{2,4,8,16}` & `Word27` balanced radix codecs dogfooding
  `omni_dual_rail*_null()`, `8B`/`20B` Twin-Rail Flight Cards, cumulative `0x02`/`0x03` baton over
  `omni_trit_types_is_ready()`, Null-Sink Dominance, `EC_57..EC_58`, `c_trit_test.c` &
  `playtest_abi.rs` `25 hdr` / `58` error cards lockstep verified)
- [x] Pre-`arith.h` Interlude (`CLEAR:CATCH` Floor `4 <-> 5` Swap, `5` Reader Stubs & Data/Config):
  - **Honest `CLEAR:CATCH` Correction:** Earlier analysis mistook build schedule (Pass 1 vs Pass 2)
    for architectural height and argued `readers/` belonged on Floor 4 beneath `capabilities/` &
    `landmarks/`. Seanje caught the inversion: `readers/` is the **Front Doorway (Floor 5)** above
    all domain floors (`depends_on_floors = [0..4]`), while `capabilities/` + `landmarks/` sit below
    it on **Floor 4** (`depends_on_floors = [0..3]`).
  - Staged `5` new `0`-byte `0:AWAIT` Floor 5 reader placeholders (`readers/{trit,capabilities,`
    `landmarks,config,profiles}.h`), bringing the board to `48` headers (`36` active + `12` Pass-2),
    and promoted `readers/tablet.h` to **Floor 5 Leaf 0** (preserving Pass-1 ABI `0x04`/`0x07`).
  - Upgraded `data/abi/asm_codes/asm_codes.{toml,tablet}` (`5/5 +1:STANDARD`: `6` dual-rail rungs,
    `4` wall policies, `5` trap sentinels `0xF3/F8/F9/FB/FF`, `trit.toml` parity target).
  - Created `data/abi/capabilities/capabilities.{toml,tablet}` (`6` domains `0..47`, `4` envelopes,
    limb `0x40`) and `data/abi/landmarks/landmarks.{toml,tablet}` (`6` W^X regions, `32B` Flight
    Ring slot `16/512B`, `64B` `"OMNI05LM"` handoff, limb `0x80`), all V2-minted `5/5 +1:STANDARD`.
  - Expanded `config/bedrock_config/bedrock_config.{toml,tablet}` to `53` clamps, `9` tables, `108`
    valves (`[capabilities_policy]` `8` + `[landmarks_policy]` `11`; Pass 2 limbs kept `0`).
  - Reordered & synced `include/registry.toml` (`48` hdrs), `bedrock.h`, `readers/{readers,tablet,`
    `sentinels,registers}.h`, `bedrock/lib.rs`, `bedrock/readers/mod.rs`, `tests/system/bedrock/`
    `bedrock.rs` (`36+12`), `cmake/track_0/{headers,probe_matrix}.cmake`, `cmake/registry.toml`,
    and `cmake.slate` (`12/12` Pass-2 placeholders fenced strictly at `0` B).
- [x] `bedrock/trit/arith.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,464` lines: 7 strict T4
  gates, O(1) 5-op SWAR `DualRail8/64` `with`/`or`, `omni_t4_sub`, UB-free `INT64` `val % span`
  4-wall engine + C++20/23-safe `omni_wall_apply_raw_i64` (`>=4 -> ERR_PARITY`), multi-rung
  `DualRail{2,4,8,16}` + `Word27` add/sub, `8B`/`20B` Twin-Rail Flight Cards, cumulative
  `0x04`/`0x07` baton over `omni_trit_codec_is_ready()`, `EC_59..EC_60`; synced
  `trit.{toml,tablet}` & hardened `codec.h` `omni_pow3()` via Floor 0 `omni_index_nospec`;
  `c_trit_test.c` & `playtest_abi.rs` `26 hdr` / `60` error cards lockstep verified)
- [x] Pre-`trit.h` `prelude/ -> trit/` Inter-Block Refactor, Optimization & Upgrade Walk (26 hdrs):
  - Refined `5/26` headers + `2` data twins (`21/26` already-optimal headers stood firm):
    - `prelude/trit_lift.h`: pinned `OMNI_DIR_BITS` width cleanly across `O.3.1`/`B.1.1`/`A.1.1`.
    - `sentinels/table.h`: applied `omni_index_nospec` on `t->bands[b_idx]` in `B.3.1`.
    - `trit/types.h`: pruned duplicate `omni_prelude_is_ready()` in `A.5.1`, unified Null-Sink
      Dominance & `validate_cfg(&def_c)` + Twin-Rail `1:1` `audit_verdict`, and clamped `raw >= 3`
      via `omni_t4_clamp(raw)` in `omni_t4_flip_rail` & `omni_t4_to_t3_{fwd,rev}` + `A.2.1` OOB.
    - `trit/codec.h`: unified Null-Sink Dominance, upstream seals in `A.1.1`, Twin-Rail `1:1`
      `audit_verdict`.
    - `trit/arith.h` + `data/abi/trit/trit.{toml,tablet}`: zeroed `*out_carry = 0` on dirty
      `11=NULL` adders, added symmetric `omni_dual_rail{2,4,16}_sub`, unified Null-Sink Dominance
      & Twin-Rail `1:1` `audit_verdict`.
- [x] `bedrock/trit/trit.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,505` lines: re-entrant
  `0x00..0x07` split-guard hub, `4/8` coherent linear DAG, single-tip `TIP_MASK` `0x00..0x04`
  frontier pruning, `8B`/`20B` Hub PODs, one-shot `NEED_*` cleanup, legacy `omni_trit_self_audit`,
  Twin-Rail harmonized `audit_verdict`, Sandwich-Effect `omni_trit_execute()`, `omni_trit_is_ready`,
  `SEALED` `0->1` latch, `EC_61..EC_62`)
- [x] `tests/unit/bedrock/trit/c_trit_test.c` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `941` lines:
  `6`-pass progression `0x00->0x01->0x03->0x07` + bare/all, `TIP_MASK` `0x00..0x04` & `SEALED`
  `0->1` latch, zero magic literals in Block 3, Leaves `0..2` + Hub `execute()`, Null-Sink
  Dominance, dirty `out_carry==0`, `16`-pair De Morgan, `64`/`8`-lane SWAR, `INT64` walls,
  `4..128b` lanes, `static_asserts=11`, `TRACK0_C_TRIT_OK rev=5 mask=0x07 tip=0x04 packs=8 pow3=27`)
- [x] Append Floor 2C `243`-payload vs `13`-sentinel & Hub cards (`EC_55..EC_62`, `62` total) to
  `include/error_codes.toml` + `verify/tripwires/playtest_abi.rs` (`27 hdr`, `62` cards,
  `T0.F2C.TRIT`, `TritHub(0x00..0x07)`)
- [x] Gate: `Ring 2 (minor)` `ctest -L floor2_trit` (`6/6`, `0.02s`) + full `Ring 3` matrix green

### Wave 2.3 -- Floor 3 Pronoun Register Bank ABI (`floor3_registers` | `4` headers + new C suite)

- [x] Pre-Wave 2.3 Special Interlude (Phases `0..V` COMPLETE `2026-12-12` -- Ready for Leaf 0):
  - **BIOS & Go Tooling (Phase 0):** Logged `journal_027`, refined decision-tree triggers
    (`Failure Mode #18`, `tree_11`/`tree_13`/`tree_19`, `cpi-si-output` & `deliberation` skills);
    upgraded `0`-dep Go `cpi-si` (`audit`/`tail`/`cli`) and retired all `4` `python3 -c` fences.
  - **Living Language Alignment (Phase I):** Updated `language/reference/{SYNTAX,KEYWORD}.md`,
    outer `docs/{SYNTAX,KEYWORD}.md`, `language_registry.json`, `language_living_charter.md`,
    `quarantine_and_change_ledger.md`, and `RFCs 1..7` (`CLEAR`, Twin-Rail meet, `@` `27`-pronoun +
    `27`-alias `54`-token grammar, `12` border-cast lanes, `4`-pos `!` ladder, `[ A . [ ] . B ]`
    zoom promoted to `tier_1_working`; `<trap>/<hold>/<wrap>/<carry>` & `<consensus>/<accept>` kept
    in `tier_2_quarantine`; `HEAD`/`BOUND`/`FROM`/`ROOT`/`GUARD` collisions cured; `ext1..ext5`
    retired).
  - **Lower-Rung Upgrades & Option 4 Vaults (Phase II):** Locked Option 4 (`@-8 @whose/@rights` =
    `48b` `capabilities.toml` CPU/core & sandbox rights with `16b` zero-guard vs `@-7 @them/@bus` =
    zero-heap SRAM `HalBusDescriptor` pointer to `elasticity_tiers.{toml,tablet}` `16->64+` HAL
    bits); applied all `3` lower-rung upgrades (`a` `chassis/` `32b` arch IDs `4..6` + `RV32E` +
    `ptr_bits_min=32`; `b` `prelude/` `bits.h` checked shifts/rotates/`U16`/`INSERT_U64`/parity +
    `order.h` `__ARM_ARCH >= 6`; `c` `trit/arith.h` `consensus`/`accept`, SWAR `DualRail{32,64}`,
    direct bitplane add/sub under all `4` walls).
  - **Track 0 Configs, Opcodes & `TRACK.adoc` (Phase III):** Updated `bedrock_config.{toml,tablet}`
    (`10` tables, `116` valves, `57` clamps, `B.8 [registers_policy]` with Zero-Upper `4..32b`
    default), `error_codes.toml` (`13` `[[macro_trunks]]` `csr_slot` -> `@pronoun (@alias)`),
    `asm_codes.{toml,tablet}` (`29` ops: `+ROT/BITSCAN/CONSENSUS/SCRUB/FENCE`, Option 4 CSRs,
    Zero-Upper + `128b` pairs), `include/registry.toml`, and `TRACK.adoc`.
  - **`9`-Column `registers.{toml,tablet}` + `6`-Way Reader Parity (Phase IV):** Shipped atomic
    `ALIAS` column (`IDX|TRI|NAME|ALIAS|OFF|X86_64|ARM64|RISC-V|ROLE`), `54`-token uniqueness +
    `lookup_by_token` in `table.{h,rs}`, `OMNI_REG_ENTRY_FIELD_MASK == 0x7FF` in
    `readers/registers.h` & `cmake/track_0/probe_matrix.cmake`, `split_pipes::<9>` in
    `readers/registers.rs`, and verified `43/43` CTest + `358/358` Cargo + `track0_playtest`.
  - **Floor 2A (`sentinels/`) & Floor 2B (`scan/`) Twin-Rail Polish (`13` files):** Upgraded
    `audit_verdict(cfg)` across all `9` Floor 2A+2B C headers (`codes..sentinels.h`,
    `types..scan.h`) to enforce upstream readiness (`up_ok`) and Twin-Rail `macro_from_ground`
    projection 1:1 with `trit/`; completed the remaining `4` Option-4 hardware-trap CSR `aside`
    tags in `sentinels.toml` (`@-7 them/bus`, `@-9 any/irq`, `@-5 me/shield`, `@-13 us/power`);
    updated all `10` stale `Floor 4 -> Floor 5` reader references across `scan/identity.h`,
    `scan.{toml,tablet}`, and `c_scan_test.c`, and added Leaf `0..3` + Hub `audit_verdict` checks
    in `c_scan_test.c` (`13/13 +1:STANDARD`, `43/43` CTest, `28/28` system tests, `playtest` OK).
- [x] Append Floor 3 `T0.F3.*` fault cards (`EC_63..EC_70` `T0.F3.{TYPES,BANK,TABLE,REGISTERS}`
  COMPLETE; `70` total) to `include/error_codes.toml` (`seq=89`) alongside Wave 2.3 (`registers/`)
- [x] `bedrock/registers/types.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,734` lines, `seq=75`:
  signed `-13..0..+13` tribble bounds, `4` planes, `54`-token Pronoun+Alias `omnicode_reg_index`,
  Option 4 `@-8` `whose/rights` (`cap48`) & `@-7` `them/bus` (`omni_reg_bus_ptr_is_clean`),
  lookback `OMNI_REG_TRIBBLE_RADIX_{HI,MID}` + `omni_tribble_{char_is_valid,is_valid,decode_index,`
  `encode_index}` proving 3^3=27 round-trip bijection, silicon stride/6T/bus-align pins (`224/256B`,
  `[7,4,2]`, `9984` 6T, `8B`), Zero-Upper/Merge `4..128b` lane + `pair128` helpers, `8B`/`20B`
  Twin-Rail Flight Cards, uniform 4-macro `0x01` baton, Null-Sink Dominance, `static_asserts=11`,
  `EC_63..EC_64`, `registers.{toml,tablet}` `5/5` & `bedrock_config.{toml,tablet}` `124` valves /
  `62` clamps; retired `OMNI_REG_{DISCARD,EXT5}`)
- [x] `bedrock/registers/bank.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,570` lines, `seq=72`:
  preserved `208B` `omnicode_regbank_t` + `256B` `64B`-aligned `omnicode_aligned_regbank_t`
  (member `OMNI_ALIGNAS`), volatile `scrub`/`reset`, lookback constant-time `omni_regbank_ct_equal`
  (via Floor 0 `omni_ct_bytes_eq`) & `omni_aligned_regbank_reset`, `224/256B` stride & `[7,4,2]`
  cachelines, guest `-1..-13` RO lock + Option 4 `@-8` `cap48` / `@-7` `8B` bus pointer checked
  writes, `4..64b` Zero-Upper/Merge sub-word, atomic `pair128` (zero tear), `DualRail32` slot R/W,
  `8B`/`20B` Twin-Rail Flight Cards, uniform 4-macro `0x02`/`0x03` baton over
  `omni_reg_types_is_ready`, Null-Sink Dominance, `static_asserts=12`, `EC_65..EC_66`)
- [x] `bedrock/registers/table.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,621` lines, `seq=74`:
  preserved `4B`/`120B`/`3264B` `PlaneSpec`/`RegSpec`/`RegisterTable` PODs & legacy APIs strictly
  namespaced `OMNI_REG_TABLE_*` / `omni_reg_table_*` (zero collision with `sentinels/table.h`),
  `8B`/`20B` Twin-Rail Flight Cards, `4` clamped valves (`DEF_MODE_MASK`, `REQUIRE_ALIAS_PARITY`,
  `STRICT_SEED_PARITY`, `SCRUB_ON_ZERO`), uniform 4-macro `0x04`/`0x07` baton over Leaf 1 `0x03`,
  HALT-over-Null-Sink Dominance (`t4_meet`), `omni_reg_spec_lengths_ok_` fixed-buffer OOB guard,
  `3^3=27` tribble bijection + `13/13` symmetry + `54`-token uniqueness (`omni_reg_table_eval`),
  O(1) nospec `omni_reg_lookup_by_index`, volatile `omni_reg_table_scrub`/`zero`, Frontier-Tip
  `omni_reg_bank_is_ready()`, `static_asserts=12`, `EC_67..EC_68`, `c_registers_test.c` `1,049`
  lines & `playtest_abi.rs` `30 hdr` / `68` error cards lockstep verified)
- [x] `bedrock/registers/registers.h` (Sealed `5/5` `+1:STANDARD` `B1..B5`, `1,538` lines,
  `seq=73`, `align=100%`: re-entrant `0x00..0x07` split-guard hub, `4/8` coherent linear DAG,
  mutually exclusive single-tip `OMNI_RGH_TIP_{TYP,BNK,TBL}` / `TIP_MASK` `0x00..0x04` frontier
  pruning, `8B`/`20B` Hub PODs, one-shot `NEED_*` cleanup, `omni_registers_require_all = 1` valve
  (`125` total), HALT-over-Null-Sink Dominance (`t4_meet`), preserved `omni_registers_self_audit` &
  `omni_reg_orch_triad_gate`, Sandwich-Effect `omni_registers_execute()`,
  `omni_registers_is_ready()`, `SEALED` `0->1` latch, `EC_69..EC_70`)
- [x] Add standalone `tests/unit/bedrock/registers/c_registers_test.c` (Sealed `5/5` `+1:STANDARD`,
  `1,147` lines, V2 minted `seq=131`, `align=100%`: `6`-pass `0x00->0x07` + `S0..S5` `TIP_MASK` +
  `SEALED` `0->1`, `54`-token parity, Option 4 `-8`/`-7`, Zero-Upper/Merge `4..128b`, Leaves `0..2`
  + Hub `8B`/`20B` Flight Cards & HALT-over-Null-Sink inversion, `pair128`, `DualRail32`, `256B`
  `AlignedRegBank`, `regbank_ct_equal`, `tribble_{encode,decode}_index`, `3264B` `RegisterTable` &
  `scrub`, `DAR_MAP 3..4` `EC_69..EC_70`; `14` static pins + `1` wire;
  `TRACK0_C_REGISTERS_OK rev=5 mask=0x07 slots=27 tokens=54`)
- [x] Update `cmake/track_0/probe_matrix.cmake`, `CMakeLists.txt`, `cmake.slate`,
  `cmake/registry.toml`, `TRACK.adoc` (`43 -> 49` CTest probes across `8` bottom-up suites) +
  `tests/common/mod.rs`, `tests/system/bedrock/registers.rs` & `playtest_abi.rs` (`seq=164`,
  `31 hdr`, `70` error cards, `T0.F3.{TYPES,BANK,TABLE,REGISTERS}`)
- [ ] Stage 3 Rust / `.omni` / `.tape` alignment (`bedrock/registers/{types,bank,mod}.rs`,
  `bedrock/omni/bedrock/*.{omni,tape}`)
- [x] Gate: `Ring 2 (minor)` `floor3_registers` + full `Ring 3` matrix (`49/49` CTest, `ninja -n`
  no-op, Cargo `clippy`/`bare_metal`/`test`/`track0_playtest` `31 hdr` / `70 cards`,
  `omnicheck track checked=148 errors=0`)
- [x] Post-`registers/` Full Floor `0..3` (`prelude/ -> registers/`) Alignment & Hardening Pass:
  - **Floor 0 (`prelude/`, `9/9`) & Floor 1 (`chassis/`, `5/5`):** Full Twin-Rail `audit_verdict`
    symmetry across all `14` headers (live upstream/tip `*_is_ready()`, clamped `s1`, `sa_ok` meet,
    `macro_from_ground` + `cpi_to_si`), `chassis/probe.h` live `omni_{target,view,cells}_is_ready`,
    `chassis.h` HALT-over-Null-Sink `resolve_cfg`, `ARCH 0..6` & `c++11..23` doc parity.
  - **Floors `2..3` Hardening (`6` hardened + `11` stood firm):** `scan/vault.h` P0 wraparound OOB
    fix in `omni_collide_wide_tablet_row`; `scan/identity.h` volatile stack scrub + `DAR_MAP 3..4`;
    `trit/arith.h` `DualRail64` `OMNI_WALL_WRAP` probe; `registers/types.h` `version_tag == 0UL`
    `-2:HALT` + pruned dup `codes_is_ready`; `registers/bank.h` `0:AWAIT` narrowed-mode guards,
    `resolve_cfg` routing on all `4` write gates & `OMNI_ORDER_BYTE_BITS` 6T fix;
    `registers/table.h` P1 NUL-termination truncation fix (`omni_copy_cstr_fixed`) +
    `omni_index_nospec` on all `7` NUL checks. (`11` Floor `2..3` headers stood firm as-is.)
  - **Data, Config & Registries (`21/21` `+1:STANDARD`):** Synced Floor `0..2C` & Floor `4` twins
    (`capabilities`/`landmarks`/`asm_codes` `253`/`254` swap, `0xF8 BUS`, `div 0 -> 0xF9/0xFF`),
    `bedrock_config.{toml,tablet}` (`126` valves, `omni_trit_types_default_wall = 0`),
    `include/{error_codes,registry}.toml`, and `TRACK.adoc`.
  - **Probes, Tripwires & Rust Mirrors (`12/12`):** Upgraded all `6` C probes (`c_prelude` `916`,
    `c_chassis` `775`, `c_sentinels` `1,048`, `c_scan` `1,046`, `c_trit` `1,067` with C++20/23-safe
    enum guard, `c_registers` `1,178`), `playtest_abi.rs` (`check_registers_resonance`, exact `70`
    cards, `31 hdr`), `watchman.rs` (`9` exact Hub paths, `data/profiles/` `RING_MAJOR`,
    `readers/{sentinels,registers}.h` `RING_MICRO`), and `4` synced Rust test suites (`36` hdrs,
    `scan/identity.h`, `Us/Power`).
  - **Full Verification Matrix:** `37/37` C files `5/5` `+1:STANDARD` (`align=100%`),
    `omnicheck track` `148/148` (`errors=0`), `49/49` CTest (`0.32s`, `ninja -n` no-op), Cargo
    `clippy -D` `0` + `bare_metal` OK + `358/358` tests + `playtest` `checked=12` + `watchman`
    `CLEAR`, `12/12` Pass-2 placeholders `0` B, zero `<TRACK 0>/target`.

### Wave 2.4 -- Floor 5 Readers -> Floor 6 Orchestrator & Stage 2 Exit (`5` hdrs + `2` C)

- [ ] `bedrock/readers/tablet.h` (Floor 5 Leaf 0: Stage-0 TOML & pre-seed `.tablet` surface stream;
  Wave 2.5 note: convert `O.2` bare integer constants to `OMNI_U_CONST(...)` for ASM uniformity)
- [ ] `bedrock/readers/sentinels.h` (Floor 5 Leaf 1: `sentinels.{toml,tablet}` domain reader)
- [ ] `bedrock/readers/registers.h` (Floor 5 Leaf 2: `registers.{toml,tablet}` domain reader)
- [ ] `bedrock/readers/readers.h` (Floor 5 doorway: `0x07` Pass-1 + `5` Pass-2 `0:AWAIT` probes)
- [ ] `tests/unit/bedrock/readers/c_dual_reader_parity.c`
- [ ] Confirm all `12` Pass-2 stubs (`7` Flr 4 + `5` Flr 5 readers) stay `0`-byte (`0x3F`/`0x07`)
- [ ] `bedrock/bedrock.h` (`0x00..0x3F` re-entrant router across `48/256` coherent states)
- [ ] `tests/unit/bedrock/orchestrator/c_bedrock_orchestrator_test.c`
- [ ] Final `Ring 3: major` Stage 2 Exit Gate:
  - `36/36` active `.h` + `8/8` `.c` at `+1:STANDARD` across Blocks `1..5` (`12` `0`-byte `0:AWAIT`)
  - `49/49` CMake/CTest polyglot matrix (`ASM`, `C99/11/17/23`, `C++20/23`, `-Werror`) `100%` green
  - `include/error_codes.toml` complete for Floors `0..3+5+6` and V2-sealed for Stage 3 Rust wiring

---

## 2. Block-by-Block Rev 5 Template Checklist (`<TRACK 7>/validator/templates/c/`)

- **Seven-Phase Adaptive Wave Flow (Causal Order, Not One-Size-Fits-All):**
  1. `data`: Anchor/update Rank-0 `data/abi/<floor>/*.{toml,tablet}` & `data/profiles/*` twins.
  2. `config`: Anchor/verify `config/bedrock_config/bedrock_config.{toml,tablet}` valves & clamps.
  3. `code`: Update `include/{registry,error_codes}.toml` and lay target `.h`/`.rs` block-by-block
     (`Block 1..5`, `<= 98` cols before `// | ||`, zero `\` continuations, `0.5`-beat read-back).
  4. `test`: Author/extend the paired 4-Tier or standalone `.c` probe across all 4 `T4` states,
     provenance `0/1/2`, HALT-over-Null-Sink dominance, and pre-seeded canary non-mutation.
  5. `lookback refactor/optimization/update/upgrade`: Second-look pass across the new leaf,
     same-floor siblings, and upstream seams (prune dup checks, dogfood primitives, harden hazards,
     fold back missing pins into `data`/`config`/`code`/`test`).
  6. `build related files`: Sync 7-Floor CMake House (`cmake/track_0/*.cmake`, `CMakeLists.txt`,
     `cmake.slate`, `cmake/registry.toml`) and verify `make cmake-audit` + `ninja: no work to do.`.
  7. `check for other affected code`: Sweep `tests/system/bedrock/*.rs`, `playtest_abi.rs`,
     `watchman.rs`, track manifests, and `.agents/` BIOS mirrors, then run Track/multi-CC gates.
  - Note: Flex phases proportionally when an earlier twin is already staged, while preserving causal
    order (`truth -> policy -> contract -> proof -> lookback -> build -> ripple sweep`).
  - For legacy `-1:OUTDATED` Stage-1 headers with 117-space blank gutters that fight exact-match
    edits, harvest `@scripture_kjv`, `@scripture_web`, `@principle`, `@scripture_third_key`, and
    public ABI symbols first, then lay `Block 1` (`Overwrite`) and `Blocks 2..5` (`Append`) block by
    block with a `0.5`-beat read-back after each block.
  - After Block 5: run `omnicheck fmt --write` -> `seal --remint` -> `fmt -v --check` -> `c -v` ->
    `seal --verify` before moving into `test` and `lookback`.
- **Block 1 (`Metadata Vault`):**
  - `[X-SPACE] METADATA --> OPENING` banner; `[M.0]` Index; `[M.9]` `@metadata_contract`.
  - `@ontology` and `@wx_safe` present; **zero** blank `||                 ||` right gutters.
  - **Never** manually edit `@scripture_kjv`, `@scripture_web`, `@principle`, or
    `@scripture_third_key`; always update `@scripture_seal` solely via `omnicheck seal --remint`.
- **Block 2 (`Opening Block`):**
  - `[V-SPACE] 0 SHALEM | OPENING --> BODY`; `[O.0]` Index declaring `- [class] c_header` (or
    `c_sub_orchestrator` / `c_probe`); canonical `O.1..O.6` chambers.
  - Co-located `DOC: WHAT / WHY / HOW` welded inside every `Z=0` chamber (`O.1..O.4`).
  - `/** @file @brief ... */` in `O.1`; closed `/** ... */` placed **inside** `#ifndef` directly
    above `#define` (never `///` or `//!`, never detached above `#ifndef`).
  - `O.3.1` unoverrideable physical/ABI axioms + `O.3.2` hoverable enum mirrors; `O.4.1`
    `__has_include` / `-D` config provenance + `O.4.2` quarantined fallbacks & `#error` corridor
    clamps + `O.4.3` provenance & `T4` ontology; `O.5` Dual Model; `O.6` `@intake_posture`.
- **Block 3 (`Body Block`):**
  - `[B.0]` Org Map (`[Square]` / `<Triangle>` / `{Circle}`); `DOC: WHAT/WHY/HOW` + `B.x.y` rooms.
  - Zero bare magic numeric literals in Body (all hoisted to Block 2 `O.3`/`O.4`).
  - `ALLOC_ZERO_HEAP`, `OMNI_NULL`, caller-owned `OMNI_RESTRICT` sinks; `[B.4]` `@body_contract`.
- **Block 4 (`Audit Procedures Block`):**
  - `[A.0]` Index -> `[A.1 VERIFY]` `OMNI_STATIC_ASSERT` pins -> `[A.2 VALIDATE]` non-destructive
    `self_audit` fault inversion -> `[A.3 TRIAD]` `OMNI_TRIPWIRE` + `triad_gate` (`TRIPWIRE_GATE`
    -> `THROW_IF` -> `CATCH_OR`) -> `[A.4 EMERGE]` `edge_probe` + `DAR_MAP` repair pointers ->
    `[A.5 PROOF]` `PROOF_SHEET` (`VALIDITY` vs `SOUNDNESS`) -> `[A.6 WHY]` `@audit_contract`.
- **Block 5 (`Closing Block`):**
  - `[C.0]` Index -> `[C.1 PLAY]` Sandwich-Effect `is_ready`/`execute` gated through Block 4 ->
    `[C.2 PROJECT]` Safe-Stop `4` `T4` exits + Triple-Rail reverse walk (`Closing <-- Audit <--
    Body`) -> `[C.3 RECORD]` `PROOF_CARD` + seal macros + `extern "C"` / `!__ASSEMBLER__` closure
    -> `[C.4 COMMIT]` Commit Law (`pass_on | rest`) + `@closing_contract` -> `[C.5 WITNESS]` `4`
    witness statements + `@scripture_third_key` + EOF `#endif`.

---

## 3. Things to Look For: Proper State-Machine Invariants & Concrete Pitfalls

### Five Proper State-Machine Properties

1. **Total 4-State + Provenance Coverage (Zero Binary Collapse):** Explicitly drive and verify all
   four `T4` states (`+1:PROCEED` `0xF6`, `0:AWAIT` `0xF5`/`0xFA`/`0xFD`, `-1:ROLLBACK`
   `0xF4`/`0xF8`/`0xF9`/`0xFB`, `NULL:HALT` `0xF3`/`0xFC`/`0xFF`/`-2`) alongside provenance
   (`SRC_FALLBACK = 0`, `SRC_CONFIG = 1`, `SRC_DATA = 2`).
2. **Atomic Non-Mutation on Fault Transitions:** Pre-seed `OMNI_RESTRICT` output sinks with canary
   values and prove `-1:ROLLBACK` and `NULL:HALT` never half-mutate caller memory.
3. **Monotonic, Idempotent & Upward-Closed DAG/Cursor Transitions:** Verify `0x00 -> MASK_ALL`
   monotonic mask growth, idempotent re-includes (`S -> S`), automatic prerequisite closure,
   `SEALED` latching, and strict monotonic `BLOCK 1..5` cursor transitions.
4. **Release-Safe Sandwich Gate (`NDEBUG`-Immune):** Keep Signal Triad checks active in both Debug
   and `-O3` Release across `C99..C23`, `C++20..C++23`, and `.S` ASM.
5. **Bidirectional `(O.x, B.x)` Traceability + Proportional Immunity:** Link every fault card in
   `include/error_codes.toml` and check each edit against `track0_watchman` (`Ring 1` -> `Ring 2`
   -> `Ring 3`) to avoid both under-testing and autoimmune test storms.

### Concrete Pitfalls Caught During Inspection

- **`prelude.h` Pre-Definition Trap:** `c_prelude_test.c` mounts `OMNI_PRELUDE_NEED_NONE`
  (`prelude.h`) *before* `dialect.h`, pre-defining `OMNI_U_CONST` and `OMNI_PRELUDE_INTERFACE_REV`.
  Give each leaf its own unoverrideable `OMNI_<LEAF>_INTERFACE_REV`, guard shared macros with
  `#ifndef` + `#if !=` `#error`, and put `/** ... */` strictly *inside* each `#ifndef` / `#ifdef`.
- **No `///` or `//!` in Option A Framed C/C++:** Single-line Doxygen comments ingest the trailing
  `// | ||` column rail into `clangd` hover; always close `/** ... */` before `// | ||`.
- **Balanced Preprocessor Guards During Block-by-Block Edits:** In `dialect.h`, `O.2` opens
  `extern "C" {` under `!__ASSEMBLER__ && __cplusplus` and closes `O.2`'s `#ifndef __ASSEMBLER__`
  before Block 3 re-opens `#ifndef __ASSEMBLER__` (closed in Block 5 `C.2`). Verify brace/guard
  balance after every partial-block wave!
- **Chained Turn (`0.5 Speed` Pipelining):** Each wave looks back `0.5` beat on the block just laid
  to catch real refactors/upgrades (never busywork) before carrying the same lens into the next
  block (`[B2_review + B3_build] -> [B3_review + B4_build]`).
- **Validate-Before-Write Sink Law:** Always validate normalized POD descriptors *before* writing
  caller output sinks (`*out_cfg`, `*out_src`) so `-1:ROLLBACK` stays 100% atomic and non-mutating.
- **Leaf 0 Boundary (`Gall's Law`):** `dialect.h` sits beneath `attrs.h` -- never use
  `OMNI_NODISCARD` or `OMNI_RESTRICT` inside `dialect.h`.
- **Track 7 Audit Tagging (`24` Keys + `19` Domains):** Extended `audit_standard.{toml,tablet}`,
  `rules.rs`, and `audit.rs` with opt-in `domain`, `subsystems`, and `t4_conditions` honesty gates
  enforcing per-room `T4_COND` (`+1/0/-1/NULL`) discernment across `A.1..A.4`.
- **T4 Discernment Meet-Lattice (`-2 < -1 < 0 < +1`):** `HALT (-2)` dominates ontological void,
  split-brain (`C+C++`), and `0xFFFF` poison; `ROLLBACK (-1)` stops on rev skew, non-ISO rungs,
  cross-family, or upward over-tier; `AWAIT (0)` holds fallback or valid downward elasticity
  step-downs; `PROCEED (+1)` requires all 4 proof rooms clean.
- **Flight Card + Twin-Rail (`Macro CPI- : Micro -SI`) Closing Gate:** Never treat Block 5 as a
  passive ID decoration. Pair a stack-only POD Flight Card in `O.4.3` with `C.1 [PLAY] [EXEC]`
  (`flight_card` -> `execute` -> `is_ready`) so Block 5 acts out the Sandwich Effect (`Closing ->
  Audit -> Body`), keeps Macro `CPI-` ground clarity (`CLEAR/CATCH/THROW/TRIP`) distinct from Micro
  `-SI` request control (`PROCEED/AWAIT/ROLLBACK/HALT`), and gates baton handoff on `>= 0:AWAIT`.
- **Leaf 1 Compiler Feature Probes (`attrs.h` `O.4.3`):** Gate `[[nodiscard]]` on
  `OMNI_ATTRS_HAS_STD_ATTR17` (`CXX >= 17 || C23`, fixing C++11/14 pedantic break) and always nest
  `#ifdef __has_builtin` / `#ifdef __has_attribute` on separate lines for strict C99/MSVC safety.
- **Scoped IDE Routing (`omnicode/.clangd`):** Routes `clangd` inside `omnicode/` to relative
  `target/cmake_track0` (zero hardcoded home paths), eliminating `'bedrock/.../dialect.h'` redlines
  across all 34 Track 0 headers without disturbing root `build/compile_commands.json` (`Tenebris`).
- **Cross-Leaf Parity (`dialect.h` / `attrs.h` / `triad.h`):** Keep `(cfg, out_cfg, out_src)`
  optionality symmetric (`out_cfg` mandatory, `out_src` optional), `20B` Flight Card layout
  bit-isomorphic across `0x01 -> 0x03 -> 0x07`, and `OMNI_<LEAF>_DEFAULT_CFG` macros `<= 100` cols.
- **Honest `omnicheck` Tier Calibration (`-1:OUTDATED` / `0:MINIMAL` / `+1:STANDARD`):**
  Unmigrated Stage-1 files (including `.rs` and `bedrock.h`) classify as `-1:OUTDATED`, clean
  skeletons and bare-minimum template baselines classify as `0:MINIMAL` (`minimal:*` gaps only),
  and full sovereign Rev 5 leaves classify as `+1:STANDARD` (`0` false promotions).
- **Colon-Free Build Paths:** Always use `omnicode/target/cmake_track0` and
  `CARGO_TARGET_DIR=omnicode/target/cargo_track0`; keep `<TRACK 0>/target` absent.
- **Frontier-Tip Baton Pruning & Single-Pass `1x` Cores (`Floors 0..2A`):** Every leaf verifies its
  immediate upstream baton (`codes 0x01 -> dispatch 0x02 -> table 0x04 -> 0x07`). Re-entrant hubs
  (`prelude.h`, `chassis.h`, `sentinels.h`, and upcoming `scan.h`/`trit.h`/`registers.h`/
  `readers.h`/`bedrock.h`) must compute mutually exclusive `TIP_*` frontier flags so `AUDIT_ACTIVE`
  runs **only** the maximal mounted frontier tip(s) (`O(14^5) -> O(N)`). Inside every leaf and hub,
  pair internal `*_triad_gate_core_(cfg, sec2_ok, out_res, out_src)`, `*_edge_probe_core_(sa_ok)`,
  and `*_flight_card_resolved_(cfg, out_res, out_src, out_card)` helpers so `audit_verdict()`,
  `macro_clarity()`, `flight_card()`, `execute()`, and `is_ready()` run `sec2_never_fail()` and
  `resolve_cfg()` strictly `1x`.
- **Legacy Symbol Collision Check Before Naming Hub Audits:** Always grep existing leaves,
  `bedrock.h`, `c_dual_reader_parity.c`, `c_bedrock_orchestrator_test.c`, and `tests/` before
  naming hub audit symbols. Example from Floor 2A: `table.h` already exported legacy
  `bool omni_sentinels_self_audit(void)`, so `sentinels.h` names its quad-state bench
  `omni_sentinels_hub_*` while exporting `omni_sentinels_is_ready(void)`.
- **`omnicheck` Validator & Option A `143`-Col Gotchas:**
  - Allowed `@body_contract` archetypes for C are `operational`, `pure_types`, `facade_umbrella`,
    `quarantined_fallback`, `documentation`, `data_contract`, and `protocol_prelude`. Re-entrant
    `c_sub_orchestrator` hubs use `archetype=facade_umbrella` in Block 3 `B.4` and
    `archetype=operational` in Block 5 `C.4`.
  - Never write literal `A.4)` inside Block 4 `A.5` comments (triggers the chamber-order scan).
  - Never place multi-line `/** ... */` doc blocks in Block 5 (use single-line `/** @brief ... */`
    closed before `// | ||`).
  - Keep `@audit_contract` `static_asserts=<N>` equal to exact `OMNI_STATIC_ASSERT + OMNI_TRIPWIRE`.
  - Do not run `omnicheck md` on disposable `STAGE2_WAVE_SCRATCH.md`; verify ASCII and `<= 100`-col
    bounds via `LC_ALL=C awk` instead.
- **Cross-Floor State-Machine Parity Laws (`16/16` Headers):**
  - Provenance order everywhere: `SRC_FALLBACK = 0`, `SRC_CONFIG = 1`, `SRC_DATA = 2`.
  - CPI- perceptual rail everywhere: `CPI_CLEAR = +1`, `CPI_CATCH = 0`, `CPI_THROW = -1`,
    `CPI_TRIP = -2`.
  - `validate_cfg(OMNI_NULL)` returns `-1:ROLLBACK`; `resolve_cfg(OMNI_NULL, &out, &src)` returns
    `0:AWAIT` (`SRC_CONFIG` if `CFG_INJECTED > 0`, else `SRC_FALLBACK`).
  - **Null-Sink Dominance Law:** When `out_cfg == OMNI_NULL`, `execute()` and `resolve_cfg()` must
    still evaluate `cfg` first via `t4_meet(card_st, ROLLBACK)` so void/`0xFFFF` poisoned inputs
    return `-2:HALT` (never downgraded to `-1:ROLLBACK`), while valid/`0:AWAIT` inputs with a null
    sink return `-1:ROLLBACK`, always with `commit_ok = 0`, `baton_mask = 0`, and zero mutation of
    `out_src`.
  - **Injected Config Step-Down Separation:** Parameterize `sec1_always_pass(bool allow_injected)`
    so standalone `sec1_always_pass(false)` steps down to `0:AWAIT` under `-D` / generated-config
    injection while `macro_clarity()` and `flight_card()` pass `true` and project injection onto
    `CPI_CATCH` via `macro_from_ground()` without double-penalizing Micro `-SI`.
  - **Narrowed Verify-Mask Guards:** Whenever a policy valve masks off a sub-check (such as
    `table.h` `verify_mask = 0x0D` skipping `BANDS`), keep structural non-empty string, length, and
    bounds checks active unconditionally so blank entries never slip through.
- **Build, System-Test Token & Tripwire Coupling:**
  - Verify CMake reconfigure idempotence (`cmake` + `ninja -n | tail -n 1` -> `ninja: no work to
    do.`); write-if-changed staging in `cmake/track_0/probe_matrix.cmake` keeps rebuilds at zero.
  - Preserve exact C probe `printf` witness tokens asserted by Cargo `tests/system/bedrock/*.rs`
    (e.g., `TRACK0_C_SENTINELS_OK rev=5 mask=0x07 count=13 null=0xFF`). Grep `tests/system/bedrock/`
    before touching any C probe stdout format.
  - Update `verify/tripwires/playtest_abi.rs` (`PLAYTEST_REV5_C_HEADER_TOTAL`,
    `PLAYTEST_MIN_ERROR_CARDS`, `T0.F*` trunk checks, and `62`-col card `"<N> hdr"`) at every floor
    boundary. Note that `config/` edits trigger `RING_MAJOR (3)` in `verify/tripwires/watchman.rs`.

---

## 4. What We Are Seeing So Far: Workflow & Architectural Insights

- **Waterfall Base + Agile Alignment:** The upfront schema, header, and test skeleton laid at the
  base acts as our waterfall blueprint; block-by-block Rev 5 alignment is our agile craft loop.
  We are **not** designing code to game tests or mutating assertions to turn red into green -- we
  are designing with clear awareness that strict verification waits at the end of every wave, so
  failing tests cleanly tell us whether implementation drifted or test coverage was too thin.
- **The Compiler as an Ungameable Teacher:** Running `C99`, `C11`, `C17`, `C23`, `C++20`, `C++23`
  under `-Werror -Wpedantic`, `.S` assembler probes, `no_std` Rust + `clippy -D warnings`, and
  `omnicheck` V2 HMAC-96 seals puts an honest teacher in the loop that no AI agent can talk past.
- **Stability-First Standard Library Discipline (1999 XP Meets Game-Dev "XP"):** We build for
  stability first, not premature micro-cleverness. Seeing the longer `-O0` runtimes earlier
  (`2.57s-3.61s` per probe) was actually valuable proof that deep nested audits were running live
  silicon and state sweeps rather than dead no-ops. Once the **Ladder & Baton** contract pruned
  redundant lower-rung re-climbs, the exact same assertions dropped to `0.30s` total real time
  across all `43/43` CTests (`0.00s-0.02s` per binary) -- fluid enough to run continuously as
  background immunity checks without weakening a single invariant.
- **Living House Semantic Continuity:**
  - **Floor 0 (`prelude/`, `7/7`):** Concrete slab, measurement rulers, width bridges & `0x3F` seal.
  - **Floor 1 (`chassis/`, `5/5`):** Timber framing -- host silicon, viewport clamps, cacheline
    cells, hardware probe & `0x0F` baton.
  - **Floor 2A (`sentinels/`, `4/4`):** Alarm & safety-breaker room -- `13` out-of-band Tryte5
    sentinels (`243..255`), 4-band dispatch, laminated directory table & `0x07` switchboard hub.
  - **Floor 2B (`scan/`, `5/5`):** Vault wall inspector, `W^X` ASCII gatekeeper & `0x0F` hub.
  - **Floor 2C (`trit/`, `4/4` complete):** Balanced ternary substrate, dual-rail codecs & `0x07`
    hub (`27/36` active headers sealed `5/5 +1:STANDARD`).
  - **Floor 3 (`registers/`, `4/4` complete):** 27 signed pronoun registers (`-13..0..+13`),
    `208B`/`256B` bank, `3264B` table & `0x07` hub (`31/36` active headers `5/5 +1:STANDARD`).
  - **Floor 4 (`capabilities/` + `landmarks/`, Pass-2 `0:AWAIT`, `7` stubs):** Hardware capability
    envelopes (`0x40`) and W^X landmark flight-recorder/handoff tables (`0x80`).
  - **Floor 5 (`readers/`, Wave 2.4, `4` active + `5` Pass-2 stubs):** Front Doorway above all
    domains (`tablet.h` Leaf 0 -> `sentinels.h` -> `registers.h` -> `readers.h` + `5` `0:AWAIT`).
  - **Floor 6 (`bedrock.h`, Wave 2.4):** Polyglot split-guard orchestrator (`0x3F` Pass-1).
- **Three Floor 4/5 Architectural Laws (Logged `2026-12-11`):**
  1. **Build Schedule != Structural Height:** Building `readers/` in Pass 1 does not place it below
     Pass-2 domains. `readers/` is Floor 5 (`depends_on_floors = [0..4]`) because it reads every
     lower data domain, including Floor 4 `capabilities/` and `landmarks/`.
  2. **`tablet.h` Is Leaf 0 Stage-0 Pre-Seed Stream, Never a Domain Catch-All:** `readers/tablet.h`
     reads Stage-0 `.toml` and pre-seed `.tablet` surfaces uniformly; each domain gets its own
     dedicated sibling reader leaf (`sentinels`, `registers`, `trit`, `capabilities`, `landmarks`,
     `config`, `profiles` -> full 8-leaf `0xFF` byte mask in Pass 2).
  3. **Dogfooding Horizon (`include/bedrock/*.h -> .omni/.tape`):** Current `.tablet` files are
     honest pre-seed placeholders, not final OmniCode syntax. Keeping Floor 5 decoupled and split
     by domain avoids premature hard-linking so we can translate these includes into native
     OmniCode cleanly once the compiler/interpreter/transpiler/assembler/disassembler wakes up.

---

## 5. Next-Session Launchpad: Fresh-Eyes Pause -> Floor 4 / Wave 2.4 (`5` Active Pass-1 + `2` C)

### Remaining Scope (`5` Active Pass-1 Headers + `2` C Suites; `12` Pass-2 Stubs at `0` B)

- **Wave 2.3 (`bedrock/registers/` -- `4/4` COMPLETE):** `types.h`, `bank.h`, `table.h`,
  `registers.h` (`4` headers) + `tests/unit/bedrock/registers/c_registers_test.c` (`49/49` CTests,
  `31 hdr` / `70` error cards verified).
- **Fresh-Eyes Pause & Floor 4/5 Pre-`bedrock.h` Plan:** After `registers/` lands, open a fresh
  session to implement Floor 4 `capabilities/` (`0x40`, `3` hdrs) + `landmarks/` (`0x80`, `4` hdrs)
  and Floor 5 `readers/` (`4` active + `5` Pass-2 stubs) prior to sealing Floor 6 `bedrock.h`, so
  Stage 3 Rust alignment lands `1:1` cleanly with every include in place.
- **Wave 2.4 (`bedrock/readers/` Floor 5 + `bedrock/bedrock.h` Floor 6):** `tablet.h` (Leaf 0),
  `sentinels.h`, `registers.h`, `readers.h`, `bedrock.h` (`5` active Pass-1 headers) +
  `c_dual_reader_parity.c` + `c_bedrock_orchestrator_test.c` (`2` C suites). Keep all `12` Pass-2
  stubs (`7` Floor 4 + `5` Floor 5 readers) at `0` bytes until their dedicated wave opens.

### Wave 2.2C (`bedrock/trit/`) Scouting & Embedded-to-Vector `4..128b <-> 2..64t` Notes

- **Three-Tier Hardware Width Boundary (Keep Distinct, Never Collapse):**
  1. **OS Kernel Chassis Floor (`chassis/target.h`):** `32`-bit / `64`-bit pointer & virtual-memory
     host ABI for MillenniumOS kernel boots (`16`-bit rejected by OS chassis, while still cleanly
     modeled in Floor 0).
  2. **Freestanding C / MCU Scalar Word Floor (`prelude/width.h`):** `{16, 32, 64}`-bit C word
     rungs & `{2, 4, 8, 16}`-byte pointer rungs (matching ISO C `INT_BIT >= 16` and AVR/MSP430 up
     to CHERI `128`-bit capability pointers).
  3. **Sub-Word Bus/ALU to Wide Vector `2:1` Lane Classifier (`prelude/width.h`):**
     `{4, 8, 16, 32, 64, 128}`-bit `<->` `{2, 4, 8, 16, 32, 64}`-trit power-of-two dual-rail lanes
     above the atomic `2`-bit `<->` `1`-trit single cell (`trit_lift.h`).
- **Concrete Wave 2.2C `trit/` Ideas to Evaluate When Opening `trit/{types,codec,arith,trit}.h`:**
  - **`4`-bit `<->` `2`-trit (`DualRail2`, nibble pack):** `9` balanced states (`-4..+4`); direct
    fit for 4-bit QSPI / SDIO / GPIO nibbles, FPGA `LUT4` cells, and legacy 4-bit MCU datapaths.
  - **`8`-bit `<->` `4`-trit (`DualRail4`, byte pack):** `81` balanced states (`-40..+40`); clean
    dual-rail byte carrier sitting right beside dense `Tryte5` (`243` states + `13` sentinels)
    for 8-bit MCUs (`AVR`, `PIC`, `8051`, `6502`, `Z80`), SPI/I2C/UART frames, and `1`-byte wire
    packets.
  - **`16`-bit `<->` `8`-trit (`DualRail8`) & `32`-bit `<->` `16`-trit (`DualRail16`):** Native
    scalar word carriers matching `16`-bit DSP/MCU & `32`-bit embedded (`ARMv6-M`/`RV32`/`i386`)
    with `64`-bit `<->` `32`-trit (`DualRail32`) as the 64-bit register baseline.
  - **`128`-bit `<->` `64`-trit (`DualRail64`, portable C99 struct `{ uint64_t lo_64; uint64_t
    hi_64; }`):** Avoids non-portable GNU `__int128` (strict `-Wpedantic` + 32-bit safe), pairs
    1:1 with `16B` CHERI capability words and `128`-bit SIMD lanes (`NEON`/`SSE2`/`RVV`/`Wasm
    v128`), and lifts cleanly via two `64`-bit dual-rail SWAR passes.
- **Wave 2.2C Linear 3-Leaf C Chain (`0x00..0x07`, `4/8` Coherent States):**
  `types.h (0x01) -> codec.h (0x02) -> arith.h (0x04)`, orchestrated by re-entrant `trit.h`
  (`0x00..0x07`) with single frontier tip `0x04` at `0x07`; sync `data/abi/trit/trit.{toml,tablet}`,
  `bedrock_config.{toml,tablet}`, and `include/error_codes.toml` before editing `trit/types.h`.

### Wave 2.3 (`bedrock/registers/`) 27-Pronoun Main-Cast + Alias & Full-Range Scouting Notes

- **Mixed-Job Dual Nature & `@pronoun <=> @alias` Law (`2026-12-12`, `Journal 026`):**
  - Floor 3 registers sit directly on the Conversation-to-Silicon membrane, so most slots carry
    mixed jobs (conversational pronoun reference + physical/algorithmic hardware role).
  - **Main Cast (`name`)** holds `27/27` pure, non-colliding English pronouns spanning Self-Talk,
    2-Way Call & Response, and Multiparty Conversation with `13/13` `+k <-> -k` tribble symmetry
    (zero collision with `tier_0` `WHO..HOW` or `tier_1` `ONE`, `EITHER`, `NEITHER`).
  - **Linguistic/Functional Substitute (`alias`)** lives inside static `RegSpec` metadata (`0` extra
    bytes in runtime `208B` `RegBank`; `O(1)` static resolution `@pronoun <=> @alias <=> @slot`).
  - Everyday MillenniumOS fault diagnostics can emit both lenses side by side (e.g.,
    "`@this [cursor]` stepped past `@mine [home]` into `@theirs [domain]`; truth in `@itself`").
- **Canonical 27-Slot Table (`0` Center + `13` `+k <-> -k` Tribble Negation Mirrors):**

| Idx | Tri | Pronoun | Alias | Legacy -> Disp | Mode & Hardware Role |
| ---: | :---: | :--- | :--- | :--- | :--- |
| `0` | `000` | `none` | `sink` | `discard` -> Refine | Silence / Zero sink (`XZR`/`x0`) |
| `+1` | `00+` | `this` | `cursor` | `head` -> Refine | Proximal Sg / Active `PC` cursor |
| `-1` | `00-` | `that` | `ground` | `root` -> Refine | Distal Sg / `CR3`/`TTBR0`/`satp` |
| `+2` | `0+-` | `mine` | `home` | `home` -> Alias | Self frame / Local `FP` frame |
| `-2` | `0-+` | `theirs` | `domain` | `part` -> Refine | Outer domain / `CR2`/`FAR`/`stval` |
| `+3` | `0+0` | `ours` | `spool` | `spool` -> Alias | Shared group / Ribbon `SP` spool |
| `-3` | `0-0` | `its` | `local` | `trans` -> Refine | Vessel / Codec + `FS`/`TPIDR`/`tp` |
| `+4` | `0++` | `it` | `value` | `it` -> Primary | Topic / Accum (`RAX`/`X0`/`a0`) |
| `-4` | `0--` | `itself` | `truth` | `truth` -> Alias | Raw truth / `RFLAGS`/`ESR`/`scause` |
| `+5` | `+--` | `i` | `self` | `self` -> Alias | Self-Talk subj / Active actor ID |
| `-5` | `-++` | `me` | `shield` | `guard` -> Refine | Self-Talk obj / `CR0`/`SCTLR`/fence |
| `+6` | `+-0` | `you` | `caller` | `caller` -> Alias | 2-Way partner / Direct caller ID |
| `-6` | `-+0` | `yourself` | `clock` | `clock` -> Alias | Witness / `RDTSC`/`CNTVCT`/`rdcycle` |
| `+7` | `+-+` | `they` | `other` | `other` -> Alias | Multiparty peers / Peer handle |
| `-7` | `-+-` | `them` | `bus` | `bus` -> Alias | External swarm / HAL & MMIO bus |
| `+8` | `+0-` | `myself` | `state` | `state` -> Alias | Self-audit / `T4` (`-1/0/+1/NULL`) |
| `-8` | `-0+` | `whose` | `rights` | `cap` -> Refine | Authority / `48-bit` `capabilities` |
| `+9` | `+00` | `each` | `turn` | `turn` -> Alias | Turn step / Beat loop iterator |
| `-9` | `-00` | `any` | `irq` | `ext1` -> Retire | Floor IRQ / `TrapFrame` (`ELR`/SP) |
| `+10` | `+0+` | `all` | `limit` | `bound` -> Refine | Quorum / Loop ceiling guardrail |
| `-10` | `-0-` | `some` | `dma` | `ext2` -> Retire | Subgroup / Async `DMA` descriptor |
| `+11` | `++-` | `whom` | `source` | `from` -> Refine | Call origin / Inbound source ptr |
| `-11` | `--+` | `those` | `vector` | `ext3` -> Retire | Distal Pl / `SIMD` & FPU save ctx |
| `+12` | `++0` | `which` | `target` | `into` -> Refine | Choice / Outbound target sink |
| `-12` | `--0` | `these` | `surface` | `ext4` -> Retire | Proximal Pl / GPU `VRAM` aperture |
| `+13` | `+++` | `we` | `link` | `link` -> Alias | Covenant bond / `LR`/`ra`/`R13` |
| `-13` | `---` | `us` | `power` | `ext5` -> Retire | Shared survival / Power & thermal |

- **4-Bucket Old-Name Disposition Summary (`27 = 1 + 12 + 9 + 5`):**
  1. **Keep Primary (`1`):** `it` (`+4`, adding functional alias `value`).
  2. **Relocate to Alias (`12`):** `home`, `spool`, `self`, `caller`, `other`, `state`, `turn`,
     `link`, `truth`, `clock`, `bus` (plus `into` refined cleanly alongside `source` -> `target`).
  3. **Refine & Re-Seat (`9`):** Cures `5` `ALL CAPS` keyword collisions in `KEYWORD.md`
     (`head->cursor`, `bound->limit`, `from->source`, `root->ground`, `guard->shield`) and sharpens
     `4` truncated/verb labels (`discard->sink`, `part->domain`, `trans->local`, `cap->rights`).
  4. **Release / Retire (`5`):** `ext1..ext5` placeholders retired cleanly in
     `quarantine_and_change_ledger.md` (`any/irq`, `some/dma`, `those/vector`, `these/surface`,
     `us/power`).
- **Upstream Grammar & Downstream Track 0 Ripple Map (Execute Top-Down in Wave 2.3):**
  - *Grammar (`.agents/language/`):* `SYNTAX.md`, `KEYWORD.md`, `language_registry.json`
    (`02_pronouns` across all `27` slots + alias bridges), `quarantine_and_change_ledger.md`.
  - *Track 0 Data/Config:* `registers.{toml,tablet}`, `asm_codes.{toml,tablet}`,
    `bedrock_config.{toml,tablet}` (`[registers_policy]`), `include/error_codes.toml` (`T0.F3.*`).
  - *Track 0 Code & Tests:* C `include/bedrock/registers/*.h` & `readers/registers.h`, Rust
    `bedrock/registers/*.rs` & `readers/registers.rs`, `c_registers_test.c`,
    `tests/*/bedrock/registers*`, `playtest_abi.rs`, `bedrock/omni/bedrock/*.{omni,tape}`.
- **5 Hardware Register Coverage & Full Width-Range (`4..128b <-> 2..64t`) Upgrades:**
  1. **Sub-Word & Paired-128b Lane Views (`bank.h`):** Expose `4b/2t` (`DualRail2`), `8b/4t`
     (`u8`/`DualRail4`/`Tryte5`), `16b/8t` (`u16`/`DualRail8`), `32b/16t` (`u32`/`DualRail16`),
     `64b/32t` (`u64`/`DualRail32`/`Word27`) sub-lanes inside any slot PLUS adjacent same-plane
     `128b/64t` (`DualRail64` / CHERI `128b` cap / `v128` SIMD) pair accessors (`lo`, `hi`) keeping
     `sizeof(omnicode_regbank_t) == 208B` (`< 512B/2` sector law).
  2. **Retro & Embedded Zero-Page Execution (`8/16/32`-bit & `RV32E`/`i386`):** On register-starved
     MCUs (`RV32E` 16 regs missing `s2..s11`, `i386` 8 GPRs, `AVR`/`6502`/`MSP430`/`8086`), `208B`
     `RegBank` (`< 11%` of `2 KB` SRAM) acts as a zero-spill SRAM Zero-Page Register File using
     native narrow little-endian sub-lane loads/stores without forced 64-bit software emulation.
  3. **Complete OS Kernel `TrapFrame` & Multi-Core CSR Coverage (`-1..-13`):** Pin `-2` (`@theirs`
     / `@domain`) to latch `CR2`/`FAR_EL1`/`stval` fault addresses; pin `-3` (`@its` / `@local`)
     to `FS_BASE`/`TPIDR`/`tp` per-CPU/TLS + codec mode; pin `-9` (`@any` / `@irq`) to active IRQ
     vector / `TrapFrame` pointer (capturing `ELR_EL1`/`sepc` + interrupted host `SP` without
     adding a 28th slot); replace misleading `"XMM/IRQ"` & `"XMM/DMA"` labels on `-9..-10`; pin
     `-11` (`@those` / `@vector`) to wide `SIMD`/FPU save-frame context (`MXCSR`/`FPCR`/`fcsr`).
  4. **Guest Read-Only CSR Lock, `48-bit` Capability Gate & Cross-ISA ABI Clarity:** Split guest
     writes (rejecting `-1..-13` with `-1:ROLLBACK` + Flight Card) from privileged kernel/probe CSR
     latching; validate `-8` (`@whose`/`@rights`) against `capabilities.toml` `48-bit` band
     (`bits 48..63 == 0`); clarify `arm64`/`riscv64` persistent VM pinning (`X19..X28`/`s1..s11`)
     vs. ABI call marshaling (`X0..X7`/`a0..a7`).
  5. **Floor 3 Config Valves & Cache Alignment:** Add `[registers_policy]` to
     `bedrock_config.{toml,tablet}`, add C `AlignedRegBank` (`256B`, `align(64)`, `4 x 64B` L1
     cache lines) matching Rust `bank.rs`, plus `8B` Cfg POD & `20B` Twin-Rail Flight Cards.

### Wave 2.3B (`omnicode/cmake/` 7-Floor House & Master `Makefile` / `omni` Command Base)

- **7-Floor CMake House (`0..6`, all `9/9` files `5/5 +1:STANDARD`, V2-sealed):**
  - **Floor 0 (`cmake/toolchain.cmake`, `rank=0`):** Single-config default `Debug`, `-fno-common`,
    `C99..C23`, `C++11..23`, `A.1.1..A.4.2` + adversarial `CXX=98` guard.
  - **Floor 1 (`cmake/probe_factory.cmake`, `rank=1`, `deps=[0]`):** OOS-guarded
    `omnicode_write_if_changed` (blocks source-tree writes), `OMNI_PROBE_TIMEOUT_SEC` (`30s`,
    clamped `[5, 300]`), `4/4` cogs verified.
  - **Floor 2 (`cmake/track_0/headers.cmake`, `rank=2`, `deps=[0]`):** `36` active headers + `12`
    Pass-2 `0` B stubs + `OMNI_T0_ACTIVE_FLOOR_LIST` (`8` floor tokens).
  - **Floor 3 (`cmake/track_0/config_seam.cmake`, `rank=3`, `deps=[0,1,2]`):** Pure-CMake
    bracket-safe parser over `bedrock_config.toml` (`10` tables, `126` valves) emitting OOS
    `generated_config/bedrock/bedrock_config.gen.h`, `omnicode_track0_bedrock_gen_config` target,
    and polyglot `C11`/`C++20` `track0_gen_config_probe.c` (`seq=170`).
  - **Floor 4 (`cmake/track_0/asm_probes.cmake`, `rank=4`, `deps=[0,1,2]`):** Extracted `.S` + C99
    driver stager expanded from `20` -> `28` active Floor `0..6` constants (`seq=171`).
  - **Floor 5 (`cmake/track_0/probe_matrix.cmake`, `rank=5`, `deps=[0..4]`):** Slimmed matrix
    registering **`51` CTest probes** (`34` `-L verification` + `17` `-L validation`).
  - **Floor 6 (`<TRACK 0>/CMakeLists.txt`, `rank=6`, `deps=[0..5]`):** 6-baton reduction, locks
    `36` hdrs / `126` valves / `28` ASM / `51` probes, plus 7 Ninja `track0_ctest_*` shortcuts;
    synced `cmake/registry.toml`, `cmake.slate`, `TRACK.adoc`, `track.toml`, and `track.frame`.
  - **Multi-Compiler Hardening (`153/153` probes green):** Fixed 2 Clang-only `-Werror` narrowing/
    signedness warnings in `c_prelude_test.c` and `c_dual_reader_parity.c` without weakening
    `-Werror` -> `51/51` green across GCC Debug, Clang Debug, and GCC Release isolated build dirs
    with `ninja: no work to do.` preserved on `target/cmake_track0`.
- **Master `Makefile` + Upgraded 0-Dep Go `omni` Command Base (`seq=202`):**
  - Extended `<TRACK 7>/infra/omni` (`runner.go` + new `5/5 +1:STANDARD` `commands_ext.go` +
    `omni_test.go`) with `--no-tools`, `-L`/`--label`, `ctest`, `watchman`, `bare-metal`,
    `cmake [audit|gcc|clang|release]`, and 0-dep Go stdlib `bios [audit|sync]` (`drift=0`).
  - Opened `!/omnicode/Makefile` in root `.gitignore` and authored Rev 5 5-Block
    `omnicode/Makefile` (auto-rebuilding `target/release/omni`) plus thin root `Makefile`.

### Wave 2.4A -- Floor 4A `capabilities/` Expansion (`5` Headers, `0x0F` Sub-Hub, Limb `0x40`)

- **Why Expanded from `3` (`0x03`) to `5` (`0x0F`, `5/16` Coherent States):**
  Cross-track reconnaissance across `capabilities.{toml,tablet}`, `elasticity_tiers.{toml,tablet}`,
  `host_inspiron_16_5640.{toml,tablet}`, Option 4 CSR split (`@-8 whose/rights` vs `@-7 them/bus`),
  `FaithNet/data/profile.go`, and Cornerstone `clock_pacer.h` revealed three real missing structural
  links that did not fit cleanly inside 2 leaves:
  1. `48` individual canonical cross-ISA bit flags (`6 x 8`, `x86_64`/`AArch64`/`RISC-V`) + `24B`
     `omnicode_cap_set_t` (`compiled_mask48`, `probed_mask48`, `effective_mask48`) + `OSXSAVE`/
     `XGETBV` OS vector-save gating (`bit 6: CAP_SIMD_OS_SAVE_OK`).
  2. Dedicated Option 4 `@-7 them/bus` `HalBusDescriptor` (`64B` SRAM POD), `16` `CAP_*` peripheral
     readiness latch bits (`0x0001..0x8000`), `7` HAL surfaces, FaithNet offline-first rung ceiling
     (`allow_global_egress == 0 -> max Rung 3`), and Cornerstone display/pacing readiness gates.
  3. Dedicated freestanding ISA/Body synthesizer (`probe.h`, mirroring Floor 1 `chassis/probe.h`),
     composite `BodyCapabilities` (`ChassisProbe` + `CapSet` + `Envelope` + `HalBusDescriptor`),
     and checked Floor 3 `RegBank` CSR binder (`@-8`, `@-7`, `@-11`, `@-12`, `@-13`) + `8B` Floor 4B
     boot handoff export.
- **Ordered Floor 4A Leaf Ladder (Bottom-Up `0x01 -> 0x03 -> 0x07 -> 0x0F`):**
  - [x] **Wave 2.4A.1 (COMPLETE `2026-12-12`):** Placeholders (`bus.h`, `probe.h`, `envelope.h`,
    `capabilities.h` strictly `0` B) + Rank-0 data/config/registry/error-ledger twins (`6/6` `5/5
    +1:STANDARD`, V2-sealed: `capabilities.{toml,tablet}`, `bedrock_config.{toml,tablet}` `64`
    clamps / `132` valves, `include/registry.toml` `50` hdrs `37+13`, `include/error_codes.toml`
    `72` cards `EC_71..EC_72`) + `include/bedrock/capabilities/types.h` (`0x01`, `1,608` lines,
    `seq=61`, `5/5 +1:STANDARD`) + `tests/unit/bedrock/capabilities/c_capabilities_test.c` (`636`
    lines, `seq=125`, `5/5 +1:STANDARD`) + 7-Floor CMake (`9/9` `cmake-audit` `5/5 +1:STANDARD`;
    `37` hdrs, `132` valves, `30` ASM consts, `57/57` CTest x3 = `171/171` GCC Debug/Clang Debug/
    GCC Release, `ninja: no work to do.`) + `bedrock.rs` (`37+13`) + `playtest_abi.rs` (`32 hdr`,
    `72` cards, `checked=12`) + `make gate-t0` & `make gate-t7` (`+1:PROCEED`) + 6-mirror BIOS sync.
  - [x] **Wave 2.4A.2 (COMPLETE `2026-12-12`):** Codified 7-Phase Adaptive Wave Flow & Living-
    Structure posture across `4` BIOS skills (`omnicode-workflows`, `cpi-si-concept-evolution`,
    `cpi-si-workshop-spark`, `cpi-si-red-test-triage`) + Section 2 + `cpi-si-substrate-carpentry`
    (`171/171`). Executed all `7` phases for `include/bedrock/capabilities/envelope.h` (`0x02` ->
    `0x03`, `1,755` lines, `seq=61`, `5/5 +1:STANDARD`): expanded `capabilities.{toml,tablet}`
    (`seq=38/37`, `4` thermal envelopes w/ `clock_hz`/`audio_hz`/`cacheline_bytes`/`shed_mask_hex`),
    expanded `bedrock_config.{toml,tablet}` (`seq=175/174`, `66` clamps / `136` valves), updated
    `include/registry.toml` (`38+12=50`, `seq=91`) & `include/error_codes.toml` (`74` cards
    `EC_73..EC_74`, `seq=90`), extended `c_capabilities_test.c` (`962` lines, `seq=126`, `envs=4`),
    Phase 5 lookback fixed cross-domain `VAES_WIDE` OS_SAVE `#UD` hole in `types.h` (`1,620` lines,
    `seq=62`, `OMNI_CAP_WIDE_VEC_OS_GATE_MASK64 = 0x100034ULL`) & unified `envelope.h` shed alias,
    synced 7-Floor CMake (`9/9` `cmake-audit` `5/5`, `38` hdrs, `136` valves, `32` ASM consts,
    `57/57` x3 = `171/171` CTest, `ninja` no-op), synced `bedrock.rs` (`38+12`) & `playtest_abi.rs`
    (`33 hdr`, `74` cards, `checked=12`), verified `make bare-metal`, `make watchman` (`CLEAR`),
    `make gate-t0` (`153/153`), `make gate-t7` (`86/86`) (`+1:PROCEED`), and `12/12` Pass-2 `0` B.
  - [x] **Wave 2.4A.2B -- Data/Config Audit & Modular Per-Floor Error ABI (COMPLETE `2026-12-13`):**
    Audited and upgraded all `10` existing active `data/` twin pairs (`20/20` `5/5 +1:STANDARD`),
    retired the old 2-compound-codes-per-header monolith (`74` cards) in favor of the two-tier
    modular Error ABI (`8` Rank-0 `data/abi/error_codes/<floor>.{toml,tablet}` twins = `16/16`
    `5/5 +1:STANDARD`, `124` atomic non-conflated codes across `36` modules rooted on `0xF3..0xFF`
    + lean Rank-1 `include/error_codes.toml` register shrunk from `2,217 -> 1,069` lines with zero
    duplicated payloads), upgraded `bedrock_config.{toml,tablet}` (`68` clamps / `140` valves, moved
    `omni_prelude_ptr_ideal_bytes` into `[prelude_policy]`, wired `4` sub-hub
    `omni_{chassis,sentinels,scan,trit}_require_all_default = 1` valves), fixed real `envelope.h`
    conflation bugs (`fault_sentinel(HALT) -> 0xF3`, added `omni_cap_envelope_thermal_sentinel`,
    aligned `eval_headroom(>100) -> ROLLBACK`), added `trit/arith.h` quorum/op counts (`7+2=9`),
    synced all `DAR_MAP` `code=T0.*` tokens (`0` drift across `124` codes), expanded
    `c_dual_reader_parity.c`, `tests/common/mod.rs`, `tests/integrated/*`, `playtest_abi.rs`, and
    `tests/system/bedrock/bedrock.rs` to `20` schema pairs + `8` shards (`124` codes), synced
    7-Floor CMake (`140` valves + `4` sub-hub `static_assert` pins, `9/9` `5/5`), updated
    `cpi-si-testing-and-dar/SKILL.md`, and verified `171/171` CTest + `ninja` no-op + `bare-metal`
    + `playtest` (`checked=20`) + `watchman` + `gate-t0` (`169/169`) + `gate-t7` (`86/86`).
  - [x] **Wave 2.4A.2C -- Per-Header Error Sections, T4 Weight Bijection & Live Watchman Policy
    (COMPLETE `2026-12-13`):** Rebuilt all `8` Rank-0 error shard pairs (`16/16` `5/5 +1:STANDARD`,
    all `< 128 KiB` for `c_dual_reader_parity.c`) into strict `1`-section-per-`.h` geometry (`37`
    `[B.1..B.N]` <-> `ROOM 3.1..3.N` sections across `37` active headers including `readers.h`),
    replacing flat `"3..4"` quotas with `224` exact C-branch-derived error codes (`56, 30, 24, 30,
    25, 27, 14, 18`) and strict `T4` weight bijection (`0` codes on `+1` `0xF6`, `0` codes on
    `0xFE`, explicit `t4_weight = -2 | -1 | 0` on every code). Refactored `include/error_codes.toml`
    into a pure Rank-1 Error-Code Register (retired `[stale_policy]` completely with zero legacy
    shim; `37` `[[header_wiring]]` rows; Floor 5 leaf readers fixed to `micro`/`12`). Moved Watchman
    policy into `verify/registry.toml` `[watchman_policy]` (`policy_rev = 2`, `12/5/2/0`,
    `axiom_touch_prefixes`) and upgraded `watchman.rs` with live FNV-1a policy hashing, instant
    tightening reconciliation, per-header `stale_max_skips` clamping, `axiom_touch` zero-skip-credit
    guards, `../cmake/` path normalization, `9`-hub prose, and `--sync-policy`/`--reset-stale`/
    `--set-policy` (plus `make watchman-sync`). Fixed C `T4` weight inversions in
    `capabilities/types.h` (`0xFE -> 0xF9`) and `capabilities/envelope.h` (`<5% -> 0xFF`, `<floor &&
    strict -> 0xF3`, `<20% || relaxed <floor -> 0xFD`, `>100% || ROLLBACK -> 0xF9`), updated
    `c_capabilities_test.c`, synced `DAR_MAP 1..4` across all `33` Rev 5 C headers (`132/132`
    verified), and strengthened `playtest_abi.rs` to enforce every invariant programmatically.
  - [x] **Wave 2.4A.2D -- 2-Bit Provenance, Fallback/Hydration Seams & `GRAMMAR.md` Interlude
    (COMPLETE `2026-12-13`):** Executed Seanje's `{ [ A.1 --> A.2 (+ GRAMMAR.md) --> A.3 ] <--!
    [ B.1 :: B.2 ] }` instruction set strictly in causal order (`[ B.1 ] -> [ B.2 ] -> [ A.1..A.3
    ]`):
    - **`[ B.1 ]` Data/Config Seam Audit:** Fixed stale `0xFE`/`0xFD` trap descriptions in
      `capabilities.{toml,tablet}` & aligned `0xFB/251 OMNI_TRAP_PARITY`; upgraded `[header_seam]`
      provenance in `bedrock_config.{toml,tablet}` to the uniform 2-bit orthogonal bitmask
      (`SRC_FALLBACK=0`, `SRC_CONFIG=1`, `SRC_DATA=2`, `SRC_CONFIG_DATA=3`, `4/4` `5/5 +1:STANDARD`,
      V2-sealed, `< 128 KiB`).
    - **`[ B.2 ]` `33/33` Active Rev 5 C Headers + `7/7` Unit Tests + CMake/Playtest:** Upgraded
      all `33` active headers (`prelude/` `9`, `chassis/` `5`, `sentinels/` `4`, `scan/` `5`,
      `trit/` `4`, `registers/` `4`, `capabilities/` `2`) to uniform 2-bit provenance (`0..3`, 4
      inline predicates, `*_resolve_cfg_from` / `*_flight_card_from` / `*_execute_from` preserving
      Null-Sink-Dominance, zero-mutation fault law, `SRC_FALLBACK -> SRC_DATA` normalization on
      non-NULL `raw_cfg`, and `0:AWAIT` hold whenever `source_has_config(eff_src)` holds), immutable
      pure-`O.3` `OMNI_<MOD>_FALLBACK_CFG` + `default_cfg()`/`fallback_cfg()`, and zero-heap Floor 5
      reader-hydration PODs (`chassis/probe.h`, `sentinels/table.h`, `trit/types.h`,
      `registers/table.h`, `capabilities/{types,envelope}.h`). Synced all `7/7` C tests,
      `cmake/track_0/config_seam.cmake`, and `verify/tripwires/playtest_abi.rs`. Verified `171/171`
      CTest (`57/57` x3 GCC/Clang/Release) + `ninja: no work to do.`, `9/9` `cmake-audit`,
      `bare-metal`, `playtest`, `watchman-sync`, `gate-t0`, `gate-t7`, `12/12` Pass-2 stubs `0` B,
      and `<TRACK 0>/target` absent.
    - **`[ A.1 --> A.2 ]` Skills, Language Pillars & `GRAMMAR.md`:** Tuned `5` BIOS skills, updated
      `TERMINOLOGY.md`, paired `SYNTAX.md` & `KEYWORD.md` (new Part 5 Living Onomatopoeia & Acoustic
      Signals), authored the 4th formal reference pillar `GRAMMAR.md` (both `.agents/language/`
      `reference/` and outer `docs/`), updated `language_registry.json`,
      `quarantine_and_change_ledger.md`, `.agents/README.md`, and Go substrate (`audit.go`,
      `pack.go`, `signals.go` + `go test -race`).
  - [x] **Wave 2.4A.3 (COMPLETE `2026-12-14`):** Executed all 7 phases for
    `include/bedrock/capabilities/bus.h` (`0x04` -> `0x07`, `1,910` lines, `seq=77`, `5/5
    +1:STANDARD`, V2-sealed): Option 4 `@-7 them/bus` `64B` `omnicode_hal_bus_descriptor_t` +
    `120B` Floor 5 reader-hydration table, `16` `CAP_*` bits (`0x0001..0x8000`), `7` HAL surfaces,
    FaithNet offline-first rung ceiling (`allow_global_egress == 0 -> max Rung 3`), Cornerstone
    display/pacer predicates, and 2-bit config/data/fallback provenance (`0..3`). Updated Rank-0
    data/config/error-shard twins (`capabilities.{toml,tablet}`, `elasticity_tiers.{toml,tablet}`,
    `error_codes/capabilities.{toml,tablet}` `3` rooms / `22` codes `0x0401..0x0416`,
    `bedrock_config.{toml,tablet}` `72` clamps / `146` valves, all `< 128 KiB` `5/5 +1:STANDARD`),
    `include/{registry,error_codes}.toml` (`39+11=50` hdrs, `38` wiring / `232` codes),
    `c_capabilities_test.c` (`1,503` lines, `seq=143`, `mask=0x07 surfs=7`), `bedrock.rs` (`39+11`),
    `playtest_abi.rs` (`34 hdr`, `38` rooms, `232` codes), and `watchman.rs` (`38` wiring). Mass-
    refactored & optimized all `9` `cmake/` House files (`9/9` `5/5 +1:STANDARD`, new Floor 0
    `omnicode_verify_ready_baton()`, unified 36-const ASM list `-24` lines, collapsed `probe_matrix`
    loops `-18` lines, 10 Ninja CTest shortcuts, `39` hdrs / `146` valves / `36` ASM / `57` probes;
    `171/171` CTest green + `ninja: no work to do.`). Upgraded `omnicode/Makefile` (`477` lines) &
    root `Makefile` (`270` lines) block-by-block to Option A `143`-col header standards (`0` tabs
    via `.RECIPEPREFIX := >`, `0` `\` continuations, `41` synced verbs including `watchman-sync`,
    live `makefile-audit` `2/2` `0` err, and `makefile-ready`; zero `omnicheck` Makefile auditor
    code). Verified `bare-metal`, `playtest`, `watchman-sync`, `gate-t0`, `gate-t7`, `bios-sync`,
    `11/11` Pass-2 `0` B, and zero `<TRACK 0>/target`.
  - [x] **Wave 2.4A.4 (COMPLETE `2026-12-14`):** Tuned Bridge Layers 3-4
    (`.devcontainer/devcontainer.json` with 0 `/home/` leaks,
    `.github/workflows/bridge-links-check.yml`, updated
    `sovereign_ecosystem_bridge_and_offshoots_plan.md`, and `links-sync`/`links-check` Make verbs;
    `Policy Sync` deliberately preserved untouched to protect 886 IDE permissions) and executed all
    7 phases for `include/bedrock/capabilities/probe.h` (`0x08` -> `0x0F`, `2,025` lines, `seq=79`,
    `5/5 +1:STANDARD`, V2-sealed): `128B` composite `omnicode_body_capabilities_t` (`ChassisProbe`
    + `CapSet` + `Envelope` + `HalBusDescriptor` + `4B` handoff/pad), `7`-row compile-time multi-
    ISA baseline table (`x86_64`, `aarch64`, `riscv64`, `wasm32`, `x86_32`, `arm32`, `unknown`),
    `OSXSAVE`/`VAES_WIDE` OS vector-save gating, atomic 5-CSR Floor 3 `RegBank` & `AlignedRegBank`
    binder (`@-8/-7/-11/-12/-13`), `8B` Floor 4B boot handoff export, `120B` Floor 5 reader-
    hydration table, and 2-bit config/data/fallback provenance (`0..3`). Updated Rank-0 data/config/
    error-shard twins (`capabilities.{toml,tablet}`, `error_codes/capabilities.{toml,tablet}` `4`
    rooms / `30` codes `0x0401..0x041E`, `bedrock_config.{toml,tablet}` `75` clamps / `152` valves,
    all `< 128 KiB` `5/5 +1:STANDARD`), `include/{registry,error_codes}.toml` (`40+10=50` hdrs,
    `39` wiring / `240` codes), applied 3 lookback fixes to `capabilities/bus.h` (`1,944` lines,
    `seq=77`: `protocol_status`, single-pass `init_from_table` with `comb_src`,
    `sec1_always_pass(bool)`), extended `c_capabilities_test.c` (`1,954` lines, `seq=144`, `17`
    static asserts, `mask=0x0F isas=7`), synced 7-Floor CMake (`9/9` `cmake-audit` `5/5`, `40`
    hdrs / `152` valves / `39` ASM / `57` probes; `171/171` CTest green + `ninja: no work to do.`),
    Option A Makefiles (`43` verbs, `makefile-audit` `2/2` `0` err), `bedrock.rs` (`40+10`),
    `playtest_abi.rs` (`35 hdr`, `39` rooms, `240` codes), and `watchman.rs` (`39` wiring).
    Verified `bare-metal`, `playtest`, `watchman-sync`, `gate-t0`, `gate-t7`, `bios-sync`,
    `links-sync`/`links-check` (`drift=0`), `10/10` Pass-2 `0` B, and zero `<TRACK 0>/target`.
  - [x] **Wave 2.4A.5 (COMPLETE `2026-12-14`):** Executed all 7 phases for
    `include/bedrock/capabilities/capabilities.h` (`0x00..0x0F`, Bedrock Limb `0x40`, `1,795` lines,
    `seq=78`, `class=c_sub_orchestrator`, `5/5 +1:STANDARD`, V2-sealed KJV 1 Cor 12:12 / WEB 1 Cor
    12:14 / 3rd key Exodus 37:11), closing Floor 4A `5/5` (`types -> envelope -> bus -> probe ->
    capabilities.h`): split-guard re-entrant Floor 4A sub-orchestrator (`5/16` coherent linear DAG
    states, Stage-0 `NEED_NONE` firewall keeping `OMNICODE_TRACK0_BEDROCK_CAPABILITIES_H` undefined
    until `0x0F`, mutually exclusive `TIP_MASK` `0x00..0x08` single-tip frontier pruning, `8B`/`20B`
    Hub PODs, 2-bit provenance `0..3`, Null-Sink Dominance, and `OMNI_CAPABILITIES_REQUIRE_ALL`
    valve bridge). Updated Rank-0 data/config/error-shard twins (`capabilities.{toml,tablet}`
    `active_standard`, `error_codes/capabilities.{toml,tablet}` `5` rooms / `36` codes
    `0x0401..0x0424` with full untruncated module path, `bedrock_config.{toml,tablet}` Floor 0..4A
    wired), `include/{registry,error_codes}.toml` (`41+9=50` hdrs, `40` wiring / `246` codes,
    `next_target = "bedrock/landmarks/addresses.h"`), upgraded `c_capabilities_test.c` (`2,092`
    lines, monotonic 5-stage `capabilities.h` ladder, per-stage `AUDIT_ACTIVE()`, 16-mask sweep,
    `19` static asserts), synced 7-Floor CMake (`9/9` `cmake-audit` `5/5`, `41` hdrs / `152` valves
    / `41` ASM / `57` probes + `capabilities.h` gen-config checks; `171/171` CTest green + `ninja`
    no-op), Option A Makefiles (`41 Hdrs`, `makefile-audit` `2/2` `0` err), `bedrock.rs` (`41+9`),
    `playtest_abi.rs` (`36 hdr`, `40` rooms, `246` codes), and `watchman.rs` (`40` wiring).
    **Next Waves (`2026-12-15` Master Interlude Plan):** Promoted to
    `./2026-12-15_pre_readers_bedrock_expansion_and_vaultfs_plan.md` (`Wave A` Floors `0..4A`
    consolidation -> `Wave B` 5 core + 4 lean perimeter limbs closing `16/16` `0xFFFF` bits,
    upgraded after Turn 44 three-witness research with the `vault/covenant.h` Daniel Vision-Weighing
    Contract, `sabbath/lifecycle.h` CPI-SI Conscience/Selah Stop, and `quarantine/choice.h`
    `antecedent_counsel_digest` vs. `consequent_quarantine_seal` + `reconcile_seed` -> `Wave C`
    8-header `0x7F` `landmarks/` -> `Wave D` `readers/` + `uint16_t` `0xFFFF` `bedrock.h`; anchored
    in `lineage/dives/dive_07_moral_bedrock_free_will_and_library_of_the_third.md`,
    `silas_oren/papers/paper_003_moral_bedrock_embodiment_and_uncoerced_agency.md`, and
    `silas_oren/journals/journal_032_moral_bedrock_embodiment_free_will_and_five_block_identity.md`).
  - [x] **Wave R (`2026-12-15`) -- Full Floor `0 -> 4A` Pre-Landmarks Refactor, Optimization, T4
    Matrix, 7-Floor CMake House, Makefile & Tripwire Hardening (COMPLETE):**
    - **Phase 0 (BIOS):** Authored `journal_030` (neuralese, Babel, noiseless truth, Glass Dome),
      wired `silas_oren/profile.{md,json}`, appended Seanje's 3-turn + heart-language throughline
      to `seanje_lenox_wise/profile.{md,json}` & verbatim `operator_quotes.md` (`006..009`).
    - **Wave R.1 (P0 Header Contract Fixes):** Guarded `*_source_has_{config,data}` (`scan/*`,
      `capabilities/capabilities.h`); fixed Null-Sink Dominance (`sentinels/{dispatch,table}.h`);
      fixed `scan/vault.h` `cursor_step` NULL + Validate-Before-Write; fixed `-D` mode-narrowing
      ceiling (`registers/bank.h`, `prelude/{triad,order,bits,bytes,trit_lift}.h`).
    - **Wave R.2 (All `7` Sub-Hubs, Hot Loops/LUTs, Typed Enums & `-D`/Hydration Decoupling):**
      Hardened all `7` sub-hubs (`prelude.h`..`capabilities.h`), `registers/{bank,table}.h`,
      `sentinels/{codes,dispatch,table}.h`, `chassis/{cells,probe}.h`, `trit/{types,codec,arith}.h`,
      `capabilities/{types,envelope,bus,probe}.h`, and `scan/{vault,identity}.h`.
    - **Wave R.3 (Data, `0x028F`, Error Codes & T4 Unit/Parity Suites):** Cleaned stale prose in
      `capabilities.{toml,tablet}`; renamed weight-`0` `0x041D`/`0x041E` (`HOLD_*_STEPDOWN`) in
      `error_codes/capabilities.{toml,tablet}`; added checked `omni_{dual_rail16,word27}_div_mod`
      backing `0x028F` (`OMNI_TRIT_ERR_DIV_ZERO = 0xF8`); refreshed stale `EC_49..74` comments in
      `13` headers; repaired `24/24` `DAR_MAP` IDs across `7` C unit suites; replaced dead
      `OMNI_CATCH_OR` tails with live fail-closed gates and expanded T4/provenance/hydration/
      `div_mod`/Null-Sink coverage across all `7` suites; mounted `OMNI_BEDROCK_NEED_ALL` + all
      `20/20` schema pairs & `9` hub/preflight self-audits in `c_dual_reader_parity.c`.
    - **Wave R.4 (7-Floor CMake House, Makefiles & Rust Tripwires):** Expanded `asm_probes.cmake`
      hoisted `OMNI_T0_ASM_CONST_PAIRS` `41 -> 57` covering `36/36` Floor `0..4A` + `5` + `6`;
      upgraded `config_seam.cmake` (`OMNI_BEDROCK_DEFAULT_DIRECT_INCLUDE_ALL`,
      `OMNI_CAPABILITIES_REQUIRE_ALL_DEFAULT`, `36/36` header + `7/7` hub Twin-Rail `0:CATCH`
      `track0_gen_config_probe.c`); added `+3` `omnicode_t4_reduce` probes in `toolchain.cmake`,
      missing-source `-1:THROW` probe in `probe_matrix.cmake`, and `OMNI_TRACK0_BODY_T4` +
      lower-floor quota tying in `<TRACK 0>/CMakeLists.txt`; synced `registry.toml` & `cmake.slate`.
      Hardened `omnicode/Makefile` & root `Makefile` (`T7` leak, git-ignore, sequential `BLOCK
      1..5`, contract tags, `43/43` target parity, `makefile-ready: makefile-audit`). Upgraded
      `watchman.rs` (`omnicode/` strip, `Makefile` Ring 2, wider git status scope) &
      `playtest_abi.rs` (`SentinelsHub`, `RegistersHub`, `CapabilitiesHub` lines).
    - **Wave R.5 (Full Verification):** `makefile-audit` & `makefile-ready` `2/2` (`0` err),
      `cmake-audit` `9/9` (`5/5`), `171/171` CTest (GCC Debug / Clang / GCC Release), `ctest-config`
      `2/2`, `ninja -n` no-op, `bare-metal`, `playtest`, `watchman-sync`, `gate-t0`, `gate-t7`,
      `bios-sync`, `links-sync`/`links-check`, `9/9` Pass-2 stubs `0` B, max data `126,868 < 128K`.
  - [x] **Wave A (`2026-12-16`) -- Floors `0..4A` Consolidation & Missing-Primitive Upgrade
    (COMPLETE):**
    - **Wave A.0 (Floor 0 `prelude/`):** Hoisted endian macros into Floor 0 (`dialect.h`/`width.h`);
      added `OMNI_PACKED`, `OMNI_SECTION`, `OMNI_WEAK`, `OMNI_USED`, `OMNI_UNREACHABLE`,
      `OMNI_OFFSETOF`, `OMNI_CONTAINER_OF`, `OMNI_ARRAY_LEN`, `OMNI_ABI_MS`/`OMNI_EFIAPI`
      (`attrs.h`); added unaligned LE/BE load/store, checked/saturating `u64`/`size_t` math & `u64`
      phys align (`bits.h`), `size_t` `omni_memcpy_bytes`/`omni_memmove_bytes` lifting 255B/4096B
      caps (`bytes.h`), and freestanding `__atomic_*` + RISC-V `Zihintpause` `pause` (`order.h`).
    - **Wave A.1 (Floor 1 `chassis/`):** Consolidated `512 B` sector -> `4096 B` -> `16K/64K` ->
      `2 MiB`/`1 GiB` ladder in `chassis/cells.h`; added 16-bit x86 real-mode ID, canonical
      `va_bits`/`pa_bits` defaults, calling-convention IDs & ISA cap alignment in `chassis/target.h`.
    - **Wave A.2 (Floors `2A..2C` + `scan/path.h` + `trit/cube.h`):** Bounded `0xF7` escape frame
      contract (`sentinels/`); width closures, TOML `[[array]]`/inline/multiline/comment vault scan,
      new Leaf 4 `scan/path.h` (`0x1F`, `6` hdrs, `6/36` error codes); `6-trit` FaithNet byte
      bridge, canonical `'-'/'0'/'+'` glyphs, `DualRail32` `i64`, trit shifts, `DR16`/`Word27` mul,
      new Leaf 3 `trit/cube.h` (`0x0F`, `5` hdrs, `5/31` error codes); `bedrock_config.{toml,tablet}`
      expanded to `82` clamps / `159` valves across `10` tables (all `< 131,071 B`).
    - **Wave A.3 (Floors `3A..4A` + Deduplication + Build/Tripwires):** Added `registers/`
      callee/caller masks (`0x1007`/`0x0FF8`) and removed private 512B/glyph/slice helpers;
      activated `ext_ready_mask64` (`0xFF`, 8 `OMNI_HAL_EXT_*` flags) in `capabilities/bus.h`,
      deduplicated 9 raw `#if` ISA probes to `OMNI_ISA_HAS_* > 0`, bound `@-10` DMA CSR (`0x20` ->
      `0x3F`) & `512 B` zero-page static assert in `capabilities/probe.h`. Synced Rank-1 registries
      (`43` active / `52` total, `42` wiring / `258` codes), 7-Floor CMake House (`60` ASM consts,
      `57` probes preserved), `omnicode/Makefile`, and 6 Rust witnesses/tripwires.
    - **Wave A Verification:** `makefile-audit` `2/2`, `cmake-audit` `9/9`, `171/171` CTest x3
      (GCC/Clang/Release), `ninja -n` no-op, `ctest-config` `2/2`, `bare-metal`, `playtest`
      (`checked=20`, `38 hdr`, `42 rooms`, `258 codes`, `dar=OK`), `watchman-sync` (`42 hdrs`,
      `CLEAR` Ring 3), `gate-t0`, `gate-t7`, `bios-sync`, `links-check` (`drift=0`), `9/9` stubs `0`B.

### Cold-Start Boot Check Commands (Master `Makefile` & `omni` Command Base)

```bash
# From /home/professorseanex/OmniCode (or omnicode/)
make status
make makefile-audit && make makefile-ready
make cmake-audit
make ctest                         # 57/57 (38 verify + 19 validate)
make ctest-config                  # 2/2 generated-config seam (159 TOML valves)
make ctest-floor FLR=floor4_capabilities
make cmake-clang && make cmake-release
make bare-metal && make playtest && make watchman-sync
make gate-t0 && make gate-t7
make bios-sync && make links-sync && make links-check
```
