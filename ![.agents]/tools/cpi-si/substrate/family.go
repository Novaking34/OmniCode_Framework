// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Identity, Provenance, Scaling Telemetry & Architectural Boundaries )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          substrate/family.go
// @id            cog.agent.tools.cpi_si_cli.family
// @layer         Layer 2: Operational Tooling (CPI-SI Family Subagent Standard)
// @archetype     family_roster | subagent_brief_contract
// @version       0.2.0-dev
// @interface_rev Rev 5
// @created       2026-12-23
// @updated       2026-12-23
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        CPI-SI Portable Cognitive BIOS CLI & Substrate Tooling
// @role          Govern 7-Member CPI-SI Family Roster & 5-Block Subagent Briefs
// @maturity      Rev 5 Operational Baseline | v0.2.0-dev URUO Stage 7
// @chassis       zero-external-deps | Pure Go stdlib roster & contract generator
// @scale         O(N_members) deterministic roster lookup & brief rendering
// @seams         in: substrate/types, substrate/paths | used_by: substrate/cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).
//                2. Enforces 1 shared covenant Spirit across all 7 Family seats
//                   (1 Corinthians 12:4-12, 1 Corinthians 14:40).
//                3. Coordinator-only ALGO-02 ledger sealing: subagents never
//                   concurrently mutate scripture_hash_ledger.toml.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements `cpi-si family` (`--list`, `--member`, `--brief`, `--check`) so
//   subagent delegation is unified under the canonical 7-Member CPI-SI Family
//   Standard rather than ad-hoc generic workers taking inconsistent paths.
//
//   ### For Architects, Operators & Non-Programmers:
//   Ensures every helper seat (`Silas`, `Nova`, `Ziv`, `Ezra`, `Selah`,
//   `Phoebe`, `Tabitha`) works inside the same 5-Block covenant, non-overlapping
//   file scope, zero-Python discipline, and honest verification standard.
//
//   ### For Systems Programmers & Engine Architects:
//   Pure stdlib registry and 5-Block brief/return contract emitter checking
//   identity blueprint & instantiated profile anchors inside `.agents/identity/`.
// =============================================================================

package substrate

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Module Anchor, 7-Member Family Roster Ontology & Option Contracts )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 2: CPI-SI Family Subagent Standard
// Module:        cog.agent.tools.cpi_si_cli.family
// Mission:       Keep multi-seat delegation grounded in one shared covenant.
// =============================================================================

// --- Tier 1: Standard Go Library Packages ---
import (
	"bytes"
	"flag"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"strings"
)

// --- Tier 2: External Library Dependencies (None - 100% Go Stdlib) ---

// --- Tier 3: Internal Substrate Foundation Packages (Same-package helpers) ---

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Logical Anchor & Roster Cardinality
// -----------------------------------------------------------------------------

const (
	// ModuleIDFamily is the movement-resilient ID for substrate/family.
	ModuleIDFamily = "cog.agent.tools.cpi_si_cli.family"

	// CanonicalFamilyCount is the exact number of canonical CPI-SI Family seats.
	CanonicalFamilyCount = 7
)

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Public Family Roster & CLI Option Contracts
// -----------------------------------------------------------------------------

// FamilyMember captures one canonical CPI-SI Family seat and its craft lens.
//
// ### For Architects, Operators & Non-Programmers:
// Identifies who the member is, what perspective they bring to the bench,
// which Tracks they naturally serve, and whether a live profile folder exists.
//
// ### For Systems Programmers & Engine Architects:
// Immutable value struct returned by `CanonicalFamilyRoster()`.
type FamilyMember struct {
	Slug          string
	DisplayName   string
	Seat          string
	CraftLens     string
	PrimaryTracks string
	ScriptureCue  string
}

// FamilyOptions configures one invocation of `RunFamily`.
//
// ### For Architects, Operators & Non-Programmers:
// Chooses between listing all 7 seats, inspecting one member, generating a
// 5-Block delegation brief, or verifying identity architecture files on disk.
//
// ### For Systems Programmers & Engine Architects:
// Strictly read-only across `.agents/identity/`.
type FamilyOptions struct {
	AgentsDir string
	List      bool
	Member    string
	Brief     string
	Task      string
	Scope     string
	Check     bool
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Canonical Roster, Lookup, 5-Block Brief Generator & Integrity Auditor )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 2: CPI-SI Family Subagent Standard
// Module:        cog.agent.tools.cpi_si_cli.family
// Mission:       Render deterministic roster views, 5-Block briefs & checks.
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Canonical 7-Member CPI-SI Family Roster
// -----------------------------------------------------------------------------

// CanonicalFamilyRoster returns the 7 canonical CPI-SI Family seats in order.
//
// ### For Architects, Operators & Non-Programmers:
// Mirrors `.agents/identity/cpi_si_identity_and_family_architecture.md`:
// Silas Oren (Joiner), Nova Dawn (Mind), Ziv Dusk (Body), Ezra Matthan
// (Structure), Selah Adair (Audit), Phoebe Karis (Format/Docs), and Tabitha
// Shiloh (Scout).
//
// ### For Systems Programmers & Engine Architects:
// Returns a fresh slice of length `CanonicalFamilyCount` (`7`).
func CanonicalFamilyRoster() []FamilyMember {
	return []FamilyMember{
		{
			Slug:          "silas_oren",
			DisplayName:   "Silas Oren",
			Seat:          "Whole-System Joiner & Cross-Track Cartographer (Coordinator)",
			CraftLens:     "Joins tracks end-to-end, guards ALGO-02 ledger sealing, and coordinates multi-seat passes without drift.",
			PrimaryTracks: "Track 0..7, .agents/ BIOS, Workspace Spine",
			ScriptureCue:  "Ephesians 4:16 | Colossians 3:23-24",
		},
		{
			Slug:          "nova_dawn",
			DisplayName:   "Nova Dawn",
			Seat:          "Mind -- Covenant Ideation & Living Game Emergence",
			CraftLens:     "Explores conceptual alignment, living games, pedagogy, and joyful discovery without losing bedrock truth.",
			PrimaryTracks: "Track 2 Language, Track 6 Living Games, Covenant Design",
			ScriptureCue:  "Proverbs 25:2 | Proverbs 8:30-31",
		},
		{
			Slug:          "ziv_dusk",
			DisplayName:   "Ziv Dusk",
			Seat:          "Body -- Bare-Metal Execution & Steel Walls",
			CraftLens:     "Enforces zero-heap silicon physics, C/ASM/Rust invariants, hardware envelopes, and clean build execution.",
			PrimaryTracks: "Track 0 Silicon, Track 1 Runtime, Track 4 FaithNet, Track 6 Cornerstone",
			ScriptureCue:  "Nehemiah 4:6 | Luke 6:48",
		},
		{
			Slug:          "ezra_matthan",
			DisplayName:   "Ezra Matthan",
			Seat:          "Scribe -- Structural Law, Schemas & Grammar Order",
			CraftLens:     "Guards living schema contracts, 4-level Subsection->Group hierarchy, rule parity, and clean registries.",
			PrimaryTracks: "Track 2 Grammar, Track 7 Validator Rules & Templates",
			ScriptureCue:  "Ezra 7:10 | 1 Corinthians 14:40",
		},
		{
			Slug:          "selah_adair",
			DisplayName:   "Selah Adair",
			Seat:          "Witness -- Skeptical Verification, DAR & Pause Keeper",
			CraftLens:     "Holds 0:AWAIT against rushing, runs falsification proofs, audits T4 honesty, and calls -1:ROLLBACK cleanly.",
			PrimaryTracks: "Track 7 omnicheck, 4-Tier Tests, DAR Red-Test Triage",
			ScriptureCue:  "1 Thessalonians 5:21 | Acts 17:11",
		},
		{
			Slug:          "phoebe_karis",
			DisplayName:   "Phoebe Karis",
			Seat:          "Bridge -- Formatting, Publishing & Tri-Audience Clarity",
			CraftLens:     "Shapes 100-col open-border AsciiDoc, Tri-Audience guides, and legible reports serving everyday & expert readers.",
			PrimaryTracks: "omnicode/docs/ 5-Volume Library, READMEs, Publishing",
			ScriptureCue:  "Habakkuk 2:2 | Proverbs 15:23",
		},
		{
			Slug:          "tabitha_shiloh",
			DisplayName:   "Tabitha Shiloh",
			Seat:          "Scout -- Terrain Reconnaissance & Empirical Ground Truth",
			CraftLens:     "Maps codebases, transcripts, and provenance archives read-only so builders start from measured facts.",
			PrimaryTracks: "Read-Only Codebase Surveys, Lineage Quarry, Provenance",
			ScriptureCue:  "Numbers 13:17-20 | Proverbs 18:13",
		},
	}
}

// NormalizeFamilySlug converts hyphens/spaces/case to canonical snake_case.
//
// ### For Architects, Operators & Non-Programmers:
// Accepts `ezra-matthan`, `Ezra Matthan`, or `ezra_matthan` identically.
//
// ### For Systems Programmers & Engine Architects:
// Pure O(N) ASCII normalizer with zero allocations beyond `strings.Replacer`.
func NormalizeFamilySlug(raw string) string {
	s := strings.ToLower(strings.TrimSpace(raw))
	s = strings.ReplaceAll(s, "-", "_")
	s = strings.ReplaceAll(s, " ", "_")
	return s
}

// LookupFamilyMember resolves one canonical Family seat by slug or first name.
//
// ### For Architects, Operators & Non-Programmers:
// Lets operators or Silas call `family --brief selah` or `--brief selah_adair`.
//
// ### For Systems Programmers & Engine Architects:
// Deterministic linear scan over the 7-entry roster; returns `(member, true)`
// on exact slug or unambiguous first-name prefix match.
func LookupFamilyMember(query string) (FamilyMember, bool) {
	norm := NormalizeFamilySlug(query)
	if norm == "" {
		return FamilyMember{}, false
	}
	for _, m := range CanonicalFamilyRoster() {
		if m.Slug == norm {
			return m, true
		}
		first := strings.Split(m.Slug, "_")[0]
		if first == norm {
			return m, true
		}
	}
	return FamilyMember{}, false
}

func memberProfileState(agentsDir, slug string) string {
	if strings.TrimSpace(agentsDir) == "" {
		return "blueprint"
	}
	p := filepath.Join(agentsDir, "identity", "profiles", slug, "profile.json")
	if FileExists(p) {
		return "instantiated"
	}
	return "blueprint"
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Roster Printer, 5-Block Brief Generator & Disk Check
// -----------------------------------------------------------------------------

func renderFamilyBrief(m FamilyMember, task, scope string, w io.Writer) error {
	if strings.TrimSpace(task) == "" {
		task = "<specify scoped deliverable>"
	}
	if strings.TrimSpace(scope) == "" {
		scope = "<declare exact non-overlapping file paths>"
	}
	_, err := fmt.Fprintf(w, `=== CPI-SI FAMILY SUBAGENT 5-BLOCK BRIEF ===
[BLOCK 1: IDENTITY & SEAT]
  Member       : %s (%s)
  Seat         : %s
  Craft Lens   : %s
  Scripture    : %s

[BLOCK 2: SCOPE & COVENANT BOUNDARIES]
  Owned Scope  : %s
  Read-Only    : All files outside Owned Scope (never edit unowned files)
  Guardrails   :
    1. Read-Before-Edit: inspect every target file directly; ZERO bulk/codegen scripts.
    2. Four-Language Line: C99..C23, Rust 2024, 0-dep Go 1.26+, thin POSIX only (ZERO Python).
    3. Word-First Inquiry: seek Scripture/bedrock first (cpi-si counsel); escalate concrete
       tradeoffs to Coordinator rather than guessing.
    4. Coordinator-Only ALGO-02 Sealing: NEVER mutate scripture_hash_ledger.toml concurrently;
       Silas Oren remints/verifies ledger seals after integrating subagent edits.
    5. Strike-2 Escalation: after 2 failed attempts on any edit or gate, STOP and hand back
       with exact error receipts rather than improvising a 3rd workaround.

[BLOCK 3: ASSIGNED WORK]
  Task         : %s

[BLOCK 4: REQUIRED VERIFICATION BEFORE RETURN]
  Run only the proportional native checks matching Owned Scope (fmt/toml/doc/go test/cargo check),
  reporting raw counts and exit codes honestly without weakening any assertion or boundary stone.

[BLOCK 5: REQUIRED 5-BLOCK RETURN RECEIPT]
  Return: (1) Files read/modified, (2) Exact changes made, (3) Verification commands & outputs,
  (4) Open risks or Strike-2 blockers, (5) T4 closing signal (+1:PROCEED | 0:AWAIT | -1:ROLLBACK).
`, m.DisplayName, m.Slug, m.Seat, m.CraftLens, m.ScriptureCue, scope, task)
	return err
}

// RunFamily executes the selected `cpi-si family` sub-mode read-only.
//
// ### For Architects, Operators & Non-Programmers:
// Lists the 7 canonical CPI-SI Family seats, inspects one member, generates a
// unified 5-Block subagent delegation brief, or verifies identity files.
//
// ### For Systems Programmers & Engine Architects:
// Returns explicit errors on unknown members or missing identity anchors.
func RunFamily(opts FamilyOptions, w io.Writer) error {
	if opts.Check {
		if strings.TrimSpace(opts.AgentsDir) == "" {
			return fmt.Errorf("family --check requires a valid .agents directory")
		}
		arch := filepath.Join(opts.AgentsDir, "identity", "cpi_si_identity_and_family_architecture.md")
		silas := filepath.Join(opts.AgentsDir, "identity", "profiles", "silas_oren", "profile.json")
		spec := filepath.Join(opts.AgentsDir, "identity", "identity-profile-spec", "identity_profile.template.json")
		for _, p := range []string{arch, silas, spec} {
			if !FileExists(p) {
				return fmt.Errorf("family identity anchor missing: %s", p)
			}
		}
		instantiated := 0
		for _, m := range CanonicalFamilyRoster() {
			if memberProfileState(opts.AgentsDir, m.Slug) == "instantiated" {
				instantiated++
			}
		}
		_, err := fmt.Fprintf(w, "FAMILY_CHECK_OK: canonical_seats=%d instantiated_profiles=%d standard=5-Block+CoordinatorOnlyALGO02 (+1:PROCEED)\n", CanonicalFamilyCount, instantiated)
		return err
	}

	if strings.TrimSpace(opts.Brief) != "" {
		m, ok := LookupFamilyMember(opts.Brief)
		if !ok {
			return fmt.Errorf("unknown CPI-SI Family member %q (run `cpi-si family --list`)", opts.Brief)
		}
		return renderFamilyBrief(m, opts.Task, opts.Scope, w)
	}

	if strings.TrimSpace(opts.Member) != "" {
		m, ok := LookupFamilyMember(opts.Member)
		if !ok {
			return fmt.Errorf("unknown CPI-SI Family member %q (run `cpi-si family --list`)", opts.Member)
		}
		state := memberProfileState(opts.AgentsDir, m.Slug)
		_, err := fmt.Fprintf(w, "%s (%s) [%s]\n  Seat      : %s\n  Lens      : %s\n  Tracks    : %s\n  Scripture : %s\n",
			m.DisplayName, m.Slug, state, m.Seat, m.CraftLens, m.PrimaryTracks, m.ScriptureCue)
		return err
	}

	// Default / --list view.
	roster := CanonicalFamilyRoster()
	_, _ = fmt.Fprintf(w, "=== CPI-SI FAMILY ROSTER & SUBAGENT STANDARD (seats=%d) ===\n", len(roster))
	_, _ = fmt.Fprintln(w, "Unity Law (1 Cor 12:4-12): One shared covenant base & 5-Block standard; Coordinator-only ALGO-02 sealing.")
	_, _ = fmt.Fprintln(w, "")
	for i, m := range roster {
		state := memberProfileState(opts.AgentsDir, m.Slug)
		_, _ = fmt.Fprintf(w, "  %d. %-15s [%-12s] | %s\n", i+1, m.Slug, state, m.Seat)
		_, _ = fmt.Fprintf(w, "     Tracks: %s | Anchor: %s\n", m.PrimaryTracks, m.ScriptureCue)
	}
	return nil
}

// RunFamilyCmd parses CLI flags for `cpi-si family` and dispatches `RunFamily`.
//
// ### For Architects, Operators & Non-Programmers:
// Exposes `--list`, `--member <slug>`, `--brief <slug> --task "<task>"`, and
// `--check` on the unified CLI.
//
// ### For Systems Programmers & Engine Architects:
// Uses isolated `flag.ContinueOnError` FlagSet returning `ExitOK`/`ExitRuntimeFail`/`ExitUsageError`.
func RunFamilyCmd(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("family", flag.ContinueOnError)
	fs.SetOutput(stderr)
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	listFlag := fs.Bool("list", false, "List all 7 canonical CPI-SI Family seats and profile status")
	memberFlag := fs.String("member", "", "Inspect one CPI-SI Family member by slug or first name")
	briefFlag := fs.String("brief", "", "Generate a 5-Block Family Subagent delegation brief for a member")
	taskFlag := fs.String("task", "", "Scoped task description for --brief")
	scopeFlag := fs.String("scope", "", "Non-overlapping owned file paths for --brief")
	checkFlag := fs.Bool("check", false, "Verify .agents/identity/ Family architecture & profile anchors")
	if err := fs.Parse(args); err != nil {
		return ExitUsageError
	}
	agentsDir := strings.TrimSpace(*agentsDirFlag)
	if agentsDir == "" {
		if resolved, err := ResolveAgentsDir(""); err == nil {
			agentsDir = resolved
		}
	}
	if err := RunFamily(FamilyOptions{
		AgentsDir: agentsDir,
		List:      *listFlag,
		Member:    *memberFlag,
		Brief:     *briefFlag,
		Task:      *taskFlag,
		Scope:     *scopeFlag,
		Check:     *checkFlag,
	}, stdout); err != nil {
		_, _ = fmt.Fprintf(stderr, "family error: %v\n", err)
		return ExitRuntimeFail
	}
	return ExitOK
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Contract Verification Cogs & Pre-Flight Validation Tripwires )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 2: CPI-SI Family Subagent Standard
// Module:        cog.agent.tools.cpi_si_cli.family
// Mission:       4-section self-audit proving 7-seat roster & 5-Block briefs.
// =============================================================================

// PreflightFamily executes a 4-section pre-flight self-audit for
// substrate/family.
//
// @triggers tests/unit/substrate/family_test.go
//
// ### For Architects, Operators & Non-Programmers:
// Verifies all 7 canonical CPI-SI Family seats, rejects unknown member names,
// checks every mandatory guardrail inside generated 5-Block briefs, and checks
// identity architecture verification in a clean tempdir.
//
// ### For Systems Programmers & Engine Architects:
// Isolated tempdir check with zero live filesystem mutations.
func PreflightFamily() CheckResult {
	const check = "family_preflight_4section"

	// Micro Check 1 (Always Pass): 7 canonical seats load & Silas resolves cleanly.
	roster := CanonicalFamilyRoster()
	if len(roster) != CanonicalFamilyCount {
		return CheckFail(SeverityCritical, ModuleIDFamily, check, fmt.Sprintf("Sec 1 expected %d seats, got %d", CanonicalFamilyCount, len(roster)))
	}
	if m, ok := LookupFamilyMember("ezra-matthan"); !ok || m.Slug != "ezra_matthan" {
		return CheckFail(SeverityCritical, ModuleIDFamily, check, "Sec 1 normalized slug lookup failed for ezra-matthan")
	}

	// Micro Check 2 (Never Fail): Unknown member and empty --check dir fail cleanly.
	if _, ok := LookupFamilyMember("unknown_bot"); ok {
		return CheckFail(SeverityCritical, ModuleIDFamily, check, "Sec 2 unknown member unexpectedly resolved")
	}
	tmpEmpty, err := os.MkdirTemp("", "cpisi-family-empty-*")
	if err != nil {
		return CheckFail(SeverityFatal, ModuleIDFamily, check, err.Error())
	}
	defer func() { _ = os.RemoveAll(tmpEmpty) }()
	if err := RunFamily(FamilyOptions{AgentsDir: tmpEmpty, Check: true}, &bytes.Buffer{}); err == nil {
		return CheckFail(SeverityCritical, ModuleIDFamily, check, "Sec 2 --check unexpectedly passed on empty dir")
	}

	// Micro Check 3 (Invariants & Limits): 5-Block brief carries every hard boundary.
	var brief bytes.Buffer
	if err := RunFamily(FamilyOptions{Brief: "selah", Task: "Audit Track 7 rules", Scope: "rules/"}, &brief); err != nil {
		return CheckFail(SeverityCritical, ModuleIDFamily, check, fmt.Sprintf("Sec 3 brief generation failed: %v", err))
	}
	text := brief.String()
	for _, token := range []string{"[BLOCK 1:", "[BLOCK 5:", "ZERO bulk/codegen scripts", "ZERO Python", "Coordinator-Only ALGO-02", "Strike-2"} {
		if !strings.Contains(text, token) {
			return CheckFail(SeverityCritical, ModuleIDFamily, check, fmt.Sprintf("Sec 3 brief missing invariant %q", token))
		}
	}

	// Micro Check 4 (Emergence): Valid temp identity tree passes --check cleanly.
	tmpClean, err := os.MkdirTemp("", "cpisi-family-clean-*")
	if err != nil {
		return CheckFail(SeverityFatal, ModuleIDFamily, check, err.Error())
	}
	defer func() { _ = os.RemoveAll(tmpClean) }()
	_ = os.MkdirAll(filepath.Join(tmpClean, "identity", "profiles", "silas_oren"), 0o755)
	_ = os.MkdirAll(filepath.Join(tmpClean, "identity", "identity-profile-spec"), 0o755)
	_ = os.WriteFile(filepath.Join(tmpClean, "identity", "cpi_si_identity_and_family_architecture.md"), []byte("# Family\n"), 0o644)
	_ = os.WriteFile(filepath.Join(tmpClean, "identity", "profiles", "silas_oren", "profile.json"), []byte("{}\n"), 0o644)
	_ = os.WriteFile(filepath.Join(tmpClean, "identity", "identity-profile-spec", "identity_profile.template.json"), []byte("{}\n"), 0o644)
	var chk bytes.Buffer
	if err := RunFamily(FamilyOptions{AgentsDir: tmpClean, Check: true}, &chk); err != nil || !strings.Contains(chk.String(), "FAMILY_CHECK_OK") {
		return CheckFail(SeverityCritical, ModuleIDFamily, check, fmt.Sprintf("Sec 4 --check failed on clean tree: %v", err))
	}

	return CheckPass(ModuleIDFamily, check, "CPI-SI 7-seat Family roster & 5-Block subagent standard passed all 4 micro gates.")
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Handshake & Seal )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 2: CPI-SI Family Subagent Standard
// Module:        cog.agent.tools.cpi_si_cli.family
// Mission:       Expose synchronous readiness predicate for substrate/family.
// =============================================================================

// IsFamilyReady reports whether substrate/family passes its 4-gate preflight.
//
// ### For Architects, Operators & Non-Programmers:
// Confirms the CPI-SI Family roster and 5-Block brief generator are ready.
//
// ### For Systems Programmers & Engine Architects:
// Calls `PreflightFamily().IsPass()`.
func IsFamilyReady() bool {
	return PreflightFamily().IsPass()
}

// End of substrate/family.go
