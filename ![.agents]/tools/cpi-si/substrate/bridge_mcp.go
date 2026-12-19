// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Identity, Provenance, Scaling Telemetry & Architectural Boundaries )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          substrate/bridge_mcp.go
// @id            cog.agent.tools.cpi_si_cli.bridge_mcp
// @layer         Layer 3: Dual-Transport MCP Server, REST API & Companion HUD
// @archetype     mcp_server | bidirectional_http_api | mobile_web_hud
// @version       0.1.3-dev
// @interface_rev Rev 5
// @created       2026-12-17
// @updated       2026-12-18
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        CPI-SI Portable Cognitive BIOS CLI & Companion Control Plane
// @role          Expose Stdio MCP (PC Control Center), Streamable HTTP /mcp
//                (Remote Phone), Bidirectional REST API & Mobile/PC Web HUD
// @maturity      Rev 5 Operational Baseline | Sovereign Phone <-> PC Bridge
// @chassis       zero-external-deps | Pure Go 1.26 stdlib JSON-RPC 2.0 + HTTP
// @scale         O(1) JSON-RPC dispatch + bounded 256 KiB HTTP body limits
// @seams         in: substrate/airlock, types | out: Stdio MCP & :8777 HTTP
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, <=80 cols).
//                2. Zero external Go dependencies (100% stdlib, zero httptest).
//                3. Asymmetric MCP Tools: 12 tools on OriginLocalPC (--stdio),
//                   7 phone-safe tools on OriginRemotePhone (HTTP /mcp).
//                4. Zero remote /apply or /approve HTTP endpoints exist.
//                5. Constant-time Bearer token auth on all remote API/MCP calls.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Wraps the 4-Tier T4 Airlock (`substrate/airlock.go`) in both standard
//   agent and human transports: a local Stdio MCP server for the PC IDE
//   Control Center (`cpisi-airlock_control-center`), a Streamable HTTP `/mcp`
//   endpoint for remote phone/cloud agents, a bidirectional JSON REST API, an
//   ephemeral Gemini 4 Live token endpoint, and a zero-install Mobile/PC Web
//   Companion HUD served straight from `GET /`.
//
//   ### For Architects, Operators & Non-Programmers:
//   Gives Silas inside the PC IDE native MCP tools to message your phone and
//   review/apply staged changes, while giving your phone browser or native app
//   a live HUD and API on `faithnet.lan:8777` (or outbound tunnel) without ever
//   exposing PC-final keys or raw shell pipes.
//
//   ### For Systems Programmers & Engine Architects:
//   Implements MCP JSON-RPC 2.0 (`2025-03-26` & `2024-11-05`) with auto-framed
//   Stdio (`\n` JSONL and `Content-Length:` headers) plus Streamable HTTP,
//   backed by pure stdlib `net/http` with strict 256 KiB request ceilings.
// =============================================================================

package substrate

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Module Anchor, MCP JSON-RPC Contracts & Asymmetric Tool Definitions )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 3: Dual-Transport MCP Server & Companion HTTP API
// Module:        cog.agent.tools.cpi_si_cli.bridge_mcp
// Mission:       Define MCP JSON-RPC 2.0 structs, tool schemas & HTTP bounds.
// =============================================================================

// --- Tier 1: Standard Go Library Packages ---
import (
	"bufio"
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"time"
)

// --- Tier 2: External Library Dependencies (None - 100% Go Stdlib) ---

// --- Tier 3: Internal Substrate Foundation Packages (Same-package cogs) ---

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Logical Anchor & Protocol Constants
// -----------------------------------------------------------------------------

const (
	// ModuleIDBridgeMCP is the logical identifier for substrate/bridge_mcp.
	ModuleIDBridgeMCP = "cog.agent.tools.cpi_si_cli.bridge_mcp"

	mcpServerName           = "cpisi-airlock-control-center"
	mcpDefaultProtocolVer   = "2025-03-26"
	maxMCPHTTPBodyBytes     = 320 * 1024
	mcpErrParse             = -32700
	mcpErrInvalidRequest    = -32600
	mcpErrMethodNotFound    = -32601
	mcpErrInvalidParams     = -32602
	mcpErrInternal          = -32603
	mcpSessionHeaderName    = "Mcp-Session-Id"
	mcpContentTypeJSON      = "application/json; charset=utf-8"
	mcpToolCountLocalPC     = 12
	mcpToolCountRemotePhone = 7
)

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: JSON-RPC 2.0 & MCP Wire Schemas
// -----------------------------------------------------------------------------

// MCPRequest models one incoming JSON-RPC 2.0 request or notification.
type MCPRequest struct {
	JSONRPC string          `json:"jsonrpc"`
	ID      json.RawMessage `json:"id,omitempty"`
	Method  string          `json:"method"`
	Params  json.RawMessage `json:"params,omitempty"`
}

// MCPResponse models one outgoing JSON-RPC 2.0 result or error envelope.
type MCPResponse struct {
	JSONRPC string          `json:"jsonrpc"`
	ID      json.RawMessage `json:"id,omitempty"`
	Result  any             `json:"result,omitempty"`
	Error   *MCPError       `json:"error,omitempty"`
}

// MCPError models a standard JSON-RPC 2.0 error object.
type MCPError struct {
	Code    int    `json:"code"`
	Message string `json:"message"`
}

type mcpToolDef struct {
	Name        string         `json:"name"`
	Description string         `json:"description"`
	InputSchema map[string]any `json:"inputSchema"`
}

type mcpTextContent struct {
	Type string `json:"type"`
	Text string `json:"text"`
}

type mcpCallResult struct {
	Content           []mcpTextContent `json:"content"`
	StructuredContent any              `json:"structuredContent,omitempty"`
	IsError           bool             `json:"isError,omitempty"`
}

type mcpResourceDef struct {
	URI         string `json:"uri"`
	Name        string `json:"name"`
	Description string `json:"description"`
	MimeType    string `json:"mimeType"`
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( MCP Dispatcher, Stdio Server, Streamable HTTP /mcp, REST API & Web HUD )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 3: Dual-Transport MCP Server & Companion HTTP API
// Module:        cog.agent.tools.cpi_si_cli.bridge_mcp
// Mission:       Dispatch asymmetric MCP tools & serve Phone <-> PC HTTP API.
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Asymmetric MCP Tool & Resource Catalog
// -----------------------------------------------------------------------------

func mcpToolsForOrigin(origin string) []mcpToolDef {
	phoneSafe := []mcpToolDef{
		{
			Name:        "cpisi_bridge_status",
			Description: "Inspect Phone <-> PC T4 Airlock queue counts, host RAM headroom, safe allowlist verbs, and bridge posture.",
			InputSchema: map[string]any{"type": "object", "properties": map[string]any{}},
		},
		{
			Name:        "cpisi_phone_pass_through",
			Description: "Tier 1 (+1:CLEAR): Send a Light-IDE doc, plan, or note unhindered into _PHONE_REVIEW/docs_and_plans/ and scratchpads/active/.",
			InputSchema: map[string]any{
				"type": "object",
				"properties": map[string]any{
					"title":     map[string]any{"type": "string", "description": "Short doc or note title"},
					"body":      map[string]any{"type": "string", "description": "Markdown plan, note, or voice transcript"},
					"device_id": map[string]any{"type": "string", "description": "Optional mobile device label"},
				},
				"required": []string{"body"},
			},
		},
		{
			Name:        "cpisi_phone_gated_action",
			Description: "Tier 2 (0:CATCH): Run a Ring-1 safe workspace verb or simple additive install (go/cargo/npm/pipx/non-core apt-get --no-remove), or queue a Ring-2 PC escalation ticket (incl. sudo maintenance). Zero-Brick Ring-3 commands hard-block.",
			InputSchema: map[string]any{
				"type": "object",
				"properties": map[string]any{
					"action_verb": map[string]any{"type": "string", "description": "Workspace verb (e.g., status, watchman, airlock-staged, bridge-sync)"},
					"cmd_args":    map[string]any{"type": "array", "items": map[string]any{"type": "string"}, "description": "Optional argv for simple additive installs or escalated PC commands"},
					"title":       map[string]any{"type": "string", "description": "Optional summary for gated ticket"},
					"rationale":   map[string]any{"type": "string", "description": "Why this action is requested"},
					"device_id":   map[string]any{"type": "string", "description": "Optional mobile device label"},
				},
			},
		},
		{
			Name:        "cpisi_phone_stage_change",
			Description: "Tier 3 (0:AWAIT): Stage a newly created phone script or modified repo file copy into unified _PHONE_REVIEW/<target_path> with pre-check verification and base_sha256 conflict lock. Live repo files stay untouched until PC verifies and applies.",
			InputSchema: map[string]any{
				"type": "object",
				"properties": map[string]any{
					"target_path":      map[string]any{"type": "string", "description": "Repo-relative target path"},
					"proposed_content": map[string]any{"type": "string", "description": "Full proposed file content"},
					"title":            map[string]any{"type": "string", "description": "Short change summary"},
					"rationale":        map[string]any{"type": "string", "description": "Why this change is proposed"},
					"device_id":        map[string]any{"type": "string", "description": "Optional mobile device label"},
				},
				"required": []string{"target_path", "proposed_content"},
			},
		},
		{
			Name:        "cpisi_phone_poll_outbox",
			Description: "Read outbound PC -> Phone cards, build receipts, and staged verdicts from the Airlock outbox.",
			InputSchema: map[string]any{
				"type": "object",
				"properties": map[string]any{
					"unacked_only": map[string]any{"type": "boolean", "description": "Only return unacknowledged cards"},
					"limit":        map[string]any{"type": "integer", "description": "Max cards to return (default 25)"},
				},
			},
		},
		{
			Name:        "cpisi_phone_ack_outbox",
			Description: "Tier 1 (+1:CLEAR): Acknowledge receipt of a PC -> Phone outbox card unhindered.",
			InputSchema: map[string]any{
				"type": "object",
				"properties": map[string]any{
					"outbox_id": map[string]any{"type": "string", "description": "Outbox message ID to acknowledge"},
					"device_id": map[string]any{"type": "string", "description": "Mobile device label"},
					"note":      map[string]any{"type": "string", "description": "Optional reply note"},
				},
				"required": []string{"outbox_id"},
			},
		},
		{
			Name:        "cpisi_list_staged_and_gates",
			Description: "List Tier-3 staged critical changes and Tier-2B pending gate tickets with their current T4 review status.",
			InputSchema: map[string]any{"type": "object", "properties": map[string]any{}},
		},
	}

	if origin != OriginLocalPC {
		return phoneSafe
	}

	pcOnly := []mcpToolDef{
		{
			Name:        "cpisi_pc_send_to_phone",
			Description: "PC-ONLY: Dispatch a message, status card, or approval notice from the PC Control Center to the Phone outbox and Drive live outbox sheet.",
			InputSchema: map[string]any{
				"type": "object",
				"properties": map[string]any{
					"title":    map[string]any{"type": "string", "description": "Card headline"},
					"body":     map[string]any{"type": "string", "description": "Plain-English card message"},
					"kind":     map[string]any{"type": "string", "description": "chat_message|status_update|gate_prompt|build_receipt"},
					"t4_state": map[string]any{"type": "string", "description": "T4 tag (e.g., CLEAR:AWAIT, +1:PROCEED, 0:CATCH)"},
					"priority": map[string]any{"type": "string", "description": "normal|high"},
				},
				"required": []string{"title", "body"},
			},
		},
		{
			Name:        "cpisi_pc_inspect_staged",
			Description: "PC-ONLY: Inspect the full proposed content, _PHONE_REVIEW/ overlay path, diff summary, and live base_sha256 drift status of a Tier-3 staged copy.",
			InputSchema: map[string]any{
				"type": "object",
				"properties": map[string]any{
					"stage_id": map[string]any{"type": "string", "description": "Staged bundle ID (stg_...)"},
				},
				"required": []string{"stage_id"},
			},
		},
		{
			Name:        "cpisi_pc_verify_staged",
			Description: "PC-ONLY: Run deterministic syntax, JSON/TOML, and conflict-marker verification on a staged _PHONE_REVIEW/ copy before applying to live repo.",
			InputSchema: map[string]any{
				"type": "object",
				"properties": map[string]any{
					"stage_id": map[string]any{"type": "string", "description": "Staged bundle ID (stg_...)"},
				},
				"required": []string{"stage_id"},
			},
		},
		{
			Name:        "cpisi_pc_decide_staged",
			Description: "PC-FINAL ACTION: Apply (with base_sha256 conflict lock) or reject a Tier-3 staged phone change and notify the phone outbox.",
			InputSchema: map[string]any{
				"type": "object",
				"properties": map[string]any{
					"stage_id": map[string]any{"type": "string", "description": "Staged bundle ID (stg_...)"},
					"decision": map[string]any{"type": "string", "enum": []string{"apply", "reject"}},
					"reason":   map[string]any{"type": "string", "description": "Review rationale logged to phone outbox"},
					"force":    map[string]any{"type": "boolean", "description": "Override base_sha256 drift conflict on PC only"},
				},
				"required": []string{"stage_id", "decision"},
			},
		},
		{
			Name:        "cpisi_pc_decide_gate",
			Description: "PC-FINAL ACTION: Approve (execute inside Level 2 Sandbox) or reject a pending Tier-2B phone gate ticket and notify the phone outbox.",
			InputSchema: map[string]any{
				"type": "object",
				"properties": map[string]any{
					"gate_id":  map[string]any{"type": "string", "description": "Gate ticket ID (gate_...)"},
					"decision": map[string]any{"type": "string", "enum": []string{"approve", "reject"}},
					"reason":   map[string]any{"type": "string", "description": "Decision note logged to phone outbox"},
				},
				"required": []string{"gate_id", "decision"},
			},
		},
	}
	return append(phoneSafe, pcOnly...)
}

func mcpResourceDefs() []mcpResourceDef {
	return []mcpResourceDef{
		{
			URI:         "cpisi://airlock/status",
			Name:        "CPI-SI Airlock Status",
			Description: "Live JSON snapshot of bidirectional Phone <-> PC queues, headroom, and T4 posture.",
			MimeType:    "application/json",
		},
		{
			URI:         "cpisi://airlock/outbox",
			Name:        "PC-to-Phone Outbox Live Sheet",
			Description: "Markdown digest of outbound PC -> Phone cards and pending review items.",
			MimeType:    "text/markdown",
		},
		{
			URI:         "cpisi://airlock/staged",
			Name:        "Tier-3 Staged Phone Changes",
			Description: "JSON manifest list of incoming critical changes staged for PC review.",
			MimeType:    "application/json",
		},
	}
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Core JSON-RPC 2.0 MCP Request Handler
// -----------------------------------------------------------------------------

// HandleMCPRequest dispatches one MCP JSON-RPC 2.0 call with strict origin gating.
// Returns nil response for notifications (requests omitting `id`).
func HandleMCPRequest(cfg AirlockConfig, origin string, req MCPRequest) *MCPResponse {
	isNotification := len(bytes.TrimSpace(req.ID)) == 0
	if req.JSONRPC != "" && req.JSONRPC != "2.0" {
		if isNotification {
			return nil
		}
		return mcpErrResp(req.ID, mcpErrInvalidRequest, "jsonrpc must be 2.0")
	}
	if strings.TrimSpace(req.Method) == "" {
		if isNotification {
			return nil
		}
		return mcpErrResp(req.ID, mcpErrInvalidRequest, "method is required")
	}

	switch req.Method {
	case "initialize":
		protoVer := mcpDefaultProtocolVer
		var initParams struct {
			ProtocolVersion string `json:"protocolVersion"`
		}
		if len(req.Params) > 0 && json.Unmarshal(req.Params, &initParams) == nil {
			if initParams.ProtocolVersion == "2025-03-26" || initParams.ProtocolVersion == "2024-11-05" {
				protoVer = initParams.ProtocolVersion
			}
		}
		return mcpOKResp(req.ID, map[string]any{
			"protocolVersion": protoVer,
			"capabilities": map[string]any{
				"tools":     map[string]any{},
				"resources": map[string]any{},
			},
			"serverInfo": map[string]any{
				"name":    mcpServerName,
				"version": "0.1.3-dev",
			},
			"instructions": fmt.Sprintf("CPI-SI 4-Tier T4 Airlock MCP (%s). Minor items pass unhindered; gated actions run behind sandbox/tickets; critical file edits stage for PC review; PC holds final apply/approve authority.", origin),
		})

	case "notifications/initialized", "notifications/cancelled":
		return nil

	case "ping":
		if isNotification {
			return nil
		}
		return mcpOKResp(req.ID, map[string]any{})

	case "tools/list":
		return mcpOKResp(req.ID, map[string]any{
			"tools": mcpToolsForOrigin(origin),
		})

	case "tools/call":
		var params struct {
			Name      string         `json:"name"`
			Arguments map[string]any `json:"arguments"`
		}
		if err := json.Unmarshal(req.Params, &params); err != nil || strings.TrimSpace(params.Name) == "" {
			return mcpErrResp(req.ID, mcpErrInvalidParams, "tools/call requires name and arguments")
		}
		res := executeMCPTool(cfg, origin, params.Name, params.Arguments)
		return mcpOKResp(req.ID, res)

	case "resources/list":
		return mcpOKResp(req.ID, map[string]any{
			"resources": mcpResourceDefs(),
		})

	case "resources/read":
		var params struct {
			URI string `json:"uri"`
		}
		if err := json.Unmarshal(req.Params, &params); err != nil || strings.TrimSpace(params.URI) == "" {
			return mcpErrResp(req.ID, mcpErrInvalidParams, "resources/read requires uri")
		}
		contents, err := readMCPResource(cfg, params.URI)
		if err != nil {
			return mcpErrResp(req.ID, mcpErrInvalidParams, err.Error())
		}
		return mcpOKResp(req.ID, map[string]any{"contents": contents})

	default:
		if isNotification {
			return nil
		}
		return mcpErrResp(req.ID, mcpErrMethodNotFound, fmt.Sprintf("method %q not supported", req.Method))
	}
}

func executeMCPTool(cfg AirlockConfig, origin, name string, args map[string]any) mcpCallResult {
	if args == nil {
		args = map[string]any{}
	}
	// Hard asymmetric origin wall for all PC-exclusive tools.
	if strings.HasPrefix(name, "cpisi_pc_") && origin != OriginLocalPC {
		msg := fmt.Sprintf("-1:ROLLBACK PC_FINAL_ONLY: tool %q requires local_pc origin (remote_phone denied)", name)
		recordAirlockAudit(cfg, origin, "mcp_pc_tool_denied", AirlockTierBlocked, "-1:ROLLBACK", msg)
		return mcpErrorToolResult(msg)
	}

	switch name {
	case "cpisi_bridge_status":
		st, err := GetAirlockStatus(cfg)
		if err != nil {
			return mcpErrorToolResult(err.Error())
		}
		return mcpJSONToolResult(st, false)

	case "cpisi_phone_pass_through":
		rec, err := SubmitPhoneRequest(cfg, PhoneIngressRequest{
			Kind:     "note",
			Title:    argString(args, "title"),
			Body:     argString(args, "body"),
			DeviceID: argString(args, "device_id"),
		})
		if err != nil {
			return mcpErrorToolResult(err.Error())
		}
		return mcpJSONToolResult(rec, rec.Tier == AirlockTierBlocked)

	case "cpisi_phone_gated_action":
		rec, err := SubmitPhoneRequest(cfg, PhoneIngressRequest{
			Kind:       "action",
			ActionVerb: argString(args, "action_verb"),
			CmdArgs:    argStringSlice(args, "cmd_args"),
			Title:      argString(args, "title"),
			Rationale:  argString(args, "rationale"),
			DeviceID:   argString(args, "device_id"),
		})
		if err != nil {
			return mcpErrorToolResult(err.Error())
		}
		return mcpJSONToolResult(rec, rec.Tier == AirlockTierBlocked)

	case "cpisi_phone_stage_change":
		rec, err := SubmitPhoneRequest(cfg, PhoneIngressRequest{
			Kind:            "stage",
			TargetPath:      argString(args, "target_path"),
			ProposedContent: argString(args, "proposed_content"),
			Title:           argString(args, "title"),
			Rationale:       argString(args, "rationale"),
			DeviceID:        argString(args, "device_id"),
		})
		if err != nil {
			return mcpErrorToolResult(err.Error())
		}
		return mcpJSONToolResult(rec, rec.Tier == AirlockTierBlocked)

	case "cpisi_phone_poll_outbox":
		items, err := ListOutboxMessages(cfg, argBool(args, "unacked_only"), argInt(args, "limit", airlockDefaultLimit))
		if err != nil {
			return mcpErrorToolResult(err.Error())
		}
		return mcpJSONToolResult(map[string]any{"count": len(items), "outbox": items}, false)

	case "cpisi_phone_ack_outbox":
		rec, err := SubmitPhoneRequest(cfg, PhoneIngressRequest{
			Kind:     "ack",
			OutboxID: argString(args, "outbox_id"),
			DeviceID: argString(args, "device_id"),
			Body:     argString(args, "note"),
		})
		if err != nil {
			return mcpErrorToolResult(err.Error())
		}
		return mcpJSONToolResult(rec, rec.T4State != "+1:CLEAR")

	case "cpisi_list_staged_and_gates":
		staged, _ := ListStagedChanges(cfg)
		gates, _ := ListGateTickets(cfg)
		return mcpJSONToolResult(map[string]any{
			"staged_count": len(staged),
			"staged":       staged,
			"gates_count":  len(gates),
			"gates":        gates,
		}, false)

	case "cpisi_pc_send_to_phone":
		msg, err := SendPCMessageToPhone(cfg, origin, OutboxMessage{
			Title:    argString(args, "title"),
			Body:     argString(args, "body"),
			Kind:     argString(args, "kind"),
			T4State:  argString(args, "t4_state"),
			Priority: argString(args, "priority"),
		})
		if err != nil {
			return mcpErrorToolResult(err.Error())
		}
		return mcpJSONToolResult(msg, false)

	case "cpisi_pc_inspect_staged":
		det, err := InspectStagedChange(cfg, argString(args, "stage_id"))
		if err != nil {
			return mcpErrorToolResult(err.Error())
		}
		return mcpJSONToolResult(det, false)

	case "cpisi_pc_verify_staged":
		vRec, err := VerifyStagedChange(cfg, argString(args, "stage_id"))
		if err != nil {
			return mcpErrorToolResult(err.Error())
		}
		return mcpJSONToolResult(vRec, !vRec.Passed)

	case "cpisi_pc_decide_staged":
		rec, err := DecideStagedChange(
			cfg,
			origin,
			argString(args, "stage_id"),
			argString(args, "decision"),
			argString(args, "reason"),
			argBool(args, "force"),
		)
		if err != nil {
			if rec != nil {
				return mcpJSONToolResult(rec, true)
			}
			return mcpErrorToolResult(err.Error())
		}
		return mcpJSONToolResult(rec, false)

	case "cpisi_pc_decide_gate":
		rec, err := DecideGateTicket(
			cfg,
			origin,
			argString(args, "gate_id"),
			argString(args, "decision"),
			argString(args, "reason"),
		)
		if err != nil {
			if rec != nil {
				return mcpJSONToolResult(rec, true)
			}
			return mcpErrorToolResult(err.Error())
		}
		return mcpJSONToolResult(rec, false)

	default:
		return mcpErrorToolResult(fmt.Sprintf("unknown MCP tool %q", name))
	}
}

func readMCPResource(cfg AirlockConfig, uri string) ([]map[string]any, error) {
	switch uri {
	case "cpisi://airlock/status":
		st, err := GetAirlockStatus(cfg)
		if err != nil {
			return nil, err
		}
		raw, _ := json.MarshalIndent(st, "", "  ")
		return []map[string]any{{"uri": uri, "mimeType": "application/json", "text": string(raw)}}, nil
	case "cpisi://airlock/outbox":
		p, err := RenderOutboxMarkdown(cfg)
		if err != nil {
			return nil, err
		}
		raw, err := os.ReadFile(p)
		if err != nil {
			return nil, err
		}
		return []map[string]any{{"uri": uri, "mimeType": "text/markdown", "text": string(raw)}}, nil
	case "cpisi://airlock/staged":
		items, err := ListStagedChanges(cfg)
		if err != nil {
			return nil, err
		}
		raw, _ := json.MarshalIndent(items, "", "  ")
		return []map[string]any{{"uri": uri, "mimeType": "application/json", "text": string(raw)}}, nil
	default:
		return nil, fmt.Errorf("unknown resource URI %q", uri)
	}
}

func mcpOKResp(id json.RawMessage, result any) *MCPResponse {
	return &MCPResponse{JSONRPC: "2.0", ID: id, Result: result}
}

func mcpErrResp(id json.RawMessage, code int, msg string) *MCPResponse {
	return &MCPResponse{JSONRPC: "2.0", ID: id, Error: &MCPError{Code: code, Message: msg}}
}

func mcpJSONToolResult(v any, isErr bool) mcpCallResult {
	raw, _ := json.MarshalIndent(v, "", "  ")
	return mcpCallResult{
		Content:           []mcpTextContent{{Type: "text", Text: string(raw)}},
		StructuredContent: v,
		IsError:           isErr,
	}
}

func mcpErrorToolResult(msg string) mcpCallResult {
	return mcpCallResult{
		Content: []mcpTextContent{{Type: "text", Text: msg}},
		IsError: true,
	}
}

func argString(m map[string]any, key string) string {
	v, ok := m[key]
	if !ok || v == nil {
		return ""
	}
	if s, ok := v.(string); ok {
		return s
	}
	return fmt.Sprint(v)
}

func argBool(m map[string]any, key string) bool {
	v, ok := m[key]
	if !ok || v == nil {
		return false
	}
	if b, ok := v.(bool); ok {
		return b
	}
	return false
}

func argStringSlice(m map[string]any, key string) []string {
	v, ok := m[key]
	if !ok || v == nil {
		return nil
	}
	switch s := v.(type) {
	case []string:
		return append([]string(nil), s...)
	case []any:
		out := make([]string, 0, len(s))
		for _, item := range s {
			if str := strings.TrimSpace(fmt.Sprint(item)); str != "" {
				out = append(out, str)
			}
		}
		return out
	}
	return nil
}

func argInt(m map[string]any, key string, def int) int {
	v, ok := m[key]
	if !ok || v == nil {
		return def
	}
	switch n := v.(type) {
	case float64:
		if int(n) > 0 {
			return int(n)
		}
	case int:
		if n > 0 {
			return n
		}
	}
	return def
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Auto-Framed Stdio MCP Server (JSONL + Content-Length)
// -----------------------------------------------------------------------------

// ServeMCPStdio runs the MCP JSON-RPC 2.0 server over stdin/stdout cleanly.
func ServeMCPStdio(cfg AirlockConfig, origin string, stdin io.Reader, stdout io.Writer) error {
	if _, err := InitAirlock(cfg); err != nil {
		return err
	}
	br := bufio.NewReaderSize(stdin, 64*1024)
	for {
		payload, useContentLength, err := readNextMCPFrame(br)
		if err != nil {
			if errors.Is(err, io.EOF) {
				return nil
			}
			return err
		}
		if len(bytes.TrimSpace(payload)) == 0 {
			continue
		}
		var req MCPRequest
		if uerr := json.Unmarshal(payload, &req); uerr != nil {
			_ = writeMCPFrame(stdout, mcpErrResp(json.RawMessage("null"), mcpErrParse, "invalid JSON-RPC frame"), useContentLength)
			continue
		}
		resp := HandleMCPRequest(cfg, origin, req)
		if resp == nil {
			continue
		}
		if werr := writeMCPFrame(stdout, resp, useContentLength); werr != nil {
			return werr
		}
	}
}

func readNextMCPFrame(br *bufio.Reader) ([]byte, bool, error) {
	for {
		line, err := br.ReadString('\n')
		if err != nil && len(line) == 0 {
			return nil, false, err
		}
		trimmed := strings.TrimSpace(line)
		if trimmed == "" {
			if err != nil {
				return nil, false, err
			}
			continue
		}
		if strings.HasPrefix(strings.ToLower(trimmed), "content-length:") {
			val := strings.TrimSpace(trimmed[len("content-length:"):])
			n, perr := strconv.Atoi(val)
			if perr != nil || n < 0 || n > maxMCPHTTPBodyBytes {
				return nil, true, fmt.Errorf("invalid Content-Length %q", val)
			}
			// Drain remaining headers until blank line.
			for {
				hdr, herr := br.ReadString('\n')
				if herr != nil {
					return nil, true, herr
				}
				if strings.TrimSpace(hdr) == "" {
					break
				}
			}
			body := make([]byte, n)
			if _, rerr := io.ReadFull(br, body); rerr != nil {
				return nil, true, rerr
			}
			return body, true, nil
		}
		return []byte(trimmed), false, nil
	}
}

func writeMCPFrame(w io.Writer, resp *MCPResponse, useContentLength bool) error {
	raw, err := json.Marshal(resp)
	if err != nil {
		return err
	}
	if useContentLength {
		_, err = fmt.Fprintf(w, "Content-Length: %d\r\n\r\n%s", len(raw), raw)
		return err
	}
	_, err = fmt.Fprintf(w, "%s\n", raw)
	return err
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.4: Bidirectional HTTP REST API, Streamable HTTP /mcp & HUD
// -----------------------------------------------------------------------------

// NewAirlockHTTPMux builds the full HTTP router with zero remote PC-final paths.
func NewAirlockHTTPMux(cfg AirlockConfig) *http.ServeMux {
	mux := http.NewServeMux()

	mux.HandleFunc("/healthz", func(w http.ResponseWriter, r *http.Request) {
		writeHTTPJSON(w, http.StatusOK, map[string]any{
			"ok":      true,
			"service": mcpServerName,
			"version": "0.1.3-dev",
			"t4":      "CLEAR:AWAIT",
		})
	})

	mux.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/" {
			http.NotFound(w, r)
			return
		}
		w.Header().Set("Content-Type", "text/html; charset=utf-8")
		w.Header().Set("Cache-Control", "no-store")
		_, _ = io.WriteString(w, companionWebHUDHTML)
	})

	requireAuth := func(next http.HandlerFunc) http.HandlerFunc {
		return func(w http.ResponseWriter, r *http.Request) {
			tok := extractBearerToken(r)
			if !VerifyAirlockToken(cfg.AirlockRoot, tok) {
				recordAirlockAudit(cfg, OriginRemotePhone, "http_auth_denied", AirlockTierBlocked, "-1:ROLLBACK", r.Method+" "+r.URL.Path)
				w.Header().Set("WWW-Authenticate", `Bearer realm="cpisi-airlock"`)
				writeHTTPJSON(w, http.StatusUnauthorized, map[string]any{
					"error":    "unauthorized: valid Bearer pairing token required",
					"t4_state": "-1:ROLLBACK",
				})
				return
			}
			next(w, r)
		}
	}

	mux.HandleFunc("/api/v1/status", requireAuth(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodGet {
			writeHTTPJSON(w, http.StatusMethodNotAllowed, map[string]string{"error": "GET required"})
			return
		}
		st, err := GetAirlockStatus(cfg)
		if err != nil {
			writeHTTPJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
		writeHTTPJSON(w, http.StatusOK, st)
	}))

	mux.HandleFunc("/api/v1/phone-to-pc", requireAuth(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost {
			writeHTTPJSON(w, http.StatusMethodNotAllowed, map[string]string{"error": "POST required"})
			return
		}
		body, err := io.ReadAll(io.LimitReader(r.Body, maxMCPHTTPBodyBytes))
		if err != nil {
			writeHTTPJSON(w, http.StatusBadRequest, map[string]string{"error": "unable to read body"})
			return
		}
		var req PhoneIngressRequest
		if err := json.Unmarshal(body, &req); err != nil {
			writeHTTPJSON(w, http.StatusBadRequest, map[string]string{"error": "invalid JSON payload"})
			return
		}
		rec, err := SubmitPhoneRequest(cfg, req)
		if err != nil {
			writeHTTPJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
		status := http.StatusOK
		if rec.Tier == AirlockTierBlocked {
			status = http.StatusForbidden
		} else if rec.Tier == AirlockTierStagedReview || rec.Status == GateStatusPending {
			status = http.StatusAccepted
		}
		writeHTTPJSON(w, status, rec)
	}))

	mux.HandleFunc("/api/v1/pc-to-phone", requireAuth(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodGet {
			writeHTTPJSON(w, http.StatusMethodNotAllowed, map[string]string{"error": "GET required"})
			return
		}
		unacked := r.URL.Query().Get("unacked_only") == "true"
		limit := airlockDefaultLimit
		if q := r.URL.Query().Get("limit"); q != "" {
			if n, err := strconv.Atoi(q); err == nil && n > 0 && n <= 100 {
				limit = n
			}
		}
		items, err := ListOutboxMessages(cfg, unacked, limit)
		if err != nil {
			writeHTTPJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
		writeHTTPJSON(w, http.StatusOK, map[string]any{"count": len(items), "outbox": items})
	}))

	mux.HandleFunc("/api/v1/pc-to-phone/ack", requireAuth(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost {
			writeHTTPJSON(w, http.StatusMethodNotAllowed, map[string]string{"error": "POST required"})
			return
		}
		body, _ := io.ReadAll(io.LimitReader(r.Body, 32*1024))
		var req struct {
			OutboxID string `json:"outbox_id"`
			ID       string `json:"id"`
			DeviceID string `json:"device_id"`
			Note     string `json:"note"`
		}
		if err := json.Unmarshal(body, &req); err != nil {
			writeHTTPJSON(w, http.StatusBadRequest, map[string]string{"error": "invalid JSON payload"})
			return
		}
		oid := strings.TrimSpace(req.OutboxID)
		if oid == "" {
			oid = strings.TrimSpace(req.ID)
		}
		rec, err := SubmitPhoneRequest(cfg, PhoneIngressRequest{
			Kind:     "ack",
			OutboxID: oid,
			DeviceID: req.DeviceID,
			Body:     req.Note,
		})
		if err != nil {
			writeHTTPJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
		writeHTTPJSON(w, http.StatusOK, rec)
	}))

	mux.HandleFunc("/api/v1/staged", requireAuth(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodGet {
			writeHTTPJSON(w, http.StatusMethodNotAllowed, map[string]string{"error": "GET required (apply/reject are PC-final only)"})
			return
		}
		items, err := ListStagedChanges(cfg)
		if err != nil {
			writeHTTPJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
		writeHTTPJSON(w, http.StatusOK, map[string]any{"count": len(items), "staged": items})
	}))

	mux.HandleFunc("/api/v1/gates", requireAuth(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodGet {
			writeHTTPJSON(w, http.StatusMethodNotAllowed, map[string]string{"error": "GET required (approve/reject are PC-final only)"})
			return
		}
		items, err := ListGateTickets(cfg)
		if err != nil {
			writeHTTPJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
		writeHTTPJSON(w, http.StatusOK, map[string]any{"count": len(items), "gates": items})
	}))

	mux.HandleFunc("/api/v1/live-token", requireAuth(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost {
			writeHTTPJSON(w, http.StatusMethodNotAllowed, map[string]string{"error": "POST required"})
			return
		}
		dryRun := r.URL.Query().Get("dry_run") == "true"
		rec, err := MintGeminiLiveEphemeralToken(cfg, dryRun)
		if err != nil {
			writeHTTPJSON(w, http.StatusBadGateway, rec)
			return
		}
		writeHTTPJSON(w, http.StatusOK, rec)
	}))

	// Streamable HTTP MCP endpoint locked strictly to OriginRemotePhone.
	mux.HandleFunc("/mcp", requireAuth(NewMCPHTTPHandler(cfg, OriginRemotePhone)))

	return mux
}

// NewMCPHTTPHandler implements MCP Streamable HTTP (2025-03-26) over JSON.
func NewMCPHTTPHandler(cfg AirlockConfig, origin string) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		switch r.Method {
		case http.MethodDelete:
			w.WriteHeader(http.StatusOK)
			return
		case http.MethodGet:
			writeHTTPJSON(w, http.StatusMethodNotAllowed, map[string]string{
				"error": "use POST /mcp with JSON-RPC 2.0 payloads (stateless Streamable HTTP)",
			})
			return
		case http.MethodPost:
		default:
			writeHTTPJSON(w, http.StatusMethodNotAllowed, map[string]string{"error": "POST required"})
			return
		}

		body, err := io.ReadAll(io.LimitReader(r.Body, maxMCPHTTPBodyBytes))
		if err != nil {
			writeHTTPJSON(w, http.StatusBadRequest, mcpErrResp(json.RawMessage("null"), mcpErrParse, "read error"))
			return
		}
		trimmed := bytes.TrimSpace(body)
		if len(trimmed) == 0 {
			writeHTTPJSON(w, http.StatusBadRequest, mcpErrResp(json.RawMessage("null"), mcpErrParse, "empty body"))
			return
		}

		sid := r.Header.Get(mcpSessionHeaderName)
		if sid == "" {
			sid = makeAirlockID("mcp")
		}
		w.Header().Set(mcpSessionHeaderName, sid)

		// Support JSON-RPC batch arrays cleanly.
		if trimmed[0] == '[' {
			var batch []MCPRequest
			if err := json.Unmarshal(trimmed, &batch); err != nil {
				writeHTTPJSON(w, http.StatusBadRequest, mcpErrResp(json.RawMessage("null"), mcpErrParse, "invalid batch JSON"))
				return
			}
			var responses []*MCPResponse
			for _, req := range batch {
				if resp := HandleMCPRequest(cfg, origin, req); resp != nil {
					responses = append(responses, resp)
				}
			}
			if len(responses) == 0 {
				w.WriteHeader(http.StatusAccepted)
				return
			}
			writeHTTPJSON(w, http.StatusOK, responses)
			return
		}

		var single MCPRequest
		if err := json.Unmarshal(trimmed, &single); err != nil {
			writeHTTPJSON(w, http.StatusBadRequest, mcpErrResp(json.RawMessage("null"), mcpErrParse, "invalid JSON-RPC object"))
			return
		}
		resp := HandleMCPRequest(cfg, origin, single)
		if resp == nil {
			w.WriteHeader(http.StatusAccepted)
			return
		}
		writeHTTPJSON(w, http.StatusOK, resp)
	}
}

// ServeAirlockHTTP listens on bindAddr and serves the HUD, REST API & /mcp.
func ServeAirlockHTTP(cfg AirlockConfig, bindAddr string, out io.Writer) error {
	_, masked, err := EnsureAirlockToken(cfg.AirlockRoot, false)
	if err != nil {
		return err
	}
	srv := &http.Server{
		Addr:              bindAddr,
		Handler:           NewAirlockHTTPMux(cfg),
		ReadHeaderTimeout: 10 * time.Second,
		ReadTimeout:       30 * time.Second,
		WriteTimeout:      130 * time.Second,
		IdleTimeout:       60 * time.Second,
	}
	_, _ = fmt.Fprintf(out, "CPI_SI_AIRLOCK_HTTP_READY bind=%s token=%s mcp=/mcp hud=/\n", bindAddr, masked)
	return srv.ListenAndServe()
}

func extractBearerToken(r *http.Request) string {
	auth := strings.TrimSpace(r.Header.Get("Authorization"))
	if len(auth) > 7 && strings.EqualFold(auth[:7], "Bearer ") {
		return strings.TrimSpace(auth[7:])
	}
	return strings.TrimSpace(r.Header.Get("X-CPISI-Token"))
}

func writeHTTPJSON(w http.ResponseWriter, code int, v any) {
	w.Header().Set("Content-Type", mcpContentTypeJSON)
	w.Header().Set("Cache-Control", "no-store")
	w.WriteHeader(code)
	_ = json.NewEncoder(w).Encode(v)
}

// companionWebHUDHTML serves the zero-dep Mobile & PC Web Companion HUD.
const companionWebHUDHTML = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>CPI-SI Light IDE Companion (&lt;-&gt; Full PC IDE)</title>
<style>
:root{--bg:#0d1117;--card:#161b22;--bd:#30363d;--fg:#e6edf3;--mut:#8b949e;--ok:#3fb950;--aw:#d29922;--rb:#f85149;--acc:#58a6ff}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.45 system-ui,-apple-system,sans-serif;padding:14px}
.wrap{max-width:860px;margin:0 auto}.hdr{display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:12px}
.badge{padding:4px 10px;border-radius:999px;font-size:12px;font-weight:700;background:#1f2937;border:1px solid var(--bd)}
.card{background:var(--card);border:1px solid var(--bd);border-radius:10px;padding:14px;margin-bottom:12px}
h1{font-size:18px;margin:0}h2{font-size:15px;margin:0 0 8px;color:var(--acc)}
input,textarea,select{width:100%;background:#0b0f14;color:var(--fg);border:1px solid var(--bd);border-radius:8px;padding:9px;margin:5px 0 10px;font:inherit}
textarea{min-height:82px;font-family:ui-monospace,monospace;font-size:13px}
button{background:#238636;color:#fff;border:0;border-radius:8px;padding:9px 14px;font-weight:600;cursor:pointer;margin-right:6px}
button.sec{background:#21262d;border:1px solid var(--bd)}
pre{background:#0b0f14;border:1px solid var(--bd);border-radius:8px;padding:10px;overflow:auto;font-size:12px;max-height:260px}
.row{display:grid;grid-template-columns:1fr 1fr;gap:10px}@media(max-width:640px){.row{grid-template-columns:1fr}}
.mut{color:var(--mut);font-size:12px}
</style>
</head>
<body>
<div class="wrap">
  <div class="hdr">
    <h1>CPI-SI Light IDE Companion (&lt;-&gt; Full PC IDE)</h1>
    <span class="badge" id="posture">0:AWAIT (UNPAIRED)</span>
  </div>
  <div class="card">
    <h2>Pairing Token (Session-Only Memory)</h2>
    <input id="tok" type="password" placeholder="Paste token from PC: cpisi-airlock --token --reveal">
    <button onclick="saveTok()">Pair &amp; Refresh</button>
    <button class="sec" onclick="refreshAll()">Refresh Status + Outbox</button>
    <p class="mut">Pocket Light IDE (80-90% Docs &amp; Planning -&gt; _PHONE_REVIEW/docs_and_plans/, 10-20% Scripts &amp; Repo Copies -&gt; _PHONE_REVIEW/&lt;path&gt;). Non-Regression Law: safe verbs &amp; simple additive installs run cleanly; escalated commands queue for PC review; Zero-Brick floor hard-blocks.</p>
  </div>
  <div class="row">
    <div class="card">
      <h2>Docs &amp; Planning (+1:CLEAR Unhindered)</h2>
      <input id="nTitle" placeholder="Doc, plan, or field note title">
      <textarea id="nBody" placeholder="Outline, architecture note, or voice transcript..."></textarea>
      <button onclick="sendNote()">Send to _PHONE_REVIEW/docs_and_plans/</button>
    </div>
    <div class="card">
      <h2>Ring-1 Safe / Ring-2 Escalated PC Action</h2>
      <select id="verb">
        <option value="status">status (Ring-1 Auto-Safe)</option>
        <option value="bios-audit">bios-audit (Ring-1 Auto-Safe)</option>
        <option value="watchman">watchman (Ring-1 Auto-Safe)</option>
        <option value="airlock-staged">airlock-staged (Ring-1 Auto-Safe)</option>
        <option value="links-check">links-check (Ring-1 Auto-Safe)</option>
        <option value="bridge-status">bridge-status (Ring-1 Auto-Safe)</option>
        <option value="bridge-pull">bridge-pull (Ring-1 Auto-Safe)</option>
        <option value="tui-status">tui-status (Ring-1 Auto-Safe)</option>
        <option value="bridge-sync">bridge-sync (Ring-2 PC Gate Ticket)</option>
        <option value="build">build (Ring-2 PC Gate Ticket)</option>
        <option value="">-- Custom Command Args Below --</option>
      </select>
      <input id="aCmd" placeholder="Optional cmd args (e.g., go install tool@latest)">
      <input id="aRat" placeholder="Rationale (optional)">
      <button onclick="runAction()">Dispatch Action</button>
    </div>
  </div>
  <div class="card">
    <h2>Stage Script or Repo File Copy into _PHONE_REVIEW/ (0:AWAIT)</h2>
    <input id="sPath" placeholder="Repo-relative path (e.g., scripts/helper.sh or docs/notes.md)">
    <input id="sTitle" placeholder="Short change summary">
    <textarea id="sBody" placeholder="Full script or modified file copy (live repo file stays untouched until PC verifies &amp; promotes)"></textarea>
    <button onclick="stageChange()">Stage Copy in _PHONE_REVIEW/</button>
  </div>
  <div class="card">
    <h2>PC -&gt; Phone Outbox &amp; Live Receipt</h2>
    <pre id="out">Pair above to load PC status and outbox cards.</pre>
  </div>
</div>
<script>
const $=id=>document.getElementById(id);
if(sessionStorage.cpisiTok)$('tok').value=sessionStorage.cpisiTok;
function hdr(){return {'Content-Type':'application/json','Authorization':'Bearer '+(sessionStorage.cpisiTok||'')};}
async function api(path,opt){const r=await fetch(path,opt);const t=await r.text();try{return {s:r.status,d:JSON.parse(t)};}catch{return {s:r.status,d:t};}}
async function saveTok(){sessionStorage.cpisiTok=$('tok').value.trim();await refreshAll();}
async function refreshAll(){
  const st=await api('/api/v1/status',{headers:hdr()});
  const ob=await api('/api/v1/pc-to-phone?limit=10',{headers:hdr()});
  if(st.s===200){$('posture').textContent=st.d.t4_posture+' | review='+st.d.pending_staged_count+' gates='+st.d.pending_gates_count;}
  $('out').textContent=JSON.stringify({status:st.d,outbox:ob.d},null,2);
}
async function sendNote(){
  const r=await api('/api/v1/phone-to-pc',{method:'POST',headers:hdr(),body:JSON.stringify({kind:'note',title:$('nTitle').value,body:$('nBody').value,device_id:'light-ide-hud'})});
  $('out').textContent=JSON.stringify(r.d,null,2);
}
async function runAction(){
  const rawCmd=$('aCmd').value.trim();
  const payload={kind:'action',action_verb:$('verb').value,rationale:$('aRat').value,device_id:'light-ide-hud'};
  if(rawCmd){payload.action_verb='';payload.cmd_args=rawCmd.split(/\s+/);}
  const r=await api('/api/v1/phone-to-pc',{method:'POST',headers:hdr(),body:JSON.stringify(payload)});
  $('out').textContent=JSON.stringify(r.d,null,2);
}
async function stageChange(){
  const r=await api('/api/v1/phone-to-pc',{method:'POST',headers:hdr(),body:JSON.stringify({kind:'stage',target_path:$('sPath').value,title:$('sTitle').value,proposed_content:$('sBody').value,device_id:'light-ide-hud'})});
  $('out').textContent=JSON.stringify(r.d,null,2);
}
</script>
</body>
</html>
`

// memHTTPWriter is a zero-testing-dependency http.ResponseWriter for Block 4.
type memHTTPWriter struct {
	header http.Header
	code   int
	body   bytes.Buffer
}

func newMemHTTPWriter() *memHTTPWriter {
	return &memHTTPWriter{header: make(http.Header), code: http.StatusOK}
}

func (m *memHTTPWriter) Header() http.Header         { return m.header }
func (m *memHTTPWriter) WriteHeader(statusCode int)  { m.code = statusCode }
func (m *memHTTPWriter) Write(p []byte) (int, error) { return m.body.Write(p) }

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Hermetic 4-Section Pre-Flight Self-Audit for substrate/bridge_mcp )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 3: Dual-Transport MCP Server & Companion HTTP API
// Module:        cog.agent.tools.cpi_si_cli.bridge_mcp
// Mission:       Prove MCP initialize, tool asymmetry, auth & Streamable /mcp.
// =============================================================================

// PreflightBridgeMCP runs a 4-section hermetic audit of MCP + HTTP handlers.
//
// @triggers tests/unit/substrate/bridge_mcp_test.go
func PreflightBridgeMCP() CheckResult {
	const check = "bridge_mcp_preflight_4section"
	tmp, err := os.MkdirTemp("", "cpisi-mcp-preflight-*")
	if err != nil {
		return CheckFail(SeverityCritical, ModuleIDBridgeMCP, check, err.Error())
	}
	defer func() { _ = os.RemoveAll(tmp) }()

	agentsDir := filepath.Join(tmp, "omnicode", ".agents")
	_ = os.MkdirAll(filepath.Join(agentsDir, "scratchpads", "active"), 0o755)
	cfg, err := ResolveAirlockConfig(agentsDir, tmp, filepath.Join(tmp, "target", "companion_airlock"))
	if err != nil {
		return CheckFail(SeverityCritical, ModuleIDBridgeMCP, check, err.Error())
	}
	if _, err := InitAirlock(cfg); err != nil {
		return CheckFail(SeverityCritical, ModuleIDBridgeMCP, check, err.Error())
	}
	rawTok, _, err := EnsureAirlockToken(cfg.AirlockRoot, false)
	if err != nil {
		return CheckFail(SeverityCritical, ModuleIDBridgeMCP, check, err.Error())
	}

	// Micro Check 1 (Always Pass): initialize + asymmetric tools/list counts.
	initResp := HandleMCPRequest(cfg, OriginLocalPC, MCPRequest{
		JSONRPC: "2.0",
		ID:      json.RawMessage("1"),
		Method:  "initialize",
		Params:  json.RawMessage(`{"protocolVersion":"2025-03-26"}`),
	})
	if initResp == nil || initResp.Error != nil {
		return CheckFail(SeverityCritical, ModuleIDBridgeMCP, check, "Sec 1 initialize failed")
	}
	pcTools := mcpToolsForOrigin(OriginLocalPC)
	phoneTools := mcpToolsForOrigin(OriginRemotePhone)
	if len(pcTools) != mcpToolCountLocalPC || len(phoneTools) != mcpToolCountRemotePhone {
		return CheckFail(SeverityCritical, ModuleIDBridgeMCP, check, fmt.Sprintf("Sec 1 tool asymmetry mismatch: pc=%d phone=%d", len(pcTools), len(phoneTools)))
	}

	// Micro Check 2 (Never Fail): Unauthenticated HTTP returns 401 and remote
	// MCP hard-denies PC-only tool invocation.
	mux := NewAirlockHTTPMux(cfg)
	w401 := newMemHTTPWriter()
	req401, _ := http.NewRequest(http.MethodGet, "/api/v1/status", nil)
	mux.ServeHTTP(w401, req401)
	if w401.code != http.StatusUnauthorized {
		return CheckFail(SeverityCritical, ModuleIDBridgeMCP, check, fmt.Sprintf("Sec 2 expected 401, got %d", w401.code))
	}
	denyResp := HandleMCPRequest(cfg, OriginRemotePhone, MCPRequest{
		JSONRPC: "2.0",
		ID:      json.RawMessage("2"),
		Method:  "tools/call",
		Params:  json.RawMessage(`{"name":"cpisi_pc_decide_staged","arguments":{"stage_id":"stg_1","decision":"apply"}}`),
	})
	if denyResp == nil || denyResp.Result == nil {
		return CheckFail(SeverityCritical, ModuleIDBridgeMCP, check, "Sec 2 remote PC-tool call returned empty response")
	}
	callRes, ok := denyResp.Result.(mcpCallResult)
	if !ok || !callRes.IsError {
		return CheckFail(SeverityCritical, ModuleIDBridgeMCP, check, "Sec 2 remote PC-tool call was not marked isError")
	}

	// Micro Check 3 (Invariants & Limits): Streamable HTTP notification returns 202.
	w202 := newMemHTTPWriter()
	reqNotif, _ := http.NewRequest(http.MethodPost, "/mcp", strings.NewReader(`{"jsonrpc":"2.0","method":"notifications/initialized"}`))
	reqNotif.Header.Set("Authorization", "Bearer "+rawTok)
	mux.ServeHTTP(w202, reqNotif)
	if w202.code != http.StatusAccepted {
		return CheckFail(SeverityCritical, ModuleIDBridgeMCP, check, fmt.Sprintf("Sec 3 expected 202 for notification, got %d", w202.code))
	}

	// Micro Check 4 (Emergence): Authorized Streamable HTTP /mcp + REST round-trip.
	wNote := newMemHTTPWriter()
	reqNote, _ := http.NewRequest(http.MethodPost, "/api/v1/phone-to-pc", strings.NewReader(`{"kind":"note","title":"Preflight","body":"hello pc","device_id":"phone"}`))
	reqNote.Header.Set("Authorization", "Bearer "+rawTok)
	mux.ServeHTTP(wNote, reqNote)
	if wNote.code != http.StatusOK || !strings.Contains(wNote.body.String(), AirlockTierPassThrough) {
		return CheckFail(SeverityCritical, ModuleIDBridgeMCP, check, fmt.Sprintf("Sec 4 REST note failed: %d %s", wNote.code, wNote.body.String()))
	}

	return CheckPass(ModuleIDBridgeMCP, check, "Dual-transport MCP (12 PC / 7 Phone) & Bearer HTTP API passed all 4 gates.")
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Handshake & Seal )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 3: Dual-Transport MCP Server & Companion HTTP API
// Module:        cog.agent.tools.cpi_si_cli.bridge_mcp
// Mission:       Expose synchronous readiness predicate for substrate/bridge_mcp.
// =============================================================================

// IsBridgeMCPReady reports whether substrate/bridge_mcp passes its self-audit.
func IsBridgeMCPReady() bool {
	return PreflightBridgeMCP().IsPass()
}

// End of substrate/bridge_mcp.go
