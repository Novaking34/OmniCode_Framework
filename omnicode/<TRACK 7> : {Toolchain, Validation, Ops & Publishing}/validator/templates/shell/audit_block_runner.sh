# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Class B Runner QA Bench    | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Class B Runner Bench (class=shell_audit.runner | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]------+ || [MIN/REQ] A.0   ||
# || | - [class]   shell_audit.runner : Non-mutating `--audit-only` layout, cache-isolation & Go toolchain bench.       | || [A.0] HOST_CLS  ||
# || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `runner_verify_layout` verifying `go.mod` & cache separation.    | || [A.0] STEP_1    ||
# || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `runner_self_audit` verifying `go` toolchain on `PATH` (`127`).  | || [A.0] STEP_2    ||
# || | - [A.3]     [STD]     [ASSERT]   Signal Triad : Quad-State `+1/0/-1/NULL` posture + `DAR_MAP 1..4` coordinates.  | || [A.0] STEP_3    ||
# || | - [A.4]     [STD]     [EMERGE]   Non-Mutating : `--audit-only` probe verifying readiness with zero disk writes.  | || [A.0] STEP_4    ||
# || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : Executable `runner_proof_sheet` synthesizing 1x audit receipt.   | || [A.0] STEP_5    ||
# || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday + Intermediate + Senior/CPI-SI WHY & `@audit_contract`. | || [A.0] STEP_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (Source Layout & External Cache Isolation) | Z=0 VERIFY ]----+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Verifies `RUNNER_INTERFACE_REV == 5`, `go.mod` presence, and `CACHE_ROOT != TOOL_ROOT`.              | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Guarantees compiled binaries never leak back into tracked `.agents/` or source directories.          | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Pure read-only filesystem checks returning `RUNNER_EXIT_FAIL` (`1`) on any layout violation.         | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Source Layout & Zero-Repo-Bin Isolation Check (`runner_verify_layout`) ]---------------------------- | || [A.1.1] LAYOUT  ||
# || | - - [ Group A.1.1.a: `runner_verify_layout` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
# DOC: runner_verify_layout verifies rev pin, go.mod presence, and external cache isolation.                          # | || [A.1] DOC_VL1   ||
#   Parameters: none (checks readonly Block 2 path & policy pins).                                                    # | || [A.1] DOC_VL2   ||
#   Returns / Exit Codes: 0 on clean layout, $RUNNER_EXIT_FAIL (1) on any drift.                                      # | || [A.1] DOC_VL3   ||
#   Invariants: Read-only check enforcing CACHE_ROOT != TOOL_ROOT (zero_repo_bins).                                   # | || [A.1] DOC_VL4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] on missing go.mod or repo cache leak.                               # | || [A.1] DOC_VL5   ||
runner_verify_layout() {                                                                                              # | || [A.1] FN_VL     ||
    [ "$RUNNER_INTERFACE_REV" -eq 5 ] || return "$RUNNER_EXIT_FAIL"                                                   # | || [A.1] VL_REV    ||
    [ "$RUNNER_ZERO_REPO_BINS" = "true" ] || return "$RUNNER_EXIT_FAIL"                                               # | || [A.1] VL_ZRB    ||
    [ -f "$TOOL_ROOT/go.mod" ] || return "$RUNNER_EXIT_FAIL"                                                          # | || [A.1] VL_MOD    ||
    [ "$CACHE_ROOT" != "$TOOL_ROOT" ] || return "$RUNNER_EXIT_FAIL"                                                   # | || [A.1] VL_ISO    ||
    return "$RUNNER_EXIT_OK"                                                                                          # | || [A.1] VL_OK     ||
}                                                                                                                     # | || [A.1] FN_VLE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [MIN/REQ] [VALIDATE] Section 2 - Never Fail (Toolchain Presence Self-Audit) | Z=0 VALIDATE ]------------+ || [MIN/REQ] A.2   ||
# || | DOC: WHAT - Verifies layout plus `go` compiler availability on `PATH`, exiting `127` if toolchain is absent.     | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Fails cleanly with standard POSIX exit `127` when a fresh host lacks Go before invoking builds.      | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Chains `runner_verify_layout` and `command -v go >/dev/null 2>&1`.                                   | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Toolchain Presence & Layout Guard (`runner_self_audit`) ]------------------------------------------- | || [A.2.1] AUDIT   ||
# || | - - [ Group A.2.1.a: `runner_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
# DOC: runner_self_audit validates layout and confirms the `go` toolchain exists on PATH.                             # | || [A.2] DOC_SA1   ||
#   Parameters: none.                                                                                                 # | || [A.2] DOC_SA2   ||
#   Returns / Exit Codes: 0 on ready, 1 on layout fault, 127 if `go` is absent.                                       # | || [A.2] DOC_SA3   ||
#   Invariants: Zero filesystem writes; safe under `--audit-only`.                                                    # | || [A.2] DOC_SA4   ||
#   DAR: [E-LANG-0902 | Rollback] -> 1; [E-LANG-0904 | Halt] -> 127.                                                  # | || [A.2] DOC_SA5   ||
runner_self_audit() {                                                                                                 # | || [A.2] FN_SA     ||
    runner_verify_layout || return "$RUNNER_EXIT_FAIL"                                                                # | || [A.2] SA_VL     ||
    if ! command -v go >/dev/null 2>&1; then                                                                          # | || [A.2] SA_GO     ||
        printf '[runner:audit] go toolchain not found in PATH\n' >&2                                                  # | || [A.2] SA_ERR    ||
        return "$RUNNER_EXIT_MISSING_TOOL"                                                                            # | || [A.2] SA_127    ||
    fi                                                                                                                # | || [A.2] SA_FI     ||
    return "$RUNNER_EXIT_OK"                                                                                          # | || [A.2] SA_OK     ||
}                                                                                                                     # | || [A.2] FN_SAE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [STD] [ASSERT] Section 3 - Runner Signal Triad & DAR_MAP Coordinates | Z=0 ASSERTIONS ]-----------------+ || [STD] A.3 TRIAD ||
# || | DOC: WHAT - Binds quad-state runner signals (`+1/0/-1/NULL`) and 4 O(1) `DAR_MAP` repair pointers.               | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Localizes missing Go toolchains (`127`), layout skew (`1`), or cache permission faults instantly.    | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Paired 1:1 with `runner_proof_sheet` (`A5`) and Block 5 `exec "$BIN_PATH" "$@"`.                     | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Four-Signal Quad & O(1) Runner DAR_MAP ]------------------------------------------------------------ | || [A.3.1] DAR_MAP ||
# || | - - [ Group A.3.1.a: Signal Semantics & Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
# || | SIGNALS  : +1:CLEAR (exec/pass 0) | 0:CATCH (--audit-only 0) | -1:THROW (layout 1) | NULL:TRIPWIRE (no go 127)   | || [A.3] SIG_QUAD  ||
# || | DAR_MAP 1: sec=A.1 | code=E-LANG-0902 | target=missing_go_mod | res=R20 | restore=check TOOL_ROOT/go.mod| halt=1 | || [A.3] DAR_1     ||
# || | DAR_MAP 2: sec=A.2 | code=E-LANG-0904 | target=missing_go_bin | res=R10 | restore=install Go 1.26+ PATH | hlt=127| || [A.3] DAR_2     ||
# || | DAR_MAP 3: sec=A.3 | code=E-LANG-0901 | target=cache_in_repo  | res=R15 | restore=use XDG/Library cache | halt=1 | || [A.3] DAR_3     ||
# || | DAR_MAP 4: sec=A.4 | code=W-LANG-0903 | target=atomic_swap    | res=R5  | restore=check CACHE_ROOT perm | halt=1 | || [A.3] DAR_4     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [STD] [EMERGE] Section 4 - Non-Mutating Audit-Only Probe (`--audit-only`) | Z=0 EMERGENCE ]-------------+ || [STD] A.4 EMRG  ||
# || | DOC: WHAT - Verifies runner layout and `go` toolchain cleanly without creating cache directories or compiling.   | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Lets BIOS audits and CI sweeps verify runner scripts in Ring 0/1 with zero filesystem side effects.  | || [A.4] DOC_WHY   ||
# || | DOC: HOW  - Executed inside `runner_proof_sheet` and triggered directly when `${1:-}` is `--audit-only`.         | || [A.4] DOC_HOW   ||
# || | ---[ A.4.1: Zero-Write Audit-Only Readiness Emitter (`runner_proof_sheet`) ]------------------------------------ | || [A.4.1] EMERGE  ||
# || | - - [ Group A.4.1.a: `runner_proof_sheet` (A.4 + A.5 Combined 1x Eval) ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
# || +---[ A.5: [MIN/REQ] [PROOF] Executable Runner Proof Sheet (`runner_proof_sheet`) | Z=0 PROOF_SHEET ]--------------+ || [MIN/REQ] A.5   ||
# DOC: runner_proof_sheet runs runner_self_audit once (1x) and emits the T4 receipt.                                  # | || [A.5] DOC_PS1   ||
#   Parameters: none.                                                                                                 # | || [A.5] DOC_PS2   ||
#   Returns / Exit Codes: 0 on VALID+SOUND proof, else propagates 1 or 127.                                           # | || [A.5] DOC_PS3   ||
#   Invariants: Strictly zero-write proof invoked by `--audit-only`.                                                  # | || [A.5] DOC_PS4   ||
#   DAR: [E-LANG-0902 | Rollback] -> 1; [E-LANG-0904 | Halt] -> 127.                                                  # | || [A.5] DOC_PS5   ||
runner_proof_sheet() {                                                                                                # | || [A.5] FN_PS     ||
    runner_self_audit || return $?                                                                                    # | || [A.5] PS_SA     ||
    printf '[PASS] runner audit OK (tool_root=%s, cache_bin=%s)\n' "$TOOL_ROOT" "$BIN_PATH"                           # | || [A.5] PS_PASS   ||
    printf 'PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | T4_VERDICT=+1:PROCEED\n'                                  # | || [A.5] PS_OUT    ||
    return "$RUNNER_EXIT_OK"                                                                                          # | || [A.5] PS_OK     ||
}                                                                                                                     # | || [A.5] FN_PSE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
# ||   + - [ A.6: [MIN/REQ] [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - -+ || [MIN/REQ] A.6   ||
# ||   : For Everyday Builders: Running `--audit-only` checks that the tool source and Go compiler are ready cleanly.   : || [A.6] HUMAN     ||
# ||   : For Intermediate Developers: Separates layout/cache isolation (`1`) from missing Go (`127`) cleanly before     : || [A.6] INTERMED  ||
# ||   :   any build directory or compiled binary is touched on disk.                                                   : || [A.6] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Non-destructive `shell_audit.runner` bench verifying `zero_repo_bins`,   : || [A.6] ENGINE    ||
# ||   :   Go toolchain health & 1x `runner_proof_sheet` ahead of Block 5 `exec "$BIN_PATH" "$@"`.                      : || [A.6] ENGINE+   ||
# ||   : @audit_contract class=shell_audit.runner | archetype=operational | verify=true | validate=true                 : || [A.6] CONTRACT  ||
# ||   : @audit_contract+ t4_tripwires=true | four_sections=true | proof_sheet=true | dar_table=true | no_leak=true     : || [A.6] CONTRACT+ ||
# ||   : @audit_contract+ zero_repo_bins=true | non_destructive=true | audience=tri | schema_tier=template_schema       : || [A.6] CONTR_3   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     ||
# +=======================================================================================================================+===================+
