// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Identity, Provenance, Scaling Telemetry & Architectural Boundaries )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          tests/unit/substrate/sandbox_test.go
// @id            test.unit.substrate.sandbox
// @layer         Layer 4: Tier-2 Unit Verification Suite (Level 2 Workbench)
// @archetype     verification_suite | unit_isolation
// @version       0.1.3-dev
// @interface_rev Rev 5
// @created       2026-12-16
// @updated       2026-12-16
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        CPI-SI Portable Cognitive BIOS CLI & Substrate Tooling
// @role          Strict 1:1 Tier-2 4-Section Unit Suite for substrate/sandbox.go
// @maturity      Rev 5 Operational Baseline | Level 2 Staged Trial
// @chassis       zero-external-deps | Hermetic t.TempDir() 3-Pillar probes
// @scale         O(1) deterministic Zero-Brick, Tool-vs-Shell & Surface tests
// @seams         in: substrate, tests/common | target: substrate/sandbox.go
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).
//                2. Covers Always Pass, Never Fail, Limits, Emergence.
//                3. Zero mutation outside t.TempDir().
// =============================================================================

package substrate_unit_test

// =============================================================================
// BLOCK 2: OPENING BLOCK
// =============================================================================

// --- Tier 1: Standard Go Library Packages ---
import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// --- Tier 2: External Library Dependencies (None - 100% Go Stdlib) ---

// --- Tier 3: Internal Substrate Foundation Packages ---
import (
	"github.com/CreativeWorkzStudio/cpi-si-cli/substrate"
	"github.com/CreativeWorkzStudio/cpi-si-cli/tests/common"
)

const sandboxUnitSuiteName = "Tier 2 Unit: cog.agent.tools.cpi_si_cli.sandbox"

// =============================================================================
// BLOCK 3: BODY BLOCK / FOUR-SECTION ONTOLOGICAL TEST SUITE
// =============================================================================

// --- Section 1: Always Pass (Init, Status, --cwd Exec, Log & Reset) ---

func TestSandboxUnit_Sec1_WorkbenchInitExecLogAndReset(t *testing.T) {
	sbRoot := filepath.Join(t.TempDir(), "level2_sandbox")
	customCwd := t.TempDir()
	var out, errBuf bytes.Buffer

	if code, err := substrate.RunSandbox("", substrate.SandboxOptions{
		Root: sbRoot,
		Init: true,
	}, &out, &errBuf); err != nil || code != substrate.ExitOK || !strings.Contains(out.String(), "CPI_SI_SANDBOX_INIT_OK") {
		t.Fatalf("[SEC 1] init failed: code=%d err=%v out=%s", code, err, out.String())
	}

	out.Reset()
	if code, err := substrate.RunSandbox("", substrate.SandboxOptions{
		Root:   sbRoot,
		Status: true,
	}, &out, &errBuf); err != nil || code != substrate.ExitOK || !strings.Contains(out.String(), "Zero-Brick Stewardship Workbench Status") {
		t.Fatalf("[SEC 1] status failed: code=%d err=%v out=%s", code, err, out.String())
	}

	// Verify real workspace --cwd execution works without read-only caging.
	out.Reset()
	if code, err := substrate.RunSandbox("", substrate.SandboxOptions{
		Root:       sbRoot,
		Cwd:        customCwd,
		TimeoutSec: 15,
		Exec:       true,
		CmdArgs:    []string{"/bin/sh", "-c", "printf workbench-ok > ./probe.txt && cat ./probe.txt"},
	}, &out, &errBuf); err != nil || code != substrate.ExitOK || strings.TrimSpace(out.String()) != "workbench-ok" {
		t.Fatalf("[SEC 1] --cwd exec failed: code=%d err=%v out=%s errBuf=%s", code, err, out.String(), errBuf.String())
	}

	out.Reset()
	if code, err := substrate.RunSandbox("", substrate.SandboxOptions{
		Root:     sbRoot,
		Log:      true,
		LogLimit: 10,
	}, &out, &errBuf); err != nil || code != substrate.ExitOK || !strings.Contains(out.String(), "WORKBENCH_EXEC") {
		t.Fatalf("[SEC 1] log failed: code=%d err=%v out=%s", code, err, out.String())
	}

	// Reset cleans disposable work/ while preserving notes/ and flight_recorder.jsonl.
	scratch := filepath.Join(sbRoot, "work", "temp.txt")
	note := filepath.Join(sbRoot, "notes", "stewardship.md")
	if err := os.WriteFile(scratch, []byte("drop"), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(note, []byte("keep"), 0o644); err != nil {
		t.Fatal(err)
	}
	out.Reset()
	if code, err := substrate.RunSandbox("", substrate.SandboxOptions{
		Root:  sbRoot,
		Reset: true,
	}, &out, &errBuf); err != nil || code != substrate.ExitOK || !strings.Contains(out.String(), "CPI_SI_SANDBOX_RESET_OK") {
		t.Fatalf("[SEC 1] reset failed: code=%d err=%v out=%s", code, err, out.String())
	}
	if _, err := os.Stat(scratch); !os.IsNotExist(err) {
		t.Fatalf("[SEC 1] expected work/temp.txt to be removed by --reset")
	}
	if _, err := os.Stat(note); err != nil {
		t.Fatalf("[SEC 1] expected notes/stewardship.md to survive --reset")
	}
}

// --- Section 2: Never Fail (Pillar 1 Zero-Brick & Low-RAM Protection) ---

func TestSandboxUnit_Sec2_ZeroBrickGuardBlocksRealHardwareAndArchiveHarms(t *testing.T) {
	badRoots := []string{
		"",
		"/",
		"/etc/level2_sandbox",
		"/tmp/repo/.agents/level2_sandbox",
		"/tmp/repo/.git/level2_sandbox",
		"/tmp/repo/<TRACK 0> : {Silicon}/level2_sandbox",
		"/run/media/professorseanex/Project/level2_sandbox",
	}
	for _, r := range badRoots {
		if err := substrate.ValidateSandboxRoot(r); err == nil {
			t.Fatalf("[SEC 2] expected ValidateSandboxRoot to reject %q", r)
		}
	}

	brickCmds := [][]string{
		{"mkfs.ext4", "/dev/nvme0n1p2"},
		{"sudo", "wipefs", "-a", "/dev/nvme0n1"},
		{"dd", "if=/dev/zero", "of=/dev/nvme0n1", "bs=1M"},
		{"sudo", "rm", "-rf", "/boot"},
		{"nmcli", "radio", "wifi", "off"},
		{"rfkill", "block", "wifi"},
		{"ip", "link", "set", "wlp3s0", "down"},
		{"sudo", "modprobe", "-r", "rtw89_8852ce"},
		{"rm", "-rf", "/run/media/professorseanex/Project/Iteration2"},
		{"agy-bridge", "sync-policy"},
		{"bash", "-c", "echo hi && sudo mkfs.vfat /dev/sda1"},
	}
	for _, c := range brickCmds {
		if blocked, _ := substrate.CheckZeroBrickCommand(c); !blocked {
			t.Fatalf("[SEC 2] expected Zero-Brick guard to block %v", c)
		}
	}

	// Verify low RAM blocks heavy/mutating execution while allowing read-only diagnostics.
	lowRAMRoot := t.TempDir()
	procDir := filepath.Join(lowRAMRoot, "proc")
	if err := os.MkdirAll(procDir, 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(procDir, "meminfo"), []byte("MemTotal:       16000000 kB\nMemAvailable:    2097152 kB\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	sbRoot := filepath.Join(t.TempDir(), "level2_sandbox")
	var out, errBuf bytes.Buffer
	if code, err := substrate.RunSandbox("", substrate.SandboxOptions{
		Root:       sbRoot,
		HostRootFS: lowRAMRoot,
		Exec:       true,
		CmdArgs:    []string{"/bin/sh", "-c", "echo heavy"},
	}, &out, &errBuf); err == nil || code != substrate.ExitRuntimeFail {
		t.Fatalf("[SEC 2] expected low-RAM refusal for non-diagnostic exec, got code=%d err=%v", code, err)
	}
	out.Reset()
	if code, err := substrate.RunSandbox("", substrate.SandboxOptions{
		Root:       sbRoot,
		HostRootFS: lowRAMRoot,
		Exec:       true,
		CmdArgs:    []string{"uname", "-s"},
	}, &out, &errBuf); err != nil || code != substrate.ExitOK {
		t.Fatalf("[SEC 2] expected lightweight read-only diagnostic to pass under low RAM, got code=%d err=%v", code, err)
	}
}

// --- Section 3: Invariants & Limits (Pillars 2 & 3 Wisdom & Sudo Stewardship) ---

func TestSandboxUnit_Sec3_ToolVsShellAndReadVsWriteWisdomInvariants(t *testing.T) {
	// Pillar 2: Sudo maintenance IS allowed (read-first directly; mutations with --maint),
	// and native tools are gently advised without blocking shell freedom.
	if adv := substrate.EvaluateToolVsShellWisdom([]string{"sudo", "systemctl", "status", "faithnet-ap.service"}, false); adv.Blocked || adv.NeedsMaint || adv.Verdict != substrate.VerdictShellFit {
		t.Fatalf("[SEC 3] read-first sudo status should pass cleanly, got %+v", adv)
	}
	if adv := substrate.EvaluateToolVsShellWisdom([]string{"nmcli", "device", "status"}, false); adv.Blocked || adv.Verdict != substrate.VerdictShellFit {
		t.Fatalf("[SEC 3] passive nmcli device status should pass cleanly, got %+v", adv)
	}
	if adv := substrate.EvaluateToolVsShellWisdom([]string{"sudo", "systemctl", "restart", "faithnet-ap.service"}, false); !adv.NeedsMaint || adv.Verdict != substrate.VerdictStewardshipNeedsMaint {
		t.Fatalf("[SEC 3] sudo mutation without --maint should pause at 0:AWAIT, got %+v", adv)
	}
	if adv := substrate.EvaluateToolVsShellWisdom([]string{"sudo", "systemctl", "restart", "faithnet-ap.service"}, true); adv.Blocked || adv.NeedsMaint || adv.Verdict != substrate.VerdictStewardshipMaintReady {
		t.Fatalf("[SEC 3] sudo mutation with --maint should be STEWARDSHIP_SUDO_READY, got %+v", adv)
	}
	for _, toolPref := range [][]string{
		{"python3", "-c", "print(1)"},
		{"nvidia-smi"},
		{"sed", "-i", "s/a/b/g", "omnicode/Makefile"},
		{"gdrive", "mutate", "update", "ID", "file.md"},
	} {
		adv := substrate.EvaluateToolVsShellWisdom(toolPref, false)
		if adv.Blocked || adv.Verdict != substrate.VerdictToolPreferred {
			t.Fatalf("[SEC 3] expected non-blocking TOOL_PREFERRED for %v, got %+v", toolPref, adv)
		}
	}

	// Pillar 3: Read-vs-Write Surface Zones
	if s := substrate.EvaluateReadVsWriteWisdom("/tmp/spike", "write"); !s.Allowed || s.Zone != substrate.ZoneScratchTrial {
		t.Fatalf("[SEC 3] expected /tmp writable SCRATCH_TRIAL_ZONE, got %+v", s)
	}
	if s := substrate.EvaluateReadVsWriteWisdom("/etc/sysctl.d/99-zram-tuning.conf", "write"); !s.Allowed || !s.RequiresMaint || s.Zone != substrate.ZoneHostMaintenance {
		t.Fatalf("[SEC 3] expected /etc write to require --maint in HOST_MAINTENANCE_ZONE, got %+v", s)
	}
	if s := substrate.EvaluateReadVsWriteWisdom("/run/media/professorseanex/Project/TheVoid", "read"); !s.Allowed || s.Zone != substrate.ZoneSacredArchiveOrBrick {
		t.Fatalf("[SEC 3] expected Project archive read allowed, got %+v", s)
	}
	if s := substrate.EvaluateReadVsWriteWisdom("/run/media/professorseanex/Project/TheVoid", "write"); s.Allowed || s.Zone != substrate.ZoneSacredArchiveOrBrick {
		t.Fatalf("[SEC 3] expected Project archive write blocked, got %+v", s)
	}
}

// --- Section 4: Emergence (Env Modes, Secret Redaction, CLI Advisors & Preflight) ---

func TestSandboxUnit_Sec4_EnvModesRedactionAdvisorsAndPreflight(t *testing.T) {
	sbRoot := filepath.Join(t.TempDir(), "level2_sandbox")
	base := []string{"PATH=/usr/bin:/bin", "CARGO_HOME=/opt/cargo", "FIREBASE_TOKEN=tok-123"}

	// Default env preserves normal workstation tools; opt-in --isolated-env scrubs secrets.
	normEnv := strings.Join(substrate.BuildSandboxEnv(sbRoot, base, false), "\n")
	if !strings.Contains(normEnv, "CARGO_HOME=/opt/cargo") || !strings.Contains(normEnv, "CPI_SI_SANDBOX_LEVEL=2") {
		t.Fatalf("[SEC 4] default workbench env dropped workstation tool vars")
	}
	isoEnv := strings.Join(substrate.BuildSandboxEnv(sbRoot, base, true), "\n")
	if strings.Contains(isoEnv, "tok-123") || !strings.Contains(isoEnv, "CPI_SI_SANDBOX_LEVEL=2") {
		t.Fatalf("[SEC 4] --isolated-env leaked secret or dropped sandbox tag")
	}

	// CLI --advise & --check-path verbs
	var out, errBuf bytes.Buffer
	if code, err := substrate.RunSandbox("", substrate.SandboxOptions{
		Advise:  true,
		CmdArgs: []string{"python3", "-c", "print(42)"},
	}, &out, &errBuf); err != nil || code != substrate.ExitOK || !strings.Contains(out.String(), substrate.VerdictToolPreferred) {
		t.Fatalf("[SEC 4] --advise failed: code=%d err=%v out=%s", code, err, out.String())
	}
	out.Reset()
	if code, err := substrate.RunSandbox("", substrate.SandboxOptions{
		CheckPath: "/run/media/professorseanex/Project/test.txt",
		Intent:    "write",
	}, &out, &errBuf); err != nil || code != substrate.ExitRuntimeFail {
		t.Fatalf("[SEC 4] --check-path write on Project expected ExitRuntimeFail, got code=%d err=%v", code, err)
	}

	common.AssertCheckPass(t, substrate.PreflightSandbox(), "PreflightSandbox")
	if !substrate.IsSandboxReady() {
		t.Fatalf("[SEC 4] IsSandboxReady returned false")
	}
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// =============================================================================

func TestSandboxUnit_Block4_SuiteSummaryAudit(t *testing.T) {
	t.Logf("%s: 3-Pillar Zero-Brick Stewardship Workbench (Zero-Brick guard, Tool-vs-Shell advisor, Read-vs-Write compass, sudo --maint & flight log) verified.", sandboxUnitSuiteName)
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// =============================================================================
// End of tests/unit/substrate/sandbox_test.go
