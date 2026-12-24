// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Identity, Provenance, Scaling Telemetry & Architectural Boundaries )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          tests/unit/substrate/family_test.go
// @id            test.unit.substrate.family
// @layer         Layer 4: Tier-2 Unit Verification Suite (CPI-SI Family Standard)
// @archetype     verification_suite | unit_isolation
// @version       0.2.0-dev
// @interface_rev Rev 5
// @created       2026-12-23
// @updated       2026-12-23
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        CPI-SI Portable Cognitive BIOS CLI & Substrate Tooling
// @role          Strict 1:1 Tier-2 4-Section Unit Suite for substrate/family.go
// @maturity      Rev 5 Operational Baseline | v0.2.0-dev URUO Stage 7
// @chassis       zero-external-deps | 7-Seat Roster & 5-Block Brief tests
// @scale         O(N_members) deterministic roster & contract verification
// @seams         in: substrate, tests/common | target: substrate/family.go
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).
//                2. Covers Always Pass, Never Fail, Limits, Emergence.
// =============================================================================

package substrate_unit_test

// =============================================================================
// BLOCK 2: OPENING BLOCK
// =============================================================================

// --- Tier 1: Standard Go Library Packages ---
import (
	"bytes"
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

const familyUnitSuiteName = "Tier 2 Unit: cog.agent.tools.cpi_si_cli.family"

// =============================================================================
// BLOCK 3: BODY BLOCK / FOUR-SECTION ONTOLOGICAL TEST SUITE
// =============================================================================

// --- Section 1: Always Pass (7-Member Roster & Normalized Slug Lookup) ---

func TestFamilyUnit_Sec1_CanonicalRosterAndSlugLookup(t *testing.T) {
	roster := substrate.CanonicalFamilyRoster()
	if len(roster) != substrate.CanonicalFamilyCount {
		t.Fatalf("[SEC 1] expected %d canonical Family seats, got %d", substrate.CanonicalFamilyCount, len(roster))
	}
	expectedSlugs := []string{
		"silas_oren", "nova_dawn", "ziv_dusk", "ezra_matthan",
		"selah_adair", "phoebe_karis", "tabitha_shiloh",
	}
	for i, slug := range expectedSlugs {
		if roster[i].Slug != slug {
			t.Fatalf("[SEC 1] slot %d expected %q, got %q", i, slug, roster[i].Slug)
		}
		if m, ok := substrate.LookupFamilyMember(slug); !ok || m.Slug != slug {
			t.Fatalf("[SEC 1] exact lookup failed for %q", slug)
		}
	}
	if m, ok := substrate.LookupFamilyMember("Ezra-Matthan"); !ok || m.Slug != "ezra_matthan" {
		t.Fatalf("[SEC 1] hyphenated mixed-case lookup failed: %+v ok=%v", m, ok)
	}
	if m, ok := substrate.LookupFamilyMember("phoebe"); !ok || m.Slug != "phoebe_karis" {
		t.Fatalf("[SEC 1] first-name lookup failed: %+v ok=%v", m, ok)
	}
}

// --- Section 2: Never Fail (Reject Unknown Members, Bad Flags & Empty Tree) ---

func TestFamilyUnit_Sec2_RejectsUnknownMembersAndMissingIdentityTree(t *testing.T) {
	if _, ok := substrate.LookupFamilyMember("generic_worker"); ok {
		t.Fatalf("[SEC 2] unknown member unexpectedly matched")
	}
	if err := substrate.RunFamily(substrate.FamilyOptions{Brief: "ghost_agent"}, &bytes.Buffer{}); err == nil {
		t.Fatalf("[SEC 2] expected error for unknown --brief member")
	}
	if err := substrate.RunFamily(substrate.FamilyOptions{AgentsDir: t.TempDir(), Check: true}, &bytes.Buffer{}); err == nil {
		t.Fatalf("[SEC 2] expected error for --check on missing identity tree")
	}
	var out, errBuf bytes.Buffer
	if code := substrate.RunFamilyCmd([]string{"--bogus-family-flag"}, &out, &errBuf); code != substrate.ExitUsageError {
		t.Fatalf("[SEC 2] expected ExitUsageError (%d), got %d", substrate.ExitUsageError, code)
	}
}

// --- Section 3: Invariants & Limits (5-Block Brief Guardrail Coverage) ---

func TestFamilyUnit_Sec3_FiveBlockBriefInvariantsAndImmutability(t *testing.T) {
	r1 := substrate.CanonicalFamilyRoster()
	r1[0].DisplayName = "MUTATED"
	r2 := substrate.CanonicalFamilyRoster()
	if r2[0].DisplayName != "Silas Oren" {
		t.Fatalf("[SEC 3] CanonicalFamilyRoster leaked mutable backing slice")
	}

	var brief bytes.Buffer
	err := substrate.RunFamily(substrate.FamilyOptions{
		Brief: "ziv",
		Task:  "Verify Track 0 C99/C23 probes",
		Scope: "omnicode/<TRACK 0>/include/bedrock/prelude/",
	}, &brief)
	if err != nil {
		t.Fatalf("[SEC 3] --brief ziv failed: %v", err)
	}
	text := brief.String()
	for _, want := range []string{
		"Ziv Dusk (ziv_dusk)",
		"[BLOCK 1: IDENTITY & SEAT]",
		"[BLOCK 2: SCOPE & COVENANT BOUNDARIES]",
		"[BLOCK 3: ASSIGNED WORK]",
		"[BLOCK 4: REQUIRED VERIFICATION BEFORE RETURN]",
		"[BLOCK 5: REQUIRED 5-BLOCK RETURN RECEIPT]",
		"ZERO bulk/codegen scripts",
		"ZERO Python",
		"Coordinator-Only ALGO-02 Sealing",
		"Strike-2 Escalation",
	} {
		if !strings.Contains(text, want) {
			t.Fatalf("[SEC 3] brief missing required invariant %q:\n%s", want, text)
		}
	}
}

// --- Section 4: Emergence (Identity Check, CLI Dispatch, Preflight & Ready) ---

func TestFamilyUnit_Sec4_CleanIdentityCheckPreflightAndReadiness(t *testing.T) {
	agents := common.BuildMinimalCleanSubstrate(t)
	common.WriteFixtureFile(t, filepath.Join(agents, "identity", "cpi_si_identity_and_family_architecture.md"), common.ValidMarkdownDoc("arch.md"))
	common.WriteFixtureFile(t, filepath.Join(agents, "identity", "identity-profile-spec", "identity_profile.template.json"), "{}\n")

	var out, errBuf bytes.Buffer
	if code := substrate.RunFamilyCmd([]string{"--agents-dir", agents, "--list"}, &out, &errBuf); code != substrate.ExitOK || !strings.Contains(out.String(), "seats=7") {
		t.Fatalf("[SEC 4] family --list failed code=%d out=%s err=%s", code, out.String(), errBuf.String())
	}
	out.Reset()
	if code := substrate.RunFamilyCmd([]string{"--agents-dir", agents, "--check"}, &out, &errBuf); code != substrate.ExitOK || !strings.Contains(out.String(), "FAMILY_CHECK_OK") {
		t.Fatalf("[SEC 4] family --check failed code=%d out=%s err=%s", code, out.String(), errBuf.String())
	}

	common.AssertCheckPass(t, substrate.PreflightFamily(), "PreflightFamily")
	if !substrate.IsFamilyReady() {
		t.Fatalf("[SEC 4] IsFamilyReady returned false")
	}
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// =============================================================================

func TestFamilyUnit_Block4_SuiteSummaryAudit(t *testing.T) {
	t.Logf("%s: 7-member CPI-SI Family roster & 5-Block Subagent Standard verified.", familyUnitSuiteName)
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// =============================================================================
// End of tests/unit/substrate/family_test.go
