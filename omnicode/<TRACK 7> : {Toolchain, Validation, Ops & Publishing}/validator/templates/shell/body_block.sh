# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Class A Operational Shell Functions           | [Z:+1] BODY || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Pure Probes | [B.2] Core Workflow | [B.3] Tri-Aud WHY & Contract                 || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Shell Function Map (class=shell_body.script | B.1..B.2 -> B.3 | BODY --> AUDIT) ]------+ || [MIN/REQ] B.0   ||
# || | - [class]  shell_body.script : Pure helper probes (`B.1`) + core operational commands (`B.2`); zero top-level.   | || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   Pure Probes    : `shell_has_cmd` & `shell_probe_host_summary` read-only queries. | || [B.0] ITEM_1    ||
# || | - [B.2]    [STD]     <Triangle> Core Workflow  : `shell_run_status` & `shell_run_action` bounded subcommands.    | || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud/Seal   : Everyday + Intermediate + Senior/CPI-SI WHY & `@body_contract`. | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Read-Only Host & Command Probe Helpers | Z=0 PROBES ]--------------------------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Checks command availability (`shell_has_cmd`) and formats a concise read-only environment summary.   | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps all host inspection side-effect-free so `--status` and `--self-audit` never mutate disk state. | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses POSIX `command -v` and `uname -s` strictly within `<= 100` active columns inside `B.1.1`.       | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Non-Mutating Command & Host Summary Helpers ]------------------------------------------------------- | || [B.1.1] PROBES  ||
# || | - - [ Group B.1.1.a: `shell_has_cmd` & `shell_probe_host_summary` ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
# DOC: shell_has_cmd checks whether a POSIX command exists on PATH without executing it.                              # | || [B.1] DOC_HC1   ||
#   Parameters: $1 - command name to look up via `command -v`.                                                        # | || [B.1] DOC_HC2   ||
#   Returns / Exit Codes: 0 when found, non-zero when missing.                                                        # | || [B.1] DOC_HC3   ||
#   Invariants: Pure read-only lookup; suppresses stdout/stderr cleanly.                                              # | || [B.1] DOC_HC4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] when required POSIX bin is absent.                                  # | || [B.1] DOC_HC5   ||
shell_has_cmd() {                                                                                                     # | || [B.1] FN_HC     ||
    command -v "$1" >/dev/null 2>&1                                                                                   # | || [B.1] HC_CMD    ||
}                                                                                                                     # | || [B.1] FN_HCE    ||
# DOC: shell_probe_host_summary prints a one-line read-only host and revision summary.                                # | || [B.1] DOC_HS1   ||
#   Parameters: none (reads readonly SHELL_INTERFACE_REV and SHELL_SCRIPT_DIR).                                       # | || [B.1] DOC_HS2   ||
#   Returns / Exit Codes: 0 on stdout print; never mutates disk or environment.                                       # | || [B.1] DOC_HS3   ||
#   Invariants: Pure POSIX `uname -s` + `printf`; zero Python or external deps.                                       # | || [B.1] DOC_HS4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] if empty output fails A.4 emergence check.                              # | || [B.1] DOC_HS5   ||
shell_probe_host_summary() {                                                                                          # | || [B.1] FN_HS     ||
    local os_name                                                                                                     # | || [B.1] HS_LOC    ||
    os_name="$(uname -s 2>/dev/null || printf 'unknown')"                                                             # | || [B.1] HS_OS     ||
    printf 'rev=%s os=%s script_dir=%s\n' "$SHELL_INTERFACE_REV" "$os_name" "$SHELL_SCRIPT_DIR"                       # | || [B.1] HS_OUT    ||
}                                                                                                                     # | || [B.1] FN_HSE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [STD] <Triangle> Bounded Operational Subcommand Workflows | Z=0 WORKFLOW ]------------------------------+ || [STD] B.2 WORK  ||
# || | DOC: WHAT - Implements `--status` read-only reporting and bounded operational action dispatch (`shell_run_*`).   | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Separates function definitions (Block 3) from live execution entrypoint (`main "$@"` in Block 5).    | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Pure functions returning `T4_EXIT_*` codes with zero top-level side effects when sourced for tests.  | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Status Reporter & Bounded Action Function ]--------------------------------------------------------- | || [B.2.1] WORK    ||
# || | - - [ Group B.2.1.a: `shell_run_status` & `shell_run_action` ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
# DOC: shell_run_status prints the read-only `[shell:status]` banner and host summary.                                # | || [B.2] DOC_ST1   ||
#   Parameters: none.                                                                                                 # | || [B.2] DOC_ST2   ||
#   Returns / Exit Codes: $T4_EXIT_PROCEED (0) after printing status line.                                            # | || [B.2] DOC_ST3   ||
#   Invariants: Strictly read-only inspection safe to invoke anywhere.                                                # | || [B.2] DOC_ST4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] confirms healthy standby inspection.                                   # | || [B.2] DOC_ST5   ||
shell_run_status() {                                                                                                  # | || [B.2] FN_ST     ||
    printf '[shell:status] '                                                                                          # | || [B.2] ST_PFX    ||
    shell_probe_host_summary                                                                                          # | || [B.2] ST_CALL   ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] ST_RET    ||
}                                                                                                                     # | || [B.2] FN_STE    ||
# DOC: shell_run_action dispatches `--status` or `--self-audit` and rejects unknown flags.                            # | || [B.2] DOC_AC1   ||
#   Parameters: $1 - optional CLI mode flag (defaults to $SHELL_DEFAULT_MODE).                                        # | || [B.2] DOC_AC2   ||
#   Returns / Exit Codes: 0 on success, $T4_EXIT_ROLLBACK (1) on unknown mode.                                        # | || [B.2] DOC_AC3   ||
#   Invariants: Closed `case` table; zero unquoted eval or arbitrary command execution.                               # | || [B.2] DOC_AC4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] on unsupported CLI mode flag.                                       # | || [B.2] DOC_AC5   ||
shell_run_action() {                                                                                                  # | || [B.2] FN_ACT    ||
    local mode="${1:-$SHELL_DEFAULT_MODE}"                                                                            # | || [B.2] ACT_MOD   ||
    case "$mode" in                                                                                                   # | || [B.2] ACT_CS    ||
        --status) shell_run_status ;;                                                                                 # | || [B.2] ACT_ST    ||
        --self-audit) shell_proof_sheet ;;                                                                            # | || [B.2] ACT_AU    ||
        *) printf '[shell:error] unknown mode: %s\n' "$mode" >&2; return "$T4_EXIT_ROLLBACK" ;;                       # | || [B.2] ACT_UN    ||
    esac                                                                                                              # | || [B.2] ACT_CE    ||
}                                                                                                                     # | || [B.2] FN_ACTE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Keeps read-only inspection (`--status`) separate from mutations so checking health is   : || [B.3] HUMAN     ||
# ||   :   always safe and fast on any machine.                                                                         : || [B.3] HUMAN+    ||
# ||   : For Intermediate Developers: Defines pure functions in Block 3 with zero top-level commands so Block 4 audits  : || [B.3] INTERMED  ||
# ||   :   and external harnesses can source or invoke each command deterministically.                                  : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `shell_body.script` (`zero_python=true`, `no_leak=true`) with : || [B.3] ENGINE    ||
# ||   :   explicit T4 exit codes (`0`/`1`/`2`) ready for Block 4 `shell_self_audit` and Block 5 `main "$@"`.           : || [B.3] ENGINE+   ||
# ||   : @body_contract class=shell_body.script | archetype=operational | zero_python=true | no_leak=true               : || [B.3] CONTRACT  ||
# ||   : @body_contract+ audience=tri | schema_tier=template_schema | subsections=2 | groups=2                          : || [B.3] CONTRACT+ ||
# ||   : Operational shell functions sealed inside 143+1 cols; yielding baton to Block 4 Shell Audit Bench.             : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+
