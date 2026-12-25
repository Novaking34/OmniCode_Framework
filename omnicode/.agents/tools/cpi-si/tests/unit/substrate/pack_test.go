// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Identity, Provenance, Scaling Telemetry & Architectural Boundaries )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          tests/unit/substrate/pack_test.go
// @id            test.unit.substrate.pack
// @layer         Layer 4: Tier-2 Unit Verification Suite (Knowledge Pack Export)
// @archetype     verification_suite | unit_isolation
// @version       0.2.0-dev
// @interface_rev Rev 5
// @created       2026-11-28
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        CPI-SI Portable Cognitive BIOS CLI & Substrate Tooling
// @role          Strict 1:1 Tier-2 4-Section Unit Suite for substrate/pack.go
// @maturity      Rev 5 Operational Baseline | Tier 0 Ecosystem Bridge
// @chassis       zero-external-deps | Isolated SHA-256 & Quarantine Pack Tests
// @scale         O(N_fixture_docs) deterministic export tests
// @seams         in: substrate, tests/common | target: substrate/pack.go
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
	"encoding/json"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

// --- Tier 2: External Library Dependencies (None - 100% Go Stdlib) ---

// --- Tier 3: Internal Substrate Foundation Packages ---
import (
	"github.com/CreativeWorkzStudio/cpi-si-cli/substrate"
	"github.com/CreativeWorkzStudio/cpi-si-cli/tests/common"
)

const packUnitSuiteName = "Tier 2 Unit: cog.agent.tools.cpi_si_cli.pack"

// =============================================================================
// BLOCK 3: BODY BLOCK / FOUR-SECTION ONTOLOGICAL TEST SUITE
// =============================================================================

// --- Section 1: Always Pass (Nominal BIOS + Optional Repo Packet Export) ---

func TestPackUnit_Sec1_ExportsCuratedPacketsAndManifest(t *testing.T) {
	repo := t.TempDir()
	agents := common.BuildMinimalCleanSubstrate(t)
	common.WriteFixtureFile(t, filepath.Join(agents, "identity", "profiles", "silas_oren", "journals", "journal_009.md"), "# Journal 009\n")
	common.WriteFixtureFile(t, filepath.Join(agents, "plans", "active", "offshoot.md"), "# Plan\n")
	common.WriteFixtureFile(t, filepath.Join(agents, "reports", "reports_charter.md"), "# Reports\n")
	common.WriteFixtureFile(t, filepath.Join(agents, "games", "registry.toml"), "[schema]\ngame_count = 1\n")
	common.WriteFixtureFile(t, filepath.Join(agents, "games", "great_and_small.md"), "# Great and Small\n")
	common.WriteFixtureFile(t, filepath.Join(agents, "language", "reference", "SYNTAX.md"), "# Syntax\n")
	common.WriteFixtureFile(t, filepath.Join(agents, "language", "reference", "TERMINOLOGY.md"), "# Terminology\n")
	common.WriteFixtureFile(t, filepath.Join(agents, "language", "reference", "GRAMMAR.md"), "# Grammar\n")
	common.WriteFixtureFile(t, filepath.Join(repo, "docs", "KEYWORD.md"), "# Keywords\n")
	common.WriteFixtureFile(t, filepath.Join(repo, "docs", "GRAMMAR.md"), "# Grammar\n")
	common.WriteFixtureFile(t, filepath.Join(repo, ".links", "README.md"), "# Visual Atlas\n")
	common.WriteFixtureFile(t, filepath.Join(repo, ".links", "01_clean_room_track0_bedrock.md"), "# Track 0 Atlas\n")

	out := filepath.Join(t.TempDir(), "knowledge_pack")
	var log bytes.Buffer
	manifest, err := substrate.RunPack(substrate.PackOptions{
		AgentsDir: agents,
		RepoRoot:  repo,
		OutDir:    out,
	}, &log)
	if err != nil {
		t.Fatalf("[SEC 1] RunPack failed unexpectedly: %v", err)
	}
	if len(manifest.Packets) < 7 || !strings.Contains(log.String(), "CPI_SI_KNOWLEDGE_PACK_OK") {
		t.Fatalf("[SEC 1] expected 7 packets & OK banner, got packets=%d log=\n%s", len(manifest.Packets), log.String())
	}

	rawManifest, err := os.ReadFile(filepath.Join(out, substrate.PackManifestName))
	if err != nil {
		t.Fatalf("[SEC 1] missing manifest JSON: %v", err)
	}
	var decoded substrate.PackManifest
	if err := json.Unmarshal(rawManifest, &decoded); err != nil {
		t.Fatalf("[SEC 1] invalid manifest JSON: %v", err)
	}
	if decoded.TotalSources != manifest.TotalSources || len(decoded.Packets) != len(manifest.Packets) {
		t.Fatalf("[SEC 1] manifest disk parity mismatch")
	}
	foundOuterGrammar := false
	foundLinksAtlas := false
	for _, p := range decoded.Packets {
		for _, src := range p.Sources {
			if src == "repo/docs/GRAMMAR.md" {
				foundOuterGrammar = true
			}
			if src == "repo/.links/README.md" {
				foundLinksAtlas = true
			}
		}
	}
	if !foundOuterGrammar {
		t.Fatalf("[SEC 1] expected repo/docs/GRAMMAR.md in pack manifest sources")
	}
	if !foundLinksAtlas {
		t.Fatalf("[SEC 1] expected repo/.links/README.md in pack manifest sources")
	}
}

// --- Section 2: Never Fail (OutDir Containment & Secret/Draft Quarantine) ---

func TestPackUnit_Sec2_RejectsUnsafeOutDirAndQuarantinesSecrets(t *testing.T) {
	agents := common.BuildMinimalCleanSubstrate(t)
	common.WriteFixtureFile(t, filepath.Join(agents, ".env"), "API_TOKEN=ULTRA_SECRET_DO_NOT_EXPORT\n")
	common.WriteFixtureFile(t, filepath.Join(agents, "plans", "active", ".env.local"), "LEAK=YES\n")
	common.WriteFixtureFile(t, filepath.Join(agents, "language", "scripture.rs"), "// private scripture engine\n")
	common.WriteFixtureFile(t, filepath.Join(agents, "language", "cipher.rs"), "// private local cipher engine\n")
	common.WriteFixtureFile(t, filepath.Join(agents, "identity", "_INCOMING", "draft.md"), "# private incoming\n")

	if _, err := substrate.BuildPack(substrate.PackOptions{AgentsDir: agents, OutDir: agents}); err == nil {
		t.Fatalf("[SEC 2] expected error when OutDir == AgentsDir")
	}
	if _, err := substrate.BuildPack(substrate.PackOptions{AgentsDir: agents, OutDir: filepath.Join(agents, "nested_pack")}); err == nil {
		t.Fatalf("[SEC 2] expected error when OutDir sits inside AgentsDir")
	}

	out := t.TempDir()
	manifest, err := substrate.BuildPack(substrate.PackOptions{AgentsDir: agents, OutDir: out})
	if err != nil {
		t.Fatalf("[SEC 2] BuildPack on quarantined fixture failed: %v", err)
	}
	if manifest.DeniedSkipped < 5 {
		t.Fatalf("[SEC 2] expected >=5 denied entries skipped, got %d", manifest.DeniedSkipped)
	}
	for _, rec := range manifest.Packets {
		raw, err := os.ReadFile(filepath.Join(out, rec.Name))
		if err != nil {
			t.Fatal(err)
		}
		txt := string(raw)
		if strings.Contains(txt, "ULTRA_SECRET_DO_NOT_EXPORT") ||
			strings.Contains(txt, "private scripture engine") ||
			strings.Contains(txt, "private incoming") ||
			strings.Contains(txt, "quick.md") {
			t.Fatalf("[SEC 2] quarantined or active-draft payload leaked into packet %s", rec.Name)
		}
	}
}

// --- Section 3: Invariants & Limits (Clamp, SHA-256 Stability & Chunking) ---

func TestPackUnit_Sec3_DeterminismClampsAndChunkSplitting(t *testing.T) {
	if substrate.ClampMaxPacketBytes(0) != substrate.DefaultMaxPacketBytes ||
		substrate.ClampMaxPacketBytes(1024) != substrate.MinMaxPacketBytes ||
		substrate.ClampMaxPacketBytes(99*1024*1024) != substrate.MaxMaxPacketBytes {
		t.Fatalf("[SEC 3] ClampMaxPacketBytes boundary invariants failed")
	}

	agents := common.BuildMinimalCleanSubstrate(t)
	payloadA := strings.Repeat("Balanced ternary packet telemetry check line A.\n", 280)
	payloadB := strings.Repeat("Balanced ternary packet telemetry check line B.\n", 280)
	common.WriteFixtureFile(t, filepath.Join(agents, "plans", "active", "part_a.md"), payloadA)
	common.WriteFixtureFile(t, filepath.Join(agents, "plans", "active", "part_b.md"), payloadB)

	out1 := filepath.Join(t.TempDir(), "run1")
	out2 := filepath.Join(t.TempDir(), "run2")
	m1, err := substrate.BuildPack(substrate.PackOptions{
		AgentsDir:      agents,
		OutDir:         out1,
		MaxPacketBytes: substrate.MinMaxPacketBytes,
	})
	if err != nil {
		t.Fatal(err)
	}
	m2, err := substrate.BuildPack(substrate.PackOptions{
		AgentsDir:      agents,
		OutDir:         out2,
		MaxPacketBytes: substrate.MinMaxPacketBytes,
	})
	if err != nil {
		t.Fatal(err)
	}

	if len(m1.Packets) != len(m2.Packets) {
		t.Fatalf("[SEC 3] packet count mismatch across runs: %d vs %d", len(m1.Packets), len(m2.Packets))
	}
	hasPart02 := false
	for i := range m1.Packets {
		if m1.Packets[i].SHA256 != m2.Packets[i].SHA256 || m1.Packets[i].Name != m2.Packets[i].Name {
			t.Fatalf("[SEC 3] non-deterministic hash/name at %d: %+v vs %+v", i, m1.Packets[i], m2.Packets[i])
		}
		if len(m1.Packets[i].SourceDigests) != m1.Packets[i].SourceCount || len(m1.Packets[i].SourceDigests) != len(m1.Packets[i].Sources) {
			t.Fatalf("[SEC 3] SourceDigests count mismatch at %s: %d vs %d", m1.Packets[i].Name, len(m1.Packets[i].SourceDigests), m1.Packets[i].SourceCount)
		}
		for j, dig := range m1.Packets[i].SourceDigests {
			if dig.Path != m1.Packets[i].Sources[j] || len(dig.SHA256) != 64 {
				t.Fatalf("[SEC 3] SourceDigest entry invalid at %s[%d]: %+v", m1.Packets[i].Name, j, dig)
			}
		}
		if strings.Contains(m1.Packets[i].Name, "04_plans_and_offshoots_part02.md") {
			hasPart02 = true
		}
	}
	if !hasPart02 {
		t.Fatalf("[SEC 3] expected 04_plans_and_offshoots_part02.md split packet under MinMaxPacketBytes")
	}
}

// --- Section 4: Emergence (Stale File Cleanup, Preflight & Readiness) ---

func TestPackUnit_Sec4_CleansStalePacketsPreflightAndReadiness(t *testing.T) {
	agents := common.BuildMinimalCleanSubstrate(t)
	out := t.TempDir()
	stale := filepath.Join(out, "02_silas_workshop_journals.md")
	common.WriteFixtureFile(t, stale, "# stale packet from prior run\n")

	if _, err := substrate.BuildPack(substrate.PackOptions{AgentsDir: agents, OutDir: out}); err != nil {
		t.Fatal(err)
	}
	if substrate.FileExists(stale) {
		t.Fatalf("[SEC 4] stale packet %s should have been cleared when bucket was empty", stale)
	}
	// Verify repeat BuildPack skips rewriting unchanged packets on disk (preserves mtime).
	pkt01 := filepath.Join(out, "01_bios_identity_and_host.md")
	pastTime := time.Date(2025, 1, 2, 3, 4, 5, 0, time.UTC)
	if err := os.Chtimes(pkt01, pastTime, pastTime); err != nil {
		t.Fatalf("[SEC 4] chtimes %s: %v", pkt01, err)
	}
	if _, err := substrate.BuildPack(substrate.PackOptions{AgentsDir: agents, OutDir: out}); err != nil {
		t.Fatal(err)
	}
	fi, err := os.Stat(pkt01)
	if err != nil {
		t.Fatalf("[SEC 4] stat %s: %v", pkt01, err)
	}
	if !fi.ModTime().Equal(pastTime) {
		t.Fatalf("[SEC 4] unchanged packet %s was unexpectedly rewritten (mtime=%v want=%v)", pkt01, fi.ModTime(), pastTime)
	}
	common.AssertCheckPass(t, substrate.PreflightPack(), "PreflightPack")
	if !substrate.IsPackReady() {
		t.Fatalf("[SEC 4] IsPackReady returned false")
	}
}

func TestPackUnit_Sec4_InputsCacheFastPathAndInvalidation(t *testing.T) {
	agents := common.BuildMinimalCleanSubstrate(t)
	out := t.TempDir()

	m1, err := substrate.BuildPack(substrate.PackOptions{AgentsDir: agents, OutDir: out})
	if err != nil {
		t.Fatalf("[SEC 4 CACHE] initial BuildPack failed: %v", err)
	}
	if m1.Coordinate != substrate.PackCoordinate {
		t.Fatalf("[SEC 4 CACHE] coordinate mismatch: got %q want %q", m1.Coordinate, substrate.PackCoordinate)
	}
	cachePath := filepath.Join(out, substrate.PackInputsCacheName)
	cacheStat1, err := os.Stat(cachePath)
	if err != nil {
		t.Fatalf("[SEC 4 CACHE] missing %s: %v", substrate.PackInputsCacheName, err)
	}
	manPath := filepath.Join(out, substrate.PackManifestName)
	manStat1, err := os.Stat(manPath)
	if err != nil {
		t.Fatalf("[SEC 4 CACHE] missing %s: %v", substrate.PackManifestName, err)
	}

	// Repeat run with unchanged inputs hits stat-fingerprint cache without rewriting outputs.
	m2, err := substrate.BuildPack(substrate.PackOptions{AgentsDir: agents, OutDir: out})
	if err != nil {
		t.Fatalf("[SEC 4 CACHE] cached BuildPack failed: %v", err)
	}
	if len(m2.Packets) != len(m1.Packets) || m2.Packets[0].SHA256 != m1.Packets[0].SHA256 {
		t.Fatalf("[SEC 4 CACHE] cached manifest diverged from initial build")
	}
	cacheStat2, err := os.Stat(cachePath)
	if err != nil || !cacheStat2.ModTime().Equal(cacheStat1.ModTime()) {
		t.Fatalf("[SEC 4 CACHE] cache file was unexpectedly rewritten on cache hit")
	}
	manStat2, err := os.Stat(manPath)
	if err != nil || !manStat2.ModTime().Equal(manStat1.ModTime()) {
		t.Fatalf("[SEC 4 CACHE] manifest file was unexpectedly rewritten on cache hit")
	}

	// Mutating an input invalidates the stat-fingerprint cache and rebuilds packet SHA-256.
	readmePath := filepath.Join(agents, "README.md")
	common.WriteFixtureFile(t, readmePath, "# Updated BIOS Readme for Cache Invalidation\n")
	future := time.Now().Add(2 * time.Second)
	_ = os.Chtimes(readmePath, future, future)

	m3, err := substrate.BuildPack(substrate.PackOptions{AgentsDir: agents, OutDir: out})
	if err != nil {
		t.Fatalf("[SEC 4 CACHE] rebuild after input edit failed: %v", err)
	}
	if m3.Packets[0].SHA256 == m1.Packets[0].SHA256 {
		t.Fatalf("[SEC 4 CACHE] cache failed to invalidate after input file mutation")
	}
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// =============================================================================

func TestPackUnit_Block4_SuiteSummaryAudit(t *testing.T) {
	t.Logf("%s: quarantine refusal, SHA-256 determinism, chunk splits & manifest parity verified.", packUnitSuiteName)
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// =============================================================================
// End of tests/unit/substrate/pack_test.go
