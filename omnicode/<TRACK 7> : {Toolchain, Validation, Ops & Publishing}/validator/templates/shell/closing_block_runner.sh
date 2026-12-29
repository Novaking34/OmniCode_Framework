# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING | RUNNER  | [Z:+1] CLOSE  || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS         || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=shell_closing.runner | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]-----+ || [MIN/REQ] C.0   ||
# || | - [class]   shell_closing.runner : `--audit-only` exit, atomic rebuild trigger, `exec "$BIN_PATH" "$@"` & seal.  | || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY]    Readiness : `runner_is_ready()` verifying layout & toolchain before build/exec.  | || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT] Exit Map  : Maps `0` (`+1:PROCEED`), `1` (`-1:ROLLBACK`) & `127` (`NULL:HALT`).  | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]  Baton     : Immutable `SHELL_RUNNER_SEALED=1` & zero-repo-bin Proof Card.        | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]  Exec Gate : Source-safe `runner_main "$@"` executing `exec "$BIN_PATH" "$@"`.    | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS] 3rd Key   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.   | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] Pre-Exec Readiness Gate (`runner_is_ready`) | Z=0 PLAY ]-------------------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Verifies `runner_self_audit` passes before triggering any external cache build or `exec` handoff.    | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures clean POSIX exit codes (`1` or `127`) when prerequisites are absent.                         | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Thin readiness gate invoked by `runner_main` ahead of `runner_needs_build` and `exec`.               | || [C.1] DOC_HOW   ||
# || | ---[ C.1.1: Pre-Exec Readiness Predicate (`runner_is_ready`) ]-------------------------------------------------- | || [C.1.1] READY   ||
# || | - - [ Group C.1.1.a: `runner_is_ready` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
# DOC: runner_is_ready gates cache builds and exec handoff on runner_self_audit.                                      # | || [C.1] DOC_RD1   ||
#   Parameters: none.                                                                                                 # | || [C.1] DOC_RD2   ||
#   Returns / Exit Codes: 0 on ready, 1 on layout fault, 127 if Go is absent.                                         # | || [C.1] DOC_RD3   ||
#   Invariants: Read-only readiness gate invoked prior to any cache build.                                            # | || [C.1] DOC_RD4   ||
#   DAR: [E-LANG-0902 | Rollback] / [E-LANG-0904 | Halt] propagate verbatim.                                          # | || [C.1] DOC_RD5   ||
runner_is_ready() {                                                                                                   # | || [C.1] FN_RDY    ||
    runner_self_audit                                                                                                 # | || [C.1] RDY_SA    ||
}                                                                                                                     # | || [C.1] FN_RDYE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# || +---[ C.2: [STD] [PROJECT] Runner Exit-Code Projection | Z=0 PROJECT ]---------------------------------------------+ || [STD] C.2 PROJ  ||
# || | DOC: WHAT - Projects runner exit codes (`0`, `1`, `127`) onto canonical OmniCode T4 states.                      | || [C.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps launcher diagnostics uniform across Linux, macOS, Git hooks, and CI pipelines.                 | || [C.2] DOC_WHY   ||
# || | DOC: HOW  - Pure `case` function mapping `0 -> +1:PROCEED`, `1 -> -1:ROLLBACK`, `127/* -> NULL:HALT`.            | || [C.2] DOC_HOW   ||
# || | ---[ C.2.1: Exit-Code to T4 Verdict Projector (`runner_project_verdict`) ]-------------------------------------- | || [C.2.1] PROJ    ||
# || | - - [ Group C.2.1.a: `runner_project_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
# DOC: runner_project_verdict maps runner exit codes (0/1/127) onto T4 verdict strings.                               # | || [C.2] DOC_PV1   ||
#   Parameters: $1 - numeric runner exit code (defaults to 127 when omitted).                                         # | || [C.2] DOC_PV2   ||
#   Returns / Exit Codes: prints `+1:PROCEED`, `-1:ROLLBACK`, or `NULL:HALT` (exit 0).                                # | || [C.2] DOC_PV3   ||
#   Invariants: Pure total case mapping aligned across Linux/Darwin runners.                                          # | || [C.2] DOC_PV4   ||
#   DAR: 1 -> [E-LANG-0902 | Rollback]; 127/* -> [E-LANG-0904 | Halt].                                                # | || [C.2] DOC_PV5   ||
runner_project_verdict() {                                                                                            # | || [C.2] FN_PV     ||
    case "${1:-127}" in                                                                                               # | || [C.2] PV_CS     ||
        0) printf '+1:PROCEED\n' ;;                                                                                   # | || [C.2] PV_0      ||
        1) printf '-1:ROLLBACK\n' ;;                                                                                  # | || [C.2] PV_1      ||
        *) printf 'NULL:HALT\n' ;;                                                                                    # | || [C.2] PV_127    ||
    esac                                                                                                              # | || [C.2] PV_CE     ||
}                                                                                                                     # | || [C.2] FN_PVE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
# || +---[ C.3: [MIN/REQ] [RECORD] Baton Seal & Zero-Repo-Bin Proof Card | Z=0 RECORD ]---------------------------------+ || [MIN/REQ] C.3   ||
# || | DOC: WHAT - Declares `SHELL_RUNNER_SEALED=1` and binds `runner_proof_sheet` (`zero_repo_bins=true`).             | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Certifies that zero compiled executables exist inside tracked source trees before `exec`.            | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Readonly baton scalar + explicit `PROOF_CARD` reconciliation banner.                                 | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Runner Baton Seal & Proof Card ]-------------------------------------------------------------------- | || [C.3.1] CARD    ||
# || | - - [ Group C.3.1.a: `SHELL_RUNNER_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
readonly SHELL_RUNNER_SEALED=1                                                                                        # | || [C.3] SEALED    ||
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=TEMPLATE_SHELL_RUNNER_SEALED  | || [C.3] PCARD     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# || +---[ C.4: [MIN/REQ] [COMMIT] Source-Safe Exec Handoff Gate (`runner_main "$@"`) | Z=0 COMMIT ]--------------------+ || [MIN/REQ] C.4   ||
# || | DOC: WHAT - Handles `--audit-only`, rebuilds into `$CACHE_ROOT` if stale, and replaces process via `exec`.       | || [C.4] DOC_WHAT  ||
# || | DOC: WHY  - Zero extra shell wrapper process stays resident; signals & exit codes pass 1:1 from compiled tool.   | || [C.4] DOC_WHY   ||
# || | DOC: HOW  - Guarded by `[ "${BASH_SOURCE[0]}" = "$0" ]` so verification harnesses can source functions safely.   | || [C.4] DOC_HOW   ||
# || | ---[ C.4.1: Runner Dispatch & `exec "$BIN_PATH" "$@"` Handoff ]------------------------------------------------- | || [C.4.1] MAIN    ||
# || | - - [ Group C.4.1.a: `runner_main` & Direct-Execution Guard ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
# DOC: runner_main handles `--audit-only`, rebuilds cache if stale, and execs `$BIN_PATH`.                            # | || [C.4] DOC_MN1   ||
#   Parameters: $@ - forwarded CLI flags or `--audit-only` dry probe.                                                 # | || [C.4] DOC_MN2   ||
#   Returns / Exit Codes: replaces process via `exec` on live run, or returns 0/1/127.                                # | || [C.4] DOC_MN3   ||
#   Invariants: Source-safe when sourced; zero resident shell wrapper on `exec`.                                      # | || [C.4] DOC_MN4   ||
#   DAR: [E-LANG-0902 | Rollback] -> 1; [E-LANG-0904 | Halt] -> 127.                                                  # | || [C.4] DOC_MN5   ||
runner_main() {                                                                                                       # | || [C.4] FN_MN     ||
    if [ "${1:-}" = "--audit-only" ]; then                                                                            # | || [C.4] MN_AUD    ||
        runner_proof_sheet                                                                                            # | || [C.4] MN_PS     ||
        return $?                                                                                                     # | || [C.4] MN_RET    ||
    fi                                                                                                                # | || [C.4] MN_FI1    ||
    if runner_needs_build; then                                                                                       # | || [C.4] MN_NB     ||
        runner_is_ready || return $?                                                                                  # | || [C.4] MN_RDY    ||
        runner_build_cached                                                                                           # | || [C.4] MN_BLD    ||
    fi                                                                                                                # | || [C.4] MN_FI2    ||
    exec "$BIN_PATH" "$@"                                                                                             # | || [C.4] MN_EXEC   ||
}                                                                                                                     # | || [C.4] FN_MNE    ||
if [ "${BASH_SOURCE[0]}" = "$0" ]; then                                                                               # | || [C.4] SRC_IF    ||
    runner_main "$@"                                                                                                  # | || [C.4] SRC_RUN   ||
fi                                                                                                                    # | || [C.4] SRC_FI    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Launches the compiled tool directly with your exact arguments and zero extra clutter.   : || [C.5] HUMAN     ||
# ||   : For Intermediate Developers: Supports `--audit-only` without building, rebuilds into OS cache only when stale, : || [C.5] INTERMED  ||
# ||   :   and hands control off via `exec "$BIN_PATH" "$@"` so exit codes and signals remain 100% transparent.         : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `shell_closing.runner` (`zero_repo_bins=true`, `exec` handoff,     : || [C.5] ENGINE    ||
# ||   :   `SHELL_RUNNER_SEALED=1`), 4-state witnesses, `@closing_contract` & ALGO-02 V2 3rd-key anchor.                : || [C.5] ENGINE+   ||
# ||   : @closing_contract class=shell_closing.runner | archetype=operational | t4_state=+1:PROCEED | t4_positions=4    : || [C.5] CONTRACT  ||
# ||   : @closing_contract+ zero_repo_bins=true | double_rail=true | proof_bound=true | witness_states=4 | no_leak=true : || [C.5] CONTRACT+ ||
# ||   : @closing_contract+ audience=tri | schema_tier=template_schema | subsections=4 | groups=4                       : || [C.5] CONTR_3   ||
# ||   : - witness_proceed  (+1:PROCEED)  : Cached or freshly compiled external binary executes via `exec` cleanly (`0`): || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : `--audit-only` clears cleanly (`0`) with zero cache build or disk writes.   : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Missing `go.mod` or repo-local cache leak rejected cleanly (`exit 1`).      : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Missing `go` compiler on `PATH` stops fail-closed (`exit 127`).             : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                               : || [C.5] 3RD_KEY   ||
# ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                 : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
