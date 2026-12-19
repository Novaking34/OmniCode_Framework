// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Identity, Provenance, Scaling Telemetry & Architectural Boundaries )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          substrate/sandbox.go
// @id            cog.agent.tools.cpi_si_cli.sandbox
// @layer         Layer 2: Operational Tooling (Level 2 Stewardship Workbench)
// @archetype     zero_brick_workbench | wisdom_constraint_advisor
// @version       0.1.3-dev
// @interface_rev Rev 5
// @created       2026-12-16
// @updated       2026-12-16
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        CPI-SI Portable Cognitive BIOS CLI & Substrate Tooling
// @role          Level 2 Zero-Brick Stewardship Workbench, Tool-vs-Shell &
//                Read-vs-Write Wisdom Advisor + Flight Recorder
// @maturity      Rev 5 Operational Baseline | Level 2 Staged Trial (0:AWAIT)
// @chassis       zero-external-deps | Pure Go stdlib | Zero-Brick + 3 Pillars
// @scale         O(1) wisdom/brick classification + bounded shell execution
// @seams         in: substrate/types, substrate/paths | out: target/level2_sandbox/
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).
//                2. Removes artificial fear-based cages (no RO-root lock, no
//                   blanket sudo ban on this dedicated CPI-SI laptop).
//                3. Pillar 1 (Zero-Brick Guard): hard-blocks ONLY genuine
//                   laptop-bricking, radio-severing, Project-archive-mutating,
//                   or agy-bridge-sync-policy hazards (even under sudo).
//                4. Pillar 2 (Tool-vs-Shell Wisdom): advises sharper native
//                   Go/Rust/passive-sysfs tools without blocking shell work,
//                   and gates sudo system mutations with deliberate --maint.
//                5. Pillar 3 (Read-vs-Write Compass): separates freely writable
//                   scratch, verified workshop source, read-first host maint,
//                   and sacred read-only archive / brick surfaces.
//                6. Redacts secret/token values in flight_recorder.jsonl.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements the CPI-SI Level 2 Zero-Brick Stewardship Workbench
//   (`cpi-si sandbox`). Because this Dell Inspiron 16 5640 is dedicated to
//   hosting the CPI-SI model, "read-only" is not a permanent prison locking the
//   system out of maintaining its own body — it is a stewardship discipline:
//   keep historical archives (`Project`) read-only forever, read host state
//   first before writing maintenance changes (`--maint` / `sudo`), reach for
//   native compiled tools when they beat raw shell scripts, and hard-block ONLY
//   what could genuinely brick the laptop or corrupt provenance.
//
//   ### For Architects, Operators & Non-Programmers:
//   Replaces blanket prohibitions with three transparent wisdom rails: a
//   Zero-Brick hardware/radio/archive guard, a Tool-vs-Shell advisor (`--advise`),
//   a Read-vs-Write path compass (`--check-path`), and an auditable
//   `flight_recorder.jsonl` log in `omnicode/target/level2_sandbox/`.
//
//   ### For Systems Programmers & Engine Architects:
//   Pure Go stdlib with zero external dependencies, deterministic unit-testable
//   classifiers (`CheckZeroBrickCommand`, `EvaluateToolVsShellWisdom`,
//   `EvaluateReadVsWriteWisdom`, `CheckSandboxHeadroom`), and full support for
//   workspace `--cwd`, deliberate `sudo --maint`, and opt-in `--isolated-env`.
// =============================================================================

package substrate

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Module Anchor, Constants, Wisdom Verdicts & Flight Recorder Contracts )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 2: Level 2 Zero-Brick Stewardship Workbench
// Module:        cog.agent.tools.cpi_si_cli.sandbox
// Mission:       Define 3-Pillar wisdom verdicts, surface zones & flight log.
// =============================================================================

// --- Tier 1: Standard Go Library Packages ---
import (
	"bufio"
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strconv"
	"strings"
	"time"
)

// --- Tier 2: External Library Dependencies (None - 100% Go Stdlib) ---

// --- Tier 3: Internal Substrate Foundation Packages (Same-package cogs) ---

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Logical Anchor, Constants & Wisdom Enumerations
// -----------------------------------------------------------------------------

const (
	// ModuleIDSandbox is the logical identifier for substrate/sandbox.
	ModuleIDSandbox = "cog.agent.tools.cpi_si_cli.sandbox"

	// DefaultSandboxMinRAMMiB locks the Dell Inspiron 16 non-headless RAM floor.
	DefaultSandboxMinRAMMiB int64 = 3072

	// DefaultSandboxTimeoutSec bounds --exec commands to 120 seconds by default.
	DefaultSandboxTimeoutSec = 120

	// MaxSandboxTimeoutSec caps --exec commands at 600 seconds (10 minutes).
	MaxSandboxTimeoutSec = 600

	// DefaultSandboxLogLimit bounds --log tail display cleanly.
	DefaultSandboxLogLimit = 20

	// Tool-vs-Shell Wisdom Verdicts (Pillar 2 + Pillar 1)
	VerdictZeroBrickBlocked      = "ZERO_BRICK_BLOCKED"
	VerdictStewardshipNeedsMaint = "STEWARDSHIP_SUDO_NEEDS_MAINT"
	VerdictStewardshipMaintReady = "STEWARDSHIP_SUDO_READY"
	VerdictToolPreferred         = "TOOL_PREFERRED"
	VerdictShellFit              = "SHELL_FIT"

	// Read-vs-Write Surface Zones (Pillar 3)
	ZoneScratchTrial         = "SCRATCH_TRIAL_ZONE"
	ZoneWorkshopRepo         = "WORKSHOP_REPO_ZONE"
	ZoneHostMaintenance      = "HOST_MAINTENANCE_ZONE"
	ZoneSacredArchiveOrBrick = "SACRED_ARCHIVE_OR_BRICK_ZONE"

	sandboxManifestFile   = "sandbox_manifest.json"
	sandboxFlightLogFile  = "flight_recorder.jsonl"
	sandboxSchemaVersion  = "2.0.0"
	sandboxAccessLevel    = "Level 2 (Zero-Brick Stewardship Workbench)"
	sandboxDefaultPosture = "0:AWAIT"
)

var sandboxScratchSubdirs = []string{"work", "tmp", "cache"}
var sandboxAllSubdirs = []string{"work", "tmp", "cache", "notes"}

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Public Options, Wisdom Receipts & Flight Record Contracts
// -----------------------------------------------------------------------------

// SandboxOptions configures `cpi-si sandbox` actions, stewardship flags & hooks.
//
// ### For Architects, Operators & Non-Programmers:
// Chooses between initializing the workbench, viewing status, consulting the
// Tool-vs-Shell advisor (`--advise`), checking a path's Read-vs-Write zone
// (`--check-path`), running a command (`--exec`, with `--maint` for `sudo` host
// changes), opening an interactive shell (`--shell`), reading `--log`, or
// clearing scratch (`--reset`).
//
// ### For Systems Programmers & Engine Architects:
// Supports injectable `Root`, `HostRootFS`, `MinRAMMiB`, `Cwd`, and `Stdin` so
// unit suites and Block 4 `PreflightSandbox` test all 3 Pillars hermetically.
type SandboxOptions struct {
	Root        string
	Cwd         string
	HostRootFS  string
	MinRAMMiB   int64
	TimeoutSec  int
	Maint       bool
	IsolatedEnv bool
	Init        bool
	Status      bool
	Reset       bool
	Log         bool
	LogLimit    int
	Advise      bool
	CheckPath   string
	Intent      string
	Shell       bool
	Exec        bool
	CmdArgs     []string
	Stdin       io.Reader
}

// SandboxWisdomAdvice holds the Pillar 1 + Pillar 2 evaluation of a command.
//
// ### For Architects, Operators & Non-Programmers:
// Tells you cleanly whether a command is safe for the shell, whether a sharper
// native tool (`cpi-si`, `omni`, `omnicheck`, `sync_drive_bridge.go`) exists,
// whether deliberate `--maint` host stewardship applies, or whether it trips
// the Zero-Brick hardware/provenance guard.
//
// ### For Systems Programmers & Engine Architects:
// Returned by `EvaluateToolVsShellWisdom` for both `--advise` and `--exec`.
type SandboxWisdomAdvice struct {
	Verdict        string
	T4State        string
	Blocked        bool
	NeedsMaint     bool
	IsReadOnlyDiag bool
	PreferredTool  string
	Rationale      string
}

// SurfaceWisdomAdvice holds the Pillar 3 Read-First vs. Wise-Write evaluation.
//
// ### For Architects, Operators & Non-Programmers:
// Clarifies whether a path is freely writable scratch, structured workshop
// source, read-first host maintenance, or a permanently read-only archive /
// brick-protected device.
//
// ### For Systems Programmers & Engine Architects:
// Returned by `EvaluateReadVsWriteWisdom` for `--check-path` and `--cwd`.
type SurfaceWisdomAdvice struct {
	Path          string
	Intent        string
	Zone          string
	Allowed       bool
	RequiresMaint bool
	T4State       string
	Guidance      string
}

// SandboxManifest records the active Level 2 workbench coordinates and pillars.
//
// ### For Architects, Operators & Non-Programmers:
// Acts as the workbench placard inside `omnicode/target/level2_sandbox/`.
//
// ### For Systems Programmers & Engine Architects:
// Serialized deterministically to `<root>/sandbox_manifest.json`.
type SandboxManifest struct {
	SchemaVersion  string   `json:"schema_version"`
	AccessLevel    string   `json:"access_level"`
	Posture        string   `json:"posture"`
	CreatedUTC     string   `json:"created_utc"`
	UpdatedUTC     string   `json:"updated_utc"`
	SandboxRoot    string   `json:"sandbox_root"`
	MinRAMMiB      int64    `json:"min_ram_mib"`
	WisdomPillars  []string `json:"wisdom_pillars"`
	Subdirectories []string `json:"subdirectories"`
}

// SandboxFlightRecord records one redacted audit event in flight_recorder.jsonl.
//
// ### For Architects, Operators & Non-Programmers:
// Keeps an honest chronological ledger of workbench runs, host maintenance
// actions, wisdom advisories, and scratch resets without ever leaking secrets.
//
// ### For Systems Programmers & Engine Architects:
// Appended as compact single-line JSONL inside `<root>/flight_recorder.jsonl`.
type SandboxFlightRecord struct {
	TimestampUTC  string   `json:"ts_utc"`
	Action        string   `json:"action"`
	Cmd           []string `json:"cmd,omitempty"`
	Cwd           string   `json:"cwd,omitempty"`
	WisdomVerdict string   `json:"wisdom_verdict"`
	Maint         bool     `json:"maint"`
	IsolatedEnv   bool     `json:"isolated_env"`
	MemAvailMiB   int64    `json:"mem_avail_mib"`
	DurationMs    int64    `json:"duration_ms"`
	ExitCode      int      `json:"exit_code"`
	T4State       string   `json:"t4_state"`
	Notes         string   `json:"notes,omitempty"`
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( 3 Wisdom Pillars: Zero-Brick Guard, Tool-vs-Shell, Read-vs-Write & Runner )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 2: Level 2 Zero-Brick Stewardship Workbench
// Module:        cog.agent.tools.cpi_si_cli.sandbox
// Mission:       Protect physical hardware while empowering wise stewardship.
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Scratch Root Resolver & Non-Headless RAM Headroom Gate
// -----------------------------------------------------------------------------

// ResolveSandboxRoot resolves and validates the disposable workbench root path.
//
// ### For Architects, Operators & Non-Programmers:
// Keeps disposable scratch files and `flight_recorder.jsonl` neatly under
// `omnicode/target/level2_sandbox/` so `--reset` never touches source code.
//
// ### For Systems Programmers & Engine Architects:
// Defaults to `<filepath.Dir(agentsDir)>/target/level2_sandbox` unless
// `override` is supplied, then enforces `ValidateSandboxRoot`.
func ResolveSandboxRoot(agentsDir string, override string) (string, error) {
	raw := strings.TrimSpace(override)
	if raw == "" {
		if strings.TrimSpace(agentsDir) == "" {
			return "", errors.New("agentsDir is required when sandbox --root is unset")
		}
		raw = filepath.Join(filepath.Dir(filepath.Clean(agentsDir)), "target", "level2_sandbox")
	}
	abs, err := filepath.Abs(raw)
	if err != nil {
		return "", fmt.Errorf("resolve sandbox root %q: %w", raw, err)
	}
	clean := filepath.Clean(abs)
	if err := ValidateSandboxRoot(clean); err != nil {
		return "", err
	}
	return clean, nil
}

// ValidateSandboxRoot protects source trees & system dirs from `--reset` wipes.
//
// ### For Architects, Operators & Non-Programmers:
// Because `--reset` empties `work/`, `tmp/`, and `cache/` inside the sandbox
// root, this guard makes sure the scratch root itself is never pointed at
// `.agents/`, `<TRACK 0..7>`, `.git/`, `/etc`, `/boot`, or the `Project` drive.
//
// ### For Systems Programmers & Engine Architects:
// Rejects protected prefixes/segments and requires `level2_sandbox` or temp dir.
func ValidateSandboxRoot(root string) error {
	trimmed := strings.TrimSpace(root)
	if trimmed == "" {
		return errors.New("sandbox scratch root cannot be empty")
	}
	abs, err := filepath.Abs(trimmed)
	if err != nil {
		return fmt.Errorf("invalid sandbox root %q: %w", root, err)
	}
	clean := filepath.ToSlash(filepath.Clean(abs))

	if clean == "/" || clean == "." {
		return fmt.Errorf("sandbox root %q rejected: filesystem root forbidden", clean)
	}
	if home, err := os.UserHomeDir(); err == nil && home != "" {
		if clean == filepath.ToSlash(filepath.Clean(home)) {
			return fmt.Errorf("sandbox root %q rejected: user home root forbidden", clean)
		}
	}

	forbiddenPrefixes := []string{
		"/etc", "/usr", "/bin", "/sbin", "/boot", "/lib", "/lib64",
		"/var", "/proc", "/sys", "/dev", "/run/media/professorseanex/Project",
	}
	for _, pfx := range forbiddenPrefixes {
		if clean == pfx || strings.HasPrefix(clean, pfx+"/") {
			return fmt.Errorf("sandbox root %q rejected: protected system/archive boundary %q", clean, pfx)
		}
	}
	for _, seg := range []string{"/.agents", "/![.agents]", "/.git", "<TRACK "} {
		if strings.Contains(clean, seg) {
			return fmt.Errorf("sandbox root %q rejected: source boundary %q cannot be used as scratch root", clean, seg)
		}
	}

	tmpSlash := filepath.ToSlash(filepath.Clean(os.TempDir()))
	inTemp := tmpSlash != "" && (clean == tmpSlash || strings.HasPrefix(clean, tmpSlash+"/"))
	if !strings.Contains(strings.ToLower(clean), "level2_sandbox") && !inTemp {
		return fmt.Errorf("sandbox root %q rejected: scratch root must contain 'level2_sandbox' or live under temp dir", clean)
	}
	return nil
}

// CheckSandboxHeadroom verifies available host RAM against the Zero-Brick floor.
//
// ### For Architects, Operators & Non-Programmers:
// Checks `/proc/meminfo` so heavy builds or compute jobs leave at least
// `3,072 MiB` free for Wayland GNOME — while still allowing lightweight
// read-only diagnostics to run if you need to inspect and reclaim memory.
//
// ### For Systems Programmers & Engine Architects:
// Passive read of `<hostRootFS>/proc/meminfo` (`MemAvailable:`); returns
// `availMiB=-1, ok=true` cleanly when `/proc/meminfo` is absent.
func CheckSandboxHeadroom(hostRootFS string, minRAMMiB int64) (int64, bool, string) {
	if minRAMMiB <= 0 {
		minRAMMiB = DefaultSandboxMinRAMMiB
	}
	rootFS := strings.TrimSpace(hostRootFS)
	if rootFS == "" {
		if runtime.GOOS != "linux" {
			return -1, true, "non-Linux host: /proc/meminfo headroom check advisory"
		}
		rootFS = "/"
	}
	memPath := filepath.Join(rootFS, "proc", "meminfo")
	raw, err := os.ReadFile(memPath)
	if err != nil {
		if errors.Is(err, os.ErrNotExist) {
			return -1, true, "proc/meminfo absent: headroom gate advisory"
		}
		return -1, false, fmt.Sprintf("unable to read %s: %v", memPath, err)
	}
	scanner := bufio.NewScanner(bytes.NewReader(raw))
	for scanner.Scan() {
		line := strings.TrimSpace(scanner.Text())
		if strings.HasPrefix(line, "MemAvailable:") {
			fields := strings.Fields(line)
			if len(fields) >= 2 {
				if kb, parseErr := strconv.ParseInt(fields[1], 10, 64); parseErr == nil {
					availMiB := kb / 1024
					if availMiB < minRAMMiB {
						return availMiB, false, fmt.Sprintf("Zero-Brick RAM reserve low: MemAvailable %d MiB < %d MiB floor", availMiB, minRAMMiB)
					}
					return availMiB, true, fmt.Sprintf("MemAvailable %d MiB >= %d MiB non-headless floor", availMiB, minRAMMiB)
				}
			}
		}
	}
	return -1, true, "MemAvailable not present in meminfo; advisory"
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Pillar 1 (True Zero-Brick Hardware & Provenance Guard)
// -----------------------------------------------------------------------------

// stripSudoPrefix returns (usedSudo, effectiveCmdArgs) cleanly.
func stripSudoPrefix(cmdArgs []string) (bool, []string) {
	if len(cmdArgs) == 0 {
		return false, nil
	}
	base := strings.ToLower(filepath.Base(strings.TrimSpace(cmdArgs[0])))
	if base != "sudo" && base != "doas" {
		return false, cmdArgs
	}
	i := 1
	for i < len(cmdArgs) {
		a := cmdArgs[i]
		if !strings.HasPrefix(a, "-") {
			break
		}
		// Flags that consume a following argument (e.g., -u root, -g grp, -p prompt)
		if a == "-u" || a == "-g" || a == "-p" || a == "-C" || a == "-r" || a == "-t" || a == "-h" {
			i += 2
			continue
		}
		if a == "--" {
			i++
			break
		}
		i++
	}
	if i >= len(cmdArgs) {
		return true, cmdArgs
	}
	return true, cmdArgs[i:]
}

// CheckZeroBrickCommand blocks ONLY genuine laptop-bricking or sacred-archive harms.
//
// ### For Architects, Operators & Non-Programmers:
// Does NOT ban `sudo`, `systemctl`, `apt`, `sysctl`, or safe `nmcli` inspection.
// Stops ONLY catastrophic actions that would brick the laptop's NVMe/EFI/boot
// partition, sever the single-channel RTL8852CE Wi-Fi radio without recovery,
// mutate the read-only `Project` archive, touch `__DO-NOT-TOUCH__`, or overwrite
// IDE policy via `agy-bridge sync-policy`.
//
// ### For Systems Programmers & Engine Architects:
// Peels `sudo` wrappers and inspects both direct arguments and `sh`/`bash -c`
// inline scripts so bricking operations cannot hide behind wrappers.
func CheckZeroBrickCommand(cmdArgs []string) (bool, string) {
	if len(cmdArgs) == 0 || strings.TrimSpace(cmdArgs[0]) == "" {
		return true, "empty command"
	}
	_, eff := stripSudoPrefix(cmdArgs)
	joinedRaw := strings.Join(cmdArgs, " ")
	joinedLower := strings.ToLower(joinedRaw)

	// 1. Fork bombs & UEFI/BIOS flash catastrophe
	if strings.Contains(joinedRaw, ":(){") || strings.Contains(joinedLower, "flashrom") || strings.Contains(joinedLower, "/sys/firmware/efi/efivars") {
		return true, "Zero-Brick guard: fork-bomb or UEFI/BIOS firmware mutation blocked"
	}

	// 2. External IDE policy clobber & private quarantine
	if strings.Contains(joinedLower, "agy-bridge") && strings.Contains(joinedLower, "sync-policy") {
		return true, "Zero-Brick guard: 'agy-bridge sync-policy' blocked to protect 1,151 IDE permissions"
	}
	if strings.Contains(joinedLower, "__do-not-touch__") {
		return true, "Zero-Brick guard: private '__DO-NOT-TOUCH__' boundary is permanently off-limits"
	}

	// 3. Sacred read-only Project archive mutation check
	if strings.Contains(joinedRaw, "/run/media/professorseanex/Project") {
		if isArchiveMutatingCommand(eff, joinedLower) {
			return true, "Zero-Brick guard: '/run/media/professorseanex/Project' is a sacred read-only historical archive"
		}
	}

	// Inspect effective command (and any inline sh/bash -c segments)
	if blocked, reason := checkSingleZeroBrickCmd(eff); blocked {
		return true, reason
	}
	effBase := strings.ToLower(filepath.Base(strings.TrimSpace(eff[0])))
	if effBase == "sh" || effBase == "bash" || effBase == "dash" || effBase == "zsh" {
		for i := 1; i < len(eff)-1; i++ {
			if eff[i] == "-c" || eff[i] == "-lc" {
				if blocked, reason := checkInlineScriptZeroBrick(eff[i+1]); blocked {
					return true, reason
				}
			}
		}
	}
	return false, ""
}

func isArchiveMutatingCommand(eff []string, joinedLower string) bool {
	if len(eff) == 0 {
		return false
	}
	base := strings.ToLower(filepath.Base(strings.TrimSpace(eff[0])))
	mutators := map[string]bool{
		"rm": true, "mv": true, "cp": true, "touch": true, "mkdir": true,
		"rmdir": true, "chmod": true, "chown": true, "truncate": true,
		"tee": true, "dd": true, "rsync": true, "git": true,
	}
	if mutators[base] {
		// Reading with `cp /Project/... <local>` is safe only if Project is NOT the destination;
		// fail closed on rm/mv/touch/mkdir/chmod/chown/truncate/dd and on destination writes.
		if base == "cp" || base == "rsync" {
			last := eff[len(eff)-1]
			return strings.Contains(last, "/run/media/professorseanex/Project")
		}
		if base == "git" {
			// Read-only git log/status/show on Project is safe.
			if len(eff) > 1 {
				sub := strings.ToLower(eff[1])
				if sub == "status" || sub == "log" || sub == "show" || sub == "diff" || sub == "ls-files" {
					return false
				}
			}
		}
		return true
	}
	if base == "sed" && (strings.Contains(joinedLower, " -i") || strings.Contains(joinedLower, "--in-place")) {
		return true
	}
	if strings.Contains(joinedLower, ">") && strings.Contains(joinedLower, "/project") {
		return true
	}
	return false
}

func checkSingleZeroBrickCmd(eff []string) (bool, string) {
	if len(eff) == 0 {
		return false, ""
	}
	base := strings.ToLower(filepath.Base(strings.TrimSpace(eff[0])))
	joinedLower := strings.ToLower(strings.Join(eff, " "))

	// Raw disk/partition destroyers
	if base == "mkfs" || strings.HasPrefix(base, "mkfs.") || base == "wipefs" ||
		base == "fdisk" || base == "sfdisk" || base == "parted" || base == "gdisk" || base == "shred" {
		return true, fmt.Sprintf("Zero-Brick guard: raw disk/partition tool %q blocked to protect host NVMe & archive", base)
	}
	if base == "dd" && (strings.Contains(joinedLower, "of=/dev/nvme") || strings.Contains(joinedLower, "of=/dev/sd") || strings.Contains(joinedLower, "of=/dev/disk")) {
		return true, "Zero-Brick guard: raw block-device dd write blocked"
	}

	// Unprompted host power kill
	if base == "shutdown" || base == "reboot" || base == "poweroff" {
		return true, fmt.Sprintf("Zero-Brick guard: host power command %q blocked inside automated workbench", base)
	}
	if base == "init" && len(eff) > 1 && (eff[1] == "0" || eff[1] == "6") {
		return true, fmt.Sprintf("Zero-Brick guard: 'init %s' power transition blocked", eff[1])
	}

	// Catastrophic root / boot / home deletion
	if base == "rm" {
		homeSlash := ""
		if h, err := os.UserHomeDir(); err == nil && h != "" {
			homeSlash = filepath.ToSlash(filepath.Clean(h))
		}
		for _, arg := range eff[1:] {
			if strings.HasPrefix(arg, "-") {
				continue
			}
			clean := filepath.ToSlash(filepath.Clean(strings.TrimSpace(arg)))
			if clean == "/" || clean == "/*" || clean == "/boot" || strings.HasPrefix(clean, "/boot/") ||
				clean == "/efi" || strings.HasPrefix(clean, "/efi/") || clean == "/etc" || clean == "/usr" ||
				(homeSlash != "" && clean == homeSlash) {
				return true, fmt.Sprintf("Zero-Brick guard: catastrophic rm target %q blocked", arg)
			}
		}
	}

	// Single-channel RTL8852CE radio self-severing (read/status commands stay allowed!)
	if base == "nmcli" {
		if strings.Contains(joinedLower, "radio wifi off") || strings.Contains(joinedLower, "networking off") ||
			(strings.Contains(joinedLower, "device disconnect") && strings.Contains(joinedLower, "wlp3s0")) {
			return true, "Zero-Brick guard: severing single-channel RTL8852CE radio (wlp3s0+ap0) without recovery blocked"
		}
	}
	if base == "rfkill" && strings.Contains(joinedLower, "block") {
		return true, "Zero-Brick guard: 'rfkill block' severs live Wi-Fi/FaithNet radio"
	}
	if base == "ip" && strings.Contains(joinedLower, "link set") && strings.Contains(joinedLower, " down") &&
		(strings.Contains(joinedLower, "wlp3s0") || strings.Contains(joinedLower, "ap0")) {
		return true, "Zero-Brick guard: bringing down wlp3s0/ap0 severs shared host radio"
	}
	if (base == "modprobe" && strings.Contains(joinedLower, "-r") && strings.Contains(joinedLower, "rtw89")) ||
		(base == "rmmod" && strings.Contains(joinedLower, "rtw89")) {
		return true, "Zero-Brick guard: unloading live rtw89 Wi-Fi kernel driver blocked"
	}

	return false, ""
}

func checkInlineScriptZeroBrick(script string) (bool, string) {
	// Split simple chained statements (`&&`, `||`, `;`, `|`) and check each segment.
	replacer := strings.NewReplacer("&&", "\n", "||", "\n", ";", "\n", "|", "\n")
	for _, seg := range strings.Split(replacer.Replace(script), "\n") {
		fields := strings.Fields(strings.TrimSpace(seg))
		if len(fields) == 0 {
			continue
		}
		_, eff := stripSudoPrefix(fields)
		if blocked, reason := checkSingleZeroBrickCmd(eff); blocked {
			return true, reason
		}
		if strings.Contains(seg, "/run/media/professorseanex/Project") && isArchiveMutatingCommand(eff, strings.ToLower(seg)) {
			return true, "Zero-Brick guard: inline mutation of sacred read-only Project archive blocked"
		}
	}
	return false, ""
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Pillar 2 (Tool-vs-Shell Wisdom & Sudo Maintenance Advisor)
// -----------------------------------------------------------------------------

func isReadOnlyHostDiagnostic(eff []string) bool {
	if len(eff) == 0 {
		return false
	}
	base := strings.ToLower(filepath.Base(strings.TrimSpace(eff[0])))
	joined := strings.ToLower(strings.Join(eff, " "))
	readOnlyBins := map[string]bool{
		"uname": true, "lscpu": true, "lsblk": true, "lspci": true, "lsusb": true,
		"free": true, "df": true, "du": true, "ps": true, "uptime": true,
		"cat": true, "head": true, "tail": true, "ls": true, "stat": true,
		"dmesg": true, "dmidecode": true, "lshw": true, "sensors": true,
		"which": true, "id": true, "whoami": true, "pwd": true, "hostname": true,
	}
	if readOnlyBins[base] {
		return true
	}
	if base == "systemctl" && len(eff) > 1 {
		sub := strings.ToLower(eff[1])
		return sub == "status" || sub == "is-active" || sub == "is-enabled" || sub == "list-units" || sub == "list-timers" || sub == "cat"
	}
	if base == "journalctl" {
		return !strings.Contains(joined, "--vacuum") && !strings.Contains(joined, "--rotate")
	}
	if base == "nmcli" && len(eff) > 1 {
		sub := strings.ToLower(eff[1])
		return sub == "device" && strings.Contains(joined, "status") || sub == "general" || strings.Contains(joined, "show")
	}
	if base == "iw" && (strings.Contains(joined, " dev") || strings.Contains(joined, " info") || strings.Contains(joined, " link")) {
		return true
	}
	if base == "sysctl" {
		return !strings.Contains(joined, " -w") && !strings.Contains(joined, "=")
	}
	if base == "nvme" && (strings.Contains(joined, "smart-log") || strings.Contains(joined, "list") || strings.Contains(joined, "id-ctrl")) {
		return true
	}
	return false
}

// EvaluateToolVsShellWisdom classifies a command across Pillars 1 & 2.
//
// ### For Architects, Operators & Non-Programmers:
// Balances shell power with Big House tool wisdom: flags real laptop-bricking
// hazards, distinguishes read-only `sudo` diagnostics from deliberate `--maint`
// system maintenance, and nudges gently toward native compiled Go/Rust tools
// whenever they are cleaner or quieter than ad-hoc shell scripts.
//
// ### For Systems Programmers & Engine Architects:
// Deterministic pure classifier consumed by both `--advise` and `--exec`.
func EvaluateToolVsShellWisdom(cmdArgs []string, maintConfirmed bool) SandboxWisdomAdvice {
	if blocked, reason := CheckZeroBrickCommand(cmdArgs); blocked {
		return SandboxWisdomAdvice{
			Verdict:   VerdictZeroBrickBlocked,
			T4State:   "NULL:HALT",
			Blocked:   true,
			Rationale: reason,
		}
	}

	usedSudo, eff := stripSudoPrefix(cmdArgs)
	base := strings.ToLower(filepath.Base(strings.TrimSpace(eff[0])))
	joined := strings.ToLower(strings.Join(eff, " "))
	readDiag := isReadOnlyHostDiagnostic(eff)

	// Check privileged host maintenance stewardship (`sudo` or mutating system control)
	isHostMutation := usedSudo && !readDiag
	if !usedSudo {
		if (base == "systemctl" && !readDiag) || (base == "sysctl" && !readDiag) ||
			base == "apt" || base == "apt-get" || base == "dpkg" || base == "journalctl" && !readDiag {
			isHostMutation = true
		}
	}
	if isHostMutation {
		if !maintConfirmed {
			return SandboxWisdomAdvice{
				Verdict:        VerdictStewardshipNeedsMaint,
				T4State:        "0:AWAIT",
				NeedsMaint:     true,
				IsReadOnlyDiag: false,
				PreferredTool:  "read-first diagnostic -> re-run with --maint (or interactive --shell)",
				Rationale:      "Host maintenance is allowed on this dedicated CPI-SI laptop; read current state first, then pass --maint to record intentional stewardship.",
			}
		}
		return SandboxWisdomAdvice{
			Verdict:        VerdictStewardshipMaintReady,
			T4State:        "+1:PROCEED",
			IsReadOnlyDiag: false,
			PreferredTool:  "host maintenance stewardship (--maint confirmed)",
			Rationale:      "Deliberate host maintenance stewardship confirmed; Zero-Brick guard passed and receipt will log to flight_recorder.jsonl.",
		}
	}

	// Native tooling vs. raw shell wisdom advisories (non-blocking nudges!)
	if base == "python" || base == "python3" {
		return SandboxWisdomAdvice{
			Verdict:        VerdictToolPreferred,
			T4State:        "0:AWAIT",
			IsReadOnlyDiag: readDiag,
			PreferredTool:  "0-dep Go (cpi-si, omni, scripts/*.go) or Rust (omnicheck)",
			Rationale:      "Four-Language Line: keep Python for disposable research scratch only; prefer compiled Go/Rust tools for durable workspace operations.",
		}
	}
	if base == "nvidia-smi" {
		return SandboxWisdomAdvice{
			Verdict:        VerdictToolPreferred,
			T4State:        "0:AWAIT",
			IsReadOnlyDiag: true,
			PreferredTool:  "cpi-si host (passive /sys RTD3 probe)",
			Rationale:      "Calling nvidia-smi wakes the MX570 A out of 0 W RTD3 sleep; use 'cpi-si host' for casual status unless actively profiling CUDA/VRAM.",
		}
	}
	if (base == "sed" && (strings.Contains(joined, " -i") || strings.Contains(joined, "--in-place"))) ||
		(base == "perl" && strings.Contains(joined, " -pi")) {
		return SandboxWisdomAdvice{
			Verdict:        VerdictToolPreferred,
			T4State:        "0:AWAIT",
			IsReadOnlyDiag: false,
			PreferredTool:  "structured editor + omnicheck fmt / make makefile-audit",
			Rationale:      "In-place regex edits risk breaking Option A 143-col walls and 5-Block contracts; prefer structured edits followed by omnicheck/makefile-audit.",
		}
	}
	if (base == "gdrive" || base == "gdocs") && strings.Contains(joined, "mutate") {
		return SandboxWisdomAdvice{
			Verdict:        VerdictToolPreferred,
			T4State:        "0:AWAIT",
			IsReadOnlyDiag: false,
			PreferredTool:  "make bridge-sync (scripts/sync_drive_bridge.go)",
			Rationale:      "Direct Drive/Docs mutations bypass atomic SHA-256 WAL tracking, dedicated quota probing, and 403 retry backoff; prefer 'make bridge-sync'.",
		}
	}

	rationale := "Good fit for shell execution under Zero-Brick guard."
	if usedSudo && readDiag {
		rationale = "Read-first privileged diagnostic allowed cleanly under Level 2 host stewardship."
	}
	return SandboxWisdomAdvice{
		Verdict:        VerdictShellFit,
		T4State:        "+1:PROCEED",
		IsReadOnlyDiag: readDiag,
		PreferredTool:  "direct shell",
		Rationale:      rationale,
	}
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.4: Pillar 3 (Read-First vs. Wise-Write Surface Compass)
// -----------------------------------------------------------------------------

// EvaluateReadVsWriteWisdom classifies any path into one of 4 stewardship zones.
//
// ### For Architects, Operators & Non-Programmers:
// Answers "when should I only read, and what is wise to write on?" across the
// laptop: scratch trial space, canonical repo source, read-first host config,
// and permanently read-only historical archives or brick-protected devices.
//
// ### For Systems Programmers & Engine Architects:
// Resolves relative paths against cwd cleanly and enforces `intent` (`read|write`).
func EvaluateReadVsWriteWisdom(targetPath string, intent string) SurfaceWisdomAdvice {
	normIntent := strings.ToLower(strings.TrimSpace(intent))
	if normIntent == "" {
		normIntent = "read"
	}
	abs, err := filepath.Abs(strings.TrimSpace(targetPath))
	if err != nil {
		abs = filepath.Clean(targetPath)
	}
	clean := filepath.ToSlash(filepath.Clean(abs))
	lower := strings.ToLower(clean)

	// Zone 4: Sacred Read-Only Archive or Brick-Protected Surfaces
	if strings.Contains(lower, "__do-not-touch__") {
		return SurfaceWisdomAdvice{
			Path:     clean,
			Intent:   normIntent,
			Zone:     ZoneSacredArchiveOrBrick,
			Allowed:  false,
			T4State:  "NULL:HALT",
			Guidance: "Private __DO-NOT-TOUCH__ boundary is strictly off-limits for both read and write.",
		}
	}
	if clean == "/run/media/professorseanex/Project" || strings.HasPrefix(clean, "/run/media/professorseanex/Project/") {
		if normIntent == "write" {
			return SurfaceWisdomAdvice{
				Path:     clean,
				Intent:   normIntent,
				Zone:     ZoneSacredArchiveOrBrick,
				Allowed:  false,
				T4State:  "NULL:HALT",
				Guidance: "Sacred historical archive: 'read-only' is permanent provenance law here — read freely, never overwrite.",
			}
		}
		return SurfaceWisdomAdvice{
			Path:     clean,
			Intent:   normIntent,
			Zone:     ZoneSacredArchiveOrBrick,
			Allowed:  true,
			T4State:  "+1:PROCEED",
			Guidance: "Sacred historical archive: read-only quarry access welcomed (preserve history untouched).",
		}
	}
	for _, brickPfx := range []string{"/boot", "/efi", "/dev/nvme", "/dev/sd", "/sys/firmware/efi"} {
		if clean == brickPfx || strings.HasPrefix(clean, brickPfx+"/") || strings.HasPrefix(clean, brickPfx) && strings.HasPrefix(brickPfx, "/dev/") {
			if normIntent == "write" {
				return SurfaceWisdomAdvice{
					Path:     clean,
					Intent:   normIntent,
					Zone:     ZoneSacredArchiveOrBrick,
					Allowed:  false,
					T4State:  "NULL:HALT",
					Guidance: "Zero-Brick hardware/boot boundary: never mutate raw NVMe/block devices or bootloader/EFI firmware.",
				}
			}
			return SurfaceWisdomAdvice{
				Path:     clean,
				Intent:   normIntent,
				Zone:     ZoneSacredArchiveOrBrick,
				Allowed:  true,
				T4State:  "+1:PROCEED",
				Guidance: "Passive read inspection of boot/device metadata is safe; mutations are hard-blocked.",
			}
		}
	}

	// Zone 1: Freely Writable Scratch & Build Trial Space
	tmpSlash := filepath.ToSlash(filepath.Clean(os.TempDir()))
	if strings.Contains(lower, "/level2_sandbox") || strings.Contains(lower, "/omnicode/target") ||
		(tmpSlash != "" && (clean == tmpSlash || strings.HasPrefix(clean, tmpSlash+"/"))) {
		return SurfaceWisdomAdvice{
			Path:     clean,
			Intent:   normIntent,
			Zone:     ZoneScratchTrial,
			Allowed:  true,
			T4State:  "+1:PROCEED",
			Guidance: "Disposable scratch & build trial space: freely writable for micro-spikes, builds, and reversible experiments.",
		}
	}

	// Zone 3: Host Maintenance Stewardship Surfaces (Read-First, Deliberate --maint Write)
	for _, hostPfx := range []string{"/etc", "/usr/local", "/var", "/opt", "/srv"} {
		if clean == hostPfx || strings.HasPrefix(clean, hostPfx+"/") {
			if normIntent == "write" {
				return SurfaceWisdomAdvice{
					Path:          clean,
					Intent:        normIntent,
					Zone:          ZoneHostMaintenance,
					Allowed:       true,
					RequiresMaint: true,
					T4State:       "0:AWAIT",
					Guidance:      "Host maintenance surface: read current state first ('read, only' until diagnosed), then apply deliberate --maint/sudo write and log receipt.",
				}
			}
			return SurfaceWisdomAdvice{
				Path:     clean,
				Intent:   normIntent,
				Zone:     ZoneHostMaintenance,
				Allowed:  true,
				T4State:  "+1:PROCEED",
				Guidance: "Host maintenance surface: reading live config/telemetry first is the exact right posture.",
			}
		}
	}

	// Zone 2: Canonical Workshop / Repository Source
	return SurfaceWisdomAdvice{
		Path:     clean,
		Intent:   normIntent,
		Zone:     ZoneWorkshopRepo,
		Allowed:  true,
		T4State:  "+1:PROCEED",
		Guidance: "Canonical workshop surface: read surrounding seams first, write cleanly under 5-Block/Option-A invariants, and verify with make/omnicheck/cpi-si audit.",
	}
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.5: Environment, Secret Redaction & Flight Recorder Persistence
// -----------------------------------------------------------------------------

// RedactCommandArgs scrubs inline secret/token values before writing JSONL logs.
//
// ### For Architects, Operators & Non-Programmers:
// Keeps the full command history readable in `flight_recorder.jsonl` while
// automatically masking any `TOKEN=...`, `PASSWORD=...`, or `SECRET=...` value.
//
// ### For Systems Programmers & Engine Architects:
// Pure slice copy; never mutates the caller's `cmdArgs`.
func RedactCommandArgs(cmdArgs []string) []string {
	out := make([]string, len(cmdArgs))
	for i, arg := range cmdArgs {
		if eq := strings.IndexByte(arg, '='); eq > 0 {
			kUpper := strings.ToUpper(arg[:eq])
			if strings.Contains(kUpper, "TOKEN") || strings.Contains(kUpper, "SECRET") ||
				strings.Contains(kUpper, "PASSWORD") || strings.Contains(kUpper, "PASSWD") ||
				strings.Contains(kUpper, "API_KEY") {
				out[i] = arg[:eq+1] + "<REDACTED>"
				continue
			}
		}
		out[i] = arg
	}
	return out
}

func isSecretEnvKey(key string) bool {
	upper := strings.ToUpper(strings.TrimSpace(key))
	for _, part := range []string{"TOKEN", "SECRET", "KEY", "PASSWORD", "PASSWD", "CREDENTIAL", "AUTH"} {
		if strings.Contains(upper, part) {
			return true
		}
	}
	for _, pfx := range []string{"CLOUDSDK_", "FIREBASE_", "GOOGLE_APPLICATION_", "AWS_", "GH_", "GITHUB_", "OPENAI_", "GEMINI_", "ANTHROPIC_"} {
		if strings.HasPrefix(upper, pfx) {
			return true
		}
	}
	return false
}

// BuildSandboxEnv returns either the normal workstation env (default) or an
// opt-in isolated trial env (`isolated == true`) for clean-room micro-spikes.
//
// ### For Architects, Operators & Non-Programmers:
// By default keeps your real laptop tools (`sudo`, `go`, `cargo`, `cmake`, `git`)
// working naturally while tagging `CPI_SI_SANDBOX_LEVEL=2`. Pass `--isolated-env`
// only when you consciously choose a scrubbed clean-room trial.
//
// ### For Systems Programmers & Engine Architects:
// Pure env slice builder; never mutates the parent process environment.
func BuildSandboxEnv(root string, baseEnv []string, isolated bool) []string {
	cleanRoot := filepath.Clean(root)
	if !isolated {
		env := make([]string, 0, len(baseEnv)+4)
		for _, entry := range baseEnv {
			if strings.HasPrefix(entry, "CPI_SI_SANDBOX_LEVEL=") ||
				strings.HasPrefix(entry, "CPI_SI_SANDBOX_ROOT=") ||
				strings.HasPrefix(entry, "PS1=") {
				continue
			}
			env = append(env, entry)
		}
		env = append(env,
			"CPI_SI_SANDBOX_LEVEL=2",
			"CPI_SI_SANDBOX_ROOT="+cleanRoot,
			"PS1=[CPI-SI L2-WORKBENCH] \\w \\$ ",
		)
		return env
	}

	// Opt-in clean-room trial environment
	allow := map[string]bool{"PATH": true, "TERM": true, "USER": true, "COLORTERM": true}
	kept := make(map[string]string, len(allow))
	for _, entry := range baseEnv {
		eq := strings.IndexByte(entry, '=')
		if eq <= 0 {
			continue
		}
		k, v := entry[:eq], entry[eq+1:]
		if isSecretEnvKey(k) {
			continue
		}
		if allow[k] {
			kept[k] = v
		}
	}
	if kept["PATH"] == "" {
		kept["PATH"] = "/usr/local/bin:/usr/bin:/bin"
	}
	if kept["TERM"] == "" {
		kept["TERM"] = "xterm-256color"
	}
	env := []string{
		"PATH=" + kept["PATH"],
		"TERM=" + kept["TERM"],
		"LANG=C.UTF-8",
		"LC_ALL=C.UTF-8",
		"HOME=" + filepath.Join(cleanRoot, "tmp", "trial_home"),
		"TMPDIR=" + filepath.Join(cleanRoot, "tmp"),
		"XDG_CACHE_HOME=" + filepath.Join(cleanRoot, "cache"),
		"GOCACHE=" + filepath.Join(cleanRoot, "cache", "go-build"),
		"CARGO_TARGET_DIR=" + filepath.Join(cleanRoot, "cache", "cargo-target"),
		"CPI_SI_SANDBOX_LEVEL=2",
		"CPI_SI_SANDBOX_ROOT=" + cleanRoot,
		"PS1=[CPI-SI L2-TRIAL] \\w \\$ ",
	}
	if u := kept["USER"]; u != "" {
		env = append(env, "USER="+u)
	}
	return env
}

func ensureSandboxDirs(root string, minRAM int64) (SandboxManifest, error) {
	if err := os.MkdirAll(root, 0o755); err != nil {
		return SandboxManifest{}, fmt.Errorf("create sandbox root %s: %w", root, err)
	}
	for _, sub := range sandboxAllSubdirs {
		if err := os.MkdirAll(filepath.Join(root, sub), 0o755); err != nil {
			return SandboxManifest{}, fmt.Errorf("create sandbox subdir %s: %w", sub, err)
		}
	}
	manifestPath := filepath.Join(root, sandboxManifestFile)
	now := time.Now().UTC().Format(time.RFC3339)
	m := SandboxManifest{
		SchemaVersion: sandboxSchemaVersion,
		AccessLevel:   sandboxAccessLevel,
		Posture:       sandboxDefaultPosture,
		CreatedUTC:    now,
		UpdatedUTC:    now,
		SandboxRoot:   root,
		MinRAMMiB:     minRAM,
		WisdomPillars: []string{
			"Pillar 1: Zero-Brick Hardware/Radio/Provenance Guard (blocks ONLY laptop-bricking & archive-mutating hazards)",
			"Pillar 2: Tool-vs-Shell Wisdom Advisor (native Go/Rust/passive-sysfs guidance + deliberate --maint sudo stewardship)",
			"Pillar 3: Read-First vs Wise-Write Surface Compass (Scratch / Workshop / Host-Maint / Sacred-Archive)",
		},
		Subdirectories: append([]string(nil), sandboxAllSubdirs...),
	}
	if raw, err := os.ReadFile(manifestPath); err == nil {
		var prev SandboxManifest
		if json.Unmarshal(raw, &prev) == nil && prev.CreatedUTC != "" {
			m.CreatedUTC = prev.CreatedUTC
		}
	}
	data, err := json.MarshalIndent(m, "", "  ")
	if err != nil {
		return m, err
	}
	data = append(data, '\n')
	if err := os.WriteFile(manifestPath, data, 0o644); err != nil {
		return m, fmt.Errorf("write %s: %w", manifestPath, err)
	}
	return m, nil
}

func appendFlightRecord(root string, rec SandboxFlightRecord) error {
	logPath := filepath.Join(root, sandboxFlightLogFile)
	line, err := json.Marshal(rec)
	if err != nil {
		return err
	}
	line = append(line, '\n')
	f, err := os.OpenFile(logPath, os.O_CREATE|os.O_WRONLY|os.O_APPEND, 0o644)
	if err != nil {
		return err
	}
	defer f.Close()
	_, err = f.Write(line)
	return err
}

func readFlightRecords(root string) ([]SandboxFlightRecord, error) {
	logPath := filepath.Join(root, sandboxFlightLogFile)
	raw, err := os.ReadFile(logPath)
	if err != nil {
		if errors.Is(err, os.ErrNotExist) {
			return nil, nil
		}
		return nil, err
	}
	var recs []SandboxFlightRecord
	scanner := bufio.NewScanner(bytes.NewReader(raw))
	for scanner.Scan() {
		line := strings.TrimSpace(scanner.Text())
		if line == "" {
			continue
		}
		var r SandboxFlightRecord
		if err := json.Unmarshal([]byte(line), &r); err == nil {
			recs = append(recs, r)
		}
	}
	return recs, scanner.Err()
}

func dirDiskUsageBytes(root string) int64 {
	var total int64
	_ = filepath.Walk(root, func(_ string, info os.FileInfo, err error) error {
		if err == nil && info != nil && !info.IsDir() {
			total += info.Size()
		}
		return nil
	})
	return total
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.6: Primary Workbench Action Dispatcher
// -----------------------------------------------------------------------------

// RunSandbox executes Level 2 Stewardship Workbench actions cleanly.
//
// ### For Architects, Operators & Non-Programmers:
// Supports `--init`, `--status`, `--advise`, `--check-path`, `--exec`, `--shell`,
// `--log`, and `--reset` with full workspace/host maintenance support under the
// 3 Zero-Brick Wisdom Pillars.
//
// ### For Systems Programmers & Engine Architects:
// Returns `(exitCode, err)` cleanly so `cli.go` forwards subprocess exit codes
// without calling `os.Exit` inside testable substrate code.
func RunSandbox(agentsDir string, opts SandboxOptions, stdout, stderr io.Writer) (int, error) {
	minRAM := opts.MinRAMMiB
	if minRAM <= 0 {
		minRAM = DefaultSandboxMinRAMMiB
	}

	// Pure read-only advisors (--advise / --check-path) need zero disk mutations.
	if opts.Advise {
		adv := EvaluateToolVsShellWisdom(opts.CmdArgs, opts.Maint)
		_, _ = fmt.Fprintln(stdout, "=== CPI-SI Level 2 Tool-vs-Shell Wisdom Advisory ===")
		_, _ = fmt.Fprintf(stdout, "  Command        : %s\n", strings.Join(RedactCommandArgs(opts.CmdArgs), " "))
		_, _ = fmt.Fprintf(stdout, "  Verdict        : %s (%s)\n", adv.Verdict, adv.T4State)
		_, _ = fmt.Fprintf(stdout, "  Preferred Tool : %s\n", adv.PreferredTool)
		_, _ = fmt.Fprintf(stdout, "  Maint Flag     : %v (needs_maint=%v | read_only_diag=%v)\n", opts.Maint, adv.NeedsMaint, adv.IsReadOnlyDiag)
		_, _ = fmt.Fprintf(stdout, "  Counsel        : %s\n", adv.Rationale)
		if adv.Blocked {
			return ExitRuntimeFail, nil
		}
		return ExitOK, nil
	}
	if strings.TrimSpace(opts.CheckPath) != "" {
		surf := EvaluateReadVsWriteWisdom(opts.CheckPath, opts.Intent)
		_, _ = fmt.Fprintln(stdout, "=== CPI-SI Level 2 Read-vs-Write Surface Compass ===")
		_, _ = fmt.Fprintf(stdout, "  Path           : %s\n", surf.Path)
		_, _ = fmt.Fprintf(stdout, "  Intent         : %s\n", surf.Intent)
		_, _ = fmt.Fprintf(stdout, "  Surface Zone   : %s (%s)\n", surf.Zone, surf.T4State)
		_, _ = fmt.Fprintf(stdout, "  Allowed        : %v (requires_maint=%v)\n", surf.Allowed, surf.RequiresMaint)
		_, _ = fmt.Fprintf(stdout, "  Guidance       : %s\n", surf.Guidance)
		if !surf.Allowed {
			return ExitRuntimeFail, nil
		}
		return ExitOK, nil
	}

	root, err := ResolveSandboxRoot(agentsDir, opts.Root)
	if err != nil {
		return ExitRuntimeFail, err
	}

	actionCount := 0
	for _, b := range []bool{opts.Init, opts.Status, opts.Reset, opts.Log, opts.Shell, opts.Exec} {
		if b {
			actionCount++
		}
	}
	if actionCount == 0 {
		opts.Status = true
	} else if actionCount > 1 {
		return ExitUsageError, errors.New("specify only one of --init, --status, --reset, --log, --shell, or --exec")
	}

	switch {
	case opts.Init:
		m, err := ensureSandboxDirs(root, minRAM)
		if err != nil {
			return ExitRuntimeFail, err
		}
		availMiB, _, _ := CheckSandboxHeadroom(opts.HostRootFS, minRAM)
		_ = appendFlightRecord(root, SandboxFlightRecord{
			TimestampUTC:  time.Now().UTC().Format(time.RFC3339),
			Action:        "WORKBENCH_INIT",
			Cwd:           filepath.Join(root, "work"),
			WisdomVerdict: VerdictShellFit,
			MemAvailMiB:   availMiB,
			ExitCode:      ExitOK,
			T4State:       "+1:PROCEED",
			Notes:         "Level 2 Zero-Brick Stewardship Workbench initialized",
		})
		_, _ = fmt.Fprintf(stdout, "CPI_SI_SANDBOX_INIT_OK root=%s access=%q posture=%s min_ram_mib=%d\n",
			m.SandboxRoot, m.AccessLevel, m.Posture, m.MinRAMMiB)
		return ExitOK, nil

	case opts.Status:
		availMiB, ramOK, ramNote := CheckSandboxHeadroom(opts.HostRootFS, minRAM)
		_, statErr := os.Stat(filepath.Join(root, sandboxManifestFile))
		initialized := statErr == nil
		recs, _ := readFlightRecords(root)
		usage := dirDiskUsageBytes(root)
		_, _ = fmt.Fprintln(stdout, "=== CPI-SI Level 2 Zero-Brick Stewardship Workbench Status ===")
		_, _ = fmt.Fprintf(stdout, "  Access Level   : %s (%s)\n", sandboxAccessLevel, sandboxDefaultPosture)
		_, _ = fmt.Fprintf(stdout, "  Scratch Root   : %s (initialized=%v)\n", root, initialized)
		_, _ = fmt.Fprintln(stdout, "  Pillar 1 Guard : Zero-Brick ONLY (NVMe/EFI/boot, RTL8852CE radio drop, Project archive writes, agy-bridge sync-policy)")
		_, _ = fmt.Fprintln(stdout, "  Pillar 2 Tool  : Native Go/Rust/passive-sysfs advisor (--advise); sudo host maintenance enabled (read-first + --maint)")
		_, _ = fmt.Fprintln(stdout, "  Pillar 3 Paths : Scratch (free) | Workshop (verified) | Host (/etc read-first+--maint) | Project Archive (read-only)")
		_, _ = fmt.Fprintf(stdout, "  RAM Headroom   : %s (avail_mib=%d floor=%d ok=%v)\n", ramNote, availMiB, minRAM, ramOK)
		_, _ = fmt.Fprintf(stdout, "  Scratch Usage  : %d bytes\n", usage)
		_, _ = fmt.Fprintf(stdout, "  Flight Records : %d entries (%s)\n", len(recs), filepath.Join(root, sandboxFlightLogFile))
		if len(recs) > 0 {
			last := recs[len(recs)-1]
			_, _ = fmt.Fprintf(stdout, "  Last Event     : %s action=%s verdict=%s exit=%d t4=%s\n",
				last.TimestampUTC, last.Action, last.WisdomVerdict, last.ExitCode, last.T4State)
		}
		return ExitOK, nil

	case opts.Log:
		recs, err := readFlightRecords(root)
		if err != nil {
			return ExitRuntimeFail, err
		}
		limit := opts.LogLimit
		if limit <= 0 {
			limit = DefaultSandboxLogLimit
		}
		start := 0
		if len(recs) > limit {
			start = len(recs) - limit
		}
		_, _ = fmt.Fprintf(stdout, "=== CPI-SI Level 2 Workbench Flight Recorder (%d total, showing %d) ===\n", len(recs), len(recs)-start)
		for i := start; i < len(recs); i++ {
			r := recs[i]
			_, _ = fmt.Fprintf(stdout, "  [%d] %s | %-14s | %-28s | maint=%v | exit=%d | %dms | ram=%dMiB | %s | cmd=%v\n",
				i+1, r.TimestampUTC, r.Action, r.WisdomVerdict, r.Maint, r.ExitCode, r.DurationMs, r.MemAvailMiB, r.T4State, r.Cmd)
		}
		return ExitOK, nil

	case opts.Reset:
		if _, err := ensureSandboxDirs(root, minRAM); err != nil {
			return ExitRuntimeFail, err
		}
		for _, sub := range sandboxScratchSubdirs {
			subPath := filepath.Join(root, sub)
			if err := os.RemoveAll(subPath); err != nil {
				return ExitRuntimeFail, fmt.Errorf("reset wipe %s: %w", subPath, err)
			}
			if err := os.MkdirAll(subPath, 0o755); err != nil {
				return ExitRuntimeFail, fmt.Errorf("reset recreate %s: %w", subPath, err)
			}
		}
		availMiB, _, _ := CheckSandboxHeadroom(opts.HostRootFS, minRAM)
		_ = appendFlightRecord(root, SandboxFlightRecord{
			TimestampUTC:  time.Now().UTC().Format(time.RFC3339),
			Action:        "WORKBENCH_RESET",
			Cwd:           filepath.Join(root, "work"),
			WisdomVerdict: VerdictShellFit,
			MemAvailMiB:   availMiB,
			ExitCode:      ExitOK,
			T4State:       "+1:PROCEED",
			Notes:         "disposable work/, tmp/, cache/ wiped cleanly; notes/ and flight_recorder.jsonl preserved",
		})
		_, _ = fmt.Fprintf(stdout, "CPI_SI_SANDBOX_RESET_OK root=%s cleaned=%s preserved=notes,flight_recorder.jsonl\n",
			root, strings.Join(sandboxScratchSubdirs, ","))
		return ExitOK, nil

	case opts.Exec:
		advice := EvaluateToolVsShellWisdom(opts.CmdArgs, opts.Maint)
		if advice.Blocked {
			return ExitRuntimeFail, errors.New(advice.Rationale)
		}
		if advice.NeedsMaint {
			return ExitRuntimeFail, fmt.Errorf("0:AWAIT stewardship check: %s", advice.Rationale)
		}

		availMiB, ramOK, ramNote := CheckSandboxHeadroom(opts.HostRootFS, minRAM)
		if !ramOK && !advice.IsReadOnlyDiag {
			return ExitRuntimeFail, errors.New(ramNote)
		}
		if _, err := ensureSandboxDirs(root, minRAM); err != nil {
			return ExitRuntimeFail, err
		}

		workDir := filepath.Join(root, "work")
		if strings.TrimSpace(opts.Cwd) != "" {
			absCwd, err := filepath.Abs(opts.Cwd)
			if err != nil {
				return ExitRuntimeFail, fmt.Errorf("invalid --cwd %q: %w", opts.Cwd, err)
			}
			if info, statErr := os.Stat(absCwd); statErr != nil || !info.IsDir() {
				return ExitRuntimeFail, fmt.Errorf("--cwd %q is not an accessible directory", absCwd)
			}
			workDir = absCwd
		}

		if advice.Verdict == VerdictToolPreferred {
			_, _ = fmt.Fprintf(stderr, "[WISDOM-TIP] %s (preferred: %s)\n", advice.Rationale, advice.PreferredTool)
		}

		timeoutSec := opts.TimeoutSec
		if timeoutSec <= 0 {
			timeoutSec = DefaultSandboxTimeoutSec
		}
		if timeoutSec > MaxSandboxTimeoutSec {
			timeoutSec = MaxSandboxTimeoutSec
		}

		if opts.IsolatedEnv {
			_ = os.MkdirAll(filepath.Join(root, "tmp", "trial_home"), 0o755)
		}
		env := BuildSandboxEnv(root, os.Environ(), opts.IsolatedEnv)

		ctx, cancel := context.WithTimeout(context.Background(), time.Duration(timeoutSec)*time.Second)
		defer cancel()

		cmd := exec.CommandContext(ctx, opts.CmdArgs[0], opts.CmdArgs[1:]...)
		cmd.Dir = workDir
		cmd.Env = env
		cmd.Stdout = stdout
		cmd.Stderr = stderr

		start := time.Now()
		runErr := cmd.Run()
		elapsedMs := time.Since(start).Milliseconds()

		exitCode := ExitOK
		t4 := "+1:PROCEED"
		note := advice.Rationale
		if ctx.Err() == context.DeadlineExceeded {
			exitCode = ExitRuntimeFail
			t4 = "-1:ROLLBACK"
			note = fmt.Sprintf("command exceeded timeout (%ds)", timeoutSec)
		} else if runErr != nil {
			var exitErr *exec.ExitError
			if errors.As(runErr, &exitErr) {
				exitCode = exitErr.ExitCode()
			} else {
				exitCode = ExitRuntimeFail
			}
			t4 = "-1:ROLLBACK"
			note = runErr.Error()
		}

		_ = appendFlightRecord(root, SandboxFlightRecord{
			TimestampUTC:  time.Now().UTC().Format(time.RFC3339),
			Action:        "WORKBENCH_EXEC",
			Cmd:           RedactCommandArgs(opts.CmdArgs),
			Cwd:           workDir,
			WisdomVerdict: advice.Verdict,
			Maint:         opts.Maint,
			IsolatedEnv:   opts.IsolatedEnv,
			MemAvailMiB:   availMiB,
			DurationMs:    elapsedMs,
			ExitCode:      exitCode,
			T4State:       t4,
			Notes:         note,
		})

		if ctx.Err() == context.DeadlineExceeded {
			return ExitRuntimeFail, fmt.Errorf("workbench command timed out after %ds", timeoutSec)
		}
		if runErr != nil && exitCode != ExitOK {
			return exitCode, nil
		}
		return exitCode, runErr

	case opts.Shell:
		availMiB, _, ramNote := CheckSandboxHeadroom(opts.HostRootFS, minRAM)
		if _, err := ensureSandboxDirs(root, minRAM); err != nil {
			return ExitRuntimeFail, err
		}
		workDir := filepath.Join(root, "work")
		if strings.TrimSpace(opts.Cwd) != "" {
			if absCwd, err := filepath.Abs(opts.Cwd); err == nil {
				if info, statErr := os.Stat(absCwd); statErr == nil && info.IsDir() {
					workDir = absCwd
				}
			}
		} else if agentsDir != "" {
			// Default interactive workbench shell lands cleanly in repo root so
			// `make`, `cpi-si`, and host stewardship work immediately.
			repoCand := filepath.Dir(filepath.Dir(filepath.Clean(agentsDir)))
			if info, statErr := os.Stat(repoCand); statErr == nil && info.IsDir() {
				workDir = repoCand
			}
		}

		_, _ = fmt.Fprintf(stdout, "=== CPI-SI Level 2 Zero-Brick Stewardship Workbench (%s) ===\n", sandboxDefaultPosture)
		_, _ = fmt.Fprintf(stdout, "  Working Dir  : %s\n", workDir)
		_, _ = fmt.Fprintf(stdout, "  Scratch Root : %s (reset anytime via 'make sandbox-reset')\n", root)
		_, _ = fmt.Fprintf(stdout, "  RAM Headroom : %s\n", ramNote)
		_, _ = fmt.Fprintln(stdout, "  Stewardship  : sudo & workshop tools enabled; Zero-Brick guard protects NVMe/EFI, RTL8852CE radio & Project archive.")
		_, _ = fmt.Fprint(stdout, "  Wisdom Tools : 'cpi-si sandbox --advise -- <cmd>' | 'cpi-si sandbox --check-path <path> --intent write'\n\n")

		shellBin := "/bin/bash"
		shellArgs := []string{"--norc"}
		if _, err := os.Stat(shellBin); err != nil {
			shellBin = "/bin/sh"
			shellArgs = nil
		}
		if opts.IsolatedEnv {
			_ = os.MkdirAll(filepath.Join(root, "tmp", "trial_home"), 0o755)
		}
		env := BuildSandboxEnv(root, os.Environ(), opts.IsolatedEnv)

		cmd := exec.Command(shellBin, shellArgs...)
		cmd.Dir = workDir
		cmd.Env = env
		if opts.Stdin != nil {
			cmd.Stdin = opts.Stdin
		} else {
			cmd.Stdin = os.Stdin
		}
		cmd.Stdout = stdout
		cmd.Stderr = stderr

		start := time.Now()
		runErr := cmd.Run()
		elapsedMs := time.Since(start).Milliseconds()
		exitCode := ExitOK
		if runErr != nil {
			var exitErr *exec.ExitError
			if errors.As(runErr, &exitErr) {
				exitCode = exitErr.ExitCode()
			} else {
				exitCode = ExitRuntimeFail
			}
		}
		_ = appendFlightRecord(root, SandboxFlightRecord{
			TimestampUTC:  time.Now().UTC().Format(time.RFC3339),
			Action:        "WORKBENCH_SHELL",
			Cmd:           append([]string{shellBin}, shellArgs...),
			Cwd:           workDir,
			WisdomVerdict: VerdictShellFit,
			IsolatedEnv:   opts.IsolatedEnv,
			MemAvailMiB:   availMiB,
			DurationMs:    elapsedMs,
			ExitCode:      exitCode,
			T4State:       "+1:PROCEED",
			Notes:         "interactive Level 2 stewardship workbench shell closed",
		})
		return exitCode, nil
	}

	return ExitOK, nil
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Contract Verification Cogs & Pre-Flight Validation Tripwires )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 2: Level 2 Zero-Brick Stewardship Workbench
// Module:        cog.agent.tools.cpi_si_cli.sandbox
// Mission:       4-section self-audit proving all 3 Zero-Brick Wisdom Pillars.
// =============================================================================

// PreflightSandbox executes a 4-section pre-flight self-audit for substrate/sandbox.
//
// @triggers tests/unit/substrate/sandbox_test.go
//
// ### For Architects, Operators & Non-Programmers:
// Proves inside a disposable temp directory that the workbench initializes,
// blocks true laptop-bricking commands (even under `sudo`), guides Tool-vs-Shell
// and Read-vs-Write stewardship cleanly, redacts secrets in logs, and resets.
//
// ### For Systems Programmers & Engine Architects:
// Runs hermetically in `os.MkdirTemp` across Linux, macOS, and Windows.
func PreflightSandbox() CheckResult {
	const check = "sandbox_preflight_4section"

	tmpBase, err := os.MkdirTemp("", "cpi-si-sandbox-preflight-*")
	if err != nil {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, fmt.Sprintf("mkdirtemp failed: %v", err))
	}
	defer os.RemoveAll(tmpBase)
	sbRoot := filepath.Join(tmpBase, "level2_sandbox")

	// Micro Check 1 (Always Pass): Init, status & normal shell-fit exec work cleanly.
	var out, errBuf bytes.Buffer
	if code, err := RunSandbox("", SandboxOptions{Root: sbRoot, Init: true}, &out, &errBuf); err != nil || code != ExitOK || !strings.Contains(out.String(), "CPI_SI_SANDBOX_INIT_OK") {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, fmt.Sprintf("Sec 1 init failed: code=%d err=%v", code, err))
	}
	out.Reset()
	if code, err := RunSandbox("", SandboxOptions{Root: sbRoot, Status: true}, &out, &errBuf); err != nil || code != ExitOK || !strings.Contains(out.String(), "Zero-Brick Stewardship Workbench Status") {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, fmt.Sprintf("Sec 1 status failed: code=%d err=%v", code, err))
	}

	// Micro Check 2 (Never Fail): Zero-Brick blocks true hardware/radio/archive brick hazards even under sudo.
	for _, brick := range [][]string{
		{"mkfs.ext4", "/dev/nvme0n1p2"},
		{"sudo", "rm", "-rf", "/boot"},
		{"nmcli", "radio", "wifi", "off"},
		{"rm", "-rf", "/run/media/professorseanex/Project/TheVoid"},
		{"agy-bridge", "sync-policy"},
	} {
		if blocked, _ := CheckZeroBrickCommand(brick); !blocked {
			return CheckFail(SeverityCritical, ModuleIDSandbox, check, fmt.Sprintf("Sec 2 failed to block Zero-Brick cmd %v", brick))
		}
	}

	// Micro Check 3 (Invariants & Limits): Tool-vs-Shell & Read-vs-Write wisdom distinguishes stewardship from cages.
	if adv := EvaluateToolVsShellWisdom([]string{"nvidia-smi"}, false); adv.Verdict != VerdictToolPreferred {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, fmt.Sprintf("Sec 3 expected TOOL_PREFERRED for nvidia-smi, got %s", adv.Verdict))
	}
	if adv := EvaluateToolVsShellWisdom([]string{"sudo", "systemctl", "status", "thermald"}, false); adv.Verdict != VerdictShellFit || !adv.IsReadOnlyDiag {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, fmt.Sprintf("Sec 3 expected read-first sudo diagnostic allowed, got %+v", adv))
	}
	if adv := EvaluateToolVsShellWisdom([]string{"sudo", "sysctl", "-w", "vm.swappiness=15"}, false); adv.Verdict != VerdictStewardshipNeedsMaint {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, fmt.Sprintf("Sec 3 expected --maint prompt on sudo mutation, got %s", adv.Verdict))
	}
	if adv := EvaluateToolVsShellWisdom([]string{"sudo", "sysctl", "-w", "vm.swappiness=15"}, true); adv.Verdict != VerdictStewardshipMaintReady {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, fmt.Sprintf("Sec 3 expected STEWARDSHIP_SUDO_READY with --maint, got %s", adv.Verdict))
	}
	if surf := EvaluateReadVsWriteWisdom("/run/media/professorseanex/Project/README.md", "write"); surf.Allowed {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, "Sec 3 failed to protect Project archive from write")
	}
	if surf := EvaluateReadVsWriteWisdom("/run/media/professorseanex/Project/README.md", "read"); !surf.Allowed {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, "Sec 3 failed to allow Project archive read")
	}

	// Micro Check 4 (Emergence): Secret redaction in flight log & clean scratch reset preserving notes/.
	redacted := RedactCommandArgs([]string{"env", "FIREBASE_TOKEN=supersecret", "echo", "ok"})
	if strings.Contains(strings.Join(redacted, " "), "supersecret") {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, "Sec 4 RedactCommandArgs leaked token value")
	}
	scratch := filepath.Join(sbRoot, "work", "spike.txt")
	note := filepath.Join(sbRoot, "notes", "keep.md")
	_ = os.WriteFile(scratch, []byte("drop"), 0o644)
	_ = os.WriteFile(note, []byte("keep"), 0o644)
	out.Reset()
	if code, err := RunSandbox("", SandboxOptions{Root: sbRoot, Reset: true}, &out, &errBuf); err != nil || code != ExitOK {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, fmt.Sprintf("Sec 4 reset failed: code=%d err=%v", code, err))
	}
	if _, err := os.Stat(scratch); !errors.Is(err, os.ErrNotExist) {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, "Sec 4 reset failed to wipe work/spike.txt")
	}
	if _, err := os.Stat(note); err != nil {
		return CheckFail(SeverityCritical, ModuleIDSandbox, check, "Sec 4 reset unexpectedly removed notes/keep.md")
	}

	return CheckPass(ModuleIDSandbox, check, "Level 2 Zero-Brick Stewardship Workbench passed all 4 micro gates (3 Wisdom Pillars verified).")
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Handshake & Seal )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 2: Level 2 Zero-Brick Stewardship Workbench
// Module:        cog.agent.tools.cpi_si_cli.sandbox
// Mission:       Expose synchronous readiness predicate for substrate/sandbox.
// =============================================================================

// IsSandboxReady reports whether substrate/sandbox passes its 4-section audit.
//
// ### For Architects, Operators & Non-Programmers:
// Confirms the Level 2 Zero-Brick Stewardship Workbench and Wisdom Advisors are ready.
//
// ### For Systems Programmers & Engine Architects:
// Calls `PreflightSandbox().IsPass()`.
func IsSandboxReady() bool {
	return PreflightSandbox().IsPass()
}

// End of substrate/sandbox.go
