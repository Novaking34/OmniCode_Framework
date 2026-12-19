// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Identity, Provenance, Scaling Telemetry & Architectural Boundaries )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          tests/unit/substrate/bridge_mcp_test.go
// @id            test.unit.substrate.bridge_mcp
// @layer         Layer 4: Tier-2 Unit Verification Suite (Dual-Transport MCP)
// @archetype     verification_suite | unit_isolation
// @version       0.1.3-dev
// @interface_rev Rev 5
// @created       2026-12-17
// @updated       2026-12-18
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        CPI-SI Portable Cognitive BIOS CLI & Companion Control Plane
// @role          Strict 1:1 Tier-2 4-Section Unit Suite for substrate/bridge_mcp.go
// @maturity      Rev 5 Operational Baseline | Sovereign Phone <-> PC Bridge
// @chassis       zero-external-deps | Hermetic Stdio + httptest MCP/REST tests
// @scale         O(1) JSON-RPC framing, Bearer auth & tool asymmetry checks
// @seams         in: substrate, tests/common | target: substrate/bridge_mcp.go
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).
//                2. Covers Always Pass, Never Fail, Limits, Emergence.
//                3. Zero external network traffic or writes outside t.TempDir().
// =============================================================================

package substrate_unit_test

// =============================================================================
// BLOCK 2: OPENING BLOCK
// =============================================================================

// --- Tier 1: Standard Go Library Packages ---
import (
	"bytes"
	"encoding/json"
	"fmt"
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

const bridgeMCPUnitSuiteName = "Tier 2 Unit: cog.agent.tools.cpi_si_cli.bridge_mcp"

// =============================================================================
// BLOCK 3: BODY BLOCK / FOUR-SECTION ONTOLOGICAL TEST SUITE
// =============================================================================

// --- Section 1: Always Pass (Stdio JSONL & Content-Length Framing + Tools) ---

func TestBridgeMCPUnit_Sec1_StdioFramingAndToolDispatch(t *testing.T) {
	cfg := newTestAirlockCfg(t)

	// 1A: Newline-delimited JSON-RPC 2.0 Stdio flow on OriginLocalPC.
	var out bytes.Buffer
	inJSONL := strings.Join([]string{
		`{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}`,
		`{"jsonrpc":"2.0","method":"notifications/initialized"}`,
		`{"jsonrpc":"2.0","id":2,"method":"tools/list"}`,
		`{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"cpisi_pc_send_to_phone","arguments":{"title":"Hello Phone","body":"PC ready"}}}`,
		`{"jsonrpc":"2.0","id":4,"method":"resources/read","params":{"uri":"cpisi://airlock/outbox"}}`,
	}, "\n") + "\n"

	if err := substrate.ServeMCPStdio(cfg, substrate.OriginLocalPC, strings.NewReader(inJSONL), &out); err != nil {
		t.Fatalf("[SEC 1] ServeMCPStdio JSONL failed: %v", err)
	}
	lines := strings.Split(strings.TrimSpace(out.String()), "\n")
	if len(lines) != 4 {
		t.Fatalf("[SEC 1] expected 4 responses (notification skipped), got %d:\n%s", len(lines), out.String())
	}
	if !strings.Contains(lines[1], "cpisi_pc_verify_staged") || !strings.Contains(lines[1], "cpisi_pc_decide_staged") || !strings.Contains(lines[2], "Hello Phone") || !strings.Contains(lines[3], "CPI-SI PC-to-Phone Live Signal") {
		t.Fatalf("[SEC 1] unexpected Stdio responses:\n%s", out.String())
	}

	// 1B: Content-Length header framing auto-detection.
	payload := `{"jsonrpc":"2.0","id":9,"method":"ping"}`
	framed := fmt.Sprintf("Content-Length: %d\r\n\r\n%s", len(payload), payload)
	var outFramed bytes.Buffer
	if err := substrate.ServeMCPStdio(cfg, substrate.OriginLocalPC, strings.NewReader(framed), &outFramed); err != nil {
		t.Fatalf("[SEC 1] ServeMCPStdio Content-Length failed: %v", err)
	}
	if !strings.HasPrefix(outFramed.String(), "Content-Length:") || !strings.Contains(outFramed.String(), `"id":9`) {
		t.Fatalf("[SEC 1] unexpected Content-Length response: %q", outFramed.String())
	}
}

// --- Section 2: Never Fail (HTTP 401 & Remote /mcp PC-Final Tool Denial) ---

func TestBridgeMCPUnit_Sec2_UnauthorizedHTTPAndRemoteMCPAsymmetry(t *testing.T) {
	cfg := newTestAirlockCfg(t)
	if _, err := substrate.InitAirlock(cfg); err != nil {
		t.Fatal(err)
	}
	tok, _, err := substrate.EnsureAirlockToken(cfg.AirlockRoot, false)
	if err != nil {
		t.Fatal(err)
	}
	srv := httptest.NewServer(substrate.NewAirlockHTTPMux(cfg))
	defer srv.Close()

	// Unauthenticated API & /mcp must return 401.
	for _, ep := range []string{"/api/v1/status", "/api/v1/pc-to-phone", "/api/v1/staged", "/api/v1/gates"} {
		resp, err := http.Get(srv.URL + ep)
		if err != nil {
			t.Fatal(err)
		}
		_ = resp.Body.Close()
		if resp.StatusCode != http.StatusUnauthorized {
			t.Fatalf("[SEC 2] %s without Bearer expected 401, got %d", ep, resp.StatusCode)
		}
	}

	// Remote /mcp tools/list must expose strictly 7 phone-safe tools (zero cpisi_pc_*).
	reqList, _ := http.NewRequest(http.MethodPost, srv.URL+"/mcp", strings.NewReader(`{"jsonrpc":"2.0","id":1,"method":"tools/list"}`))
	reqList.Header.Set("Authorization", "Bearer "+tok)
	respList, err := srv.Client().Do(reqList)
	if err != nil {
		t.Fatal(err)
	}
	var listEnv struct {
		Result struct {
			Tools []struct {
				Name string `json:"name"`
			} `json:"tools"`
		} `json:"result"`
	}
	if err := json.NewDecoder(respList.Body).Decode(&listEnv); err != nil {
		t.Fatal(err)
	}
	_ = respList.Body.Close()
	if len(listEnv.Result.Tools) != 7 {
		t.Fatalf("[SEC 2] expected 7 phone-safe MCP tools on remote /mcp, got %d", len(listEnv.Result.Tools))
	}
	for _, tool := range listEnv.Result.Tools {
		if strings.HasPrefix(tool.Name, "cpisi_pc_") {
			t.Fatalf("[SEC 2] PC-only tool %q leaked to remote /mcp", tool.Name)
		}
	}

	// Direct attempt to invoke cpisi_pc_decide_staged or cpisi_pc_verify_staged on remote /mcp must fail closed.
	for _, toolCall := range []string{
		`{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cpisi_pc_decide_staged","arguments":{"stage_id":"stg_1","decision":"apply"}}}`,
		`{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"cpisi_pc_verify_staged","arguments":{"stage_id":"stg_1"}}}`,
	} {
		reqDeny, _ := http.NewRequest(http.MethodPost, srv.URL+"/mcp", strings.NewReader(toolCall))
		reqDeny.Header.Set("Authorization", "Bearer "+tok)
		respDeny, err := srv.Client().Do(reqDeny)
		if err != nil {
			t.Fatal(err)
		}
		var denyBody bytes.Buffer
		_, _ = denyBody.ReadFrom(respDeny.Body)
		_ = respDeny.Body.Close()
		if !strings.Contains(denyBody.String(), `"isError":true`) || !strings.Contains(denyBody.String(), "PC_FINAL_ONLY") {
			t.Fatalf("[SEC 2] remote /mcp did not reject PC-only tool: %s", denyBody.String())
		}
	}
}

// --- Section 3: Invariants & Limits (Notification 202, Batch & Healthz/HUD) ---

func TestBridgeMCPUnit_Sec3_StreamableHTTPBatchNotificationAndHUD(t *testing.T) {
	cfg := newTestAirlockCfg(t)
	if _, err := substrate.InitAirlock(cfg); err != nil {
		t.Fatal(err)
	}
	tok, _, _ := substrate.EnsureAirlockToken(cfg.AirlockRoot, false)
	srv := httptest.NewServer(substrate.NewAirlockHTTPMux(cfg))
	defer srv.Close()

	// Unauthenticated /healthz & / Web HUD stay reachable cleanly.
	hz, err := http.Get(srv.URL + "/healthz")
	if err != nil || hz.StatusCode != http.StatusOK {
		t.Fatalf("[SEC 3] /healthz failed: %v", err)
	}
	_ = hz.Body.Close()
	hud, err := http.Get(srv.URL + "/")
	if err != nil || hud.StatusCode != http.StatusOK {
		t.Fatalf("[SEC 3] / HUD failed: %v", err)
	}
	var hudBuf bytes.Buffer
	_, _ = hudBuf.ReadFrom(hud.Body)
	_ = hud.Body.Close()
	if !strings.Contains(hudBuf.String(), "CPI-SI Light IDE Companion") {
		t.Fatalf("[SEC 3] HUD HTML missing Light IDE title")
	}

	// Notification-only POST returns 202 Accepted.
	reqN, _ := http.NewRequest(http.MethodPost, srv.URL+"/mcp", strings.NewReader(`{"jsonrpc":"2.0","method":"notifications/initialized"}`))
	reqN.Header.Set("Authorization", "Bearer "+tok)
	respN, err := srv.Client().Do(reqN)
	if err != nil || respN.StatusCode != http.StatusAccepted {
		t.Fatalf("[SEC 3] expected 202 Accepted for notification, got status=%d err=%v", respN.StatusCode, err)
	}
	_ = respN.Body.Close()

	// Batch JSON-RPC array returns matching response array.
	reqB, _ := http.NewRequest(http.MethodPost, srv.URL+"/mcp", strings.NewReader(`[{"jsonrpc":"2.0","id":10,"method":"ping"},{"jsonrpc":"2.0","id":11,"method":"resources/list"}]`))
	reqB.Header.Set("Authorization", "Bearer "+tok)
	respB, err := srv.Client().Do(reqB)
	if err != nil || respB.StatusCode != http.StatusOK {
		t.Fatalf("[SEC 3] batch /mcp failed: err=%v", err)
	}
	var batchBuf bytes.Buffer
	_, _ = batchBuf.ReadFrom(respB.Body)
	_ = respB.Body.Close()
	if !strings.Contains(batchBuf.String(), `"id":10`) || !strings.Contains(batchBuf.String(), "cpisi://airlock/staged") {
		t.Fatalf("[SEC 3] unexpected batch response: %s", batchBuf.String())
	}
}

// --- Section 4: Emergence (Full Phone HTTP <-> Local PC Stdio MCP Loop) ---

func TestBridgeMCPUnit_Sec4_FullBidirectionalPhoneHTTPToPCStdioMCPLoop(t *testing.T) {
	cfg := newTestAirlockCfg(t)
	if _, err := substrate.InitAirlock(cfg); err != nil {
		t.Fatal(err)
	}
	tok, _, _ := substrate.EnsureAirlockToken(cfg.AirlockRoot, false)
	srv := httptest.NewServer(substrate.NewAirlockHTTPMux(cfg))
	defer srv.Close()

	// 1. Phone stages a critical new file via HTTP POST /api/v1/phone-to-pc.
	reqStage, _ := http.NewRequest(http.MethodPost, srv.URL+"/api/v1/phone-to-pc", strings.NewReader(`{
		"kind":"stage",
		"title":"Propose bridge doc",
		"target_path":"docs/mobile_proposal.txt",
		"proposed_content":"staged-from-phone\n",
		"rationale":"field note promotion",
		"device_id":"pixel-9"
	}`))
	reqStage.Header.Set("Authorization", "Bearer "+tok)
	respStage, err := srv.Client().Do(reqStage)
	if err != nil || respStage.StatusCode != http.StatusAccepted {
		t.Fatalf("[SEC 4] expected 202 Accepted for Tier-3 stage, got %d err=%v", respStage.StatusCode, err)
	}
	var stgRec substrate.AirlockReceipt
	_ = json.NewDecoder(respStage.Body).Decode(&stgRec)
	_ = respStage.Body.Close()
	if stgRec.StageID == "" || substrate.FileExists(filepath.Join(cfg.RepoRoot, "docs", "mobile_proposal.txt")) {
		t.Fatalf("[SEC 4] staged file must not exist on disk yet: %+v", stgRec)
	}

	// 2. PC IDE Control Center verifies & applies staged copy via Local Stdio MCP tools.
	verifyCall := fmt.Sprintf(`{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"cpisi_pc_verify_staged","arguments":{"stage_id":%q}}}`, stgRec.StageID)
	applyCall := fmt.Sprintf(`{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"cpisi_pc_decide_staged","arguments":{"stage_id":%q,"decision":"apply","reason":"looks solid"}}}`, stgRec.StageID)
	var stdioOut bytes.Buffer
	if err := substrate.ServeMCPStdio(cfg, substrate.OriginLocalPC, strings.NewReader(verifyCall+"\n"+applyCall+"\n"), &stdioOut); err != nil {
		t.Fatalf("[SEC 4] PC Stdio verify+apply failed: %v", err)
	}
	if !strings.Contains(stdioOut.String(), `"passed": true`) && !strings.Contains(stdioOut.String(), `"passed":true`) {
		t.Fatalf("[SEC 4] expected cpisi_pc_verify_staged passed=true in stdout: %s", stdioOut.String())
	}
	rawFinal, err := os.ReadFile(filepath.Join(cfg.RepoRoot, "docs", "mobile_proposal.txt"))
	if err != nil || string(rawFinal) != "staged-from-phone\n" {
		t.Fatalf("[SEC 4] expected applied file on disk, got err=%v content=%q", err, string(rawFinal))
	}

	// 3. Phone polls GET /api/v1/pc-to-phone and receives the PC apply receipt!
	reqPoll, _ := http.NewRequest(http.MethodGet, srv.URL+"/api/v1/pc-to-phone?unacked_only=true", nil)
	reqPoll.Header.Set("Authorization", "Bearer "+tok)
	respPoll, err := srv.Client().Do(reqPoll)
	if err != nil || respPoll.StatusCode != http.StatusOK {
		t.Fatalf("[SEC 4] phone outbox poll failed: %v", err)
	}
	var pollBuf bytes.Buffer
	_, _ = pollBuf.ReadFrom(respPoll.Body)
	_ = respPoll.Body.Close()
	if !strings.Contains(pollBuf.String(), "Staged Change Applied on PC") {
		t.Fatalf("[SEC 4] phone did not receive PC staged_verdict outbox card: %s", pollBuf.String())
	}

	common.AssertCheckPass(t, substrate.PreflightBridgeMCP(), "PreflightBridgeMCP")
	if !substrate.IsBridgeMCPReady() {
		t.Fatalf("[SEC 4] IsBridgeMCPReady returned false")
	}
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// =============================================================================

func TestBridgeMCPUnit_Block4_SuiteSummaryAudit(t *testing.T) {
	t.Logf("%s: Stdio MCP, Streamable HTTP /mcp, Bearer REST API, HUD & asymmetric PC-final authority verified.", bridgeMCPUnitSuiteName)
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// =============================================================================
// End of tests/unit/substrate/bridge_mcp_test.go
