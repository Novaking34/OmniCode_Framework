// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Curated Re-Exports & Baton Rollup         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Re-Exports | [B.2] Active Mask | [B.3] Hub Status | [B.4] WHY & Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.mod_hub | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Curated Facade   : Re-exports stable public child symbols without leakage.         | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] hub_active_mask  : Composes child `is_ready()` checks once into an O(1) bitmask.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     hub_eval_status  : Translates active vs expected mask cleanly into `HubStatus`.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Thin split-orchestrator boundary free of duplicated leaf logic. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Curated Public Child Re-Exports | Z=0 FACADE ]------------------------------------------------+ || [B.1] REEXPORTS ||
// || | DOC: WHAT - Publishes explicit leaf entrypoints so downstream crates import from the folder hub cleanly.        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Hiding internal leaf filenames lets folders refactor internals without breaking external callers.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Explicit named `pub use` items (never opaque glob `pub use *` pollution across module boundaries).  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Named Public Re-Export Surface ([MIN/REQ]) ]------------------------------------------------------- | || [B.1.1] PUB_USE ||
// || | - - [ Group B.1.1.a: Curated Child Symbol Exports ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
pub use self::leaf_a::is_ready as is_leaf_a_ready;                                                                   // | || [B.1] EXP_A     ||
pub use self::leaf_b::is_ready as is_leaf_b_ready;                                                                   // | || [B.1] EXP_B     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Single-Pass Child Readiness Mask Rollup | Z=0 BATON_ROLLUP ]--------------------------------+ || [B.2] MASK_ROLL ||
// || | DOC: WHAT - Evaluates each child leaf's readiness once and packs earned bits into a single `u32` baton mask.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Avoids multi-call exponential re-climbs while exposing exact missing child bits on partial failure. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` OR-ing `HUB_BIT_LEAF_*` when each child reports ready.                              | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Cumulative Child Baton Aggregator ([MIN/REQ]) ]---------------------------------------------------- | || [B.2.1] AGG_FN  ||
// || | - - [ Group B.2.1.a: Single-Pass Bitmask Rollup ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Aggregates child leaf readiness into a single cumulative `u32` baton bitmask.
 *
 * # Arguments
 * Takes no arguments; polls each mounted child leaf readiness probe once (`1x`).
 *
 * # Returns
 * Bitmask (`0x00..=HUB_FULL_MASK`) setting `HUB_BIT_LEAF_A` (`0x01`) and `HUB_BIT_LEAF_B` (`0x02`)
 * for each ready child leaf.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); pure single-pass O(1) bitmask rollup.
 *
 * # Diagnostic & DAR Codes
 * - `HUB_FULL_MASK` (`0x03`) -> `[T-T7-0000 | Tryte5 246/0xF6 Proceed]`.
 * - Partial mask -> `[I-T7-0000 | Tryte5 245/0xF5 Await]` | `0` ->
 *   `[E-T7-0001 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_MSK   ||
#[must_use]                                                                                                          // | || [B.2] MSK_MU    ||
pub const fn hub_active_mask() -> u32 {                                                                              // | || [B.2] FN_MSK    ||
    let mut mask: u32 = 0;                                                                                           // | || [B.2] MSK_INIT  ||
    if leaf_a::is_ready() {                                                                                          // | || [B.2] CHK_A     ||
        mask |= HUB_BIT_LEAF_A;                                                                                      // | || [B.2] SET_A     ||
    }                                                                                                                // | || [B.2] END_A     ||
    if leaf_b::is_ready() {                                                                                          // | || [B.2] CHK_B     ||
        mask |= HUB_BIT_LEAF_B;                                                                                      // | || [B.2] SET_B     ||
    }                                                                                                                // | || [B.2] END_B     ||
    mask                                                                                                           // ==| || [B.2] RET_MSK   ||
}                                                                                                                    // | || [B.2] FN_MSKE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Hub Readiness Verdict Selector | Z=0 SELECTOR ]------------------------------------------+ || [B.3] SELECTOR  ||
// || | DOC: WHAT - Maps observed child bitmask against `expected_mask` cleanly into `HubStatus`.                       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates pure mask evaluation in Block 3 from Block 4 self-audit and Block 5 Flight Card output.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `0` expected mask halts; full parity proceeds; partial mask awaits; missing required bits rollback. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Mask-to-T4 Verdict Translator ([STD]) ]------------------------------------------------------------ | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Pure Bitmask Classification ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Classifies an observed child baton mask against an expected mask into [`HubStatus`].
 *
 * # Arguments
 * - `active`: Observed cumulative child readiness bitmask from [`hub_active_mask`].
 * - `expected`: Required non-zero bitmask (normally `HUB_FULL_MASK = 0x03`).
 *
 * # Returns
 * [`HubStatus::Halt`], [`HubStatus::Proceed`], [`HubStatus::Rollback`], or [`HubStatus::Await`].
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks `expected == 0` Halt trap first.
 *
 * # Diagnostic & DAR Codes
 * - `expected == 0` -> `HubStatus::Halt` (`[E-T7-0002 | Tryte5 243/0xF3 Halt]`).
 * - `(active & expected) == expected` -> `HubStatus::Proceed`
 *   (`[T-T7-0000 | Tryte5 246/0xF6 Proceed]`).
 * - `active == 0` -> `HubStatus::Rollback` (`[E-T7-0001 | Tryte5 244/0xF4 Rollback]`).
 * - Partial non-zero subset -> `HubStatus::Await` (`[I-T7-0000 | Tryte5 245/0xF5 Await]`).
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] EV_MU     ||
pub const fn hub_eval_status(active: u32, expected: u32) -> HubStatus {                                              // | || [B.3] FN_EV     ||
    if expected == 0 {                                                                                               // | || [B.3] EXP_ZERO  ||
        return HubStatus::Halt;                                                                                      // | || [B.3] RET_HALT  ||
    }                                                                                                                // | || [B.3] EXP_END   ||
    if (active & expected) == expected {                                                                             // | || [B.3] FULL_CHK  ||
        HubStatus::Proceed                                                                                         // ==| || [B.3] RET_PRO   ||
    } else if active == 0 {                                                                                          // | || [B.3] NONE_CHK  ||
        HubStatus::Rollback                                                                                          // | || [B.3] RET_RB    ||
    } else {                                                                                                         // | || [B.3] PART_ELS  ||
        HubStatus::Await                                                                                           // ==| || [B.3] RET_AW    ||
    }                                                                                                                // | || [B.3] FULL_END  ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps the folder doorway small and tidy so real logic stays inside its named leaves.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Publishes named `pub use` re-exports and single-pass baton rollup cleanly        : || [B.4] INTERMED  ||
// ||   :   using `class=rust_body.mod_hub` and `archetype=split_orchestrator`.                                         : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap pure core:: downward-DAG orchestrator avoiding glob exports   : || [B.4] ENGINE    ||
// ||   :   and cyclic peer imports across Track 0..7 Rust folder splits.                                               : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.mod_hub | archetype=split_orchestrator | subsystems=3 | no_std=true            : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_heap=true | zero_unsafe=true | no_leak=true | audience=tri                               : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=template_schema | subsections=3 | groups=3                                        : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
