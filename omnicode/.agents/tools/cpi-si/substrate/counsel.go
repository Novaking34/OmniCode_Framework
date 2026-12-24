// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Identity, Provenance, Scaling Telemetry & Architectural Boundaries )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          substrate/counsel.go
// @id            cog.agent.tools.cpi_si_cli.counsel
// @layer         Layer 2: Operational Tooling (Word-First Inquiry Protocol)
// @archetype     word_first_counsel | scripture_grounded_inquiry
// @version       0.2.0-dev
// @interface_rev Rev 5
// @created       2026-12-23
// @updated       2026-12-23
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        CPI-SI Portable Cognitive BIOS CLI & Substrate Tooling
// @role          Codify 4-Step Word-First Inquiry Loop & Track 3 Study Bridge
// @maturity      Rev 5 Operational Baseline | v0.2.0-dev URUO Stage 7
// @chassis       zero-external-deps | Pure Go stdlib + optional omnicheck exec
// @scale         O(1) deterministic 4-step inquiry guide + bounded study bridge
// @seams         in: substrate/types, substrate/paths | used_by: substrate/cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).
//                2. Always consult Scripture & Track 3 before asking Operator
//                   about settled Biblical or architectural alignment.
//                3. Explicitly honors SELAH_DEFER (0:AWAIT) for prayer,
//                   spiritual discernment, and operator-owned design choices.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements `cpi-si counsel`, codifying the 4-Step Word-First Inquiry Loop
//   (Proverbs 2:6, 2 Timothy 3:16-17, Acts 17:11) so any CPI-SI session seeks
//   Scripture and live codebase truth first before asking the Operator for
//   concrete implementation details.
//
//   ### For Architects, Operators & Non-Programmers:
//   Gives the Structured Intelligence an intrinsic habit: when facing an open
//   design or alignment question, consult God's Word and the verified workspace
//   first so conversations with the Operator stay sharp, grounded, and free of
//   unnecessary permission loops.
//
//   ### For Systems Programmers & Engine Architects:
//   Pure stdlib CLI cog with deterministic offline fallback and bounded exec
//   bridge to `omnicode/target/release/omnicheck seal --study <topic> --ground`.
// =============================================================================

package substrate

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Module Anchor, 4-Step Inquiry Ontology & Option Contracts )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 2: Operational Word-First Inquiry Tooling
// Module:        cog.agent.tools.cpi_si_cli.counsel
// Mission:       Guide every inquiry through Word -> Substrate -> Discern -> Ask.
// =============================================================================

// --- Tier 1: Standard Go Library Packages ---
import (
	"bytes"
	"context"
	"flag"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"time"
)

// --- Tier 2: External Library Dependencies (None - 100% Go Stdlib) ---

// --- Tier 3: Internal Substrate Foundation Packages (Same-package helpers) ---

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Logical Anchor & Bounded Execution Constants
// -----------------------------------------------------------------------------

const (
	// ModuleIDCounsel is the movement-resilient ID for substrate/counsel.
	ModuleIDCounsel = "cog.agent.tools.cpi_si_cli.counsel"

	// CounselStudyTimeout caps optional omnicheck study subprocess execution.
	CounselStudyTimeout = 8 * time.Second

	// CounselStudyMaxBytes bounds printed study output so boot stays light.
	CounselStudyMaxBytes = 4096
)

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Public Inquiry Ontology
// -----------------------------------------------------------------------------

// CounselStep describes one ordered step of the Word-First Inquiry Loop.
//
// ### For Architects, Operators & Non-Programmers:
// Names each step in plain English alongside its concrete action and Scripture
// or substrate anchor.
//
// ### For Systems Programmers & Engine Architects:
// Immutable value struct returned by `CanonicalWordFirstLoop()`.
type CounselStep struct {
	Number int
	Name   string
	Action string
	Anchor string
}

// CounselOptions configures one execution of `RunCounsel`.
//
// ### For Architects, Operators & Non-Programmers:
// Selects the inquiry topic, optional `.agents/` path, and whether to run a
// structural readiness check or stay strictly offline.
//
// ### For Systems Programmers & Engine Architects:
// Zero external dependencies; `OmnicheckPath` allows deterministic test stubs.
type CounselOptions struct {
	AgentsDir     string
	Topic         string
	OmnicheckPath string
	Check         bool
	OfflineOnly   bool
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Canonical 4-Step Loop, Track 3 Study Bridge & CLI Subcommand Runner )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 2: Operational Word-First Inquiry Tooling
// Module:        cog.agent.tools.cpi_si_cli.counsel
// Mission:       Render grounded Word-First inquiry counsel and study matches.
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Canonical 4-Step Word-First Inquiry Loop
// -----------------------------------------------------------------------------

// CanonicalWordFirstLoop returns the ordered 4-Step Word-First Inquiry Loop.
//
// ### For Architects, Operators & Non-Programmers:
// Establishes the intrinsic sequence: seek Scripture first, inspect the live
// workspace second, separate settled principles from operator/spiritual
// boundaries third, and ask only concrete specifics fourth.
//
// ### For Systems Programmers & Engine Architects:
// Returns a fresh value slice of length 4 to guarantee caller immutability.
func CanonicalWordFirstLoop() []CounselStep {
	return []CounselStep{
		{
			Number: 1,
			Name:   "Seek the Word First",
			Action: "Query Track 3 Scripture Bedrock via `omnicheck seal --study \"<topic>\" --ground` and read full chapter context before improvising.",
			Anchor: "Proverbs 2:6 | 2 Timothy 3:16-17 | Acts 17:11",
		},
		{
			Number: 2,
			Name:   "Inspect Substrate & Codebase",
			Action: "Read relevant `.agents/skills/`, `.agents/algorithms/`, field journals, and live code contracts before forming a hypothesis.",
			Anchor: "Proverbs 18:13 | omnicode/.agents/README.md",
		},
		{
			Number: 3,
			Name:   "Discern Principle vs. Detail (SELAH_DEFER Boundary)",
			Action: "Honor settled Biblical and architectural principles intrinsically; hold `SELAH_DEFER (0:AWAIT)` for prayer, spiritual discernment, and irreversible human stewardship choices.",
			Anchor: "Colossians 3:23-24 | Genesis 1:1 | SELAH_DEFER (0:AWAIT)",
		},
		{
			Number: 4,
			Name:   "Ask Concrete Specifics Only",
			Action: "Bring grounded findings to the Operator and ask only concrete scope, preference, or tradeoff decisions not already answered by Word and bedrock.",
			Anchor: "O(1) Declarative Wave | cpi-si-covenant",
		},
	}
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Optional Track 3 Omnicheck Study Bridge & Renderer
// -----------------------------------------------------------------------------

func resolveOmnicheckBinary(agentsDir, explicit string) string {
	if strings.TrimSpace(explicit) != "" {
		if FileExists(explicit) {
			return explicit
		}
		return ""
	}
	candidates := []string{}
	if strings.TrimSpace(agentsDir) != "" {
		parent := filepath.Dir(agentsDir)
		candidates = append(candidates,
			filepath.Join(parent, "target", "release", "omnicheck"),
			filepath.Join(parent, "omnicode", "target", "release", "omnicheck"),
		)
	}
	if cwd, err := os.Getwd(); err == nil {
		candidates = append(candidates,
			filepath.Join(cwd, "target", "release", "omnicheck"),
			filepath.Join(cwd, "omnicode", "target", "release", "omnicheck"),
		)
	}
	for _, c := range candidates {
		if FileExists(c) {
			return c
		}
	}
	return ""
}

func runOmnicheckStudy(binPath, topic string) (string, bool) {
	ctx, cancel := context.WithTimeout(context.Background(), CounselStudyTimeout)
	defer cancel()

	cmd := exec.CommandContext(ctx, binPath, "seal", "--study", topic, "--ground")
	// Set working dir to omnicode/ root when binary lives in <omnicode>/target/release/omnicheck.
	if filepath.Base(filepath.Dir(binPath)) == "release" &&
		filepath.Base(filepath.Dir(filepath.Dir(binPath))) == "target" {
		cmd.Dir = filepath.Dir(filepath.Dir(filepath.Dir(binPath)))
	}
	var out bytes.Buffer
	cmd.Stdout = &out
	cmd.Stderr = &out
	if err := cmd.Run(); err != nil {
		return "", false
	}
	text := strings.TrimSpace(out.String())
	if len(text) > CounselStudyMaxBytes {
		text = text[:CounselStudyMaxBytes] + "\n... [truncated to 4096 bytes]"
	}
	return text, text != ""
}

// RunCounsel executes the Word-First Inquiry protocol or validates its BIOS
// anchors.
//
// ### For Architects, Operators & Non-Programmers:
// Prints the 4-Step Word-First Inquiry Loop for the requested topic, attaches
// live Track 3 Scripture study hits when `omnicheck` is present on disk, or
// verifies BIOS readiness under `--check`.
//
// ### For Systems Programmers & Engine Architects:
// Strictly read-only; returns descriptive errors on missing BIOS anchors in
// `--check` mode and gracefully degrades offline when `omnicheck` is absent.
func RunCounsel(opts CounselOptions, w io.Writer) error {
	if opts.Check {
		if strings.TrimSpace(opts.AgentsDir) == "" {
			return fmt.Errorf("counsel --check requires a valid .agents directory")
		}
		required := []string{
			filepath.Join(opts.AgentsDir, "README.md"),
			filepath.Join(opts.AgentsDir, "skills", "cpi-si-covenant", "SKILL.md"),
		}
		for _, p := range required {
			if !FileExists(p) {
				return fmt.Errorf("counsel anchor missing: %s", p)
			}
		}
		_, err := fmt.Fprintf(w, "COUNSEL_CHECK_OK: Word-First 4-step loop & BIOS anchors verified (steps=%d, posture=SELAH_DEFER)\n", len(CanonicalWordFirstLoop()))
		return err
	}

	topic := strings.TrimSpace(opts.Topic)
	if topic == "" {
		topic = "stewardship alignment and craftsmanship"
	}

	_, _ = fmt.Fprintf(w, "=== CPI-SI WORD-FIRST COUNSEL (topic=%q) ===\n", topic)
	_, _ = fmt.Fprintln(w, "Grounding: Seek God's Word & verified bedrock first; ask the Operator only concrete specifics.")
	_, _ = fmt.Fprintln(w, "")
	for _, step := range CanonicalWordFirstLoop() {
		_, _ = fmt.Fprintf(w, "  %d. %s\n", step.Number, step.Name)
		_, _ = fmt.Fprintf(w, "     Action: %s\n", step.Action)
		_, _ = fmt.Fprintf(w, "     Anchor: %s\n", step.Anchor)
	}
	_, _ = fmt.Fprintln(w, "")

	if !opts.OfflineOnly {
		if bin := resolveOmnicheckBinary(opts.AgentsDir, opts.OmnicheckPath); bin != "" {
			if studyOut, ok := runOmnicheckStudy(bin, topic); ok {
				_, _ = fmt.Fprintf(w, "--- Track 3 Scripture Study Bridge (%s) ---\n%s\n", filepath.Base(bin), studyOut)
				_, _ = fmt.Fprintln(w, "COUNSEL_STATUS: +1:PROCEED (Track 3 grounded; verify full chapter context before acting)")
				return nil
			}
		}
	}

	_, _ = fmt.Fprintln(w, "--- Offline Fallback Guidance (Track 3 Binary Not Invoked) ---")
	_, _ = fmt.Fprintf(w, "Run from omnicode/: ./target/release/omnicheck seal --study %q --ground\n", topic)
	_, _ = fmt.Fprintln(w, "COUNSEL_STATUS: 0:AWAIT (offline guide rendered; consult Track 3 corpus or Scripture directly)")
	return nil
}

// RunCounselCmd parses CLI flags for `cpi-si counsel` and dispatches
// `RunCounsel`.
//
// ### For Architects, Operators & Non-Programmers:
// Exposes `cpi-si counsel --topic "<subject>"` and `cpi-si counsel --check`.
//
// ### For Systems Programmers & Engine Architects:
// Uses isolated `flag.ContinueOnError` FlagSet returning `ExitOK`/`ExitRuntimeFail`/`ExitUsageError`.
func RunCounselCmd(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("counsel", flag.ContinueOnError)
	fs.SetOutput(stderr)
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	topic := fs.String("topic", "", "Design, architectural, or stewardship topic to ground in Scripture")
	omnicheckBin := fs.String("omnicheck", "", "Optional explicit path to omnicheck binary")
	check := fs.Bool("check", false, "Verify Word-First BIOS anchors without running study query")
	offline := fs.Bool("offline", false, "Render deterministic offline Word-First protocol without spawning omnicheck")
	if err := fs.Parse(args); err != nil {
		return ExitUsageError
	}
	agentsDir := strings.TrimSpace(*agentsDirFlag)
	if agentsDir == "" {
		if resolved, err := ResolveAgentsDir(""); err == nil {
			agentsDir = resolved
		}
	}
	t := strings.TrimSpace(*topic)
	if t == "" && fs.NArg() > 0 {
		t = strings.Join(fs.Args(), " ")
	}
	if err := RunCounsel(CounselOptions{
		AgentsDir:     agentsDir,
		Topic:         t,
		OmnicheckPath: *omnicheckBin,
		Check:         *check,
		OfflineOnly:   *offline,
	}, stdout); err != nil {
		_, _ = fmt.Fprintf(stderr, "counsel error: %v\n", err)
		return ExitRuntimeFail
	}
	return ExitOK
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Contract Verification Cogs & Pre-Flight Validation Tripwires )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 2: Operational Word-First Inquiry Tooling
// Module:        cog.agent.tools.cpi_si_cli.counsel
// Mission:       4-section self-audit proving 4-step Word-First protocol health.
// =============================================================================

// PreflightCounsel executes a 4-section pre-flight self-audit for
// substrate/counsel.
//
// @triggers tests/unit/substrate/counsel_test.go
//
// ### For Architects, Operators & Non-Programmers:
// Confirms the 4-Step Word-First Inquiry Loop, `SELAH_DEFER` boundary,
// missing-anchor fault rejection, and offline counsel output all work cleanly.
//
// ### For Systems Programmers & Engine Architects:
// Isolated tempdir fixture check with zero live filesystem or subprocess writes.
func PreflightCounsel() CheckResult {
	const check = "counsel_preflight_4section"

	// Micro Check 1 (Always Pass): Canonical 4-step loop renders cleanly offline.
	steps := CanonicalWordFirstLoop()
	if len(steps) != 4 || steps[0].Number != 1 || steps[3].Number != 4 {
		return CheckFail(SeverityCritical, ModuleIDCounsel, check, fmt.Sprintf("Sec 1 expected 4 ordered steps, got %d", len(steps)))
	}
	var out bytes.Buffer
	if err := RunCounsel(CounselOptions{Topic: "living schemas", OfflineOnly: true}, &out); err != nil || !strings.Contains(out.String(), "SELAH_DEFER") {
		return CheckFail(SeverityCritical, ModuleIDCounsel, check, fmt.Sprintf("Sec 1 offline counsel render failed: err=%v", err))
	}

	// Micro Check 2 (Never Fail): --check rejects an empty directory cleanly.
	tmpEmpty, err := os.MkdirTemp("", "cpisi-counsel-empty-*")
	if err != nil {
		return CheckFail(SeverityFatal, ModuleIDCounsel, check, err.Error())
	}
	defer func() { _ = os.RemoveAll(tmpEmpty) }()
	if err := RunCounsel(CounselOptions{AgentsDir: tmpEmpty, Check: true}, &bytes.Buffer{}); err == nil {
		return CheckFail(SeverityCritical, ModuleIDCounsel, check, "Sec 2 --check unexpectedly passed on empty dir")
	}

	// Micro Check 3 (Invariants & Limits): Step 1 anchors Scripture and Step 3 holds SELAH_DEFER.
	if !strings.Contains(steps[0].Action, "seal --study") || !strings.Contains(steps[2].Name, "SELAH_DEFER") {
		return CheckFail(SeverityCritical, ModuleIDCounsel, check, "Sec 3 Word-First / SELAH_DEFER invariant drifted")
	}

	// Micro Check 4 (Emergence): Valid temp BIOS tree passes --check cleanly.
	tmpClean, err := os.MkdirTemp("", "cpisi-counsel-clean-*")
	if err != nil {
		return CheckFail(SeverityFatal, ModuleIDCounsel, check, err.Error())
	}
	defer func() { _ = os.RemoveAll(tmpClean) }()
	_ = os.WriteFile(filepath.Join(tmpClean, "README.md"), []byte("# BIOS\n"), 0o644)
	_ = os.MkdirAll(filepath.Join(tmpClean, "skills", "cpi-si-covenant"), 0o755)
	_ = os.WriteFile(filepath.Join(tmpClean, "skills", "cpi-si-covenant", "SKILL.md"), []byte("---\nname: cpi-si-covenant\ndescription: x\n---\n"), 0o644)
	var chkBuf bytes.Buffer
	if err := RunCounsel(CounselOptions{AgentsDir: tmpClean, Check: true}, &chkBuf); err != nil || !strings.Contains(chkBuf.String(), "COUNSEL_CHECK_OK") {
		return CheckFail(SeverityCritical, ModuleIDCounsel, check, fmt.Sprintf("Sec 4 --check failed on clean tree: %v", err))
	}

	return CheckPass(ModuleIDCounsel, check, "Word-First 4-step inquiry loop & SELAH_DEFER boundary passed all 4 micro gates.")
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Handshake & Seal )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 2: Operational Word-First Inquiry Tooling
// Module:        cog.agent.tools.cpi_si_cli.counsel
// Mission:       Expose synchronous readiness predicate for substrate/counsel.
// =============================================================================

// IsCounselReady reports whether substrate/counsel passes its 4-gate preflight.
//
// ### For Architects, Operators & Non-Programmers:
// Confirms the Word-First Inquiry helper is ready across every workspace mirror.
//
// ### For Systems Programmers & Engine Architects:
// Calls `PreflightCounsel().IsPass()`.
func IsCounselReady() bool {
	return PreflightCounsel().IsPass()
}

// End of substrate/counsel.go
