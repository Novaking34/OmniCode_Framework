// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Identity, Provenance, Scaling Telemetry & Architectural Boundaries )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          tests/unit/substrate/counsel_test.go
// @id            test.unit.substrate.counsel
// @layer         Layer 4: Tier-2 Unit Verification Suite (Word-First Counsel)
// @archetype     verification_suite | unit_isolation
// @version       0.2.0-dev
// @interface_rev Rev 5
// @created       2026-12-23
// @updated       2026-12-23
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        CPI-SI Portable Cognitive BIOS CLI & Substrate Tooling
// @role          Strict 1:1 Tier-2 4-Section Unit Suite for substrate/counsel.go
// @maturity      Rev 5 Operational Baseline | v0.2.0-dev URUO Stage 7
// @chassis       zero-external-deps | 4-Step Word-First & SELAH_DEFER tests
// @scale         O(1) deterministic protocol + offline/sandbox fixture checks
// @seams         in: substrate, tests/common | target: substrate/counsel.go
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
	"strings"
	"testing"
)

// --- Tier 2: External Library Dependencies (None - 100% Go Stdlib) ---

// --- Tier 3: Internal Substrate Foundation Packages ---
import (
	"github.com/CreativeWorkzStudio/cpi-si-cli/substrate"
	"github.com/CreativeWorkzStudio/cpi-si-cli/tests/common"
)

const counselUnitSuiteName = "Tier 2 Unit: cog.agent.tools.cpi_si_cli.counsel"

// =============================================================================
// BLOCK 3: BODY BLOCK / FOUR-SECTION ONTOLOGICAL TEST SUITE
// =============================================================================

// --- Section 1: Always Pass (4-Step Word-First Loop & Offline Render) ---

func TestCounselUnit_Sec1_CanonicalFourStepLoopAndOfflineRender(t *testing.T) {
	steps := substrate.CanonicalWordFirstLoop()
	if len(steps) != 4 {
		t.Fatalf("[SEC 1] expected 4 Word-First steps, got %d", len(steps))
	}
	for i, s := range steps {
		if s.Number != i+1 || s.Name == "" || s.Action == "" || s.Anchor == "" {
			t.Fatalf("[SEC 1] malformed step %d: %+v", i, s)
		}
	}

	var buf bytes.Buffer
	err := substrate.RunCounsel(substrate.CounselOptions{
		Topic:       "living schema templates",
		OfflineOnly: true,
	}, &buf)
	if err != nil {
		t.Fatalf("[SEC 1] offline RunCounsel failed: %v", err)
	}
	out := buf.String()
	for _, want := range []string{"Seek the Word First", "Inspect Substrate", "SELAH_DEFER", "Ask Concrete Specifics Only", "living schema templates"} {
		if !strings.Contains(out, want) {
			t.Fatalf("[SEC 1] offline counsel output missing %q:\n%s", want, out)
		}
	}
}

// --- Section 2: Never Fail (Reject Missing Anchors & Bad CLI Flags) ---

func TestCounselUnit_Sec2_RejectsMissingAnchorsAndBadFlags(t *testing.T) {
	if err := substrate.RunCounsel(substrate.CounselOptions{AgentsDir: "", Check: true}, &bytes.Buffer{}); err == nil {
		t.Fatalf("[SEC 2] expected error on empty AgentsDir with --check")
	}
	if err := substrate.RunCounsel(substrate.CounselOptions{AgentsDir: t.TempDir(), Check: true}, &bytes.Buffer{}); err == nil {
		t.Fatalf("[SEC 2] expected error on missing covenant anchor in empty tempdir")
	}
	var out, errBuf bytes.Buffer
	if code := substrate.RunCounselCmd([]string{"--bogus-counsel-flag"}, &out, &errBuf); code != substrate.ExitUsageError {
		t.Fatalf("[SEC 2] expected ExitUsageError (%d), got %d", substrate.ExitUsageError, code)
	}
}

// --- Section 3: Invariants & Limits (Immutable Loop & SELAH_DEFER Boundary) ---

func TestCounselUnit_Sec3_ImmutabilityAndSelahDeferInvariants(t *testing.T) {
	first := substrate.CanonicalWordFirstLoop()
	first[0].Name = "MUTATED"
	second := substrate.CanonicalWordFirstLoop()
	if second[0].Name != "Seek the Word First" {
		t.Fatalf("[SEC 3] CanonicalWordFirstLoop leaked mutable backing slice")
	}
	if !strings.Contains(second[0].Action, "omnicheck seal --study") {
		t.Fatalf("[SEC 3] Step 1 must anchor omnicheck seal --study")
	}
	if !strings.Contains(second[2].Anchor, "SELAH_DEFER") {
		t.Fatalf("[SEC 3] Step 3 must anchor SELAH_DEFER boundary")
	}
}

// --- Section 4: Emergence (Clean BIOS Check, CLI Dispatch, Preflight & Ready) ---

func TestCounselUnit_Sec4_CleanBIOSCheckPreflightAndReadiness(t *testing.T) {
	agents := common.BuildMinimalCleanSubstrate(t)
	var out, errBuf bytes.Buffer
	if code := substrate.RunCounselCmd([]string{"--agents-dir", agents, "--check"}, &out, &errBuf); code != substrate.ExitOK || !strings.Contains(out.String(), "COUNSEL_CHECK_OK") {
		t.Fatalf("[SEC 4] counsel --check failed code=%d out=%s err=%s", code, out.String(), errBuf.String())
	}
	out.Reset()
	if code := substrate.RunCounselCmd([]string{"--agents-dir", agents, "--offline", "--topic", "stewardship"}, &out, &errBuf); code != substrate.ExitOK || !strings.Contains(out.String(), "COUNSEL_STATUS:") {
		t.Fatalf("[SEC 4] counsel --offline failed code=%d out=%s err=%s", code, out.String(), errBuf.String())
	}
	common.AssertCheckPass(t, substrate.PreflightCounsel(), "PreflightCounsel")
	if !substrate.IsCounselReady() {
		t.Fatalf("[SEC 4] IsCounselReady returned false")
	}
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// =============================================================================

func TestCounselUnit_Block4_SuiteSummaryAudit(t *testing.T) {
	t.Logf("%s: 4-Step Word-First Inquiry Loop & SELAH_DEFER boundary verified.", counselUnitSuiteName)
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// =============================================================================
// End of tests/unit/substrate/counsel_test.go
