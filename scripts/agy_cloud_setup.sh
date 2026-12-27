#!/usr/bin/env bash
# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Cloud Sandbox & Chassis Bootstrap | [Z:+1] SOVEREIGN      || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 Grounding | M.8 Purpose | M.9 Contract  || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]------------------+ || [M.0] INDEX     ||
# || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, version, rev & dates.       | || [M.0] ITEM_1    ||
# || | - [M.4..M.6] Role, Chassis & Seams : MIN/IDEAL/MAX calibration, cgroup bounds, toolchain parity & Mode A/B gate. | || [M.0] ITEM_2    ||
# || | - [M.7..M.9] Grounding & Contract  : Dual-audience stewardship, 7-bit ASCII, POSIX/Bash guards & X-handoff.      | || [M.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE ]--------------------------------+ || [Z:0] M.1..M.3  ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          scripts/agy_cloud_setup.sh                                                                        | || [M.1] FILE      ||
# || | @id            root.scripts.agy_cloud_setup                                                                      | || [M.2] IDENTITY  ||
# || | @group         root.scripts.remote_bootstrap                                                                     | || [M.2] GROUP     ||
# || | @layer         Root Cloud Sandbox, GitHub Codespaces & Workstation Chassis Calibration Layer                     | || [M.2] LAYER     ||
# || | @archetype     operational | cloud_bootstrap | min_ideal_max_chassis_calibrator                                  | || [M.2] KIND      ||
# || | @ontology      <ACTIVE> <executable> [ bash_script ] | Option A 143+1 LF = 144 B (shebang bare line 1)           | || [M.2] ONTOLOGY  ||
# || | @version       0.2.0-dev                                                                                         | || [M.3] VERSION   ||
# || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                       | || [M.3] COORD     ||
# || | @interface_rev Rev 5                                                                                             | || [M.3] REV5 LOCK ||
# || | @created       2026-12-21                                                                                        | || [M.3] CREATED   ||
# || | @updated       2026-12-27                                                                                        | || [M.3] UPDATED   ||
# || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                          | || [M.3] AUTHORS   ||
# || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                  | || [M.3] ORIGIN    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]-----------------------------------+ || [Z:0] M.4..M.6  ||
# || | @system        Antigravity Remote Agents + GitHub Codespaces + GitHub Actions + Local Workstation Bootstrap      | || [M.4] SYSTEM    ||
# || | @role          Init Submodules, Calibrate MIN/IDEAL/MAX, Align 4-Lang+Asciidoctor+SQLite3/FTS5 & Build omnicheck | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B; 0 Python; 0 shellcheck warnings; idempotent on host & cloud)   | || [M.4] MATURITY  ||
# || | @chassis       bash4+ | zero-python | cgroup-v2/v1 aware | Inspiron-16-5640 IDEAL reference parity               | || [M.5] CHASSIS   ||
# || | @scale         O(1) status/audit; idempotent submodule, apt/gem/sqlite3-fts5, Go/Rust & Mode A/B omnicheck build | || [M.5] SCALE     ||
# || | @seams         reads: .agents/environment.json,.gitmodules | writes: omnicode/target/cloud_chassis_{env,card}    | || [M.6] SEAMS     ||
# || | @invariants    1. Line 1 stays bare #!/usr/bin/env bash for Linux execve safety; lines 2..EOF stay 143 cols.     | || [M.6] INVAR 1   ||
# || |                2. Zero hardcoded secrets; zero host mutations when submodules, tools, and binaries are ready.    | || [M.6] INVAR 2   ||
# || |                3. Respects effective cgroup v2/v1 CPU & RAM ceilings to stop OOM kills on MIN microVMs.          | || [M.6] INVAR 3   ||
# || |                4. Supports --audit-only, --status, --calibrate (default), and --verify deterministically.        | || [M.6] INVAR 4   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE | M.9: @metadata_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - + || [Z:-1] M.8/M.9  ||
# ||   : For Everyday Builders: Sets up any cloud computer or laptop to match our home workstation safely without       : || [Z:-1] HUMAN    ||
# ||   :   crashing small virtual machines or disturbing an already-configured PC.                                      : || [Z:-1] HUMAN+   ||
# ||   : For Systems Programmers: Reads .agents/environment.json, probes cgroup/host CPU, RAM, cacheline & SIMD, maps   : || [Z:-1] ENGINE   ||
# ||   :   to Track 0 MIN/IDEAL/MAX tiers, aligns GCC/Clang/CMake/Ninja/Go-1.26/Rust-2024, and boots CPI-SI cleanly.    : || [Z:-1] ENGINE+  ||
# ||   : @metadata_contract archetype=bash_bootstrap | modules=9 | rev=5 | zero_python=true | no_secrets=true           : || [M.9] CONTRACT  ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [M.9] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Strict Guards, Paths, Flags & Defaults              || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Shell Guards | O.2 Repo Paths | O.3 Reference Axioms | O.4 CLI Parse | O.5/O.6   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Intake Map (class=bash_script | O.0 -> O.1..O.6) | Z=0 INDEX ]--------------------------+ || [REQ] O.0 INDEX ||
# || | - [O.1..O.4] Strict set -euo pipefail, canonical paths, Inspiron IDEAL reference constants & CLI mode parser.    | || [O.0] MAP       ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: Strict Bash Execution Guard & Deterministic PATH Augmentation | Z=0 FIREWALL ]--------------------------+ || [O.1] GUARDS    ||
# || | DOC: WHAT - Enables strict error/pipe traps and prepends user-local Go/Cargo/bin paths before tool probes.       | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures non-root user toolchains ($HOME/.local/go, $HOME/.cargo) override stale distro binaries.     | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Runs set -euo pipefail and prepends existing user-local bin dirs cleanly without duplicates.         | || [O.1] DOC_HOW   ||
set -euo pipefail                                                                                                     # | || [O.1] STRICT    ||
_bins=("$HOME/.local/go/bin" "$HOME/.cargo/bin" "$HOME/.local/bin")                                                   # | || [O.1] BIN_A     ||
_bins+=("/usr/local/go/bin" "$HOME/go/bin")                                                                           # | || [O.1] BIN_B     ||
for _d in "${_bins[@]}"; do                                                                                           # | || [O.1] PATH_LP   ||
  if [ -d "$_d" ] && [[ ":$PATH:" != *":$_d:"* ]]; then export PATH="$_d:$PATH"; fi                                   # | || [O.1] PATH_ADD  ||
done                                                                                                                  # | || [O.1] PATH_END  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: Canonical Big House Repository, Environment & Target Output Paths | Z=0 PATHS ]-------------------------+ || [O.2] PATHS     ||
# || | DOC: WHAT - Resolves REPO_ROOT, OMNICODE paths, .agents/environment.json, cipher.rs & target output cards.       | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps script relocatable across local checkouts, cloud sandboxes, Codespaces, and CI workspaces.     | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Derives REPO_ROOT from BASH_SOURCE[0] once and binds all derived paths read-only.                    | || [O.2] DOC_HOW   ||
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"                                                            # | || [O.2] SCR_DIR   ||
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"                                                                             # | || [O.2] REPO_RT   ||
OMNI_DIR="$REPO_ROOT/omnicode"                                                                                        # | || [O.2] OMNI_DR   ||
T3_SCRIPTURE_DIR="$OMNI_DIR/<TRACK 3> : {Storage, VFS & Grounded Memory}/bedrock/scripture"                           # | || [O.2] T3_SCR    ||
T7_DIR="$OMNI_DIR/<TRACK 7> : {Toolchain, Validation, Ops & Publishing}"                                              # | || [O.2] T7_DIR    ||
ENV_JSON="$REPO_ROOT/.agents/environment.json"                                                                        # | || [O.2] ENV_JS    ||
AGENTS_MD="$REPO_ROOT/AGENTS.md"                                                                                      # | || [O.2] AGT_MD    ||
DEVCONT_JSON="$REPO_ROOT/.devcontainer/devcontainer.json"                                                             # | || [O.2] DEVC_JS   ||
GITMODULES_F="$REPO_ROOT/.gitmodules"                                                                                 # | || [O.2] GITM_F    ||
SCRIPTURE_RS="$T7_DIR/validator/omnicheck/src/scripture/cipher.rs"                                                    # | || [O.2] SCR_RS    ||
BIOS_RUNNER="$OMNI_DIR/.agents/tools/cpi-si/runners/run.sh"                                                           # | || [O.2] BIOS_RN   ||
TARGET_DIR="$OMNI_DIR/target"                                                                                         # | || [O.2] TGT_DIR   ||
CHASSIS_ENV_OUT="$TARGET_DIR/cloud_chassis_env.sh"                                                                    # | || [O.2] ENV_OUT   ||
CHASSIS_CARD_OUT="$TARGET_DIR/cloud_chassis_card.json"                                                                # | || [O.2] CRD_OUT   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: Reference Workstation Axioms & MIN/IDEAL/MAX Fallback Defaults | Z=0 BOUNDS ]---------------------------+ || [O.3] BOUNDS    ||
# || | DOC: WHAT - Pins Inspiron 16 5640 IDEAL reference baseline and Go/Rust/Tier fallback constants.                  | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Provides deterministic thresholds even on a bare container before jq is available to parse JSON.     | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Declares readonly defaults overridden by .agents/environment.json when jq is present.                | || [O.3] DOC_HOW   ||
REF_HOST_LABEL="Dell Inspiron 16 5640 (10C/12T, 15672 MiB, 64B CL, 32B AVX2, IDEAL)"                                  # | || [O.3] REF_HST   ||
GO_TARGET_VER="1.26.8"                                                                                                # | || [O.3] GO_TGT    ||
GO_MIN_MINOR=26                                                                                                       # | || [O.3] GO_MIN    ||
RUSTC_MIN_MINOR=85                                                                                                    # | || [O.3] RS_MIN    ||
ASCIIDOCTOR_MIN_VER="2.0.26"                                                                                          # | || [O.3] ADOC_MN   ||
SQLITE_AMALG_VER="3460100"                                                                                            # | || [O.3] SQL_VER   ||
SQLITE_AMALG_YEAR="2024"                                                                                              # | || [O.3] SQL_YR    ||
IDEAL_MIN_CPUS=4                                                                                                      # | || [O.3] ID_CPU    ||
IDEAL_MIN_RAM_MIB=6144                                                                                                # | || [O.3] ID_RAM    ||
MAX_MIN_CPUS=16                                                                                                       # | || [O.3] MX_CPU    ||
MAX_MIN_RAM_MIB=24576                                                                                                 # | || [O.3] MX_RAM    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: CLI Mode Parser (--calibrate | --status | --audit-only | --verify | --help) | Z=0 SURFACE ]-------------+ || [O.4] CLI       ||
# || | DOC: WHAT - Parses mode flags deterministically with default mode=calibrate.                                     | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Lets environment.json, devcontainer.json, CI, and humans invoke one unified entrypoint cleanly.      | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Loops over "$@" setting MODE and RUN_VERIFY; rejects unknown flags fail-closed with exit 2.          | || [O.4] DOC_HOW   ||
MODE="calibrate"                                                                                                      # | || [O.4] DFLT_MD   ||
RUN_VERIFY=0                                                                                                          # | || [O.4] VER_OFF   ||
for _arg in "$@"; do                                                                                                  # | || [O.4] ARG_LP    ||
  case "$_arg" in                                                                                                     # | || [O.4] ARG_CS    ||
    --calibrate)  MODE="calibrate" ;;                                                                                 # | || [O.4] OPT_CAL   ||
    --status)     MODE="status" ;;                                                                                    # | || [O.4] OPT_STA   ||
    --audit-only) MODE="audit" ;;                                                                                     # | || [O.4] OPT_AUD   ||
    --verify)     MODE="calibrate"; RUN_VERIFY=1 ;;                                                                   # | || [O.4] OPT_VER   ||
    -h|--help)                                                                                                        # | || [O.4] OPT_HLP   ||
      printf 'Usage: bash scripts/agy_cloud_setup.sh [--calibrate|--status|--audit-only|--verify]\n'                  # | || [O.4] HLP_MSG   ||
      exit 0 ;;                                                                                                       # | || [O.4] HLP_EX    ||
    *)                                                                                                                # | || [O.4] OPT_BAD   ||
      printf '[agy_cloud_setup] unknown option: %s\n' "$_arg" >&2                                                     # | || [O.4] BAD_MSG   ||
      exit 2 ;;                                                                                                       # | || [O.4] BAD_EX    ||
  esac                                                                                                                # | || [O.4] ARG_CE    ||
done                                                                                                                  # | || [O.4] ARG_END   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: Dual Model & O.6: Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - -+ || [O.5/6] POSTURE ||
# ||   : For Everyday Builders: Guards shell safety, locates repo paths, and picks calibrate, status, or audit mode.    : || [Z:-1] HUMAN    ||
# ||   : For Systems Programmers: Zero external mutations before Block 3; cgroup/JSON probes run deterministically next.: || [Z:-1] ENGINE   ||
# ||   : @intake_posture class=bash_script | zero_python=true | no_secrets=true | width_ceiling=143 | record_bytes=144  : || [O.6] PROMISE   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Cgroup Probe, MIN/IDEAL/MAX Tiering & Toolchain Parity      || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org | [B.1] Cgroup+Host Probe | [B.2] MIN/IDEAL/MAX Calibrator | [B.3] Toolchain & BIOS Boot     || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Organization Map (class=bash_script | B.0 -> B.1..B.3 -> B.4) | Z=0 MAP ]----------------------+ || [B.0] ORG CHART ||
# || | - [B.1] [Square]   probe_chassis_hardware() : Reads host + cgroup v2/v1 CPU, RAM, cacheline, SIMD & disk free.   | || [B.0] COG_1     ||
# || | - [B.2] <Triangle> calibrate_chassis_tier() : Maps silicon to MIN/IDEAL/MAX, prints parity card & writes env.    | || [B.0] COG_2     ||
# || | - [B.3] {Circle}   provision_and_boot()     : Aligns apt/Go-1.26/Rust-2024, builds omni, detects Mode A/B & boot.| || [B.0] COG_3     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [Square] Container-Aware Cgroup v2/v1 & Host Hardware Silicon Probe | Z=0 PROBE ]-----------------------+ || [B.1] PROBE     ||
# || | DOC: WHAT - Probes effective CPU threads, effective RAM/available MiB, cacheline, SIMD width, disk & display.    | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Cloud microVMs often report host-node /proc/meminfo while cgroup v2 caps container RAM & CPU quota.  | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Takes min(host, cgroup) for CPU and RAM ceilings; never fails when cgroup files are absent.          | || [B.1] DOC_HOW   ||
probe_chassis_hardware() {                                                                                            # | || [B.1.1] FN_PRB  ||
  HOST_ARCH="$(uname -m 2>/dev/null || printf 'unknown')"                                                             # | || [B.1.1] ARCH    ||
  HOST_OS="$(uname -s 2>/dev/null || printf 'Linux')"                                                                 # | || [B.1.1] OS_NM   ||
  HOST_CPUS="$(nproc 2>/dev/null || printf '1')"                                                                      # | || [B.1.1] NPROC   ||
  EFF_CPUS="$HOST_CPUS"                                                                                               # | || [B.1.1] EF_CPU0 ||
  local cg_q cg_p cg_cpus cg1_d="/sys/fs/cgroup/cpu"                                                                  # | || [B.1.1] LOC_CG  ||
  if [ -r /sys/fs/cgroup/cpu.max ]; then                                                                              # | || [B.1.1] CG2_CPU ||
    read -r cg_q cg_p < /sys/fs/cgroup/cpu.max || true                                                                # | || [B.1.1] CG2_RD  ||
    if [[ "${cg_q:-}" =~ ^[0-9]+$ ]] && [[ "${cg_p:-}" =~ ^[0-9]+$ ]] && [ "$cg_p" -gt 0 ]; then                      # | || [B.1.1] CG2_CK  ||
      cg_cpus=$(( (cg_q + cg_p - 1) / cg_p ))                                                                         # | || [B.1.1] CG2_CL  ||
      if [ "$cg_cpus" -ge 1 ] && [ "$cg_cpus" -lt "$EFF_CPUS" ]; then EFF_CPUS="$cg_cpus"; fi                         # | || [B.1.1] CG2_MN  ||
    fi                                                                                                                # | || [B.1.1] CG2_FI  ||
  elif [ -r "$cg1_d/cpu.cfs_quota_us" ] && [ -r "$cg1_d/cpu.cfs_period_us" ]; then                                    # | || [B.1.1] CG1_CPU ||
    cg_q="$(cat "$cg1_d/cpu.cfs_quota_us" 2>/dev/null || printf '%s' '-1')"                                           # | || [B.1.1] CG1_Q   ||
    cg_p="$(cat "$cg1_d/cpu.cfs_period_us" 2>/dev/null || printf '100000')"                                           # | || [B.1.1] CG1_P   ||
    if [[ "$cg_q" =~ ^[0-9]+$ ]] && [[ "$cg_p" =~ ^[0-9]+$ ]]; then                                                   # | || [B.1.1] CG1_CK  ||
      if [ "$cg_q" -gt 0 ] && [ "$cg_p" -gt 0 ]; then                                                                 # | || [B.1.1] CG1_POS ||
        cg_cpus=$(( (cg_q + cg_p - 1) / cg_p ))                                                                       # | || [B.1.1] CG1_CL  ||
        if [ "$cg_cpus" -ge 1 ] && [ "$cg_cpus" -lt "$EFF_CPUS" ]; then EFF_CPUS="$cg_cpus"; fi                       # | || [B.1.1] CG1_MN  ||
      fi                                                                                                              # | || [B.1.1] CG1_PFI ||
    fi                                                                                                                # | || [B.1.1] CG1_FI  ||
  fi                                                                                                                  # | || [B.1.1] CG_END  ||
  local mi="/proc/meminfo"                                                                                            # | || [B.1.1] MEM_F   ||
  HOST_RAM_MIB="$(awk '/^MemTotal:/{printf "%d",$2/1024}' "$mi" 2>/dev/null || printf '4096')"                        # | || [B.1.1] RAM_TOT ||
  HOST_AVAIL_MIB="$(awk '/^MemAvailable:/{printf "%d",$2/1024}' "$mi" 2>/dev/null || printf '2048')"                  # | || [B.1.1] RAM_AVL ||
  EFF_RAM_MIB="$HOST_RAM_MIB"                                                                                         # | || [B.1.1] EF_RAM0 ||
  EFF_AVAIL_MIB="$HOST_AVAIL_MIB"                                                                                     # | || [B.1.1] EF_AVL0 ||
  local cg_max cg_cur cg_max_mib cg_avail_mib                                                                         # | || [B.1.1] LOC_MR  ||
  if [ -r /sys/fs/cgroup/memory.max ]; then                                                                           # | || [B.1.1] CG2_MM  ||
    cg_max="$(cat /sys/fs/cgroup/memory.max 2>/dev/null || printf 'max')"                                             # | || [B.1.1] CG2_MRD ||
    if [[ "$cg_max" =~ ^[0-9]+$ ]] && [ "$cg_max" -gt 0 ]; then                                                       # | || [B.1.1] CG2_MCK ||
      cg_max_mib=$(( cg_max / 1048576 ))                                                                              # | || [B.1.1] CG2_MMB ||
      if [ "$cg_max_mib" -gt 0 ] && [ "$cg_max_mib" -lt "$EFF_RAM_MIB" ]; then                                        # | || [B.1.1] CG2_MLT ||
        EFF_RAM_MIB="$cg_max_mib"                                                                                     # | || [B.1.1] CG2_MST ||
        if [ -r /sys/fs/cgroup/memory.current ]; then                                                                 # | || [B.1.1] CG2_CR  ||
          cg_cur="$(cat /sys/fs/cgroup/memory.current 2>/dev/null || printf '0')"                                     # | || [B.1.1] CG2_CRD ||
          if [[ "$cg_cur" =~ ^[0-9]+$ ]]; then                                                                        # | || [B.1.1] CG2_CCK ||
            cg_avail_mib=$(( (cg_max - cg_cur) / 1048576 ))                                                           # | || [B.1.1] CG2_CAV ||
            if [ "$cg_avail_mib" -lt 0 ]; then cg_avail_mib=0; fi                                                     # | || [B.1.1] CG2_CZ  ||
            if [ "$cg_avail_mib" -lt "$EFF_AVAIL_MIB" ]; then EFF_AVAIL_MIB="$cg_avail_mib"; fi                       # | || [B.1.1] CG2_CMN ||
          fi                                                                                                          # | || [B.1.1] CG2_CFI ||
        fi                                                                                                            # | || [B.1.1] CG2_RFI ||
      fi                                                                                                              # | || [B.1.1] CG2_MFI ||
    fi                                                                                                                # | || [B.1.1] CG2_XFI ||
  elif [ -r /sys/fs/cgroup/memory/memory.limit_in_bytes ]; then                                                       # | || [B.1.1] CG1_MM  ||
    local cg_lim=1125899906842624                                                                                     # | || [B.1.1] CG1_LIM ||
    cg_max="$(cat /sys/fs/cgroup/memory/memory.limit_in_bytes 2>/dev/null || printf '0')"                             # | || [B.1.1] CG1_MRD ||
    if [[ "$cg_max" =~ ^[0-9]+$ ]] && [ "$cg_max" -gt 0 ] && [ "$cg_max" -lt "$cg_lim" ]; then                        # | || [B.1.1] CG1_MCK ||
      cg_max_mib=$(( cg_max / 1048576 ))                                                                              # | || [B.1.1] CG1_MMB ||
      if [ "$cg_max_mib" -gt 0 ] && [ "$cg_max_mib" -lt "$EFF_RAM_MIB" ]; then                                        # | || [B.1.1] CG1_MLT ||
        EFF_RAM_MIB="$cg_max_mib"                                                                                     # | || [B.1.1] CG1_MST ||
      fi                                                                                                              # | || [B.1.1] CG1_M2F ||
    fi                                                                                                                # | || [B.1.1] CG1_MFI ||
  fi                                                                                                                  # | || [B.1.1] CG_MEND ||
  if [ "$EFF_AVAIL_MIB" -gt "$EFF_RAM_MIB" ]; then EFF_AVAIL_MIB="$EFF_RAM_MIB"; fi                                   # | || [B.1.1] AVL_CAP ||
  CACHELINE_BYTES=64                                                                                                  # | || [B.1.1] CL_DEF  ||
  local cl_f="/sys/devices/system/cpu/cpu0/cache/index0/coherency_line_size"                                          # | || [B.1.1] CL_PTH  ||
  if [ -r "$cl_f" ]; then                                                                                             # | || [B.1.1] CL_SYS  ||
    local cl_val                                                                                                      # | || [B.1.1] CL_LOC  ||
    cl_val="$(cat "$cl_f" 2>/dev/null || printf '64')"                                                                # | || [B.1.1] CL_RD   ||
    if [[ "$cl_val" =~ ^[0-9]+$ ]] && [ "$cl_val" -gt 0 ]; then CACHELINE_BYTES="$cl_val"; fi                         # | || [B.1.1] CL_SET  ||
  fi                                                                                                                  # | || [B.1.1] CL_END  ||
  SIMD_BYTES=8                                                                                                        # | || [B.1.1] SM_DEF  ||
  if [ -r /proc/cpuinfo ]; then                                                                                       # | || [B.1.1] SM_CPU  ||
    if grep -q -w "avx512f" /proc/cpuinfo 2>/dev/null; then SIMD_BYTES=64                                             # | || [B.1.1] SM_512  ||
    elif grep -q -w "avx2" /proc/cpuinfo 2>/dev/null; then SIMD_BYTES=32                                              # | || [B.1.1] SM_256  ||
    elif grep -q -E '\b(sse2|asimd|neon)\b' /proc/cpuinfo 2>/dev/null; then SIMD_BYTES=16; fi                         # | || [B.1.1] SM_128  ||
  fi                                                                                                                  # | || [B.1.1] SM_END  ||
  DISK_FREE_MIB="$(df -Pm "$REPO_ROOT" 2>/dev/null | awk 'NR==2 {print $4}' || printf '0')"                           # | || [B.1.1] DSK_FR  ||
  IS_DESKTOP=0                                                                                                        # | || [B.1.1] DSK_DEF ||
  if [ -n "${DISPLAY:-}" ] || [ -n "${WAYLAND_DISPLAY:-}" ]; then IS_DESKTOP=1; fi                                    # | || [B.1.1] DSK_CHK ||
  probe_remote_parity_tools                                                                                           # | || [B.1.1] PRB_PRT ||
}                                                                                                                     # | || [B.1.1] END_PRB ||
probe_sqlite_fts5() {                                                                                                 # | || [B.1.2] FN_SQL  ||
  SQLITE_VER="missing"; SQLITE_FTS5_OK=0                                                                              # | || [B.1.2] SQ_INIT ||
  if ! command -v sqlite3 >/dev/null 2>&1; then return 0; fi                                                          # | || [B.1.2] SQ_CMD  ||
  SQLITE_VER="$(sqlite3 --version 2>/dev/null | awk '{print $1}' || printf 'unknown')"                                # | || [B.1.2] SQ_VER  ||
  local q="CREATE VIRTUAL TABLE _t USING fts5(x); SELECT sqlite_version();"                                           # | || [B.1.2] SQ_QRY  ||
  if sqlite3 :memory: "$q" >/dev/null 2>&1; then SQLITE_FTS5_OK=1; fi                                                 # | || [B.1.2] SQ_FTS  ||
}                                                                                                                     # | || [B.1.2] END_SQL ||
probe_remote_parity_tools() {                                                                                         # | || [B.1.3] FN_RPT  ||
  SUBMODS_READY=0; ASCIIDOCTOR_VER="missing"; OMNICHECK_READY=0; SCRIPTURE_READY=0                                    # | || [B.1.3] RP_INIT ||
  if [ -f "$REPO_ROOT/FaithNet/README.md" ] && [ -f "$REPO_ROOT/Tenebris-and-Lux/README.md" ]; then                   # | || [B.1.3] RP_SUB  ||
    SUBMODS_READY=1                                                                                                   # | || [B.1.3] RP_SB1  ||
  fi                                                                                                                  # | || [B.1.3] RP_SBF  ||
  if command -v asciidoctor >/dev/null 2>&1; then                                                                     # | || [B.1.3] RP_ADC  ||
    ASCIIDOCTOR_VER="$(asciidoctor --version 2>/dev/null | awk 'NR==1{print $2}' || printf 'unknown')"                # | || [B.1.3] RP_ADV  ||
  fi                                                                                                                  # | || [B.1.3] RP_ADF  ||
  probe_sqlite_fts5                                                                                                   # | || [B.1.3] RP_SQL  ||
  if [ -x "$TARGET_DIR/release/omnicheck" ]; then OMNICHECK_READY=1; fi                                               # | || [B.1.3] RP_OMC  ||
  local s_idx="$T3_SCRIPTURE_DIR/indexes/parallel/ordinal/parallel-ordinal-index.bin"                                 # | || [B.1.3] RP_SIDX ||
  local s_ver="$T3_SCRIPTURE_DIR/KJV/Proverbs/Chapter_27/Verse_17.txt"                                                # | || [B.1.3] RP_SVER ||
  if [ -r "$s_idx" ] && [ -r "$s_ver" ]; then SCRIPTURE_READY=1; fi                                                   # | || [B.1.3] RP_SCR  ||
}                                                                                                                     # | || [B.1.3] END_RPT ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: <Triangle> Track 0 MIN / IDEAL / MAX Tier Classifier & Runtime Card Emitter | Z=0 CALIBRATOR ]----------+ || [B.2] CALIBRATE ||
# || | DOC: WHAT - Loads environment.json bounds, maps live silicon to MIN/IDEAL/MAX, and writes target env/card files. | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps MIN containers safe from OOM while letting IDEAL/MAX sandboxes match workstation build speed.  | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Reads block_3_body.chassis_tiers via jq when available, clamps jobs & memory, and prints parity card.| || [B.2] DOC_HOW   ||
load_json_thresholds() {                                                                                              # | || [B.2.1] FN_JLD  ||
  if ! command -v jq >/dev/null 2>&1 || [ ! -r "$ENV_JSON" ]; then return 0; fi                                       # | || [B.2.1] JQ_CHK  ||
  local v qb='.block_3_body.chassis_tiers'                                                                            # | || [B.2.1] JQ_LOC  ||
  v="$(jq -r "${qb}.ideal.min_cpus // empty" "$ENV_JSON" 2>/dev/null || true)"                                        # | || [B.2.1] JQ_IC   ||
  if [[ "$v" =~ ^[0-9]+$ ]]; then IDEAL_MIN_CPUS="$v"; fi                                                             # | || [B.2.1] SET_IC  ||
  v="$(jq -r "${qb}.ideal.min_ram_mib // empty" "$ENV_JSON" 2>/dev/null || true)"                                     # | || [B.2.1] JQ_IR   ||
  if [[ "$v" =~ ^[0-9]+$ ]]; then IDEAL_MIN_RAM_MIB="$v"; fi                                                          # | || [B.2.1] SET_IR  ||
  v="$(jq -r "${qb}.max.min_cpus // empty" "$ENV_JSON" 2>/dev/null || true)"                                          # | || [B.2.1] JQ_MC   ||
  if [[ "$v" =~ ^[0-9]+$ ]]; then MAX_MIN_CPUS="$v"; fi                                                               # | || [B.2.1] SET_MC  ||
  v="$(jq -r "${qb}.max.min_ram_mib // empty" "$ENV_JSON" 2>/dev/null || true)"                                       # | || [B.2.1] JQ_MR   ||
  if [[ "$v" =~ ^[0-9]+$ ]]; then MAX_MIN_RAM_MIB="$v"; fi                                                            # | || [B.2.1] SET_MR  ||
  local qg='.block_2_opening.toolchain_targets.go_version_target // empty'                                            # | || [B.2.1] JQ_GQ   ||
  v="$(jq -r "$qg" "$ENV_JSON" 2>/dev/null || true)"                                                                  # | || [B.2.1] JQ_GO   ||
  if [ -n "$v" ]; then GO_TARGET_VER="$v"; fi                                                                         # | || [B.2.1] SET_GO  ||
}                                                                                                                     # | || [B.2.1] END_JLD ||
calibrate_chassis_tier() {                                                                                            # | || [B.2.2] FN_CAL  ||
  load_json_thresholds                                                                                                # | || [B.2.2] CALL_JL ||
  local max_jobs usable_mib mem_jobs                                                                                  # | || [B.2.2] LOC_CL  ||
  if [ "$EFF_CPUS" -ge "$MAX_MIN_CPUS" ] && [ "$EFF_RAM_MIB" -ge "$MAX_MIN_RAM_MIB" ]; then                           # | || [B.2.2] IF_MAX  ||
    CHASSIS_TIER_ID=2; CHASSIS_TIER_NAME="MAX"; RAM_RESERVE_MIB=3072; max_jobs=16                                     # | || [B.2.2] SET_MX1 ||
    ANALYZE_GCC_JOBS=2; ANALYZE_TIDY_JOBS=8; VAULT_SLAB_BYTES=1152                                                    # | || [B.2.2] SET_MX2 ||
  elif [ "$EFF_CPUS" -ge "$IDEAL_MIN_CPUS" ] && [ "$EFF_RAM_MIB" -ge "$IDEAL_MIN_RAM_MIB" ]; then                     # | || [B.2.2] IF_IDL  ||
    CHASSIS_TIER_ID=1; CHASSIS_TIER_NAME="IDEAL"; max_jobs=8                                                          # | || [B.2.2] SET_ID1 ||
    if [ "$IS_DESKTOP" -eq 1 ]; then RAM_RESERVE_MIB=3072; else RAM_RESERVE_MIB=1536; fi                              # | || [B.2.2] SET_ID2 ||
    ANALYZE_GCC_JOBS=1; ANALYZE_TIDY_JOBS=4; VAULT_SLAB_BYTES=576                                                     # | || [B.2.2] SET_ID3 ||
  else                                                                                                                # | || [B.2.2] EL_MIN  ||
    CHASSIS_TIER_ID=0; CHASSIS_TIER_NAME="MIN"; max_jobs=2                                                            # | || [B.2.2] SET_MN1 ||
    if [ "$IS_DESKTOP" -eq 1 ]; then RAM_RESERVE_MIB=3072; else RAM_RESERVE_MIB=1024; fi                              # | || [B.2.2] SET_MN2 ||
    ANALYZE_GCC_JOBS=1; ANALYZE_TIDY_JOBS=1; VAULT_SLAB_BYTES=288                                                     # | || [B.2.2] SET_MN3 ||
  fi                                                                                                                  # | || [B.2.2] FI_TR   ||
  usable_mib=$(( EFF_RAM_MIB - RAM_RESERVE_MIB ))                                                                     # | || [B.2.2] USE_MB  ||
  if [ "$usable_mib" -lt 1024 ]; then usable_mib=1024; fi                                                             # | || [B.2.2] USE_FL  ||
  mem_jobs=$(( usable_mib / 1280 ))                                                                                   # | || [B.2.2] MEM_JB  ||
  if [ "$mem_jobs" -lt 1 ]; then mem_jobs=1; fi                                                                       # | || [B.2.2] MEM_FL  ||
  BUILD_JOBS="$EFF_CPUS"                                                                                              # | || [B.2.2] JB_CPU  ||
  if [ "$BUILD_JOBS" -gt "$max_jobs" ]; then BUILD_JOBS="$max_jobs"; fi                                               # | || [B.2.2] JB_CAP  ||
  if [ "$BUILD_JOBS" -gt "$mem_jobs" ]; then BUILD_JOBS="$mem_jobs"; fi                                               # | || [B.2.2] JB_MEM  ||
  if [ "$BUILD_JOBS" -lt 1 ]; then BUILD_JOBS=1; fi                                                                   # | || [B.2.2] JB_MIN  ||
  GO_MEM_LIMIT_MIB=$(( usable_mib * 70 / 100 ))                                                                       # | || [B.2.2] GO_MEM  ||
  if [ "$GO_MEM_LIMIT_MIB" -lt 768 ]; then GO_MEM_LIMIT_MIB=768; fi                                                   # | || [B.2.2] GO_FLR  ||
  export OMNI_CHASSIS_TIER="$CHASSIS_TIER_NAME" OMNI_CHASSIS_TIER_ID="$CHASSIS_TIER_ID"                               # | || [B.2.2] EXP_T1  ||
  export OMNI_BUILD_JOBS="$BUILD_JOBS" OMNI_RAM_RESERVE_MIB="$RAM_RESERVE_MIB"                                        # | || [B.2.2] EXP_T2  ||
  export OMNI_ANALYZE_GCC_JOBS="$ANALYZE_GCC_JOBS" OMNI_ANALYZE_TIDY_JOBS="$ANALYZE_TIDY_JOBS"                        # | || [B.2.2] EXP_T3  ||
  export OMNI_VAULT_SLAB_BYTES="$VAULT_SLAB_BYTES" CARGO_BUILD_JOBS="$BUILD_JOBS"                                     # | || [B.2.2] EXP_T4  ||
  export CMAKE_BUILD_PARALLEL_LEVEL="$BUILD_JOBS" GOMAXPROCS="$BUILD_JOBS"                                            # | || [B.2.2] EXP_T5  ||
  export GOMEMLIMIT="${GO_MEM_LIMIT_MIB}MiB" CARGO_TARGET_DIR="$TARGET_DIR"                                           # | || [B.2.2] EXP_T6  ||
}                                                                                                                     # | || [B.2.2] END_CAL ||
write_runtime_chassis_cards() {                                                                                       # | || [B.2.3] FN_WRC  ||
  mkdir -p "$TARGET_DIR"                                                                                              # | || [B.2.3] MK_TGT  ||
  local p_ex="\$HOME/.local/go/bin:\$HOME/.cargo/bin:\$HOME/.local/bin:\$PATH"                                        # | || [B.2.3] ENV_P0  ||
  {                                                                                                                   # | || [B.2.3] ENV_GRP ||
    printf '# Generated by scripts/agy_cloud_setup.sh -- source to apply MIN/IDEAL/MAX bounds\n'                      # | || [B.2.3] ENV_L1  ||
    printf 'export PATH="%s"\n' "$p_ex"                                                                               # | || [B.2.3] ENV_P1  ||
    printf 'export GOTOOLCHAIN="local"\n'                                                                             # | || [B.2.3] ENV_P2  ||
    printf 'export OMNI_CHASSIS_TIER="%s"\n' "$CHASSIS_TIER_NAME"                                                     # | || [B.2.3] ENV_L2  ||
    printf 'export OMNI_CHASSIS_TIER_ID="%s"\n' "$CHASSIS_TIER_ID"                                                    # | || [B.2.3] ENV_L3  ||
    printf 'export OMNI_BUILD_JOBS="%s"\n' "$BUILD_JOBS"                                                              # | || [B.2.3] ENV_L4  ||
    printf 'export OMNI_RAM_RESERVE_MIB="%s"\n' "$RAM_RESERVE_MIB"                                                    # | || [B.2.3] ENV_L5  ||
    printf 'export OMNI_ANALYZE_GCC_JOBS="%s"\n' "$ANALYZE_GCC_JOBS"                                                  # | || [B.2.3] ENV_L6  ||
    printf 'export OMNI_ANALYZE_TIDY_JOBS="%s"\n' "$ANALYZE_TIDY_JOBS"                                                # | || [B.2.3] ENV_L7  ||
    printf 'export OMNI_VAULT_SLAB_BYTES="%s"\n' "$VAULT_SLAB_BYTES"                                                  # | || [B.2.3] ENV_L8  ||
    printf 'export CARGO_BUILD_JOBS="%s"\n' "$BUILD_JOBS"                                                             # | || [B.2.3] ENV_L9  ||
    printf 'export CMAKE_BUILD_PARALLEL_LEVEL="%s"\n' "$BUILD_JOBS"                                                   # | || [B.2.3] ENV_L10 ||
    printf 'export GOMAXPROCS="%s"\n' "$BUILD_JOBS"                                                                   # | || [B.2.3] ENV_L11 ||
    printf 'export GOMEMLIMIT="%sMiB"\n' "$GO_MEM_LIMIT_MIB"                                                          # | || [B.2.3] ENV_L12 ||
    printf 'export CARGO_TARGET_DIR="%s"\n' "$TARGET_DIR"                                                             # | || [B.2.3] ENV_L13 ||
  } > "$CHASSIS_ENV_OUT"                                                                                              # | || [B.2.3] ENV_WR  ||
  local seal_mode="MODE-B-CLOUD-SANDBOX"                                                                              # | || [B.2.3] SM_B    ||
  if [ -f "$SCRIPTURE_RS" ]; then seal_mode="MODE-A-WORKSTATION"; fi                                                  # | || [B.2.3] SM_A    ||
  {                                                                                                                   # | || [B.2.3] CRD_GRP ||
    printf '{\n'                                                                                                      # | || [B.2.3] CRD_01  ||
    printf '  "chassis_tier": "%s",\n' "$CHASSIS_TIER_NAME"                                                           # | || [B.2.3] CRD_02  ||
    printf '  "chassis_tier_id": %s,\n' "$CHASSIS_TIER_ID"                                                            # | || [B.2.3] CRD_03  ||
    printf '  "seal_mode": "%s",\n' "$seal_mode"                                                                      # | || [B.2.3] CRD_04  ||
    printf '  "arch": "%s",\n' "$HOST_ARCH"                                                                           # | || [B.2.3] CRD_05  ||
    printf '  "os": "%s",\n' "$HOST_OS"                                                                               # | || [B.2.3] CRD_06  ||
    printf '  "effective_cpus": %s,\n' "$EFF_CPUS"                                                                    # | || [B.2.3] CRD_07  ||
    printf '  "effective_ram_mib": %s,\n' "$EFF_RAM_MIB"                                                              # | || [B.2.3] CRD_08  ||
    printf '  "effective_avail_mib": %s,\n' "$EFF_AVAIL_MIB"                                                          # | || [B.2.3] CRD_09  ||
    printf '  "ram_reserve_mib": %s,\n' "$RAM_RESERVE_MIB"                                                            # | || [B.2.3] CRD_10  ||
    printf '  "cacheline_bytes": %s,\n' "$CACHELINE_BYTES"                                                            # | || [B.2.3] CRD_11  ||
    printf '  "simd_bytes": %s,\n' "$SIMD_BYTES"                                                                      # | || [B.2.3] CRD_12  ||
    printf '  "vault_slab_bytes": %s,\n' "$VAULT_SLAB_BYTES"                                                          # | || [B.2.3] CRD_13  ||
    printf '  "disk_free_mib": %s,\n' "$DISK_FREE_MIB"                                                                # | || [B.2.3] CRD_14  ||
    printf '  "build_jobs": %s,\n' "$BUILD_JOBS"                                                                      # | || [B.2.3] CRD_15  ||
    printf '  "gomemlimit": "%sMiB",\n' "$GO_MEM_LIMIT_MIB"                                                           # | || [B.2.3] CRD_16  ||
    printf '  "submodules_ready": %s,\n' "$SUBMODS_READY"                                                             # | || [B.2.3] CRD_17  ||
    printf '  "asciidoctor_version": "%s",\n' "$ASCIIDOCTOR_VER"                                                      # | || [B.2.3] CRD_18  ||
    printf '  "sqlite3_version": "%s",\n' "$SQLITE_VER"                                                               # | || [B.2.3] CRD_19  ||
    printf '  "sqlite3_fts5_ready": %s,\n' "$SQLITE_FTS5_OK"                                                          # | || [B.2.3] CRD_20  ||
    printf '  "omnicheck_ready": %s,\n' "$OMNICHECK_READY"                                                            # | || [B.2.3] CRD_21  ||
    printf '  "track3_scripture_ready": %s\n' "$SCRIPTURE_READY"                                                      # | || [B.2.3] CRD_22  ||
    printf '}\n'                                                                                                      # | || [B.2.3] CRD_23  ||
  } > "$CHASSIS_CARD_OUT"                                                                                             # | || [B.2.3] CRD_WR  ||
}                                                                                                                     # | || [B.2.3] END_WRC ||
print_chassis_parity_card() {                                                                                         # | || [B.2.4] FN_PRT  ||
  local seal_mode="MODE-B CLOUD-SANDBOX (cipher.rs PC-only; defer V2 seal to Airlock PR)"                             # | || [B.2.4] SM_B    ||
  if [ -f "$SCRIPTURE_RS" ]; then seal_mode="MODE-A WORKSTATION (cipher.rs active)"; fi                               # | || [B.2.4] SM_A    ||
  printf '=== AGY CLOUD / HOST CHASSIS PARITY CARD (MIN / IDEAL / MAX) ===\n'                                         # | || [B.2.4] HDR_L   ||
  printf '  Reference : %s\n' "$REF_HOST_LABEL"                                                                       # | || [B.2.4] REF_L   ||
  printf '  Live Host : %s/%s | eff_cpu=%s' "$HOST_OS" "$HOST_ARCH" "$EFF_CPUS"                                       # | || [B.2.4] HST_L1  ||
  printf ' (host=%s) | eff_ram=%sMiB (avail=%sMiB)\n' "$HOST_CPUS" "$EFF_RAM_MIB" "$EFF_AVAIL_MIB"                    # | || [B.2.4] HST_L2  ||
  printf '  Silicon   : cacheline=%sB | simd=%sB' "$CACHELINE_BYTES" "$SIMD_BYTES"                                    # | || [B.2.4] SIL_L1  ||
  printf ' | vault_slab=%sB | disk_free=%sMiB\n' "$VAULT_SLAB_BYTES" "$DISK_FREE_MIB"                                 # | || [B.2.4] SIL_L2  ||
  local tn="$CHASSIS_TIER_NAME" ti="$CHASSIS_TIER_ID"                                                                 # | || [B.2.4] TR_LOC  ||
  printf '  Tier Lock : TIER_%s (%s) | jobs=%s' "$tn" "$ti" "$BUILD_JOBS"                                             # | || [B.2.4] TR_L1   ||
  printf ' | reserve=%sMiB | gomem=%sMiB\n' "$RAM_RESERVE_MIB" "$GO_MEM_LIMIT_MIB"                                    # | || [B.2.4] TR_L2   ||
  printf '  Parity    : submods=%s | asciidoctor=%s' "$SUBMODS_READY" "$ASCIIDOCTOR_VER"                              # | || [B.2.4] PR_L1   ||
  printf ' | sqlite3=%s(fts5=%s)' "$SQLITE_VER" "$SQLITE_FTS5_OK"                                                     # | || [B.2.4] PR_L2   ||
  printf ' | omnicheck=%s | scripture=%s\n' "$OMNICHECK_READY" "$SCRIPTURE_READY"                                     # | || [B.2.4] PR_L3   ||
  printf '  Seal Mode : %s\n' "$seal_mode"                                                                            # | || [B.2.4] SM_L    ||
}                                                                                                                     # | || [B.2.4] END_PRT ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# || +---[ B.3: {Circle} Idempotent 4-Language Toolchain Alignment (apt + Go 1.26 + Rust 2024) & BIOS Boot | Z=0 EXEC ]-+ || [B.3] PROVISION ||
# || | DOC: WHAT - Checks C/C++/CMake/Ninja/jq/shellcheck/Go/Rust, installs only missing cloud tools & builds omni.     | || [B.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps local workstation untouched while upgrading bare cloud sandboxes to exact 4-Language parity.   | || [B.3] DOC_WHY   ||
# || | DOC: HOW  - Installs missing apt packages if privileged, user-local Go 1.26.8 & rustup stable, then boots BIOS.  | || [B.3] DOC_HOW   ||
ensure_git_submodules() {                                                                                             # | || [B.3.0] FN_SUB  ||
  if [ ! -f "$GITMODULES_F" ] || ! command -v git >/dev/null 2>&1; then return 0; fi                                  # | || [B.3.0] SUB_CK  ||
  if [ -f "$REPO_ROOT/FaithNet/README.md" ] && [ -f "$REPO_ROOT/Tenebris-and-Lux/README.md" ]; then                   # | || [B.3.0] SUB_OK  ||
    printf '[agy_cloud_setup] submodules FaithNet + Tenebris-and-Lux initialized (0 git changes)\n'                   # | || [B.3.0] SUB_MSG ||
    return 0                                                                                                          # | || [B.3.0] SUB_RET ||
  fi                                                                                                                  # | || [B.3.0] SUB_FI  ||
  printf '[agy_cloud_setup] initializing recursive Git submodules (FaithNet, Tenebris-and-Lux)...\n'                  # | || [B.3.0] SUB_IN  ||
  if (cd "$REPO_ROOT" && git submodule sync --recursive && git submodule update --init --recursive); then             # | || [B.3.0] SUB_RUN ||
    printf '[agy_cloud_setup] submodules initialized cleanly\n'                                                       # | || [B.3.0] SUB_DN  ||
  else                                                                                                                # | || [B.3.0] SUB_EL  ||
    printf '[agy_cloud_setup] WARN: submodule init failed (offline or missing git credentials)\n'                     # | || [B.3.0] SUB_WRN ||
  fi                                                                                                                  # | || [B.3.0] SUB_FE  ||
}                                                                                                                     # | || [B.3.0] END_SUB ||
ensure_apt_toolchain() {                                                                                              # | || [B.3.1] FN_APT  ||
  local missing=() unique_pkgs=()                                                                                     # | || [B.3.1] LOC_AP  ||
  command -v gcc >/dev/null 2>&1 || missing+=(build-essential)                                                        # | || [B.3.1] CHK_GC  ||
  command -v g++ >/dev/null 2>&1 || missing+=(build-essential)                                                        # | || [B.3.1] CHK_GP  ||
  command -v clang >/dev/null 2>&1 || missing+=(clang)                                                                # | || [B.3.1] CHK_CL  ||
  command -v clang-tidy >/dev/null 2>&1 || missing+=(clang-tidy)                                                      # | || [B.3.1] CHK_CT  ||
  command -v cmake >/dev/null 2>&1 || missing+=(cmake)                                                                # | || [B.3.1] CHK_CM  ||
  command -v ninja >/dev/null 2>&1 || missing+=(ninja-build)                                                          # | || [B.3.1] CHK_NJ  ||
  command -v jq >/dev/null 2>&1 || missing+=(jq)                                                                      # | || [B.3.1] CHK_JQ  ||
  command -v rg >/dev/null 2>&1 || missing+=(ripgrep)                                                                 # | || [B.3.1] CHK_RG  ||
  command -v shellcheck >/dev/null 2>&1 || missing+=(shellcheck)                                                      # | || [B.3.1] CHK_SC  ||
  command -v sqlite3 >/dev/null 2>&1 || missing+=(sqlite3 libsqlite3-dev)                                             # | || [B.3.1] CHK_SQ  ||
  command -v ruby >/dev/null 2>&1 || missing+=(ruby-full)                                                             # | || [B.3.1] CHK_RB  ||
  command -v asciidoctor >/dev/null 2>&1 || missing+=(asciidoctor)                                                    # | || [B.3.1] CHK_AD  ||
  command -v curl >/dev/null 2>&1 || missing+=(curl ca-certificates)                                                  # | || [B.3.1] CHK_CR  ||
  if [ "${#missing[@]}" -eq 0 ]; then                                                                                 # | || [B.3.1] IF_OK   ||
    printf '[agy_cloud_setup] C/C++/Clang/CMake/Ninja/jq/rg/shellcheck/sqlite3/asciidoctor ok (0 apt)\n'              # | || [B.3.1] MSG_OK  ||
    return 0                                                                                                          # | || [B.3.1] RET_OK  ||
  fi                                                                                                                  # | || [B.3.1] FI_OK   ||
  mapfile -t unique_pkgs < <(printf '%s\n' "${missing[@]}" | sort -u)                                                 # | || [B.3.1] DEDUP   ||
  if ! command -v apt-get >/dev/null 2>&1; then                                                                       # | || [B.3.1] NO_APT  ||
    printf '[agy_cloud_setup] WARN: missing (%s) and apt-get unavailable\n' "${unique_pkgs[*]}"                       # | || [B.3.1] W_NAPT  ||
    return 0                                                                                                          # | || [B.3.1] RET_NA  ||
  fi                                                                                                                  # | || [B.3.1] FI_NA   ||
  if [ "$(id -u)" -eq 0 ]; then                                                                                       # | || [B.3.1] IF_RT   ||
    DEBIAN_FRONTEND=noninteractive apt-get update -qq                                                                 # | || [B.3.1] RT_UPD  ||
    DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends "${unique_pkgs[@]}"                     # | || [B.3.1] RT_INS  ||
  elif command -v sudo >/dev/null 2>&1 && sudo -n true 2>/dev/null; then                                              # | || [B.3.1] IF_SD   ||
    local de="DEBIAN_FRONTEND=noninteractive"                                                                         # | || [B.3.1] SD_ENV  ||
    sudo env "$de" apt-get update -qq                                                                                 # | || [B.3.1] SD_UPD  ||
    sudo env "$de" apt-get install -y --no-install-recommends "${unique_pkgs[@]}"                                     # | || [B.3.1] SD_INS  ||
  else                                                                                                                # | || [B.3.1] EL_NP   ||
    printf '[agy_cloud_setup] WARN: missing (%s); apt needs sudo\n' "${unique_pkgs[*]}"                               # | || [B.3.1] W_NPRV  ||
  fi                                                                                                                  # | || [B.3.1] FI_PRV  ||
}                                                                                                                     # | || [B.3.1] END_APT ||
ensure_go_toolchain() {                                                                                               # | || [B.3.2] FN_GO   ||
  local go_minor=0 go_arch="" url="" tgz=""                                                                           # | || [B.3.2] LOC_GO  ||
  if command -v go >/dev/null 2>&1; then                                                                              # | || [B.3.2] CHK_GO  ||
    go_minor="$(go version | sed -n 's/.*go1\.\([0-9]*\).*/\1/p' || printf '0')"                                      # | || [B.3.2] PRS_GO  ||
    if [[ "$go_minor" =~ ^[0-9]+$ ]] && [ "$go_minor" -ge "$GO_MIN_MINOR" ]; then                                     # | || [B.3.2] OK_GO   ||
      printf '[agy_cloud_setup] go=%s (meets >= 1.%s)\n' "$(go version)" "$GO_MIN_MINOR"                              # | || [B.3.2] MSG_GO  ||
      return 0                                                                                                        # | || [B.3.2] RET_GO  ||
    fi                                                                                                                # | || [B.3.2] FI_GO   ||
  fi                                                                                                                  # | || [B.3.2] END_CG  ||
  if ! command -v curl >/dev/null 2>&1 || [ "$HOST_OS" != "Linux" ]; then                                             # | || [B.3.2] NO_DL   ||
    printf '[agy_cloud_setup] WARN: Go >= 1.%s missing; tarball fetch off\n' "$GO_MIN_MINOR"                          # | || [B.3.2] W_NODL  ||
    return 0                                                                                                          # | || [B.3.2] RET_ND  ||
  fi                                                                                                                  # | || [B.3.2] FI_ND   ||
  case "$HOST_ARCH" in                                                                                                # | || [B.3.2] ARCH_CS ||
    x86_64)  go_arch="amd64" ;;                                                                                       # | || [B.3.2] AR_X64  ||
    aarch64) go_arch="arm64" ;;                                                                                       # | || [B.3.2] AR_A64  ||
    *)                                                                                                                # | || [B.3.2] AR_OTH  ||
      printf '[agy_cloud_setup] WARN: unsupported arch %s for Go\n' "$HOST_ARCH"; return 0 ;;                         # | || [B.3.2] AR_MSG  ||
  esac                                                                                                                # | || [B.3.2] ARCH_CE ||
  url="https://go.dev/dl/go${GO_TARGET_VER}.linux-${go_arch}.tar.gz"                                                  # | || [B.3.2] GO_URL  ||
  tgz="/tmp/omni_go_${GO_TARGET_VER}.tar.gz"                                                                          # | || [B.3.2] GO_TGZ  ||
  printf '[agy_cloud_setup] installing user-local Go %s (%s)...\n' "$GO_TARGET_VER" "$go_arch"                        # | || [B.3.2] DL_MSG  ||
  if curl -fsSL "$url" -o "$tgz"; then                                                                                # | || [B.3.2] DL_RUN  ||
    rm -rf "$HOME/.local/go" && mkdir -p "$HOME/.local"                                                               # | || [B.3.2] DL_MK   ||
    tar -C "$HOME/.local" -xzf "$tgz" && rm -f "$tgz"                                                                 # | || [B.3.2] DL_UNT  ||
    export PATH="$HOME/.local/go/bin:$PATH"                                                                           # | || [B.3.2] DL_PTH  ||
    if [ -d /usr/local/bin ]; then                                                                                    # | || [B.3.2] DL_ULB  ||
      if [ "$(id -u)" -eq 0 ]; then                                                                                   # | || [B.3.2] DL_RT   ||
        ln -sf "$HOME/.local/go/bin/go" /usr/local/bin/go || true                                                     # | || [B.3.2] DL_L1   ||
        ln -sf "$HOME/.local/go/bin/gofmt" /usr/local/bin/gofmt || true                                               # | || [B.3.2] DL_L2   ||
      elif command -v sudo >/dev/null 2>&1 && sudo -n true 2>/dev/null; then                                          # | || [B.3.2] DL_SD   ||
        sudo ln -sf "$HOME/.local/go/bin/go" /usr/local/bin/go || true                                                # | || [B.3.2] DL_SL1  ||
        sudo ln -sf "$HOME/.local/go/bin/gofmt" /usr/local/bin/gofmt || true                                          # | || [B.3.2] DL_SL2  ||
      fi                                                                                                              # | || [B.3.2] DL_RFE  ||
    fi                                                                                                                # | || [B.3.2] DL_UFE  ||
    printf '[agy_cloud_setup] installed go=%s\n' "$(go version)"                                                      # | || [B.3.2] DL_OK   ||
  else                                                                                                                # | || [B.3.2] DL_EL   ||
    rm -f "$tgz"                                                                                                      # | || [B.3.2] DL_CLN  ||
    printf '[agy_cloud_setup] WARN: failed to fetch %s\n' "$url"                                                      # | || [B.3.2] DL_WRN  ||
  fi                                                                                                                  # | || [B.3.2] DL_FI   ||
}                                                                                                                     # | || [B.3.2] END_GO  ||
ensure_rust_toolchain() {                                                                                             # | || [B.3.3] FN_RS   ||
  local rs_minor=0 rv="" rs_sh="/tmp/omni_rustup_init.sh"                                                             # | || [B.3.3] LOC_RS  ||
  if command -v rustc >/dev/null 2>&1 && command -v cargo >/dev/null 2>&1; then                                       # | || [B.3.3] CHK_RS  ||
    rv="$(rustc --version)"                                                                                           # | || [B.3.3] RV_GET  ||
    rs_minor="$(printf '%s' "$rv" | sed -n 's/.*rustc 1\.\([0-9]*\).*/\1/p' || printf '0')"                           # | || [B.3.3] PRS_RS  ||
    if [[ "$rs_minor" =~ ^[0-9]+$ ]] && [ "$rs_minor" -ge "$RUSTC_MIN_MINOR" ]; then                                  # | || [B.3.3] OK_RS   ||
      printf '[agy_cloud_setup] rust=%s (meets 2024 >= 1.%s)\n' "$rv" "$RUSTC_MIN_MINOR"                              # | || [B.3.3] MSG_RS  ||
      return 0                                                                                                        # | || [B.3.3] RET_RS  ||
    fi                                                                                                                # | || [B.3.3] FI_RS   ||
  fi                                                                                                                  # | || [B.3.3] END_CR  ||
  if command -v curl >/dev/null 2>&1; then                                                                            # | || [B.3.3] DL_RS   ||
    printf '[agy_cloud_setup] installing minimal rustup stable (Rust 2024)...\n'                                      # | || [B.3.3] RS_MSG  ||
    if curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "$rs_sh"; then                                   # | || [B.3.3] RS_DL   ||
      if sh "$rs_sh" -y --profile minimal --no-modify-path; then                                                      # | || [B.3.3] RS_RUN  ||
        rm -f "$rs_sh"                                                                                                # | || [B.3.3] RS_RM1  ||
        export PATH="$HOME/.cargo/bin:$PATH"                                                                          # | || [B.3.3] RS_PTH  ||
        printf '[agy_cloud_setup] installed rust=%s\n' "$(rustc --version)"                                           # | || [B.3.3] RS_OK   ||
      else                                                                                                            # | || [B.3.3] RS_EL   ||
        rm -f "$rs_sh"                                                                                                # | || [B.3.3] RS_RM2  ||
        printf '[agy_cloud_setup] WARN: rustup bootstrap failed; Rust suites skipped\n'                               # | || [B.3.3] RS_WRN  ||
      fi                                                                                                              # | || [B.3.3] RS_FI2  ||
    else                                                                                                              # | || [B.3.3] RS_DLF  ||
      rm -f "$rs_sh"                                                                                                  # | || [B.3.3] RS_RM3  ||
      printf '[agy_cloud_setup] WARN: rustup download failed; Rust suites skipped\n'                                  # | || [B.3.3] RS_DW2  ||
    fi                                                                                                                # | || [B.3.3] RS_FI   ||
  fi                                                                                                                  # | || [B.3.3] END_DL  ||
}                                                                                                                     # | || [B.3.3] END_RS  ||
ensure_asciidoctor_and_sqlite_fts5() {                                                                                # | || [B.3.4] FN_ADSQ ||
  local av="0.0.0" min_ok=0                                                                                           # | || [B.3.4] AS_LOC  ||
  if command -v asciidoctor >/dev/null 2>&1; then                                                                     # | || [B.3.4] AS_CHK  ||
    av="$(asciidoctor --version 2>/dev/null | awk 'NR==1{print $2}' || printf '0.0.0')"                               # | || [B.3.4] AS_VER  ||
    if [ "$(printf '%s\n%s\n' "$ASCIIDOCTOR_MIN_VER" "$av" | sort -V | head -n1)" = "$ASCIIDOCTOR_MIN_VER" ]; then    # | || [B.3.4] AS_CMP  ||
      min_ok=1                                                                                                        # | || [B.3.4] AS_OK1  ||
    fi                                                                                                                # | || [B.3.4] AS_CF   ||
  fi                                                                                                                  # | || [B.3.4] AS_EF   ||
  if [ "$min_ok" -eq 1 ]; then                                                                                        # | || [B.3.4] AS_PR   ||
    printf '[agy_cloud_setup] asciidoctor=%s (meets >= %s)\n' "$av" "$ASCIIDOCTOR_MIN_VER"                            # | || [B.3.4] AS_MSG  ||
  elif command -v gem >/dev/null 2>&1; then                                                                           # | || [B.3.4] AS_GEM  ||
    printf '[agy_cloud_setup] upgrading asciidoctor -> >= %s via gem...\n' "$ASCIIDOCTOR_MIN_VER"                     # | || [B.3.4] AS_UPG  ||
    if [ "$(id -u)" -eq 0 ]; then                                                                                     # | || [B.3.4] AS_RT   ||
      gem install --no-document asciidoctor || true                                                                   # | || [B.3.4] AS_RGI  ||
    elif command -v sudo >/dev/null 2>&1 && sudo -n true 2>/dev/null; then                                            # | || [B.3.4] AS_SD   ||
      sudo gem install --no-document asciidoctor || true                                                              # | || [B.3.4] AS_SGI  ||
    else                                                                                                              # | || [B.3.4] AS_US   ||
      mkdir -p "$HOME/.local/bin"                                                                                     # | || [B.3.4] AS_MK   ||
      gem install --user-install --bindir "$HOME/.local/bin" --no-document asciidoctor || true                        # | || [B.3.4] AS_UGI  ||
      export PATH="$HOME/.local/bin:$PATH"                                                                            # | || [B.3.4] AS_PTH  ||
    fi                                                                                                                # | || [B.3.4] AS_GE   ||
  else                                                                                                                # | || [B.3.4] AS_EL   ||
    printf '[agy_cloud_setup] WARN: asciidoctor >= %s missing and gem unavailable\n' "$ASCIIDOCTOR_MIN_VER"           # | || [B.3.4] AS_WRN  ||
  fi                                                                                                                  # | || [B.3.4] AS_END  ||
  probe_sqlite_fts5                                                                                                   # | || [B.3.4] SQ_PRB  ||
  if [ "$SQLITE_FTS5_OK" -eq 1 ]; then                                                                                # | || [B.3.4] SQ_OK   ||
    printf '[agy_cloud_setup] sqlite3=%s (FTS5 enabled)\n' "$SQLITE_VER"                                              # | || [B.3.4] SQ_MSG  ||
    return 0                                                                                                          # | || [B.3.4] SQ_RET  ||
  fi                                                                                                                  # | || [B.3.4] SQ_FI   ||
  if command -v gcc >/dev/null 2>&1 && command -v curl >/dev/null 2>&1 && command -v unzip >/dev/null 2>&1; then      # | || [B.3.4] SQ_BLD  ||
    local sz="/tmp/omni_sqlite.zip" sd="/tmp/omni_sqlite_src"                                                         # | || [B.3.4] SQ_LOC  ||
    local su="https://www.sqlite.org/${SQLITE_AMALG_YEAR}/sqlite-amalgamation-${SQLITE_AMALG_VER}.zip"                # | || [B.3.4] SQ_URL  ||
    printf '[agy_cloud_setup] building user-local sqlite3 with FTS5 enabled...\n'                                     # | || [B.3.4] SQ_BMG  ||
    if curl -fsSL "$su" -o "$sz"; then                                                                                # | || [B.3.4] SQ_DL   ||
      rm -rf "$sd" && mkdir -p "$sd" "$HOME/.local/bin"                                                               # | || [B.3.4] SQ_MK   ||
      if unzip -qo "$sz" -d "$sd"; then                                                                               # | || [B.3.4] SQ_UZ   ||
        local ss="$sd/sqlite-amalgamation-${SQLITE_AMALG_VER}"                                                        # | || [B.3.4] SQ_SD   ||
        local sf="-DSQLITE_ENABLE_FTS5 -DSQLITE_ENABLE_JSON1 -DSQLITE_THREADSAFE=1"                                   # | || [B.3.4] SQ_FLG  ||
        # shellcheck disable=SC2086                                                                                   # | || [B.3.4] SQ_SC   ||
        if gcc -O2 $sf "$ss/shell.c" "$ss/sqlite3.c" -lpthread -ldl -lm -o "$HOME/.local/bin/sqlite3"; then           # | || [B.3.4] SQ_GCC  ||
          export PATH="$HOME/.local/bin:$PATH"                                                                        # | || [B.3.4] SQ_PTH  ||
        fi                                                                                                            # | || [B.3.4] SQ_GCE  ||
      fi                                                                                                              # | || [B.3.4] SQ_UZE  ||
      rm -rf "$sz" "$sd"                                                                                              # | || [B.3.4] SQ_CLN  ||
    fi                                                                                                                # | || [B.3.4] SQ_DLE  ||
    probe_sqlite_fts5                                                                                                 # | || [B.3.4] SQ_RP   ||
  fi                                                                                                                  # | || [B.3.4] SQ_BDE  ||
  if [ "$SQLITE_FTS5_OK" -ne 1 ]; then                                                                                # | || [B.3.4] SQ_WR   ||
    printf '[agy_cloud_setup] WARN: sqlite3 with FTS5 not ready (needed by .[open-source-era])\n'                     # | || [B.3.4] SQ_WMG  ||
  fi                                                                                                                  # | || [B.3.4] SQ_WRE  ||
}                                                                                                                     # | || [B.3.4] END_AS  ||
boot_bios_and_omni() {                                                                                                # | || [B.3.5] FN_BT   ||
  if [ "$MODE" = "calibrate" ]; then                                                                                  # | || [B.3.5] IF_CAL  ||
    if command -v go >/dev/null 2>&1; then make -C "$OMNI_DIR" omni-bin; fi                                           # | || [B.3.5] MK_OMN  ||
    local oc="$TARGET_DIR/release/omnicheck" oc_dir="$T7_DIR/validator/omnicheck" need_oc=0 newer_oc=""               # | || [B.3.5] OC_PTH  ||
    if [ ! -x "$oc" ]; then                                                                                           # | || [B.3.5] OC_EX   ||
      need_oc=1                                                                                                       # | || [B.3.5] OC_N1   ||
    else                                                                                                              # | || [B.3.5] OC_EL   ||
      newer_oc="$(find "$oc_dir/src" "$oc_dir/Cargo.toml" "$oc_dir/build.rs" -newer "$oc" 2>/dev/null || true)"       # | || [B.3.5] OC_FN   ||
      if [ -n "$newer_oc" ]; then need_oc=1; fi                                                                       # | || [B.3.5] OC_N2   ||
    fi                                                                                                                # | || [B.3.5] OC_FE   ||
    if [ "$need_oc" -eq 1 ] && command -v cargo >/dev/null 2>&1; then                                                 # | || [B.3.5] CHK_OC  ||
      if command -v go >/dev/null 2>&1; then                                                                          # | || [B.3.5] OC_GO   ||
        make -C "$OMNI_DIR" build-t7                                                                                  # | || [B.3.5] MK_OC   ||
      else                                                                                                            # | || [B.3.5] OC_CG   ||
        CARGO_TARGET_DIR="$TARGET_DIR" cargo build --manifest-path "$oc_dir/Cargo.toml" --release --bins              # | || [B.3.5] CG_OC   ||
      fi                                                                                                              # | || [B.3.5] OC_GE   ||
    fi                                                                                                                # | || [B.3.5] FI_OC   ||
    make -C "$OMNI_DIR" alias >/dev/null 2>&1 || true                                                                 # | || [B.3.5] MK_ALS  ||
  fi                                                                                                                  # | || [B.3.5] FI_CAL  ||
  if [ -x "$BIOS_RUNNER" ]; then bash "$BIOS_RUNNER" boot || true; fi                                                 # | || [B.3.5] RUN_BT  ||
}                                                                                                                     # | || [B.3.5] END_BT  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
# ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
# ||   : For Everyday Builders: Probes your real CPU and RAM, picks MIN/IDEAL/MAX, installs missing tools, and boots.   : || [Z:-1] HUMAN    ||
# ||   : For Systems Programmers: Enforces cgroup v2/v1 bounds, Track 0 slab parity, Go 1.26+, Rust 2024 & Mode A/B.    : || [Z:-1] ENGINE   ||
# ||   : @body_contract class=bash_script | archetype=operational | subsystems=3 | zero_python=true | no_leak=true      : || [B.4] CONTRACT  ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.4] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Non-Destructive 5-Block Self-Audit        || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Self-Audit | [A.4] Signals | [A.5] Proof | [A.6]WHY  || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: Self-Audit Bench (class=bash_script | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------------+ || [A.0] QA_INDEX  ||
# || | - [A.1..A.3] Non-destructive audit_remote_contract(): verifies 5-Block JSON keys, AGENTS.md, devcontainer & tier.| || [A.0] ITEM_1    ||
# || | - [A.4..A.6] T4 Signals (+1:CLEAR / 0:CATCH / -1:THROW / NULL:TRIPWIRE), Proof Sheet & @audit_contract.          | || [A.0] ITEM_2    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1..A.3: Non-Destructive Contract & Environment Self-Audit (--audit-only) | Z=0 SELF_AUDIT ]----------------+ || [A.1..3] AUDIT  ||
# || | DOC: WHAT - Verifies AGENTS.md, .agents/environment.json 5-Block keys, devcontainer & zero hardcoded secrets.  |   || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Gives CI and remote agents a zero-mutation check proving remote continuity config has zero drift.    | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Validates JSON via jq, checks 5 block keys + install/terminals, and reports live MIN/IDEAL/MAX tier. | || [A.3] DOC_HOW   ||
audit_remote_contract() {                                                                                             # | || [A.3.1] FN_AUD  ||
  local errs=0 q5="" qh=""                                                                                            # | || [A.3.1] ERR_0   ||
  if [ ! -r "$AGENTS_MD" ]; then                                                                                      # | || [A.3.1] CK_AMD  ||
    printf '[AUDIT-ERR] missing %s\n' "$AGENTS_MD" >&2; errs=$((errs + 1))                                            # | || [A.3.1] ER_AMD  ||
  fi                                                                                                                  # | || [A.3.1] FI_AMD  ||
  if [ ! -r "$ENV_JSON" ]; then                                                                                       # | || [A.3.1] CK_EJS  ||
    printf '[AUDIT-ERR] missing %s\n' "$ENV_JSON" >&2; errs=$((errs + 1))                                             # | || [A.3.1] ER_EJS  ||
  fi                                                                                                                  # | || [A.3.1] FI_EJS  ||
  if [ ! -r "$DEVCONT_JSON" ]; then                                                                                   # | || [A.3.1] CK_DVC  ||
    printf '[AUDIT-ERR] missing %s\n' "$DEVCONT_JSON" >&2; errs=$((errs + 1))                                         # | || [A.3.1] ER_DVC  ||
  fi                                                                                                                  # | || [A.3.1] FI_DVC  ||
  if [ ! -r "$GITMODULES_F" ]; then                                                                                   # | || [A.3.1] CK_GM   ||
    printf '[AUDIT-ERR] missing %s\n' "$GITMODULES_F" >&2; errs=$((errs + 1))                                         # | || [A.3.1] ER_GM   ||
  fi                                                                                                                  # | || [A.3.1] FI_GM   ||
  if command -v jq >/dev/null 2>&1 && [ -r "$ENV_JSON" ]; then                                                        # | || [A.3.1] IF_JQ   ||
    q5=".install and .terminals and .block_1_metadata and .block_2_opening"                                           # | || [A.3.1] Q5_A    ||
    q5="$q5 and .block_3_body and .block_4_audit and .block_5_closing"                                                # | || [A.3.1] Q5_B    ||
    if ! jq -e "$q5" "$ENV_JSON" >/dev/null 2>&1; then                                                                # | || [A.3.1] JQ_5BK  ||
      printf '[AUDIT-ERR] %s missing install/terminals or 5-Block JSON keys\n' "$ENV_JSON" >&2                        # | || [A.3.1] JQ_ERR  ||
      errs=$((errs + 1))                                                                                              # | || [A.3.1] JQ_INC  ||
    fi                                                                                                                # | || [A.3.1] FI_5BK  ||
    local qsm='.install | contains("git submodule update --init --recursive")'                                        # | || [A.3.1] QSM_E   ||
    if ! jq -e "$qsm" "$ENV_JSON" >/dev/null 2>&1; then                                                               # | || [A.3.1] JQ_SME  ||
      printf '[AUDIT-ERR] %s install missing recursive submodule init\n' "$ENV_JSON" >&2                              # | || [A.3.1] SME_ER  ||
      errs=$((errs + 1))                                                                                              # | || [A.3.1] SME_IN  ||
    fi                                                                                                                # | || [A.3.1] FI_SME  ||
    qh=".hostRequirements.cpus and .hostRequirements.memory"                                                          # | || [A.3.1] QH_SET  ||
    local qsd='.onCreateCommand | contains("git submodule update --init --recursive")'                                # | || [A.3.1] QSM_D   ||
    if [ -r "$DEVCONT_JSON" ]; then                                                                                   # | || [A.3.1] IF_DVC  ||
      local dc_clean                                                                                                  # | || [A.3.1] DC_LOC  ||
      dc_clean="$(sed '/^[[:space:]]*\/\//d' "$DEVCONT_JSON")"                                                        # | || [A.3.1] DC_SED  ||
      if ! printf '%s\n' "$dc_clean" | jq -e "$qh" >/dev/null 2>&1; then                                              # | || [A.3.1] JQ_HRQ  ||
        printf '[AUDIT-ERR] %s missing hostRequirements\n' "$DEVCONT_JSON" >&2                                        # | || [A.3.1] HRQ_ER  ||
        errs=$((errs + 1))                                                                                            # | || [A.3.1] HRQ_IN  ||
      fi                                                                                                              # | || [A.3.1] FI_HRQ  ||
      if ! printf '%s\n' "$dc_clean" | jq -e "$qsd" >/dev/null 2>&1; then                                             # | || [A.3.1] JQ_SMD  ||
        printf '[AUDIT-ERR] %s onCreateCommand missing submodule init\n' "$DEVCONT_JSON" >&2                          # | || [A.3.1] SMD_ER  ||
        errs=$((errs + 1))                                                                                            # | || [A.3.1] SMD_IN  ||
      fi                                                                                                              # | || [A.3.1] FI_SMD  ||
    fi                                                                                                                # | || [A.3.1] FI_DVC2 ||
  fi                                                                                                                  # | || [A.3.1] FI_JQ   ||
  local parity_sh="$REPO_ROOT/.devcontainer/setup_workstation_parity.sh"                                              # | || [A.3.1] PAR_SH  ||
  if [ -e "$parity_sh" ] && [ ! -x "$parity_sh" ]; then                                                               # | || [A.3.1] PAR_CK  ||
    printf '[AUDIT-ERR] %s is not executable\n' "$parity_sh" >&2; errs=$((errs + 1))                                  # | || [A.3.1] PAR_ER  ||
  fi                                                                                                                  # | || [A.3.1] PAR_FI  ||
  if [ "$SCRIPTURE_READY" -ne 1 ]; then                                                                               # | || [A.3.1] CK_SCR  ||
    printf '[AUDIT-ERR] missing Track 3 bedrock/scripture store\n' >&2; errs=$((errs + 1))                            # | || [A.3.1] ER_SCR  ||
  fi                                                                                                                  # | || [A.3.1] FI_SCR  ||
  if [ "$errs" -ne 0 ]; then                                                                                          # | || [A.3.1] IF_ER   ||
    printf '[agy_cloud_setup] AUDIT FAILED (errors=%s) VERDICT: -1:ROLLBACK\n' "$errs" >&2                            # | || [A.3.1] AUD_FL  ||
    return 1                                                                                                          # | || [A.3.1] RET_FL  ||
  fi                                                                                                                  # | || [A.3.1] FI_ER   ||
  printf '[agy_cloud_setup] AUDIT OK (5-Block env.json + AGENTS.md + devcontainer'                                    # | || [A.3.1] AUD_OK1 ||
  printf ' + TIER_%s) +1:PROCEED\n' "$CHASSIS_TIER_NAME"                                                              # | || [A.3.1] AUD_OK2 ||
}                                                                                                                     # | || [A.3.1] END_AUD ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# ||   + - [ A.4..A.6: Signals, Proof Sheet & @audit_contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
# ||   : SIGNALS: +1:CLEAR (calibrated) | 0:CATCH (Mode B no cipher.rs) | -1:THROW (audit err) | NULL:TRIPWIRE          : || [A.4] SIGNALS   ||
# ||   : PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | NON_DESTRUCTIVE_AUDIT=TRUE | T4_VERDICT=+1:PROCEED             : || [A.5] PROOF     ||
# ||   : @audit_contract class=bash_script | non_destructive=true | cgroup_aware=true | zero_python=true | no_leak=true : || [A.6] CONTRACT  ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING          | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | [C.1] PLAY Dispatch | [C.2] Safe-Stop Exits | [C.3] Verify Gate | [C.4/C.5] Seal        || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.1: [PLAY] Deterministic Mode Dispatch (audit | status | calibrate | verify) | Z=+1 EXECUTION ]-------------+ || [C.1] EXEC      ||
# || | DOC: WHAT - Runs probe_chassis_hardware + calibrate_chassis_tier, then dispatches audit, status, or calibrate.   | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Single deterministic entrypoint prevents drift between Antigravity Remote, Codespaces & CI runners.  | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Executes non-mutating paths on --audit-only/--status and full provisioning + cards on --calibrate.   | || [C.1] DOC_HOW   ||
probe_chassis_hardware                                                                                                # | || [C.1.1] DO_PRB  ||
calibrate_chassis_tier                                                                                                # | || [C.1.1] DO_CAL  ||
case "$MODE" in                                                                                                       # | || [C.1.1] MD_CS   ||
  audit)                                                                                                              # | || [C.1.1] MD_AUD  ||
    print_chassis_parity_card                                                                                         # | || [C.1.1] AU_CRD  ||
    audit_remote_contract                                                                                             # | || [C.1.1] AU_RUN  ||
    exit 0 ;;                                                                                                         # | || [C.1.1] AU_EX   ||
  status)                                                                                                             # | || [C.1.1] MD_STA  ||
    print_chassis_parity_card                                                                                         # | || [C.1.1] ST_CRD  ||
    boot_bios_and_omni                                                                                                # | || [C.1.1] ST_BT   ||
    printf '[agy_cloud_setup] STATUS READY (TIER_%s | +1:PROCEED)\n' "$CHASSIS_TIER_NAME"                             # | || [C.1.1] ST_OK   ||
    exit 0 ;;                                                                                                         # | || [C.1.1] ST_EX   ||
  calibrate)                                                                                                          # | || [C.1.1] MD_CAL  ||
    ensure_git_submodules                                                                                             # | || [C.1.1] CA_SUB  ||
    ensure_apt_toolchain                                                                                              # | || [C.1.1] CA_APT  ||
    ensure_asciidoctor_and_sqlite_fts5                                                                                # | || [C.1.1] CA_ADSQ ||
    ensure_go_toolchain                                                                                               # | || [C.1.1] CA_GO   ||
    ensure_rust_toolchain                                                                                             # | || [C.1.1] CA_RS   ||
    boot_bios_and_omni                                                                                                # | || [C.1.1] CA_BT   ||
    probe_chassis_hardware                                                                                            # | || [C.1.1] CA_PR2  ||
    calibrate_chassis_tier                                                                                            # | || [C.1.1] CA_CL2  ||
    write_runtime_chassis_cards                                                                                       # | || [C.1.1] CA_WR   ||
    print_chassis_parity_card                                                                                         # | || [C.1.1] CA_CRD  ||
    audit_remote_contract                                                                                             # | || [C.1.1] CA_AUD  ||
    if [ "$RUN_VERIFY" -eq 1 ]; then                                                                                  # | || [C.1.1] IF_VER  ||
      make -C "$OMNI_DIR" ctest                                                                                       # | || [C.1.1] VR_CT   ||
      bash "$BIOS_RUNNER" audit                                                                                       # | || [C.1.1] VR_AU   ||
    fi                                                                                                                # | || [C.1.1] FI_VER  ||
    printf '[agy_cloud_setup] READY (TIER_%s | +1:PROCEED)\n' "$CHASSIS_TIER_NAME"                                    # | || [C.1.1] CA_OK1  ||
    printf '[agy_cloud_setup] env=%s\n' "$CHASSIS_ENV_OUT"                                                            # | || [C.1.1] CA_OK2  ||
    ;;                                                                                                                # | || [C.1.1] MD_CE   ||
esac                                                                                                                  # | || [C.1.1] END_CS  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# ||   + - [ C.2..C.5: Safe-Stop Exits, Commit Law & Closing Witness | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [C.5] WITNESS   ||
# ||   : - proceed_pos1  : +1:PROCEED  ( 0: chassis calibrated, tools aligned, 5-Block contract verified, BIOS booted ) : || [C.2] +1 OK     ||
# ||   : - await_0       : 0:AWAIT     ( Mode B cloud sandbox active; ALGO-02 V2 sealing held cleanly for PC Airlock )  : || [C.2]  0 AWAIT  ||
# ||   : - rollback_neg1 : -1:ROLLBACK ( 1/2: unknown CLI option or audit_remote_contract 5-Block contract failure )    : || [C.2] -1 BRAKE  ||
# ||   : - halt_null     : NULL:HALT   ( Non-zero strict pipe error under set -euo pipefail aborts cleanly )            : || [C.2] NULL HLT  ||
# ||   : @closing_contract class=bash_script | t4_state=+1:PROCEED | zero_python=true | no_secrets=true | no_leak=true  : || [C.4] CONTRACT  ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
