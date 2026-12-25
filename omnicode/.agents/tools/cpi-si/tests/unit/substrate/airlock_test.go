// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Identity, Provenance, Scaling Telemetry & Architectural Boundaries )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          tests/unit/substrate/airlock_test.go
// @id            test.unit.substrate.airlock
// @layer         Layer 4: Tier-2 Unit Verification Suite (Phone <-> PC Airlock)
// @archetype     verification_suite | unit_isolation
// @version       0.1.3-dev
// @interface_rev Rev 5
// @created       2026-12-17
// @updated       2026-12-18
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        CPI-SI Portable Cognitive BIOS CLI & Companion Control Plane
// @role          Strict 1:1 Tier-2 4-Section Unit Suite for substrate/airlock.go
// @maturity      Rev 5 Operational Baseline | Sovereign Phone <-> PC Bridge
// @chassis       zero-external-deps | Hermetic t.TempDir() 4-Tier T4 tests
// @scale         O(1) deterministic hygiene, staging, token & outbox checks
// @seams         in: substrate, tests/common | target: substrate/airlock.go
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).
//                2. Covers Always Pass, Never Fail, Limits, Emergence.
//                3. Zero writes outside t.TempDir().
// =============================================================================

package substrate_unit_test

// =============================================================================
// BLOCK 2: OPENING BLOCK
// =============================================================================

// --- Tier 1: Standard Go Library Packages ---
import (
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"

	// --- Tier 3: Internal Substrate Foundation Packages ---
	"github.com/CreativeWorkzStudio/cpi-si-cli/substrate"
	"github.com/CreativeWorkzStudio/cpi-si-cli/tests/common"
)

// --- Tier 2: External Library Dependencies (None - 100% Go Stdlib) ---

const airlockUnitSuiteName = "Tier 2 Unit: cog.agent.tools.cpi_si_cli.airlock"

func newTestAirlockCfg(t *testing.T) substrate.AirlockConfig {
	t.Helper()
	repoRoot := t.TempDir()
	agentsDir := filepath.Join(repoRoot, "omnicode", ".agents")
	if err := os.MkdirAll(filepath.Join(agentsDir, "scratchpads", "active"), 0o755); err != nil {
		t.Fatal(err)
	}
	cfg, err := substrate.ResolveAirlockConfig(agentsDir, repoRoot, filepath.Join(repoRoot, "omnicode", "target", "companion_airlock"))
	if err != nil {
		t.Fatalf("ResolveAirlockConfig failed: %v", err)
	}
	cfg.SafeVerbRunner = func(verb string, cmdArgs []string, maint bool, _ substrate.AirlockConfig) (string, int, error) {
		tag := "maint=false"
		if maint {
			tag = "maint=true"
		}
		if verb != "" {
			return "sandbox-ok:" + tag + ":" + verb, 0, nil
		}
		return "sandbox-ok:" + tag + ":" + strings.Join(cmdArgs, " "), 0, nil
	}
	return cfg
}

// =============================================================================
// BLOCK 3: BODY BLOCK / FOUR-SECTION ONTOLOGICAL TEST SUITE
// =============================================================================

// --- Section 1: Always Pass (Tier 1 Pass-Through, Outbox Send & ACK) ---

func TestAirlockUnit_Sec1_PassThroughOutboxAndAck(t *testing.T) {
	cfg := newTestAirlockCfg(t)
	st, err := substrate.InitAirlock(cfg)
	if err != nil || st.T4Posture != "CLEAR:AWAIT" {
		t.Fatalf("[SEC 1] InitAirlock failed: err=%v st=%+v", err, st)
	}

	// Minor note passes through unhindered to _PHONE_REVIEW/docs_and_plans/ & scratchpads/active/.
	rec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind:     "note",
		Title:    "Walk Thought",
		Body:     "Remember to wire FaithNet LAN HUD.",
		DeviceID: "pixel-9",
	})
	if err != nil || rec.Tier != substrate.AirlockTierPassThrough || rec.T4State != "+1:CLEAR" || !substrate.FileExists(rec.ScratchpadPath) || !substrate.FileExists(rec.ReviewCopyPath) {
		t.Fatalf("[SEC 1] Tier 1 note failed: err=%v rec=%+v", err, rec)
	}

	// Read-only query passes through unhindered.
	qRec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind:     "query",
		DeviceID: "pixel-9",
	})
	if err != nil || qRec.Tier != substrate.AirlockTierPassThrough || !strings.Contains(qRec.Output, `"inbox_count":1`) {
		t.Fatalf("[SEC 1] Tier 1 query failed: err=%v rec=%+v", err, qRec)
	}

	// PC -> Phone outbox card + phone ACK round-trip.
	msg, err := substrate.SendPCMessageToPhone(cfg, substrate.OriginLocalPC, substrate.OutboxMessage{
		Kind:     "status_update",
		T4State:  "+1:PROCEED",
		Priority: "high",
		Title:    "Track 0 Green",
		Body:     "189/189 CTest passed.",
	})
	if err != nil || msg.ID == "" {
		t.Fatalf("[SEC 1] SendPCMessageToPhone failed: %v", err)
	}
	ackRec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind:     "ack",
		OutboxID: msg.ID,
		DeviceID: "pixel-9",
		Body:     "copy that",
	})
	if err != nil || ackRec.T4State != "+1:CLEAR" || ackRec.Status != "ACKED" {
		t.Fatalf("[SEC 1] phone ack failed: err=%v rec=%+v", err, ackRec)
	}
	unacked, err := substrate.ListOutboxMessages(cfg, true, 10)
	if err != nil || len(unacked) != 0 {
		t.Fatalf("[SEC 1] expected 0 unacked outbox cards after ACK, got %d err=%v", len(unacked), err)
	}
}

// --- Section 2: Never Fail (Hygiene, Secrets, Zero-Brick & PC-Only Blocks) ---

func TestAirlockUnit_Sec2_BlocksSecretsTraversalZeroBrickAndRemoteApply(t *testing.T) {
	cfg := newTestAirlockCfg(t)
	if _, err := substrate.InitAirlock(cfg); err != nil {
		t.Fatal(err)
	}

	// Bad airlock roots rejected.
	for _, bad := range []string{"", "/", "/etc/airlock", "/tmp/repo/.agents/airlock", "/tmp/repo/.git/airlock", "/run/media/professorseanex/Project/airlock"} {
		if err := substrate.ValidateAirlockRoot(bad); err == nil {
			t.Fatalf("[SEC 2] expected ValidateAirlockRoot to reject %q", bad)
		}
	}

	// Secret & traversal targets blocked at hygiene gate.
	for _, target := range []string{".env", ".env.local", "../outside.txt", "/etc/passwd", "scripture.rs", "src/scripture/cipher.rs", "_INCOMING/raw.txt", ".git/config"} {
		rec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
			Kind:            "stage",
			TargetPath:      target,
			ProposedContent: "payload",
		})
		if err != nil || rec.Tier != substrate.AirlockTierBlocked {
			t.Fatalf("[SEC 2] expected target %q to be blocked, got err=%v rec=%+v", target, err, rec)
		}
	}

	// Null byte smuggling & oversize payloads blocked.
	nullRec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind: "note",
		Body: "clean\x00hidden",
	})
	if err != nil || nullRec.Tier != substrate.AirlockTierBlocked || nullRec.T4State != "NULL:HALT" {
		t.Fatalf("[SEC 2] null byte smuggling not halted: %+v", nullRec)
	}
	bigRec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind: "note",
		Body: strings.Repeat("A", substrate.DefaultAirlockMaxBytes+64),
	})
	if err != nil || bigRec.Tier != substrate.AirlockTierBlocked {
		t.Fatalf("[SEC 2] oversize payload not blocked: %+v", bigRec)
	}

	// Ring 3 Zero-Brick commands hard-block; Ring 2 sudo maintenance escalates cleanly!
	brickRec, _ := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind:    "action",
		CmdArgs: []string{"wipefs", "-a", "/dev/nvme0n1"},
	})
	if brickRec.Tier != substrate.AirlockTierBlocked || brickRec.ActionRing != substrate.ActionRingZeroBrickCeiling {
		t.Fatalf("[SEC 2] Zero-Brick disk tool must be blocked in Ring 3: %+v", brickRec)
	}
	sudoRec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind:    "action",
		CmdArgs: []string{"sudo", "systemctl", "restart", "nginx"},
	})
	if err != nil || sudoRec.Tier != substrate.AirlockTierGatedAction || sudoRec.ActionRing != substrate.ActionRingEscalationReview || sudoRec.Status != substrate.GateStatusPending {
		t.Fatalf("[SEC 2] non-bricking sudo must escalate to Ring 2 gate (not hard-block): err=%v rec=%+v", err, sudoRec)
	}
	sudoApprove, err := substrate.DecideGateTicket(cfg, substrate.OriginLocalPC, sudoRec.GateID, "approve", "reviewed on PC")
	if err != nil || sudoApprove.Status != substrate.GateStatusApproved || !strings.Contains(sudoApprove.Output, "maint=true") {
		t.Fatalf("[SEC 2] PC approval of escalated sudo ticket failed: err=%v rec=%+v", err, sudoApprove)
	}

	// Broken script staged into _PHONE_REVIEW/ must fail VerifyStagedChange and block non-forced apply!
	badScriptRec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind:            "stage",
		Title:           "Broken shell helper",
		TargetPath:      "scripts/broken_probe.sh",
		ProposedContent: "#!/usr/bin/env bash\nif true; then\n  echo missing_fi\n",
	})
	if err != nil || badScriptRec.Tier != substrate.AirlockTierStagedReview || badScriptRec.Verified {
		t.Fatalf("[SEC 2] broken script must stage with verified=false: err=%v rec=%+v", err, badScriptRec)
	}
	if !substrate.FileExists(badScriptRec.ReviewCopyPath) || substrate.FileExists(filepath.Join(cfg.RepoRoot, "scripts", "broken_probe.sh")) {
		t.Fatalf("[SEC 2] broken script must live in _PHONE_REVIEW/ only, never live repo")
	}
	vBad, err := substrate.VerifyStagedChange(cfg, badScriptRec.StageID)
	if err != nil || vBad.Passed {
		t.Fatalf("[SEC 2] VerifyStagedChange must reject broken bash syntax: err=%v rec=%+v", err, vBad)
	}
	if _, err := substrate.DecideStagedChange(cfg, substrate.OriginLocalPC, badScriptRec.StageID, "apply", "should fail verify", false); err == nil {
		t.Fatalf("[SEC 2] non-forced apply must fail when VerifyStagedChange fails")
	}

	// Git conflict marker must also fail VerifyStagedChange.
	conflictRec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind:            "stage",
		TargetPath:      "docs/conflict_note.md",
		ProposedContent: "<<<<<<< HEAD\nold\n=======\nnew\n>>>>>>> phone\n",
	})
	if err != nil || conflictRec.Verified {
		t.Fatalf("[SEC 2] conflict markers must fail verification: err=%v rec=%+v", err, conflictRec)
	}

	// Remote caller cannot forge PC outbox or finalize staged/gate decisions.
	if _, err := substrate.SendPCMessageToPhone(cfg, substrate.OriginRemotePhone, substrate.OutboxMessage{Title: "forged"}); err == nil {
		t.Fatalf("[SEC 2] remote phone must not send PC outbox cards")
	}
	if _, err := substrate.DecideStagedChange(cfg, substrate.OriginRemotePhone, "stg_1", "apply", "", false); err == nil {
		t.Fatalf("[SEC 2] remote phone must not apply staged changes")
	}
	if _, err := substrate.DecideGateTicket(cfg, substrate.OriginRemotePhone, "gate_1", "approve", ""); err == nil {
		t.Fatalf("[SEC 2] remote phone must not approve gate tickets")
	}
}

// --- Section 3: Invariants & Limits (Base-SHA256 Lock & Token Verification) ---

func TestAirlockUnit_Sec3_BaseSHA256ConflictLockAndConstantTimeToken(t *testing.T) {
	cfg := newTestAirlockCfg(t)
	if _, err := substrate.InitAirlock(cfg); err != nil {
		t.Fatal(err)
	}

	raw1, mask1, err := substrate.EnsureAirlockToken(cfg.AirlockRoot, false)
	if err != nil || !strings.HasPrefix(raw1, "cpisi_") || !strings.Contains(mask1, "...") {
		t.Fatalf("[SEC 3] token init failed: err=%v mask=%s", err, mask1)
	}
	if !substrate.VerifyAirlockToken(cfg.AirlockRoot, raw1) || substrate.VerifyAirlockToken(cfg.AirlockRoot, raw1+"x") {
		t.Fatalf("[SEC 3] VerifyAirlockToken mismatch")
	}
	raw2, _, err := substrate.EnsureAirlockToken(cfg.AirlockRoot, true)
	if err != nil || raw2 == raw1 || substrate.VerifyAirlockToken(cfg.AirlockRoot, raw1) || !substrate.VerifyAirlockToken(cfg.AirlockRoot, raw2) {
		t.Fatalf("[SEC 3] token rotation failed")
	}

	// Stage edit against an existing tracked file, then modify disk before apply.
	tracked := filepath.Join(cfg.RepoRoot, "docs", "spec.txt")
	if err := os.MkdirAll(filepath.Dir(tracked), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(tracked, []byte("original-v1\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	stgRec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind:            "stage",
		Title:           "Update spec",
		TargetPath:      "docs/spec.txt",
		ProposedContent: "phone-v2\n",
		Rationale:       "clarify paragraph",
	})
	if err != nil || stgRec.Tier != substrate.AirlockTierStagedReview || stgRec.BaseSHA256 == "" || !stgRec.Verified {
		t.Fatalf("[SEC 3] stage failed: err=%v rec=%+v", err, stgRec)
	}
	if !substrate.FileExists(stgRec.ReviewCopyPath) || !strings.HasSuffix(filepath.ToSlash(stgRec.ReviewCopyPath), "_PHONE_REVIEW/docs/spec.txt") {
		t.Fatalf("[SEC 3] expected mirrored overlay copy in _PHONE_REVIEW/docs/spec.txt, got %q", stgRec.ReviewCopyPath)
	}
	liveBefore, _ := os.ReadFile(tracked)
	if string(liveBefore) != "original-v1\n" {
		t.Fatalf("[SEC 3] staging modified live repo file unexpectedly: %q", string(liveBefore))
	}

	// Simulate PC concurrent edit -> drift lock must reject non-forced apply.
	if err := os.WriteFile(tracked, []byte("pc-concurrent-edit\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	det, err := substrate.InspectStagedChange(cfg, stgRec.StageID)
	if err != nil || !det.BaseDrifted || !strings.Contains(det.DiffPreview, "live:docs/spec.txt") {
		t.Fatalf("[SEC 3] expected BaseDrifted=true + diff preview, got err=%v det=%+v", err, det)
	}
	if _, err := substrate.DecideStagedChange(cfg, substrate.OriginLocalPC, stgRec.StageID, "apply", "no-force", false); err == nil {
		t.Fatalf("[SEC 3] expected drift conflict refusal without force")
	}
	// Explicit PC force applies cleanly and notifies outbox.
	appRec, err := substrate.DecideStagedChange(cfg, substrate.OriginLocalPC, stgRec.StageID, "apply", "verified merge", true)
	if err != nil || appRec.Status != substrate.StageStatusApplied || appRec.OutboxID == "" {
		t.Fatalf("[SEC 3] forced PC apply failed: err=%v rec=%+v", err, appRec)
	}
	diskNow, _ := os.ReadFile(tracked)
	if string(diskNow) != "phone-v2\n" {
		t.Fatalf("[SEC 3] applied disk content mismatch: %q", string(diskNow))
	}
}

// --- Section 4: Emergence (End-to-End Gated Action, Live Token & Preflight) ---

func TestAirlockUnit_Sec4_GatedVerbsEphemeralTokenAndPreflight(t *testing.T) {
	cfg := newTestAirlockCfg(t)
	if _, err := substrate.InitAirlock(cfg); err != nil {
		t.Fatal(err)
	}

	// Ring-1 safe allowlisted verb executes immediately and posts receipt to outbox.
	safeRec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind:       "action",
		ActionVerb: "watchman",
		DeviceID:   "pixel-9",
	})
	if err != nil || safeRec.Tier != substrate.AirlockTierGatedAction || safeRec.ActionRing != substrate.ActionRingAutoSafeOrInstall || safeRec.T4State != "+1:PROCEED" || safeRec.OutboxID == "" {
		t.Fatalf("[SEC 4] Ring-1 safe verb failed: err=%v rec=%+v", err, safeRec)
	}

	// Ring-1 simple additive install (go install) auto-runs without nagging PC!
	installRec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind:     "action",
		CmdArgs:  []string{"go", "install", "golang.org/x/tools/gopls@latest"},
		DeviceID: "pixel-9",
	})
	if err != nil || installRec.ActionRing != substrate.ActionRingAutoSafeOrInstall || installRec.T4State != "+1:PROCEED" {
		t.Fatalf("[SEC 4] Ring-1 additive install failed: err=%v rec=%+v", err, installRec)
	}

	// Markdown extraction from Drive Mobile_Inbox stages real file copy + deduplicates.
	inboxMD := filepath.Join(cfg.RepoRoot, "mobile_drop.md")
	mdBody := "# Phone Drop\n\n```bash file:scripts/mobile_probe.sh\n#!/usr/bin/env bash\necho hello_from_light_ide\n```\n"
	if err := os.WriteFile(inboxMD, []byte(mdBody), 0o644); err != nil {
		t.Fatal(err)
	}
	extracted1, err := substrate.IngestMarkdownFilesIntoAirlock(cfg, inboxMD, "mobile-inbox")
	if err != nil || len(extracted1) != 1 || !extracted1[0].Verified || !substrate.FileExists(extracted1[0].ReviewCopyPath) {
		t.Fatalf("[SEC 4] IngestMarkdownFilesIntoAirlock first pass failed: err=%v recs=%+v", err, extracted1)
	}
	extracted2, err := substrate.IngestMarkdownFilesIntoAirlock(cfg, inboxMD, "mobile-inbox")
	if err != nil || len(extracted2) != 0 {
		t.Fatalf("[SEC 4] IngestMarkdownFilesIntoAirlock deduplication failed: err=%v recs=%+v", err, extracted2)
	}

	// Tier-2B higher-impact verb queues 0:CATCH ticket until PC approves.
	gateRec, err := substrate.SubmitPhoneRequest(cfg, substrate.PhoneIngressRequest{
		Kind:       "action",
		ActionVerb: "bridge-sync",
		Rationale:  "sync drive docs",
		DeviceID:   "pixel-9",
	})
	if err != nil || gateRec.T4State != "0:CATCH" || gateRec.Status != substrate.GateStatusPending {
		t.Fatalf("[SEC 4] Tier-2B gate queue failed: err=%v rec=%+v", err, gateRec)
	}
	aprRec, err := substrate.DecideGateTicket(cfg, substrate.OriginLocalPC, gateRec.GateID, "approve", "cleared")
	if err != nil || aprRec.Status != substrate.GateStatusApproved || aprRec.ExitCode != 0 {
		t.Fatalf("[SEC 4] PC gate approve failed: err=%v rec=%+v", err, aprRec)
	}

	// Mock upstream v1beta/auth_tokens server confirms server-side key usage & zero leak.
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("x-goog-api-key") != "test-secret-only-on-pc" {
			w.WriteHeader(http.StatusUnauthorized)
			return
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = w.Write([]byte(`{"name":"auth_tokens/ephemeral_test_123"}`))
	}))
	defer srv.Close()

	_ = os.WriteFile(filepath.Join(cfg.RepoRoot, ".env"), []byte("GEMINI_API_KEY=test-secret-only-on-pc\n"), 0o600)
	t.Setenv("GEMINI_API_KEY", "")
	cfg.LiveTokenEndpoint = srv.URL
	cfg.HTTPClient = srv.Client()

	dryRec, err := substrate.MintGeminiLiveEphemeralToken(cfg, true)
	if err != nil || !dryRec.KeyPresent || dryRec.T4State != "+1:CLEAR" || strings.Contains(dryRec.Note, "test-secret-only-on-pc") {
		t.Fatalf("[SEC 4] live token dry-run failed or leaked secret: err=%v rec=%+v", err, dryRec)
	}
	liveRec, err := substrate.MintGeminiLiveEphemeralToken(cfg, false)
	if err != nil || liveRec.TokenName != "auth_tokens/ephemeral_test_123" || liveRec.T4State != "+1:PROCEED" {
		t.Fatalf("[SEC 4] live token mint failed: err=%v rec=%+v", err, liveRec)
	}

	common.AssertCheckPass(t, substrate.PreflightAirlock(), "PreflightAirlock")
	if !substrate.IsAirlockReady() {
		t.Fatalf("[SEC 4] IsAirlockReady returned false")
	}
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// =============================================================================

func TestAirlockUnit_Block4_SuiteSummaryAudit(t *testing.T) {
	t.Logf("%s: 4-tier gating, Genesis 3 hygiene, base_sha256 lock, PC-only final actions & live token minting verified.", airlockUnitSuiteName)
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// =============================================================================
// End of tests/unit/substrate/airlock_test.go
