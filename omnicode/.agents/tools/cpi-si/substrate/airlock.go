// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Identity, Provenance, Scaling Telemetry & Architectural Boundaries )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          substrate/airlock.go
// @id            cog.agent.tools.cpi_si_cli.airlock
// @layer         Layer 3: Bidirectional Light-IDE <-> Full-IDE T4 Airlock Core
// @archetype     covenant_airlock | light_ide_overlay_and_non_regression_gate
// @version       0.2.0-dev
// @interface_rev Rev 5
// @created       2026-12-17
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        CPI-SI Portable Cognitive BIOS CLI & Companion Control Plane
// @role          Drive Unified _PHONE_REVIEW/ Overlay, Non-Regression Safe-
//                Install & Escalation Classifier, Pre-Promotion Verifier & Ping
// @maturity      Rev 5 Operational Baseline | Light-IDE <-> Full-IDE Bus
// @chassis       zero-external-deps | Pure Go 1.26 stdlib + atomic WAL rename
// @scale         O(1) token/hygiene/ring checks; O(N) bounded JSONL & MD scan
// @seams         in: substrate/sandbox, paths, host, types | out: _PHONE_REVIEW
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, <=80 cols).
//                2. Zero external Go dependencies (100% stdlib).
//                3. Non-Regression Law: phone can initiate any non-bricking
//                   work, but cannot inject unverified errors onto live trunk.
//                4. Unified _PHONE_REVIEW/ Overlay holds docs_and_plans/, new
//                   scripts, and mirrored repo file copies (live untouched).
//                5. Secrets (.env, GEMINI_API_KEY, pairing_token) never leak.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements the distributed workspace bus between the PC Full IDE Control
//   Center and the Phone Light IDE (`cpi-si airlock`). Most phone work (80-90%)
//   flows unhindered as documentation and planning; scripts and modified copies
//   of repo files materialize as real files inside `_PHONE_REVIEW/` with
//   deterministic pre-promotion syntax/conflict verification; safe checks and
//   additive installs execute cleanly while escalated mutations queue for PC
//   review rather than being permanently banned.
//
//   ### For Architects, Operators & Non-Programmers:
//   Lets your phone act as a true pocket Light IDE across FaithNet LAN
//   (`+1:CLEAR`), outbound tunnel (`0:CATCH`), or offline Drive hold
//   (`0:AWAIT`) — placing every created script and modified repo file copy into
//   `_PHONE_REVIEW/` for instant inspection and verified promotion.
//
//   ### For Systems Programmers & Engine Architects:
//   Pure Go stdlib engine storing ledgers in `omnicode/target/companion_airlock`
//   and human-navigable mirrored overlays in `<repoRoot>/_PHONE_REVIEW/`, with
//   constant-time Bearer checks, base-SHA256 drift locks, markdown fence
//   extraction, extension-aware pre-promotion checks, and multi-rung ping.
// =============================================================================

package substrate

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Module Anchor, 4-Tier T4 Constants, 3-Ring Action Policy & Data Contracts )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 3: Bidirectional Light-IDE <-> Full-IDE T4 Airlock
// Module:        cog.agent.tools.cpi_si_cli.airlock
// Mission:       Declare overlay, action rings, verification & ping contracts.
// =============================================================================

// --- Tier 1: Standard Go Library Packages ---
import (
	"bufio"
	"bytes"
	"context"
	"crypto/rand"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
	"sync"
	"time"
)

// --- Tier 2: External Library Dependencies (None - 100% Go Stdlib) ---

// --- Tier 3: Internal Substrate Foundation Packages (Same-package cogs) ---

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Logical Anchor, Origins, Tiers, Action Rings & Constants
// -----------------------------------------------------------------------------

const (
	// ModuleIDAirlock is the logical identifier for substrate/airlock.
	ModuleIDAirlock = "cog.agent.tools.cpi_si_cli.airlock"

	// Caller origin tokens enforcing asymmetric PC-final authority.
	OriginLocalPC     = "local_pc"
	OriginRemotePhone = "remote_phone"

	// Four-tier T4 gating classifications.
	AirlockTierPassThrough  = "TIER1_PASS_THROUGH"
	AirlockTierGatedAction  = "TIER2_GATED_ACTION"
	AirlockTierStagedReview = "TIER3_STAGED_REVIEW"
	AirlockTierBlocked      = "TIER4_BLOCKED_OR_PC_ONLY"

	// Three-ring Non-Regression command classification labels.
	ActionRingAutoSafeOrInstall = "RING1_AUTO_SAFE_OR_INSTALL"
	ActionRingEscalationReview  = "RING2_ESCALATION_REVIEW"
	ActionRingZeroBrickCeiling  = "RING3_ZERO_BRICK_CEILING"

	// Staged change & gate ticket lifecycle statuses.
	StageStatusPending  = "PENDING_PC_REVIEW"
	StageStatusApplied  = "APPLIED_BY_PC"
	StageStatusRejected = "REJECTED_BY_PC"

	GateStatusPending  = "PENDING_PC_GATE"
	GateStatusApproved = "APPROVED_AND_EXECUTED"
	GateStatusRejected = "REJECTED_BY_PC"

	// DefaultAirlockMaxBytes caps inbound mobile payloads at 256 KiB.
	DefaultAirlockMaxBytes = 256 * 1024

	// DefaultAirlockBind binds loopback only unless --lan is requested.
	DefaultAirlockBind = "127.0.0.1:8777"

	// LANAirlockBind exposes the API on FaithNet-HomeRoom ap0 behind WAN guard.
	LANAirlockBind = "0.0.0.0:8777"

	// DefaultLiveTokenEndpoint is the upstream Gemini v1beta ephemeral token URL.
	DefaultLiveTokenEndpoint = "https://generativelanguage.googleapis.com/v1beta/auth_tokens"

	// DefaultLiveModel pins Gemini 4 Live for constrained WebSocket handoffs.
	DefaultLiveModel = "models/gemini-4-live"

	// DefaultPhoneReviewDirName is the unified workspace Light-IDE review folder.
	DefaultPhoneReviewDirName = "_PHONE_REVIEW"

	airlockTokenFile      = "pairing_token.secret"
	airlockInboxFile      = "inbox.jsonl"
	airlockOutboxFile     = "outbox.jsonl"
	airlockAuditFile      = "audit.jsonl"
	airlockOutboxLiveMD   = "PC_TO_PHONE_OUTBOX_LIVE.md"
	airlockGatesDirName   = "gates"
	airlockStagedDirName  = "staged"
	airlockDefaultLimit   = 25
	airlockMaxOutputRunes = 4000
)

var airlockHostileSignatures = []string{
	"<script",
	"javascript:",
	"onerror=",
	"onload=",
	"<?php",
	"rm -rf /",
	"drop table",
	"union select",
	":(){",
	"flashrom",
	"/sys/firmware/efi/efivars",
	"agy-bridge sync-policy",
	"__do-not-touch__",
}

// AllowedSafePhoneVerbs lists Ring-1 bounded, non-destructive workspace verbs.
var AllowedSafePhoneVerbs = map[string]string{
	"status":         "Workspace & Omni conductor status snapshot",
	"bios-audit":     "Run CPI-SI Portable Cognitive BIOS Rev-5 audit",
	"ctest":          "Run Track 0 CTest verification matrix",
	"watchman":       "Run Track 0 Watchman sentinel verification",
	"playtest":       "Run Track 0 ABI playtest harness",
	"links-check":    "Check static .links/ GitHub atlas drift",
	"bridge-status":  "Show 50-target Google Drive WAL bridge status",
	"bridge-pull":    "Pull Drive Mobile_Inbox drops into _PHONE_REVIEW/",
	"bridge-outbox":  "Push PC_TO_PHONE_OUTBOX_LIVE.md to Drive Mobile_Outbox",
	"tui-status":     "Show Antigravity TUI stack & gated baton posture",
	"sandbox-status": "Show Level 2 Zero-Brick Stewardship Sandbox status",
	"airlock-status": "Show Light-IDE <-> Full-IDE T4 Airlock status",
	"airlock-staged": "List staged scripts & modified repo copies in _PHONE_REVIEW",
	"makefile-audit": "Run Block 4 Option A 143-col audit on both Makefiles",
	"cmake-audit":    "Run Track 0 7-Floor CMake House audit",
	"track-fast":     "Run fast Track 0/7 static audit",
}

var (
	reSafeAptPkgName  = regexp.MustCompile(`^[a-z0-9][a-z0-9.+_-]{0,80}$`)
	reSafeGoPkgSpec   = regexp.MustCompile(`^[A-Za-z0-9._~/@:-]{3,200}$`)
	reSafeCrateOrTool = regexp.MustCompile(`^[@A-Za-z0-9._/-]{1,120}$`)
	reHeadingFileHint = regexp.MustCompile(`(?i)^\s*(?:#{1,6}\s*|[-*]\s*|\*\*)?(?:file|path|target|script)\s*[:=]\s*` + "`?" + `([^\s` + "`" + `"'<>|]+)` + "`?")
	reFenceFileAttr   = regexp.MustCompile(`(?i)(?:file|path)[:=]([^\s"'<>|]+)`)
)

var protectedSystemPkgPrefixes = []string{
	"linux-", "nvidia-", "grub", "network-manager", "systemd",
	"hostapd", "wpasupplicant", "openssh-server", "ufw", "iptables",
	"shim", "fwupd", "initramfs",
}

var airlockIOMu sync.Mutex

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Public Configuration, Requests, Receipts & Ledger Contracts
// -----------------------------------------------------------------------------

// AirlockConfig holds resolved directories and injectable test seams.
type AirlockConfig struct {
	AgentsDir         string
	RepoRoot          string
	AirlockRoot       string
	ReviewDir         string
	SandboxRoot       string
	HostRootFS        string
	LiveTokenEndpoint string
	HTTPClient        *http.Client
	SafeVerbRunner    func(verb string, cmdArgs []string, maint bool, cfg AirlockConfig) (string, int, error)
}

// PhoneIngressRequest models any incoming Light-IDE note, doc, action, or stage.
type PhoneIngressRequest struct {
	Kind            string   `json:"kind"`
	Title           string   `json:"title,omitempty"`
	Body            string   `json:"body,omitempty"`
	ActionVerb      string   `json:"action_verb,omitempty"`
	CmdArgs         []string `json:"cmd_args,omitempty"`
	TargetPath      string   `json:"target_path,omitempty"`
	ProposedContent string   `json:"proposed_content,omitempty"`
	Rationale       string   `json:"rationale,omitempty"`
	OutboxID        string   `json:"outbox_id,omitempty"`
	DeviceID        string   `json:"device_id,omitempty"`
}

// AirlockReceipt is the deterministic T4 verdict returned for every airlock op.
type AirlockReceipt struct {
	ID             string `json:"id"`
	TimestampUTC   string `json:"ts_utc"`
	Tier           string `json:"tier"`
	ActionRing     string `json:"action_ring,omitempty"`
	T4State        string `json:"t4_state"`
	Status         string `json:"status"`
	Reason         string `json:"reason,omitempty"`
	ScratchpadPath string `json:"scratchpad_path,omitempty"`
	ReviewCopyPath string `json:"review_copy_path,omitempty"`
	StageID        string `json:"stage_id,omitempty"`
	GateID         string `json:"gate_id,omitempty"`
	TargetPath     string `json:"target_path,omitempty"`
	BaseSHA256     string `json:"base_sha256,omitempty"`
	ProposedSHA256 string `json:"proposed_sha256,omitempty"`
	Verified       bool   `json:"verified,omitempty"`
	VerifyNote     string `json:"verify_note,omitempty"`
	OutboxID       string `json:"outbox_id,omitempty"`
	ExitCode       int    `json:"exit_code,omitempty"`
	Output         string `json:"output,omitempty"`
}

// InboxEntry records one inbound Phone -> PC ledger line in inbox.jsonl.
type InboxEntry struct {
	ID           string `json:"id"`
	TimestampUTC string `json:"ts_utc"`
	DeviceID     string `json:"device_id"`
	Kind         string `json:"kind"`
	Tier         string `json:"tier"`
	T4State      string `json:"t4_state"`
	Status       string `json:"status"`
	Title        string `json:"title,omitempty"`
	Body         string `json:"body,omitempty"`
	TargetPath   string `json:"target_path,omitempty"`
	RefID        string `json:"ref_id,omitempty"`
}

// OutboxMessage records one outbound PC -> Phone card in outbox.jsonl.
type OutboxMessage struct {
	ID           string `json:"id"`
	TimestampUTC string `json:"ts_utc"`
	Kind         string `json:"kind"`
	T4State      string `json:"t4_state"`
	Priority     string `json:"priority"`
	Title        string `json:"title"`
	Body         string `json:"body"`
	RefID        string `json:"ref_id,omitempty"`
	Acked        bool   `json:"acked"`
	AckedUTC     string `json:"acked_utc,omitempty"`
	AckedBy      string `json:"acked_by,omitempty"`
	AckNote      string `json:"ack_note,omitempty"`
}

// StagedChangeManifest records one Tier-3 script or mirrored repo edit copy.
type StagedChangeManifest struct {
	StageID        string `json:"stage_id"`
	CreatedUTC     string `json:"created_utc"`
	UpdatedUTC     string `json:"updated_utc"`
	DeviceID       string `json:"device_id"`
	Title          string `json:"title"`
	Rationale      string `json:"rationale"`
	TargetRelPath  string `json:"target_rel_path"`
	ReviewCopyPath string `json:"review_copy_path,omitempty"`
	DiffPath       string `json:"diff_path,omitempty"`
	ExistsBefore   bool   `json:"exists_before"`
	BaseSHA256     string `json:"base_sha256"`
	ProposedSHA256 string `json:"proposed_sha256"`
	ProposedBytes  int    `json:"proposed_bytes"`
	ProposedLines  int    `json:"proposed_lines"`
	Verified       bool   `json:"verified"`
	VerifyNote     string `json:"verify_note,omitempty"`
	Status         string `json:"status"`
	DecisionNote   string `json:"decision_note,omitempty"`
	BriefPath      string `json:"brief_path,omitempty"`
}

// StagedChangeDetail pairs a staged manifest with live disk drift status.
type StagedChangeDetail struct {
	Manifest        StagedChangeManifest `json:"manifest"`
	CurrentDiskHash string               `json:"current_disk_sha256"`
	DiskExists      bool                 `json:"disk_exists"`
	BaseDrifted     bool                 `json:"base_drifted"`
	ProposedContent string               `json:"proposed_content"`
	DiffPreview     string               `json:"diff_preview,omitempty"`
}

// VerifyStagedReceipt records deterministic PC pre-promotion syntax checks.
type VerifyStagedReceipt struct {
	StageID        string `json:"stage_id"`
	TargetRelPath  string `json:"target_rel_path"`
	ReviewCopyPath string `json:"review_copy_path"`
	Passed         bool   `json:"passed"`
	T4State        string `json:"t4_state"`
	Checker        string `json:"checker"`
	Detail         string `json:"detail"`
}

// GateTicket records one Ring-2 escalated phone action awaiting PC review.
type GateTicket struct {
	GateID       string   `json:"gate_id"`
	CreatedUTC   string   `json:"created_utc"`
	UpdatedUTC   string   `json:"updated_utc"`
	DeviceID     string   `json:"device_id"`
	Title        string   `json:"title"`
	ActionVerb   string   `json:"action_verb,omitempty"`
	CmdArgs      []string `json:"cmd_args,omitempty"`
	NeedsMaint   bool     `json:"needs_maint,omitempty"`
	Rationale    string   `json:"rationale,omitempty"`
	Status       string   `json:"status"`
	DecisionNote string   `json:"decision_note,omitempty"`
	ExitCode     int      `json:"exit_code,omitempty"`
	Output       string   `json:"output,omitempty"`
}

// AirlockAuditEvent records security, gate, and decision telemetry.
type AirlockAuditEvent struct {
	TimestampUTC string `json:"ts_utc"`
	Origin       string `json:"origin"`
	Action       string `json:"action"`
	Tier         string `json:"tier"`
	T4State      string `json:"t4_state"`
	Detail       string `json:"detail"`
}

// AirlockStatus summarizes live Light-IDE <-> Full-IDE bridge state.
type AirlockStatus struct {
	SchemaVersion      string   `json:"schema_version"`
	T4Posture          string   `json:"t4_posture"`
	RepoRoot           string   `json:"repo_root"`
	AirlockRoot        string   `json:"airlock_root"`
	ReviewDir          string   `json:"review_dir"`
	PairingTokenMask   string   `json:"pairing_token_mask"`
	InboxCount         int      `json:"inbox_count"`
	OutboxCount        int      `json:"outbox_count"`
	UnackedOutboxCount int      `json:"unacked_outbox_count"`
	PendingGatesCount  int      `json:"pending_gates_count"`
	PendingStagedCount int      `json:"pending_staged_count"`
	MemAvailMiB        int64    `json:"mem_avail_mib"`
	HeadroomNote       string   `json:"headroom_note"`
	GeminiKeyPresent   bool     `json:"gemini_key_present"`
	TunnelTokenPresent bool     `json:"tunnel_token_present"`
	SafeAllowlistVerbs []string `json:"safe_allowlist_verbs"`
	OutboxMarkdownPath string   `json:"outbox_markdown_path"`
}

// LiveTokenReceipt returns a single-use Gemini 4 Live ephemeral token handle.
type LiveTokenReceipt struct {
	DryRun               bool   `json:"dry_run"`
	KeyPresent           bool   `json:"key_present"`
	Endpoint             string `json:"endpoint"`
	Model                string `json:"model"`
	Uses                 int    `json:"uses"`
	TokenName            string `json:"token_name,omitempty"`
	ExpireTime           string `json:"expire_time"`
	NewSessionExpireTime string `json:"new_session_expire_time"`
	WSMethod             string `json:"ws_method"`
	T4State              string `json:"t4_state"`
	Note                 string `json:"note"`
}

// PhonePingReport summarizes live multi-rung PC -> Phone ping telemetry.
type PhonePingReport struct {
	TimestampUTC       string `json:"ts_utc"`
	FaithNetPeerIP     string `json:"faithnet_peer_ip,omitempty"`
	FaithNetPeerMAC    string `json:"faithnet_peer_mac,omitempty"`
	FaithNetReachable  bool   `json:"faithnet_reachable"`
	FaithNetRTTNote    string `json:"faithnet_rtt_note"`
	OutboxID           string `json:"outbox_id"`
	OutboxMarkdownPath string `json:"outbox_markdown_path"`
	GeminiKeyReady     bool   `json:"gemini_key_ready"`
	T4State            string `json:"t4_state"`
}

// ActionClassification holds the 3-Ring Non-Regression command decision.
type ActionClassification struct {
	Ring       string
	T4State    string
	AutoRun    bool
	NeedsMaint bool
	Reason     string
}

// AirlockCLIOptions groups all CLI flags for `cpi-si airlock`.
type AirlockCLIOptions struct {
	AgentsDir    string
	RepoRoot     string
	AirlockRoot  string
	ReviewDir    string
	SandboxRoot  string
	HostRootFS   string
	Init         bool
	Status       bool
	JSONOut      bool
	Token        bool
	RevealToken  bool
	RotateToken  bool
	Send         bool
	Inbox        bool
	Outbox       bool
	UnackedOnly  bool
	SubmitPhone  bool
	IngestMD     string
	Gates        bool
	ApproveGate  string
	RejectGate   string
	Staged       bool
	ShowStaged   string
	VerifyStaged string
	ApplyStaged  string
	RejectStage  string
	Force        bool
	LiveToken    bool
	PingPhone    bool
	DryRun       bool
	Serve        bool
	BindAddr     string
	LAN          bool
	Limit        int
	Kind         string
	Title        string
	Body         string
	T4State      string
	Priority     string
	ActionVerb   string
	TargetPath   string
	Content      string
	ContentFile  string
	Rationale    string
	DeviceID     string
	OutboxID     string
	Reason       string
	CmdArgs      []string
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Resolution, Hygiene, 3-Ring Classifier, Unified _PHONE_REVIEW/ & Ping )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 3: Bidirectional Light-IDE <-> Full-IDE T4 Airlock
// Module:        cog.agent.tools.cpi_si_cli.airlock
// Mission:       Execute Light-IDE overlay, non-regression gates & phone ping.
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Root Resolution, Validation & Pairing Token Helpers
// -----------------------------------------------------------------------------

// ResolveAirlockConfig derives validated RepoRoot, AirlockRoot & ReviewDir.
func ResolveAirlockConfig(agentsDir, repoRootOverride, airlockRootOverride string) (AirlockConfig, error) {
	cfg := AirlockConfig{
		LiveTokenEndpoint: DefaultLiveTokenEndpoint,
	}
	if trimmed := strings.TrimSpace(agentsDir); trimmed != "" {
		absA, err := filepath.Abs(trimmed)
		if err != nil {
			return cfg, fmt.Errorf("resolve agents dir: %w", err)
		}
		cfg.AgentsDir = filepath.Clean(absA)
	}

	if trimmed := strings.TrimSpace(repoRootOverride); trimmed != "" {
		absR, err := filepath.Abs(trimmed)
		if err != nil {
			return cfg, fmt.Errorf("resolve repo root: %w", err)
		}
		cfg.RepoRoot = filepath.Clean(absR)
	} else if cfg.AgentsDir != "" {
		parent := filepath.Dir(cfg.AgentsDir)
		if filepath.Base(parent) == StagedAgentsChild {
			cfg.RepoRoot = filepath.Dir(parent)
		} else {
			cfg.RepoRoot = parent
		}
	} else {
		wd, err := os.Getwd()
		if err != nil {
			return cfg, fmt.Errorf("resolve cwd: %w", err)
		}
		cfg.RepoRoot = filepath.Clean(wd)
	}

	rawRoot := strings.TrimSpace(airlockRootOverride)
	if rawRoot == "" {
		if cfg.AgentsDir != "" && filepath.Base(filepath.Dir(cfg.AgentsDir)) == StagedAgentsChild {
			rawRoot = filepath.Join(filepath.Dir(cfg.AgentsDir), "target", "companion_airlock")
		} else {
			rawRoot = filepath.Join(cfg.RepoRoot, "target", "companion_airlock")
		}
	}
	absRoot, err := filepath.Abs(rawRoot)
	if err != nil {
		return cfg, fmt.Errorf("resolve airlock root: %w", err)
	}
	cfg.AirlockRoot = filepath.Clean(absRoot)
	if err := ValidateAirlockRoot(cfg.AirlockRoot); err != nil {
		return cfg, err
	}

	cfg.ReviewDir = filepath.Join(cfg.RepoRoot, DefaultPhoneReviewDirName)
	if err := ValidateReviewRoot(cfg.ReviewDir); err != nil {
		return cfg, err
	}
	return cfg, nil
}

// ValidateAirlockRoot ensures runtime queues never pollute .agents/ or tracks.
func ValidateAirlockRoot(root string) error {
	return validateQuarantinedRoot(root, "airlock root")
}

// ValidateReviewRoot ensures _PHONE_REVIEW/ never points at system or core dirs.
func ValidateReviewRoot(root string) error {
	return validateQuarantinedRoot(root, "phone review root")
}

func validateQuarantinedRoot(root, label string) error {
	trimmed := strings.TrimSpace(root)
	if trimmed == "" {
		return fmt.Errorf("%s cannot be empty", label)
	}
	abs, err := filepath.Abs(trimmed)
	if err != nil {
		return fmt.Errorf("invalid %s %q: %w", label, root, err)
	}
	clean := filepath.ToSlash(filepath.Clean(abs))
	if clean == "/" || clean == "." {
		return fmt.Errorf("%s %q rejected: filesystem root forbidden", label, clean)
	}
	if home, err := os.UserHomeDir(); err == nil && home != "" {
		if clean == filepath.ToSlash(filepath.Clean(home)) {
			return fmt.Errorf("%s %q rejected: user home root forbidden", label, clean)
		}
	}
	forbiddenPrefixes := []string{
		"/etc", "/usr", "/bin", "/sbin", "/boot", "/lib", "/lib64",
		"/var", "/proc", "/sys", "/dev", "/run/media/professorseanex/Project",
	}
	for _, pfx := range forbiddenPrefixes {
		if clean == pfx || strings.HasPrefix(clean, pfx+"/") {
			return fmt.Errorf("%s %q rejected: protected boundary %q", label, clean, pfx)
		}
	}
	for _, seg := range []string{"/.agents", "/![.agents]", "/.git", "<TRACK "} {
		if strings.Contains(clean, seg) {
			return fmt.Errorf("%s %q rejected: source boundary %q forbidden", label, clean, seg)
		}
	}
	return nil
}

func resolveReviewDir(cfg AirlockConfig) string {
	if strings.TrimSpace(cfg.ReviewDir) != "" {
		return filepath.Clean(cfg.ReviewDir)
	}
	return filepath.Join(cfg.RepoRoot, DefaultPhoneReviewDirName)
}

// InitAirlock prepares runtime directories, _PHONE_REVIEW/ overlay & token.
func InitAirlock(cfg AirlockConfig) (*AirlockStatus, error) {
	if err := ValidateAirlockRoot(cfg.AirlockRoot); err != nil {
		return nil, err
	}
	revDir := resolveReviewDir(cfg)
	if err := ValidateReviewRoot(revDir); err != nil {
		return nil, err
	}
	dirs := []string{
		cfg.AirlockRoot,
		filepath.Join(cfg.AirlockRoot, airlockGatesDirName),
		filepath.Join(cfg.AirlockRoot, airlockStagedDirName),
		revDir,
		filepath.Join(revDir, "docs_and_plans"),
		filepath.Join(revDir, ".meta"),
	}
	for _, d := range dirs {
		if err := os.MkdirAll(d, 0o755); err != nil {
			return nil, fmt.Errorf("mkdir %s: %w", d, err)
		}
	}
	_ = os.Chmod(cfg.AirlockRoot, 0o700)
	if _, _, err := EnsureAirlockToken(cfg.AirlockRoot, false); err != nil {
		return nil, err
	}
	for _, f := range []string{airlockInboxFile, airlockOutboxFile, airlockAuditFile} {
		p := filepath.Join(cfg.AirlockRoot, f)
		if !FileExists(p) {
			if err := os.WriteFile(p, nil, 0o600); err != nil {
				return nil, fmt.Errorf("init %s: %w", p, err)
			}
		}
	}
	if _, err := RenderOutboxMarkdown(cfg); err != nil {
		return nil, err
	}
	_, _ = RefreshPhoneReviewIndex(cfg)
	return GetAirlockStatus(cfg)
}

// EnsureAirlockToken loads or generates the 256-bit Bearer pairing secret.
func EnsureAirlockToken(airlockRoot string, rotate bool) (string, string, error) {
	if err := ValidateAirlockRoot(airlockRoot); err != nil {
		return "", "", err
	}
	if err := os.MkdirAll(airlockRoot, 0o700); err != nil {
		return "", "", err
	}
	tokPath := filepath.Join(airlockRoot, airlockTokenFile)
	if !rotate && FileExists(tokPath) {
		raw, err := os.ReadFile(tokPath)
		if err != nil {
			return "", "", err
		}
		tok := strings.TrimSpace(string(raw))
		if len(tok) >= 32 {
			return tok, MaskAirlockToken(tok), nil
		}
	}
	buf := make([]byte, 32)
	if _, err := rand.Read(buf); err != nil {
		return "", "", fmt.Errorf("generate pairing token: %w", err)
	}
	tok := "cpisi_" + hex.EncodeToString(buf)
	if err := atomicWriteFile(tokPath, []byte(tok+"\n"), 0o600); err != nil {
		return "", "", err
	}
	return tok, MaskAirlockToken(tok), nil
}

// VerifyAirlockToken performs constant-time comparison against the host secret.
func VerifyAirlockToken(airlockRoot, presented string) bool {
	trimmed := strings.TrimSpace(presented)
	if trimmed == "" {
		return false
	}
	tokPath := filepath.Join(airlockRoot, airlockTokenFile)
	raw, err := os.ReadFile(tokPath)
	if err != nil {
		return false
	}
	expected := strings.TrimSpace(string(raw))
	if expected == "" || len(trimmed) != len(expected) {
		return false
	}
	return subtle.ConstantTimeCompare([]byte(expected), []byte(trimmed)) == 1
}

// MaskAirlockToken redacts the secret while leaving an identifiable fingerprint.
func MaskAirlockToken(tok string) string {
	t := strings.TrimSpace(tok)
	if len(t) <= 12 {
		return "cpisi_***"
	}
	return t[:10] + "..." + t[len(t)-4:]
}

func makeAirlockID(prefix string) string {
	b := make([]byte, 4)
	_, _ = rand.Read(b)
	return fmt.Sprintf("%s_%s_%s", prefix, time.Now().UTC().Format("20060102T150405Z"), hex.EncodeToString(b))
}

func atomicWriteFile(path string, data []byte, perm os.FileMode) error {
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		return err
	}
	tmp := path + ".tmp"
	if err := os.WriteFile(tmp, data, perm); err != nil {
		return err
	}
	return os.Rename(tmp, path)
}

func appendJSONLine(path string, v any) error {
	airlockIOMu.Lock()
	defer airlockIOMu.Unlock()
	if err := os.MkdirAll(filepath.Dir(path), 0o700); err != nil {
		return err
	}
	raw, err := json.Marshal(v)
	if err != nil {
		return err
	}
	f, err := os.OpenFile(path, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o600)
	if err != nil {
		return err
	}
	defer func() { _ = f.Close() }()
	_, err = f.Write(append(raw, '\n'))
	return err
}

func recordAirlockAudit(cfg AirlockConfig, origin, action, tier, t4State, detail string) {
	if strings.TrimSpace(cfg.AirlockRoot) == "" {
		return
	}
	_ = appendJSONLine(filepath.Join(cfg.AirlockRoot, airlockAuditFile), AirlockAuditEvent{
		TimestampUTC: time.Now().UTC().Format(time.RFC3339),
		Origin:       origin,
		Action:       action,
		Tier:         tier,
		T4State:      t4State,
		Detail:       detail,
	})
}

func sha256HexBytes(b []byte) string {
	sum := sha256.Sum256(b)
	return hex.EncodeToString(sum[:])
}

func sanitizeAirlockSlug(s string) string {
	lower := strings.ToLower(strings.TrimSpace(s))
	var b strings.Builder
	for _, r := range lower {
		if (r >= 'a' && r <= 'z') || (r >= '0' && r <= '9') {
			b.WriteRune(r)
		} else if r == ' ' || r == '-' || r == '_' || r == '/' {
			if b.Len() > 0 && b.String()[b.Len()-1] != '_' {
				b.WriteByte('_')
			}
		}
		if b.Len() >= 40 {
			break
		}
	}
	res := strings.Trim(b.String(), "_")
	if res == "" {
		return "note"
	}
	return res
}

func sortedSafePhoneVerbs() []string {
	out := make([]string, 0, len(AllowedSafePhoneVerbs))
	for k := range AllowedSafePhoneVerbs {
		out = append(out, k)
	}
	sort.Strings(out)
	return out
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Genesis 3 Ingress Hygiene & Target Path Containment
// -----------------------------------------------------------------------------

// EvaluateAirlockHygiene screens incoming mobile payloads before classification.
func EvaluateAirlockHygiene(req PhoneIngressRequest, repoRoot string) (bool, string, string) {
	totalBytes := len(req.Kind) + len(req.Title) + len(req.Body) +
		len(req.ActionVerb) + len(req.TargetPath) + len(req.ProposedContent) +
		len(req.Rationale) + len(req.OutboxID) + len(req.DeviceID)
	for _, a := range req.CmdArgs {
		totalBytes += len(a)
	}
	if totalBytes > DefaultAirlockMaxBytes {
		return true, "NULL:HALT", fmt.Sprintf("payload exceeds %d-byte airlock ceiling (%d B)", DefaultAirlockMaxBytes, totalBytes)
	}

	fields := []string{
		req.Kind, req.Title, req.Body, req.ActionVerb,
		req.TargetPath, req.ProposedContent, req.Rationale, req.OutboxID, req.DeviceID,
	}
	fields = append(fields, req.CmdArgs...)
	for _, f := range fields {
		if strings.IndexByte(f, 0x00) >= 0 {
			return true, "NULL:HALT", "embedded 0x00 null-byte smuggling rejected by Genesis 3 Airlock"
		}
		lower := strings.ToLower(f)
		for _, sig := range airlockHostileSignatures {
			if strings.Contains(lower, sig) {
				return true, "-1:ROLLBACK", fmt.Sprintf("hostile or zero-brick signature %q rejected by Genesis 3 Airlock", sig)
			}
		}
	}

	if strings.TrimSpace(req.TargetPath) != "" {
		if _, _, err := resolveSafeTargetPath(repoRoot, req.TargetPath); err != nil {
			return true, "-1:ROLLBACK", err.Error()
		}
	}
	return false, "+1:CLEAR", ""
}

func resolveSafeTargetPath(repoRoot, rawTarget string) (string, string, error) {
	trimmed := strings.TrimSpace(rawTarget)
	if trimmed == "" {
		return "", "", errors.New("target_path is required")
	}
	if strings.IndexByte(trimmed, 0x00) >= 0 {
		return "", "", errors.New("target_path contains null byte")
	}
	slashRaw := filepath.ToSlash(trimmed)
	if strings.Contains(slashRaw, "/run/media/professorseanex/Project") {
		return "", "", errors.New("target_path rejected: Project archive is permanently read-only")
	}
	if filepath.IsAbs(trimmed) {
		return "", "", fmt.Errorf("target_path %q rejected: must be relative to repo root", trimmed)
	}
	cleanedRel := filepath.ToSlash(filepath.Clean(trimmed))
	if cleanedRel == "." || cleanedRel == ".." || strings.HasPrefix(cleanedRel, "../") || strings.Contains(cleanedRel, "/../") {
		return "", "", fmt.Errorf("target_path %q rejected: directory traversal forbidden", trimmed)
	}
	lower := strings.ToLower(cleanedRel)
	base := strings.ToLower(filepath.Base(cleanedRel))
	if base == ".env" || strings.HasPrefix(base, ".env.") || base == "pairing_token.secret" {
		return "", "", fmt.Errorf("target_path %q rejected: secret boundary off-limits", cleanedRel)
	}
	if base == "scripture.rs" || base == "cipher.rs" || strings.HasPrefix(lower, "_incoming/") || lower == "_incoming" ||
		strings.HasPrefix(lower, ".git/") || lower == ".git" || strings.Contains(lower, "/.git/") ||
		strings.Contains(lower, "__do-not-touch__") {
		return "", "", fmt.Errorf("target_path %q rejected: quarantined or sacred path off-limits", cleanedRel)
	}

	absRepo, err := filepath.Abs(repoRoot)
	if err != nil {
		return "", "", err
	}
	absTarget := filepath.Clean(filepath.Join(absRepo, filepath.FromSlash(cleanedRel)))
	relCheck, err := filepath.Rel(absRepo, absTarget)
	if err != nil || relCheck == ".." || strings.HasPrefix(filepath.ToSlash(relCheck), "../") {
		return "", "", fmt.Errorf("target_path %q escapes repository root", cleanedRel)
	}
	return absTarget, cleanedRel, nil
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: 3-Ring Non-Regression Command & Safe-Install Classifier
// -----------------------------------------------------------------------------

func hasShellMetachars(args []string) bool {
	for _, a := range args {
		if strings.ContainsAny(a, ";|&`$<>") {
			return true
		}
	}
	return false
}

func isProtectedSystemPackage(pkg string) bool {
	low := strings.ToLower(strings.TrimSpace(pkg))
	for _, pfx := range protectedSystemPkgPrefixes {
		if strings.HasPrefix(low, pfx) {
			return true
		}
	}
	return false
}

// ClassifyPhoneAction classifies any phone-requested command into Ring 1
// (Auto-Cleared Safe / Simple Additive Install), Ring 2 (Escalation Review
// ticket — never permanently banned), or Ring 3 (Zero-Brick Hard Ceiling).
func ClassifyPhoneAction(verb string, cmdArgs []string) ActionClassification {
	v := strings.ToLower(strings.TrimSpace(verb))
	effCheck := cmdArgs
	if len(effCheck) == 0 && v != "" {
		effCheck = []string{v}
	}
	if len(effCheck) == 0 {
		return ActionClassification{
			Ring:    ActionRingZeroBrickCeiling,
			T4State: "-1:ROLLBACK",
			Reason:  "action_verb or cmd_args is required for kind=action",
		}
	}

	// Ring 3: Hard Zero-Brick ceiling (only genuine hardware/archive harms).
	if blocked, why := CheckZeroBrickCommand(effCheck); blocked {
		return ActionClassification{
			Ring:    ActionRingZeroBrickCeiling,
			T4State: "NULL:HALT",
			Reason:  why,
		}
	}

	// Ring 1A: Allowlisted safe workspace verification/sync verbs.
	if _, isSafe := AllowedSafePhoneVerbs[v]; isSafe && len(cmdArgs) == 0 {
		return ActionClassification{
			Ring:    ActionRingAutoSafeOrInstall,
			T4State: "+1:PROCEED",
			AutoRun: true,
			Reason:  fmt.Sprintf("safe workspace verb %q auto-cleared via Level 2 Sandbox", v),
		}
	}

	// Ring 1B/1C: Inspect explicit CmdArgs (or parsed verb tokens).
	usedSudo, eff := stripSudoPrefix(effCheck)
	if len(eff) == 0 {
		return ActionClassification{
			Ring:       ActionRingEscalationReview,
			T4State:    "0:CATCH",
			NeedsMaint: usedSudo,
			Reason:     "incomplete command escalated for PC review",
		}
	}

	// Any shell chaining/redirection escalates to Ring 2 review (never auto-run).
	if hasShellMetachars(effCheck) {
		return ActionClassification{
			Ring:       ActionRingEscalationReview,
			T4State:    "0:CATCH",
			NeedsMaint: usedSudo,
			Reason:     "chained shell pipeline escalated to PC review (0:CATCH)",
		}
	}

	base := strings.ToLower(filepath.Base(strings.TrimSpace(eff[0])))

	// Safe read-only inspection commands (no sudo).
	if !usedSudo {
		switch base {
		case "df", "free", "uname", "which", "ls", "uptime":
			return ActionClassification{
				Ring:    ActionRingAutoSafeOrInstall,
				T4State: "+1:PROCEED",
				AutoRun: true,
				Reason:  fmt.Sprintf("read-only host diagnostic %q auto-cleared", base),
			}
		case "git":
			if len(eff) >= 2 {
				sub := strings.ToLower(eff[1])
				if sub == "status" || sub == "diff" || sub == "log" || sub == "branch" || sub == "rev-parse" {
					return ActionClassification{
						Ring:    ActionRingAutoSafeOrInstall,
						T4State: "+1:PROCEED",
						AutoRun: true,
						Reason:  fmt.Sprintf("read-only git %s auto-cleared", sub),
					}
				}
			}
		case "go":
			if len(eff) >= 2 && strings.ToLower(eff[1]) == "version" {
				return ActionClassification{Ring: ActionRingAutoSafeOrInstall, T4State: "+1:PROCEED", AutoRun: true, Reason: "read-only go version auto-cleared"}
			}
			// Safe additive user-space `go install <pkg>@<ver>`
			if len(eff) == 3 && strings.ToLower(eff[1]) == "install" && reSafeGoPkgSpec.MatchString(eff[2]) {
				return ActionClassification{
					Ring:    ActionRingAutoSafeOrInstall,
					T4State: "+1:PROCEED",
					AutoRun: true,
					Reason:  fmt.Sprintf("simple additive user-space `go install %s` auto-cleared", eff[2]),
				}
			}
		case "rustc":
			if len(eff) == 2 && eff[1] == "--version" {
				return ActionClassification{Ring: ActionRingAutoSafeOrInstall, T4State: "+1:PROCEED", AutoRun: true, Reason: "read-only rustc --version auto-cleared"}
			}
		case "cargo":
			// Safe additive user-space `cargo install <crate>` without --force
			if len(eff) == 3 && strings.ToLower(eff[1]) == "install" && !strings.HasPrefix(eff[2], "-") && reSafeCrateOrTool.MatchString(eff[2]) {
				return ActionClassification{
					Ring:    ActionRingAutoSafeOrInstall,
					T4State: "+1:PROCEED",
					AutoRun: true,
					Reason:  fmt.Sprintf("simple additive user-space `cargo install %s` auto-cleared", eff[2]),
				}
			}
		case "npm":
			if len(eff) == 4 && strings.ToLower(eff[1]) == "install" && eff[2] == "-g" && reSafeCrateOrTool.MatchString(eff[3]) {
				return ActionClassification{
					Ring:    ActionRingAutoSafeOrInstall,
					T4State: "+1:PROCEED",
					AutoRun: true,
					Reason:  fmt.Sprintf("simple additive `npm install -g %s` auto-cleared", eff[3]),
				}
			}
		case "pipx":
			if len(eff) == 3 && strings.ToLower(eff[1]) == "install" && !strings.HasPrefix(eff[2], "-") && reSafeCrateOrTool.MatchString(eff[2]) {
				return ActionClassification{
					Ring:    ActionRingAutoSafeOrInstall,
					T4State: "+1:PROCEED",
					AutoRun: true,
					Reason:  fmt.Sprintf("simple additive `pipx install %s` auto-cleared", eff[2]),
				}
			}
		}
	}

	// Simple additive `apt-get install -y --no-remove <safe-pkgs>` (including `sudo -n apt-get ...`).
	if (base == "apt-get" || base == "apt") && len(eff) >= 3 {
		if strings.ToLower(eff[1]) == "install" {
			safeApt := true
			pkgCount := 0
			for _, tok := range eff[2:] {
				low := strings.ToLower(tok)
				if strings.HasPrefix(low, "-") {
					if low == "-y" || low == "--yes" || low == "--no-remove" || low == "--no-install-recommends" {
						continue
					}
					safeApt = false
					break
				}
				if !reSafeAptPkgName.MatchString(low) || isProtectedSystemPackage(low) {
					safeApt = false
					break
				}
				pkgCount++
			}
			if safeApt && pkgCount > 0 {
				return ActionClassification{
					Ring:       ActionRingAutoSafeOrInstall,
					T4State:    "+1:PROCEED",
					AutoRun:    true,
					NeedsMaint: usedSudo,
					Reason:     fmt.Sprintf("simple additive apt install (%d non-core pkg) auto-cleared", pkgCount),
				}
			}
		}
	}

	// Ring 2: Anything else non-bricking (including sudo maintenance, upgrades,
	// service restarts, custom scripts, git pushes) queues cleanly for PC review!
	reason := "action requires PC escalation review (0:CATCH); non-bricking actions are queued, not permanently banned"
	if usedSudo {
		reason = "elevated sudo maintenance action escalated to PC review (0:CATCH, --maint on approval)"
	}
	return ActionClassification{
		Ring:       ActionRingEscalationReview,
		T4State:    "0:CATCH",
		AutoRun:    false,
		NeedsMaint: usedSudo,
		Reason:     reason,
	}
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.4: Phone -> PC 4-Tier Ingress & Unified _PHONE_REVIEW/ Overlay
// -----------------------------------------------------------------------------

// SubmitPhoneRequest routes a Phone Light-IDE request across Tiers 1..4.
func SubmitPhoneRequest(cfg AirlockConfig, req PhoneIngressRequest) (*AirlockReceipt, error) {
	if _, err := InitAirlock(cfg); err != nil {
		return nil, err
	}
	nowUTC := time.Now().UTC().Format(time.RFC3339)
	devID := strings.TrimSpace(req.DeviceID)
	if devID == "" {
		devID = "phone-light-ide"
	}

	if blocked, t4, reason := EvaluateAirlockHygiene(req, cfg.RepoRoot); blocked {
		rec := &AirlockReceipt{
			ID:           makeAirlockID("blk"),
			TimestampUTC: nowUTC,
			Tier:         AirlockTierBlocked,
			ActionRing:   ActionRingZeroBrickCeiling,
			T4State:      t4,
			Status:       "BLOCKED",
			Reason:       reason,
			TargetPath:   req.TargetPath,
		}
		recordAirlockAudit(cfg, OriginRemotePhone, "phone_ingress", rec.Tier, rec.T4State, reason)
		return rec, nil
	}

	kind := strings.ToLower(strings.TrimSpace(req.Kind))
	if kind == "" {
		if strings.TrimSpace(req.TargetPath) != "" {
			kind = "stage"
		} else if strings.TrimSpace(req.ActionVerb) != "" || len(req.CmdArgs) > 0 {
			kind = "action"
		} else if strings.TrimSpace(req.OutboxID) != "" {
			kind = "ack"
		} else {
			kind = "note"
		}
	}
	if (kind == "note" || kind == "doc") && strings.TrimSpace(req.TargetPath) != "" {
		norm := filepath.ToSlash(filepath.Clean(req.TargetPath))
		if !strings.Contains(norm, "scratchpads/active/") {
			kind = "stage"
		}
	}

	switch kind {
	case "note", "doc":
		return handleTier1Note(cfg, req, devID, nowUTC)
	case "query":
		return handleTier1Query(cfg, devID, nowUTC)
	case "ack":
		return handleTier1Ack(cfg, req, devID, nowUTC)
	case "action":
		return handleTier2Action(cfg, req, devID, nowUTC)
	case "stage":
		return handleTier3Stage(cfg, req, devID, nowUTC)
	default:
		rec := &AirlockReceipt{
			ID:           makeAirlockID("blk"),
			TimestampUTC: nowUTC,
			Tier:         AirlockTierBlocked,
			T4State:      "-1:ROLLBACK",
			Status:       "REJECTED",
			Reason:       fmt.Sprintf("unsupported phone request kind %q (use note|doc|query|ack|action|stage)", kind),
		}
		recordAirlockAudit(cfg, OriginRemotePhone, "phone_ingress", rec.Tier, rec.T4State, rec.Reason)
		return rec, nil
	}
}

func handleTier1Note(cfg AirlockConfig, req PhoneIngressRequest, devID, nowUTC string) (*AirlockReceipt, error) {
	id := makeAirlockID("note")
	title := strings.TrimSpace(req.Title)
	if title == "" {
		title = "Light-IDE Planning Note"
	}
	body := strings.TrimSpace(req.Body)
	if body == "" {
		body = "(empty note)"
	}

	fname := fmt.Sprintf("%s_%s.md",
		time.Now().UTC().Format("2006-01-02_150405"),
		sanitizeAirlockSlug(title))
	md := fmt.Sprintf(
		"# Light-IDE Docs & Planning Note: %s\n\n"+
			"- **Airlock ID:** `%s`\n"+
			"- **Tier / T4:** `%s` (`+1:CLEAR` — unhindered Light-IDE docs/planning lane)\n"+
			"- **Device:** `%s`\n"+
			"- **Timestamp (UTC):** `%s`\n\n"+
			"## Content\n\n%s\n",
		title, id, AirlockTierPassThrough, devID, nowUTC, body,
	)

	// Primary landing: unified _PHONE_REVIEW/docs_and_plans/
	revDir := resolveReviewDir(cfg)
	reviewPath := filepath.Join(revDir, "docs_and_plans", fname)
	_ = atomicWriteFile(reviewPath, []byte(md), 0o644)

	// Mirror lightweight copy into .agents/scratchpads/active/ for `cpi-si bench`.
	var scratchPath string
	if strings.TrimSpace(cfg.AgentsDir) != "" {
		activeDir := filepath.Join(cfg.AgentsDir, "scratchpads", "active")
		if err := os.MkdirAll(activeDir, 0o755); err == nil {
			full := filepath.Join(activeDir, "mobile_note_"+fname)
			if err := atomicWriteFile(full, []byte(md), 0o644); err == nil {
				scratchPath = full
			}
		}
	}

	_ = appendJSONLine(filepath.Join(cfg.AirlockRoot, airlockInboxFile), InboxEntry{
		ID:           id,
		TimestampUTC: nowUTC,
		DeviceID:     devID,
		Kind:         "note",
		Tier:         AirlockTierPassThrough,
		T4State:      "+1:CLEAR",
		Status:       "DELIVERED_UNHINDERED",
		Title:        title,
		Body:         truncateRunes(body, 500),
		TargetPath:   reviewPath,
	})
	_, _ = RefreshPhoneReviewIndex(cfg)
	recordAirlockAudit(cfg, OriginRemotePhone, "tier1_note", AirlockTierPassThrough, "+1:CLEAR", title)

	return &AirlockReceipt{
		ID:             id,
		TimestampUTC:   nowUTC,
		Tier:           AirlockTierPassThrough,
		T4State:        "+1:CLEAR",
		Status:         "DELIVERED_UNHINDERED",
		Reason:         "docs/planning note delivered unhindered into _PHONE_REVIEW/docs_and_plans/",
		ScratchpadPath: scratchPath,
		ReviewCopyPath: reviewPath,
	}, nil
}

func handleTier1Query(cfg AirlockConfig, devID, nowUTC string) (*AirlockReceipt, error) {
	st, err := GetAirlockStatus(cfg)
	if err != nil {
		return nil, err
	}
	raw, _ := json.Marshal(st)
	id := makeAirlockID("qry")
	recordAirlockAudit(cfg, OriginRemotePhone, "tier1_query", AirlockTierPassThrough, "+1:CLEAR", devID)
	return &AirlockReceipt{
		ID:           id,
		TimestampUTC: nowUTC,
		Tier:         AirlockTierPassThrough,
		T4State:      "+1:CLEAR",
		Status:       "QUERY_OK",
		Reason:       "read-only PC telemetry returned unhindered",
		Output:       string(raw),
	}, nil
}

func handleTier1Ack(cfg AirlockConfig, req PhoneIngressRequest, devID, nowUTC string) (*AirlockReceipt, error) {
	outID := strings.TrimSpace(req.OutboxID)
	if outID == "" {
		return &AirlockReceipt{
			ID:           makeAirlockID("blk"),
			TimestampUTC: nowUTC,
			Tier:         AirlockTierBlocked,
			T4State:      "-1:ROLLBACK",
			Status:       "REJECTED",
			Reason:       "outbox_id is required for ack",
		}, nil
	}
	msg, err := AckOutboxMessage(cfg, outID, devID, req.Body)
	if err != nil {
		return &AirlockReceipt{
			ID:           makeAirlockID("ack"),
			TimestampUTC: nowUTC,
			Tier:         AirlockTierPassThrough,
			T4State:      "-1:ROLLBACK",
			Status:       "NOT_FOUND",
			Reason:       err.Error(),
			OutboxID:     outID,
		}, nil
	}
	return &AirlockReceipt{
		ID:           makeAirlockID("ack"),
		TimestampUTC: nowUTC,
		Tier:         AirlockTierPassThrough,
		T4State:      "+1:CLEAR",
		Status:       "ACKED",
		Reason:       fmt.Sprintf("outbox message %s acknowledged by %s", msg.ID, devID),
		OutboxID:     msg.ID,
	}, nil
}

func handleTier2Action(cfg AirlockConfig, req PhoneIngressRequest, devID, nowUTC string) (*AirlockReceipt, error) {
	verb := strings.ToLower(strings.TrimSpace(req.ActionVerb))
	cls := ClassifyPhoneAction(verb, req.CmdArgs)

	if cls.Ring == ActionRingZeroBrickCeiling {
		recordAirlockAudit(cfg, OriginRemotePhone, "ring3_zerobrick_block", AirlockTierBlocked, cls.T4State, cls.Reason)
		return &AirlockReceipt{
			ID:           makeAirlockID("blk"),
			TimestampUTC: nowUTC,
			Tier:         AirlockTierBlocked,
			ActionRing:   cls.Ring,
			T4State:      cls.T4State,
			Status:       "BLOCKED_ZERO_BRICK",
			Reason:       cls.Reason,
		}, nil
	}

	if cls.AutoRun {
		// Verify RAM headroom before running safe installs / builds.
		if _, ok, hrNote := CheckSandboxHeadroom(cfg.HostRootFS, DefaultSandboxMinRAMMiB); !ok {
			cls.AutoRun = false
			cls.Ring = ActionRingEscalationReview
			cls.Reason = "RAM headroom below 3072 MiB floor (" + hrNote + "); escalated for PC review"
		}
	}

	if cls.AutoRun {
		runArgs := req.CmdArgs
		if len(runArgs) > 0 && cls.NeedsMaint {
			// Enforce non-interactive `-n` on auto-cleared additive apt installs.
			usedSudo, eff := stripSudoPrefix(runArgs)
			if usedSudo {
				runArgs = append([]string{"sudo", "-n"}, eff...)
			}
		}
		outText, exitCode, runErr := executeSafeVerb(verb, runArgs, cls.NeedsMaint, cfg)
		// If non-interactive sudo requires password, smoothly escalate to Ring 2!
		if cls.NeedsMaint && exitCode != 0 && strings.Contains(strings.ToLower(outText), "password is required") {
			return queueEscalationTicket(cfg, req, verb, devID, nowUTC, true,
				"non-interactive sudo requires operator confirmation; escalated cleanly to PC gate ticket")
		}
		t4 := "+1:PROCEED"
		status := "EXECUTED_SAFE_GATED"
		reason := cls.Reason
		if runErr != nil || exitCode != 0 {
			t4 = "-1:ROLLBACK"
			status = "EXECUTED_SAFE_GATED_FAILED"
			if runErr != nil {
				reason = fmt.Sprintf("safe action failed: %v", runErr)
			}
		}
		label := verb
		if label == "" {
			label = strings.Join(req.CmdArgs, " ")
		}
		recID := makeAirlockID("act")
		bounded := truncateRunes(outText, airlockMaxOutputRunes)
		outMsg, _ := appendOutboxInternal(cfg, OutboxMessage{
			ID:           makeAirlockID("out"),
			TimestampUTC: nowUTC,
			Kind:         "build_receipt",
			T4State:      t4,
			Priority:     "normal",
			Title:        fmt.Sprintf("Ring-1 Safe Action Receipt: %s (exit=%d)", label, exitCode),
			Body:         bounded,
			RefID:        recID,
		})
		_ = appendJSONLine(filepath.Join(cfg.AirlockRoot, airlockInboxFile), InboxEntry{
			ID:           recID,
			TimestampUTC: nowUTC,
			DeviceID:     devID,
			Kind:         "action",
			Tier:         AirlockTierGatedAction,
			T4State:      t4,
			Status:       status,
			Title:        label,
			RefID:        outMsg.ID,
		})
		recordAirlockAudit(cfg, OriginRemotePhone, "ring1_safe_exec", AirlockTierGatedAction, t4, fmt.Sprintf("label=%s exit=%d", label, exitCode))
		return &AirlockReceipt{
			ID:           recID,
			TimestampUTC: nowUTC,
			Tier:         AirlockTierGatedAction,
			ActionRing:   ActionRingAutoSafeOrInstall,
			T4State:      t4,
			Status:       status,
			Reason:       reason,
			OutboxID:     outMsg.ID,
			ExitCode:     exitCode,
			Output:       bounded,
		}, nil
	}

	return queueEscalationTicket(cfg, req, verb, devID, nowUTC, cls.NeedsMaint, cls.Reason)
}

func queueEscalationTicket(cfg AirlockConfig, req PhoneIngressRequest, verb, devID, nowUTC string, needsMaint bool, reason string) (*AirlockReceipt, error) {
	gateID := makeAirlockID("gate")
	title := strings.TrimSpace(req.Title)
	if title == "" {
		if verb != "" {
			title = fmt.Sprintf("Escalated action: %s", verb)
		} else {
			title = fmt.Sprintf("Escalated command: %s", strings.Join(req.CmdArgs, " "))
		}
	}
	ticket := GateTicket{
		GateID:     gateID,
		CreatedUTC: nowUTC,
		UpdatedUTC: nowUTC,
		DeviceID:   devID,
		Title:      title,
		ActionVerb: verb,
		CmdArgs:    req.CmdArgs,
		NeedsMaint: needsMaint,
		Rationale:  strings.TrimSpace(req.Rationale + " " + req.Body),
		Status:     GateStatusPending,
	}
	if err := saveGateTicket(cfg, ticket); err != nil {
		return nil, err
	}
	_ = appendJSONLine(filepath.Join(cfg.AirlockRoot, airlockInboxFile), InboxEntry{
		ID:           gateID,
		TimestampUTC: nowUTC,
		DeviceID:     devID,
		Kind:         "action",
		Tier:         AirlockTierGatedAction,
		T4State:      "0:CATCH",
		Status:       GateStatusPending,
		Title:        title,
		RefID:        gateID,
	})
	_, _ = RenderOutboxMarkdown(cfg)
	_, _ = RefreshPhoneReviewIndex(cfg)
	recordAirlockAudit(cfg, OriginRemotePhone, "ring2_escalation_queued", AirlockTierGatedAction, "0:CATCH", fmt.Sprintf("gate=%s maint=%t title=%s", gateID, needsMaint, title))
	return &AirlockReceipt{
		ID:           gateID,
		TimestampUTC: nowUTC,
		Tier:         AirlockTierGatedAction,
		ActionRing:   ActionRingEscalationReview,
		T4State:      "0:CATCH",
		Status:       GateStatusPending,
		Reason:       reason + "; approve on PC via `cpisi-airlock --approve-gate " + gateID + "`",
		GateID:       gateID,
	}, nil
}

func handleTier3Stage(cfg AirlockConfig, req PhoneIngressRequest, devID, nowUTC string) (*AirlockReceipt, error) {
	absTarget, relTarget, err := resolveSafeTargetPath(cfg.RepoRoot, req.TargetPath)
	if err != nil {
		return &AirlockReceipt{
			ID:           makeAirlockID("blk"),
			TimestampUTC: nowUTC,
			Tier:         AirlockTierBlocked,
			T4State:      "-1:ROLLBACK",
			Status:       "BLOCKED",
			Reason:       err.Error(),
			TargetPath:   req.TargetPath,
		}, nil
	}
	proposed := req.ProposedContent
	if proposed == "" {
		proposed = req.Body
	}
	if proposed == "" {
		return &AirlockReceipt{
			ID:           makeAirlockID("blk"),
			TimestampUTC: nowUTC,
			Tier:         AirlockTierBlocked,
			T4State:      "-1:ROLLBACK",
			Status:       "REJECTED",
			Reason:       "proposed_content (or body) is required to stage a file change",
			TargetPath:   relTarget,
		}, nil
	}

	var existsBefore bool
	var baseHash string
	var oldText string
	if rawOld, readErr := os.ReadFile(absTarget); readErr == nil {
		existsBefore = true
		baseHash = sha256HexBytes(rawOld)
		oldText = string(rawOld)
	}
	proposedBytes := []byte(proposed)
	proposedHash := sha256HexBytes(proposedBytes)
	proposedLines := strings.Count(proposed, "\n") + 1

	stageID := makeAirlockID("stg")
	stageDir := filepath.Join(cfg.AirlockRoot, airlockStagedDirName, stageID)
	if err := os.MkdirAll(stageDir, 0o700); err != nil {
		return nil, err
	}
	if err := atomicWriteFile(filepath.Join(stageDir, "proposed.blob"), proposedBytes, 0o600); err != nil {
		return nil, err
	}

	// Materialize real readable file copy inside unified `_PHONE_REVIEW/<relTarget>`
	// (0644 non-executable until verified & promoted; live repo file stays untouched).
	revDir := resolveReviewDir(cfg)
	reviewCopyPath := filepath.Join(revDir, filepath.FromSlash(relTarget))
	if err := atomicWriteFile(reviewCopyPath, proposedBytes, 0o644); err != nil {
		return nil, fmt.Errorf("write phone review overlay copy: %w", err)
	}

	diffText := buildCompactDiffSummary(relTarget, existsBefore, oldText, proposed)
	diffPath := filepath.Join(revDir, ".meta", stageID+".diff")
	_ = atomicWriteFile(diffPath, []byte(diffText), 0o644)

	title := strings.TrimSpace(req.Title)
	if title == "" {
		if existsBefore {
			title = fmt.Sprintf("Modified repo copy: %s", relTarget)
		} else {
			title = fmt.Sprintf("New phone script/file: %s", relTarget)
		}
	}
	rationale := strings.TrimSpace(req.Rationale)
	if rationale == "" {
		rationale = "Staged from mobile Light IDE into _PHONE_REVIEW/ for PC verification before promotion."
	}

	// Run deterministic PC syntax/conflict pre-check right away!
	vPassed, vChecker, vDetail := verifyProposedContent(relTarget, reviewCopyPath, proposedBytes)

	var briefPath string
	if strings.TrimSpace(cfg.AgentsDir) != "" {
		activeDir := filepath.Join(cfg.AgentsDir, "scratchpads", "active")
		if err := os.MkdirAll(activeDir, 0o755); err == nil {
			briefPath = filepath.Join(activeDir, fmt.Sprintf("staged_review_%s.md", stageID))
			brief := fmt.Sprintf(
				"# Light-IDE Staged Review: %s\n\n"+
					"- **Stage ID:** `%s`\n"+
					"- **Tier / T4:** `%s` (`0:AWAIT` — live file untouched)\n"+
					"- **Review Overlay Copy:** `%s`\n"+
					"- **Live Target Path:** `%s` (exists_before=`%t`)\n"+
					"- **Base SHA-256:** `%s` | **Proposed SHA-256:** `%s`\n"+
					"- **PC Pre-Check (`%s`):** passed=`%t` (%s)\n"+
					"- **Rationale:** %s\n\n"+
					"## PC Review & Promotion Commands\n\n"+
					"```bash\n"+
					"cpisi-airlock --verify-staged %s\n"+
					"cpisi-airlock --show-staged %s\n"+
					"cpisi-airlock --apply-staged %s\n"+
					"```\n",
				title, stageID, AirlockTierStagedReview, reviewCopyPath,
				relTarget, existsBefore, emptyOrDash(baseHash), proposedHash,
				vChecker, vPassed, vDetail, rationale, stageID, stageID, stageID,
			)
			_ = atomicWriteFile(briefPath, []byte(brief), 0o644)
		}
	}

	manifest := StagedChangeManifest{
		StageID:        stageID,
		CreatedUTC:     nowUTC,
		UpdatedUTC:     nowUTC,
		DeviceID:       devID,
		Title:          title,
		Rationale:      rationale,
		TargetRelPath:  relTarget,
		ReviewCopyPath: reviewCopyPath,
		DiffPath:       diffPath,
		ExistsBefore:   existsBefore,
		BaseSHA256:     baseHash,
		ProposedSHA256: proposedHash,
		ProposedBytes:  len(proposedBytes),
		ProposedLines:  proposedLines,
		Verified:       vPassed,
		VerifyNote:     fmt.Sprintf("[%s] %s", vChecker, vDetail),
		Status:         StageStatusPending,
		BriefPath:      briefPath,
	}
	if err := saveStagedManifest(cfg, manifest); err != nil {
		return nil, err
	}
	_ = appendJSONLine(filepath.Join(cfg.AirlockRoot, airlockInboxFile), InboxEntry{
		ID:           stageID,
		TimestampUTC: nowUTC,
		DeviceID:     devID,
		Kind:         "stage",
		Tier:         AirlockTierStagedReview,
		T4State:      "0:AWAIT",
		Status:       StageStatusPending,
		Title:        title,
		TargetPath:   relTarget,
		RefID:        stageID,
	})
	_, _ = RenderOutboxMarkdown(cfg)
	_, _ = RefreshPhoneReviewIndex(cfg)
	recordAirlockAudit(cfg, OriginRemotePhone, "tier3_staged_overlay", AirlockTierStagedReview, "0:AWAIT",
		fmt.Sprintf("stage=%s target=%s overlay=%s precheck=%t", stageID, relTarget, reviewCopyPath, vPassed))

	return &AirlockReceipt{
		ID:             stageID,
		TimestampUTC:   nowUTC,
		Tier:           AirlockTierStagedReview,
		T4State:        "0:AWAIT",
		Status:         StageStatusPending,
		Reason:         "staged real copy in _PHONE_REVIEW/" + relTarget + "; live repo file untouched",
		ScratchpadPath: briefPath,
		ReviewCopyPath: reviewCopyPath,
		StageID:        stageID,
		TargetPath:     relTarget,
		BaseSHA256:     baseHash,
		ProposedSHA256: proposedHash,
		Verified:       vPassed,
		VerifyNote:     manifest.VerifyNote,
	}, nil
}

func buildCompactDiffSummary(relPath string, existsBefore bool, oldText, newText string) string {
	var b strings.Builder
	if !existsBefore {
		b.WriteString(fmt.Sprintf("--- /dev/null\n+++ _PHONE_REVIEW/%s (NEW FILE)\n", relPath))
		lines := strings.Split(newText, "\n")
		maxShow := len(lines)
		if maxShow > 60 {
			maxShow = 60
		}
		for i := 0; i < maxShow; i++ {
			b.WriteString("+" + lines[i] + "\n")
		}
		if len(lines) > maxShow {
			b.WriteString(fmt.Sprintf("... (%d more lines)\n", len(lines)-maxShow))
		}
		return b.String()
	}
	b.WriteString(fmt.Sprintf("--- live:%s\n+++ _PHONE_REVIEW/%s\n", relPath, relPath))
	oldLines := strings.Split(oldText, "\n")
	newLines := strings.Split(newText, "\n")
	b.WriteString(fmt.Sprintf("@@ live_lines=%d -> staged_lines=%d @@\n", len(oldLines), len(newLines)))
	maxCmp := len(oldLines)
	if len(newLines) > maxCmp {
		maxCmp = len(newLines)
	}
	shown := 0
	for i := 0; i < maxCmp && shown < 80; i++ {
		var ol, nl string
		hasO := i < len(oldLines)
		hasN := i < len(newLines)
		if hasO {
			ol = oldLines[i]
		}
		if hasN {
			nl = newLines[i]
		}
		if hasO && hasN && ol == nl {
			continue
		}
		if hasO {
			b.WriteString(fmt.Sprintf("-%4d: %s\n", i+1, ol))
			shown++
		}
		if hasN {
			b.WriteString(fmt.Sprintf("+%4d: %s\n", i+1, nl))
			shown++
		}
	}
	if shown == 0 {
		b.WriteString(" (identical content)\n")
	}
	return b.String()
}

// RefreshPhoneReviewIndex writes _PHONE_REVIEW/README.md listing active items.
func RefreshPhoneReviewIndex(cfg AirlockConfig) (string, error) {
	revDir := resolveReviewDir(cfg)
	if err := os.MkdirAll(filepath.Join(revDir, "docs_and_plans"), 0o755); err != nil {
		return "", err
	}
	staged, _ := ListStagedChanges(cfg)
	gates, _ := ListGateTickets(cfg)

	var b strings.Builder
	b.WriteString("# `_PHONE_REVIEW/` — CPI-SI Light-IDE Overlay & Review Bay\n\n")
	b.WriteString(fmt.Sprintf("- **Updated (UTC):** `%s`\n", time.Now().UTC().Format(time.RFC3339)))
	b.WriteString("- **Non-Regression Law:** Everything created or edited from your phone (scripts, modified repo copies, or planning docs) lands here first so live repo builds never break before PC verification.\n\n")

	b.WriteString("## Active Scripts & Modified Repo File Copies (`0:AWAIT`)\n\n")
	pending := 0
	for _, s := range staged {
		if s.Status != StageStatusPending {
			continue
		}
		pending++
		kindTag := "NEW SCRIPT/FILE"
		if s.ExistsBefore {
			kindTag = "MODIFIED REPO COPY"
		}
		verTag := "NEEDS_FIX"
		if s.Verified {
			verTag = "PC_PRECHECK_OK"
		}
		b.WriteString(fmt.Sprintf("- **[%s | %s]** `%s` (`%s`) — %s\n", kindTag, verTag, s.TargetRelPath, s.StageID, s.Title))
		b.WriteString(fmt.Sprintf("  - Verify: `cpisi-airlock --verify-staged %s` | Promote: `cpisi-airlock --apply-staged %s`\n", s.StageID, s.StageID))
	}
	if pending == 0 {
		b.WriteString("_No pending scripts or modified repo copies right now._\n")
	}

	b.WriteString("\n## Escalated Action Tickets (`0:CATCH`)\n\n")
	pGates := 0
	for _, g := range gates {
		if g.Status != GateStatusPending {
			continue
		}
		pGates++
		b.WriteString(fmt.Sprintf("- **`%s`** (maint=`%t`): %s — approve via `cpisi-airlock --approve-gate %s`\n", g.GateID, g.NeedsMaint, g.Title, g.GateID))
	}
	if pGates == 0 {
		b.WriteString("_No escalated action tickets pending._\n")
	}

	b.WriteString("\n## Docs & Planning Notes (`docs_and_plans/`)\n\n")
	entries, _ := os.ReadDir(filepath.Join(revDir, "docs_and_plans"))
	docCount := 0
	for _, e := range entries {
		if !e.IsDir() && strings.HasSuffix(strings.ToLower(e.Name()), ".md") {
			docCount++
			b.WriteString(fmt.Sprintf("- `docs_and_plans/%s`\n", e.Name()))
		}
	}
	if docCount == 0 {
		b.WriteString("_No Light-IDE planning notes filed yet._\n")
	}

	idxPath := filepath.Join(revDir, "README.md")
	if err := atomicWriteFile(idxPath, []byte(b.String()), 0o644); err != nil {
		return "", err
	}
	return idxPath, nil
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.5: Markdown File-Block Extractor (Gemini Mobile App -> Overlay)
// -----------------------------------------------------------------------------

type extractedFileBlock struct {
	TargetPath string
	Content    string
}

// ExtractFileBlocksFromMarkdown finds fenced scripts/edits marked with
// `file:<path>`, `path=<path>`, or a preceding `File: <path>` heading.
func ExtractFileBlocksFromMarkdown(md string) []extractedFileBlock {
	lines := strings.Split(strings.ReplaceAll(md, "\r\n", "\n"), "\n")
	var out []extractedFileBlock
	pendingHint := ""
	hintAge := 0
	inFence := false
	fenceTarget := ""
	var buf []string

	for _, line := range lines {
		trimmed := strings.TrimSpace(line)
		if !inFence {
			if strings.HasPrefix(trimmed, "```") {
				info := strings.TrimSpace(strings.TrimPrefix(trimmed, "```"))
				target := ""
				if m := reFenceFileAttr.FindStringSubmatch(info); len(m) == 2 {
					target = strings.TrimSpace(m[1])
				} else if pendingHint != "" && hintAge <= 3 {
					target = pendingHint
				}
				inFence = true
				fenceTarget = target
				buf = nil
				pendingHint = ""
				hintAge = 0
				continue
			}
			if m := reHeadingFileHint.FindStringSubmatch(line); len(m) == 2 {
				cand := strings.Trim(strings.TrimSpace(m[1]), "`*\"'")
				if cand != "" && !strings.HasPrefix(cand, "http://") && !strings.HasPrefix(cand, "https://") {
					pendingHint = cand
					hintAge = 0
					continue
				}
			}
			if trimmed != "" {
				hintAge++
			}
			continue
		}

		// Inside code fence.
		if strings.HasPrefix(trimmed, "```") {
			if fenceTarget != "" && len(buf) > 0 {
				content := strings.Join(buf, "\n") + "\n"
				out = append(out, extractedFileBlock{
					TargetPath: fenceTarget,
					Content:    content,
				})
			}
			inFence = false
			fenceTarget = ""
			buf = nil
			continue
		}
		buf = append(buf, line)
	}
	return out
}

// IngestMarkdownFilesIntoAirlock extracts real scripts & repo file copies from
// a pulled Gemini Mobile App / Drive Doc directly into `_PHONE_REVIEW/`,
// deduplicating cleanly by (TargetRelPath, ProposedSHA256) on repeat sweeps.
func IngestMarkdownFilesIntoAirlock(cfg AirlockConfig, mdPath, deviceID string) ([]AirlockReceipt, error) {
	if _, err := InitAirlock(cfg); err != nil {
		return nil, err
	}
	raw, err := os.ReadFile(mdPath)
	if err != nil {
		return nil, err
	}
	blocks := ExtractFileBlocksFromMarkdown(string(raw))
	if len(blocks) == 0 {
		return nil, nil
	}
	existing, _ := ListStagedChanges(cfg)
	seen := make(map[string]bool, len(existing))
	for _, s := range existing {
		if s.Status == StageStatusPending {
			seen[s.TargetRelPath+"|"+s.ProposedSHA256] = true
		}
	}
	if strings.TrimSpace(deviceID) == "" {
		deviceID = "gemini-mobile-drive"
	}
	srcBase := filepath.Base(mdPath)
	var receipts []AirlockReceipt
	for _, blk := range blocks {
		_, rel, err := resolveSafeTargetPath(cfg.RepoRoot, blk.TargetPath)
		if err != nil {
			continue
		}
		hash := sha256HexBytes([]byte(blk.Content))
		key := rel + "|" + hash
		if seen[key] {
			continue
		}
		rec, err := SubmitPhoneRequest(cfg, PhoneIngressRequest{
			Kind:            "stage",
			Title:           fmt.Sprintf("Extracted from %s -> %s", srcBase, rel),
			TargetPath:      rel,
			ProposedContent: blk.Content,
			Rationale:       fmt.Sprintf("Auto-extracted from Drive Mobile_Inbox doc %s on PC pickup.", srcBase),
			DeviceID:        deviceID,
		})
		if err == nil && rec != nil {
			seen[key] = true
			receipts = append(receipts, *rec)
		}
	}
	return receipts, nil
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.6: Deterministic PC Pre-Promotion Verifier (Non-Regression)
// -----------------------------------------------------------------------------

func verifyProposedContent(relPath, filePath string, data []byte) (bool, string, string) {
	if bytes.IndexByte(data, 0x00) >= 0 {
		return false, "hygiene", "embedded 0x00 null byte rejected"
	}
	text := string(data)
	for _, marker := range []string{"<<<<<<<", "=======", ">>>>>>>"} {
		for _, line := range strings.Split(text, "\n") {
			if strings.HasPrefix(line, marker) {
				return false, "conflict_guard", fmt.Sprintf("unresolved Git conflict marker %q detected", marker)
			}
		}
	}
	ext := strings.ToLower(filepath.Ext(relPath))
	switch ext {
	case ".json":
		if !json.Valid(data) {
			return false, "json_valid", "invalid JSON syntax"
		}
		return true, "json_valid", "JSON syntax valid"
	case ".sh", ".bash":
		if bashPath, err := exec.LookPath("bash"); err == nil && FileExists(filePath) {
			out, err := runBoundedCombinedOutput(15*time.Second, bashPath, "-n", filePath)
			if err != nil {
				return false, "bash_n", strings.TrimSpace(string(out))
			}
			return true, "bash_n", "bash -n syntax check passed"
		}
		return true, "static_text", "shell syntax check advisory (bash absent)"
	case ".go":
		if gofmtPath, err := exec.LookPath("gofmt"); err == nil && FileExists(filePath) {
			out, err := runBoundedCombinedOutput(15*time.Second, gofmtPath, "-e", filePath)
			if err != nil {
				return false, "gofmt_e", truncateRunes(strings.TrimSpace(string(out)), 300)
			}
			return true, "gofmt_e", "gofmt -e Go AST parse passed"
		}
		return true, "static_text", "gofmt check advisory (gofmt absent)"
	case ".toml":
		if taploPath, err := exec.LookPath("taplo"); err == nil && FileExists(filePath) {
			out, err := runBoundedCombinedOutput(15*time.Second, taploPath, "check", filePath)
			if err != nil {
				return false, "taplo_check", truncateRunes(strings.TrimSpace(string(out)), 300)
			}
			return true, "taplo_check", "taplo check passed"
		}
		return true, "static_text", "TOML conflict/hygiene check passed"
	default:
		return true, "hygiene_and_conflict", "clean UTF-8 text with zero conflict markers"
	}
}

func runBoundedCombinedOutput(timeout time.Duration, bin string, args ...string) ([]byte, error) {
	ctx, cancel := context.WithTimeout(context.Background(), timeout)
	defer cancel()
	out, err := exec.CommandContext(ctx, bin, args...).CombinedOutput()
	if errors.Is(ctx.Err(), context.DeadlineExceeded) {
		return out, fmt.Errorf("%s timed out after %s: %w", filepath.Base(bin), timeout, ctx.Err())
	}
	return out, err
}

// VerifyStagedChange runs deterministic syntax/conflict checks on a staged copy.
func VerifyStagedChange(cfg AirlockConfig, stageID string) (*VerifyStagedReceipt, error) {
	det, err := InspectStagedChange(cfg, stageID)
	if err != nil {
		return nil, err
	}
	m := det.Manifest
	checkFile := m.ReviewCopyPath
	if checkFile == "" || !FileExists(checkFile) {
		checkFile = filepath.Join(cfg.AirlockRoot, airlockStagedDirName, m.StageID, "proposed.blob")
	}
	passed, checker, detail := verifyProposedContent(m.TargetRelPath, checkFile, []byte(det.ProposedContent))
	m.Verified = passed
	m.VerifyNote = fmt.Sprintf("[%s] %s", checker, detail)
	m.UpdatedUTC = time.Now().UTC().Format(time.RFC3339)
	_ = saveStagedManifest(cfg, m)
	_, _ = RefreshPhoneReviewIndex(cfg)

	t4 := "+1:PROCEED"
	if !passed {
		t4 = "-1:ROLLBACK"
	}
	return &VerifyStagedReceipt{
		StageID:        m.StageID,
		TargetRelPath:  m.TargetRelPath,
		ReviewCopyPath: checkFile,
		Passed:         passed,
		T4State:        t4,
		Checker:        checker,
		Detail:         detail,
	}, nil
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.7: PC -> Phone Outbox & Async Markdown Sheet
// -----------------------------------------------------------------------------

// SendPCMessageToPhone appends an outbound PC -> Phone card (PC origin only).
func SendPCMessageToPhone(cfg AirlockConfig, callerOrigin string, msg OutboxMessage) (*OutboxMessage, error) {
	if callerOrigin != OriginLocalPC {
		recordAirlockAudit(cfg, callerOrigin, "pc_send_denied", AirlockTierBlocked, "-1:ROLLBACK", "PC_FINAL_ONLY: remote caller cannot forge PC outbox messages")
		return nil, errors.New("PC_FINAL_ONLY: only local_pc origin may dispatch PC -> Phone outbox cards")
	}
	if _, err := InitAirlock(cfg); err != nil {
		return nil, err
	}
	if strings.TrimSpace(msg.ID) == "" {
		msg.ID = makeAirlockID("out")
	}
	if strings.TrimSpace(msg.TimestampUTC) == "" {
		msg.TimestampUTC = time.Now().UTC().Format(time.RFC3339)
	}
	if strings.TrimSpace(msg.Kind) == "" {
		msg.Kind = "chat_message"
	}
	if strings.TrimSpace(msg.T4State) == "" {
		msg.T4State = "CLEAR:AWAIT"
	}
	if strings.TrimSpace(msg.Priority) == "" {
		msg.Priority = "normal"
	}
	if strings.TrimSpace(msg.Title) == "" {
		msg.Title = "PC Control Center Update"
	}
	return appendOutboxInternal(cfg, msg)
}

func appendOutboxInternal(cfg AirlockConfig, msg OutboxMessage) (*OutboxMessage, error) {
	if err := appendJSONLine(filepath.Join(cfg.AirlockRoot, airlockOutboxFile), msg); err != nil {
		return nil, err
	}
	_, _ = RenderOutboxMarkdown(cfg)
	recordAirlockAudit(cfg, OriginLocalPC, "pc_to_phone_send", AirlockTierPassThrough, msg.T4State, fmt.Sprintf("outbox=%s title=%s", msg.ID, msg.Title))
	return &msg, nil
}

// ListOutboxMessages reads recent PC -> Phone cards.
func ListOutboxMessages(cfg AirlockConfig, unackedOnly bool, limit int) ([]OutboxMessage, error) {
	if limit <= 0 {
		limit = airlockDefaultLimit
	}
	p := filepath.Join(cfg.AirlockRoot, airlockOutboxFile)
	if !FileExists(p) {
		return nil, nil
	}
	raw, err := os.ReadFile(p)
	if err != nil {
		return nil, err
	}
	var all []OutboxMessage
	sc := bufio.NewScanner(bytes.NewReader(raw))
	sc.Buffer(make([]byte, 0, 64*1024), 512*1024)
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		if line == "" {
			continue
		}
		var m OutboxMessage
		if json.Unmarshal([]byte(line), &m) == nil {
			if unackedOnly && m.Acked {
				continue
			}
			all = append(all, m)
		}
	}
	if len(all) > limit {
		all = all[len(all)-limit:]
	}
	return all, nil
}

// ListInboxEntries reads recent Phone -> PC ingress entries.
func ListInboxEntries(cfg AirlockConfig, limit int) ([]InboxEntry, error) {
	if limit <= 0 {
		limit = airlockDefaultLimit
	}
	p := filepath.Join(cfg.AirlockRoot, airlockInboxFile)
	if !FileExists(p) {
		return nil, nil
	}
	raw, err := os.ReadFile(p)
	if err != nil {
		return nil, err
	}
	var all []InboxEntry
	sc := bufio.NewScanner(bytes.NewReader(raw))
	sc.Buffer(make([]byte, 0, 64*1024), 512*1024)
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		if line == "" {
			continue
		}
		var e InboxEntry
		if json.Unmarshal([]byte(line), &e) == nil {
			all = append(all, e)
		}
	}
	if len(all) > limit {
		all = all[len(all)-limit:]
	}
	return all, nil
}

// AckOutboxMessage marks an outbound PC -> Phone card acknowledged by phone.
func AckOutboxMessage(cfg AirlockConfig, id, deviceID, note string) (*OutboxMessage, error) {
	airlockIOMu.Lock()
	defer airlockIOMu.Unlock()
	p := filepath.Join(cfg.AirlockRoot, airlockOutboxFile)
	raw, err := os.ReadFile(p)
	if err != nil {
		return nil, err
	}
	var list []OutboxMessage
	var found *OutboxMessage
	sc := bufio.NewScanner(bytes.NewReader(raw))
	sc.Buffer(make([]byte, 0, 64*1024), 512*1024)
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		if line == "" {
			continue
		}
		var m OutboxMessage
		if json.Unmarshal([]byte(line), &m) == nil {
			if m.ID == id {
				m.Acked = true
				m.AckedUTC = time.Now().UTC().Format(time.RFC3339)
				m.AckedBy = strings.TrimSpace(deviceID)
				m.AckNote = strings.TrimSpace(note)
				copyMsg := m
				found = &copyMsg
			}
			list = append(list, m)
		}
	}
	if found == nil {
		return nil, fmt.Errorf("outbox message %q not found", id)
	}
	var buf bytes.Buffer
	for _, m := range list {
		b, err := json.Marshal(m)
		if err != nil {
			return nil, err
		}
		buf.Write(b)
		buf.WriteByte('\n')
	}
	if err := atomicWriteFile(p, buf.Bytes(), 0o600); err != nil {
		return nil, err
	}
	return found, nil
}

// RenderOutboxMarkdown writes PC_TO_PHONE_OUTBOX_LIVE.md for Drive & Spark.
func RenderOutboxMarkdown(cfg AirlockConfig) (string, error) {
	outbox, _ := ListOutboxMessages(cfg, false, 20)
	gates, _ := ListGateTickets(cfg)
	staged, _ := ListStagedChanges(cfg)

	pendingGates := 0
	for _, g := range gates {
		if g.Status == GateStatusPending {
			pendingGates++
		}
	}
	pendingStaged := 0
	for _, s := range staged {
		if s.Status == StageStatusPending {
			pendingStaged++
		}
	}

	var b strings.Builder
	b.WriteString("# CPI-SI PC-to-Phone Live Signal & Outbox (`[CPI-SI_LIGHT_IDE_SIGNAL]`)\n\n")
	b.WriteString(fmt.Sprintf("- **Generated (UTC):** `%s`\n", time.Now().UTC().Format(time.RFC3339)))
	b.WriteString(fmt.Sprintf("- **Pending Ring-2 Escalations (`0:CATCH`):** `%d`\n", pendingGates))
	b.WriteString(fmt.Sprintf("- **Pending `_PHONE_REVIEW/` Staged Copies (`0:AWAIT`):** `%d`\n", pendingStaged))
	b.WriteString("- **Light-IDE Overlay Rule:** To draft a script or modified repo file from Gemini Mobile App, emit fenced code blocks with ` ```<lang> file:<repo/rel/path> ` inside `BigHouse_Living_Bridge/Mobile_Inbox/` — PC power-on auto-pickup extracts them directly into `_PHONE_REVIEW/<repo/rel/path>` without touching live files.\n")
	b.WriteString("- **Non-Regression Law:** From the phone you can initiate any non-bricking work; you simply cannot inject unverified regressions directly into PC trunk.\n\n")

	b.WriteString("## Recent PC -> Phone Cards\n\n")
	if len(outbox) == 0 {
		b.WriteString("_No PC -> Phone outbox cards queued yet._\n\n")
	} else {
		for i := len(outbox) - 1; i >= 0; i-- {
			m := outbox[i]
			ackTag := "UNACKED"
			if m.Acked {
				ackTag = "ACKED (" + m.AckedBy + ")"
			}
			b.WriteString(fmt.Sprintf("### [%s] %s (`%s` | `%s` | `%s`)\n\n", m.T4State, m.Title, m.ID, m.Kind, ackTag))
			b.WriteString(fmt.Sprintf("- **Time (UTC):** `%s` | **Priority:** `%s`\n\n", m.TimestampUTC, m.Priority))
			if strings.TrimSpace(m.Body) != "" {
				b.WriteString(m.Body + "\n\n")
			}
		}
	}

	b.WriteString("## Pending `_PHONE_REVIEW/` Scripts & Repo Copies (`0:AWAIT`)\n\n")
	if pendingStaged == 0 {
		b.WriteString("_None pending._\n\n")
	} else {
		for _, s := range staged {
			if s.Status != StageStatusPending {
				continue
			}
			b.WriteString(fmt.Sprintf("- `%s` -> `_PHONE_REVIEW/%s` (precheck=%t, %d B, sha256 `%s`)\n",
				s.StageID, s.TargetRelPath, s.Verified, s.ProposedBytes, shortHash(s.ProposedSHA256)))
		}
		b.WriteString("\n")
	}

	b.WriteString("## Pending Escalation Tickets (`0:CATCH`)\n\n")
	if pendingGates == 0 {
		b.WriteString("_None pending._\n")
	} else {
		for _, g := range gates {
			if g.Status != GateStatusPending {
				continue
			}
			b.WriteString(fmt.Sprintf("- `%s` -> %s (maint=`%t`)\n", g.GateID, g.Title, g.NeedsMaint))
		}
	}

	outPath := filepath.Join(cfg.AirlockRoot, airlockOutboxLiveMD)
	if err := atomicWriteFile(outPath, []byte(b.String()), 0o644); err != nil {
		return "", err
	}
	return outPath, nil
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.8: PC-Exclusive Final Actions (Verify, Apply, Approve, Reject)
// -----------------------------------------------------------------------------

func saveStagedManifest(cfg AirlockConfig, m StagedChangeManifest) error {
	raw, err := json.MarshalIndent(m, "", "  ")
	if err != nil {
		return err
	}
	p := filepath.Join(cfg.AirlockRoot, airlockStagedDirName, m.StageID, "manifest.json")
	if err := atomicWriteFile(p, append(raw, '\n'), 0o600); err != nil {
		return err
	}
	metaP := filepath.Join(resolveReviewDir(cfg), ".meta", m.StageID+".json")
	_ = atomicWriteFile(metaP, append(raw, '\n'), 0o644)
	return nil
}

func saveGateTicket(cfg AirlockConfig, g GateTicket) error {
	p := filepath.Join(cfg.AirlockRoot, airlockGatesDirName, g.GateID+".json")
	raw, err := json.MarshalIndent(g, "", "  ")
	if err != nil {
		return err
	}
	return atomicWriteFile(p, append(raw, '\n'), 0o600)
}

// ListStagedChanges returns all staged phone change manifests.
func ListStagedChanges(cfg AirlockConfig) ([]StagedChangeManifest, error) {
	dir := filepath.Join(cfg.AirlockRoot, airlockStagedDirName)
	entries, err := os.ReadDir(dir)
	if err != nil {
		if errors.Is(err, os.ErrNotExist) {
			return nil, nil
		}
		return nil, err
	}
	var out []StagedChangeManifest
	for _, e := range entries {
		if !e.IsDir() {
			continue
		}
		raw, rerr := os.ReadFile(filepath.Join(dir, e.Name(), "manifest.json"))
		if rerr != nil {
			continue
		}
		var m StagedChangeManifest
		if json.Unmarshal(raw, &m) == nil {
			out = append(out, m)
		}
	}
	sort.Slice(out, func(i, j int) bool { return out[i].CreatedUTC < out[j].CreatedUTC })
	return out, nil
}

// InspectStagedChange loads staged content, diff & live base-hash drift.
func InspectStagedChange(cfg AirlockConfig, stageID string) (*StagedChangeDetail, error) {
	id := strings.TrimSpace(stageID)
	if id == "" || strings.Contains(id, "/") || strings.Contains(id, "..") {
		return nil, fmt.Errorf("invalid stage_id %q", stageID)
	}
	dir := filepath.Join(cfg.AirlockRoot, airlockStagedDirName, id)
	rawM, err := os.ReadFile(filepath.Join(dir, "manifest.json"))
	if err != nil {
		return nil, fmt.Errorf("staged bundle %q not found: %w", id, err)
	}
	var m StagedChangeManifest
	if err := json.Unmarshal(rawM, &m); err != nil {
		return nil, err
	}
	blob, err := os.ReadFile(filepath.Join(dir, "proposed.blob"))
	if err != nil {
		return nil, err
	}
	absTarget, _, err := resolveSafeTargetPath(cfg.RepoRoot, m.TargetRelPath)
	if err != nil {
		return nil, err
	}
	detail := &StagedChangeDetail{
		Manifest:        m,
		ProposedContent: string(blob),
	}
	if m.DiffPath != "" && FileExists(m.DiffPath) {
		if dRaw, derr := os.ReadFile(m.DiffPath); derr == nil {
			detail.DiffPreview = string(dRaw)
		}
	}
	if curRaw, rerr := os.ReadFile(absTarget); rerr == nil {
		detail.DiskExists = true
		detail.CurrentDiskHash = sha256HexBytes(curRaw)
	}
	if m.ExistsBefore != detail.DiskExists || m.BaseSHA256 != detail.CurrentDiskHash {
		detail.BaseDrifted = true
	}
	return detail, nil
}

// DecideStagedChange executes a PC-ONLY verified promotion or rejection.
func DecideStagedChange(cfg AirlockConfig, callerOrigin, stageID, decision, reason string, force bool) (*AirlockReceipt, error) {
	nowUTC := time.Now().UTC().Format(time.RFC3339)
	if callerOrigin != OriginLocalPC {
		msg := "PC_FINAL_ONLY: remote phone origin cannot apply or reject staged changes"
		recordAirlockAudit(cfg, callerOrigin, "decide_staged_denied", AirlockTierBlocked, "-1:ROLLBACK", msg)
		return &AirlockReceipt{
			ID:           makeAirlockID("blk"),
			TimestampUTC: nowUTC,
			Tier:         AirlockTierBlocked,
			T4State:      "-1:ROLLBACK",
			Status:       "BLOCKED_PC_ONLY",
			Reason:       msg,
			StageID:      stageID,
		}, errors.New(msg)
	}

	detail, err := InspectStagedChange(cfg, stageID)
	if err != nil {
		return nil, err
	}
	m := detail.Manifest
	if m.Status != StageStatusPending {
		return nil, fmt.Errorf("staged bundle %s is already finalized (%s)", m.StageID, m.Status)
	}

	dec := strings.ToLower(strings.TrimSpace(decision))
	switch dec {
	case "apply":
		// Non-Regression Gate 1: Pre-promotion syntax/conflict verification.
		vRec, verr := VerifyStagedChange(cfg, m.StageID)
		if verr == nil && vRec != nil && !vRec.Passed && !force {
			why := fmt.Sprintf("VERIFICATION_FAILED (%s): %s (fix in _PHONE_REVIEW/%s or pass --force on PC)",
				vRec.Checker, vRec.Detail, m.TargetRelPath)
			recordAirlockAudit(cfg, OriginLocalPC, "apply_staged_verify_fail", AirlockTierStagedReview, "-1:ROLLBACK", why)
			return &AirlockReceipt{
				ID:           makeAirlockID("vfl"),
				TimestampUTC: nowUTC,
				Tier:         AirlockTierStagedReview,
				T4State:      "-1:ROLLBACK",
				Status:       "VERIFICATION_FAILED",
				Reason:       why,
				StageID:      m.StageID,
				TargetPath:   m.TargetRelPath,
				Verified:     false,
				VerifyNote:   vRec.Detail,
			}, errors.New(why)
		}

		// Non-Regression Gate 2: Base SHA-256 drift conflict lock.
		if detail.BaseDrifted && !force {
			why := fmt.Sprintf("base_sha256 drift detected on %s (staged=%s vs disk=%s); inspect conflict or pass --force on PC",
				m.TargetRelPath, shortHash(m.BaseSHA256), shortHash(detail.CurrentDiskHash))
			recordAirlockAudit(cfg, OriginLocalPC, "apply_staged_drift", AirlockTierStagedReview, "-1:ROLLBACK", why)
			return &AirlockReceipt{
				ID:           makeAirlockID("drf"),
				TimestampUTC: nowUTC,
				Tier:         AirlockTierStagedReview,
				T4State:      "-1:ROLLBACK",
				Status:       "BASE_DRIFT_CONFLICT",
				Reason:       why,
				StageID:      m.StageID,
				TargetPath:   m.TargetRelPath,
				BaseSHA256:   m.BaseSHA256,
			}, errors.New(why)
		}

		absTarget, _, err := resolveSafeTargetPath(cfg.RepoRoot, m.TargetRelPath)
		if err != nil {
			return nil, err
		}
		if err := atomicWriteFile(absTarget, []byte(detail.ProposedContent), 0o644); err != nil {
			return nil, fmt.Errorf("apply staged file %s: %w", m.TargetRelPath, err)
		}
		m.Status = StageStatusApplied
		m.UpdatedUTC = nowUTC
		if vRec != nil {
			m.Verified = vRec.Passed
			m.VerifyNote = fmt.Sprintf("[%s] %s", vRec.Checker, vRec.Detail)
		}
		m.DecisionNote = strings.TrimSpace(reason)
		if m.DecisionNote == "" {
			m.DecisionNote = "Verified and promoted on PC Control Center."
		}
		if err := saveStagedManifest(cfg, m); err != nil {
			return nil, err
		}
		_, _ = RefreshPhoneReviewIndex(cfg)
		outMsg, _ := appendOutboxInternal(cfg, OutboxMessage{
			ID:           makeAirlockID("out"),
			TimestampUTC: nowUTC,
			Kind:         "staged_verdict",
			T4State:      "+1:PROCEED",
			Priority:     "normal",
			Title:        fmt.Sprintf("Staged Change Applied on PC: %s", m.TargetRelPath),
			Body:         fmt.Sprintf("Stage `%s` verified and promoted on PC (sha256 `%s`). Note: %s", m.StageID, shortHash(m.ProposedSHA256), m.DecisionNote),
			RefID:        m.StageID,
		})
		recordAirlockAudit(cfg, OriginLocalPC, "apply_staged_ok", AirlockTierStagedReview, "+1:PROCEED", fmt.Sprintf("stage=%s target=%s", m.StageID, m.TargetRelPath))
		return &AirlockReceipt{
			ID:             makeAirlockID("app"),
			TimestampUTC:   nowUTC,
			Tier:           AirlockTierStagedReview,
			T4State:        "+1:PROCEED",
			Status:         StageStatusApplied,
			Reason:         m.DecisionNote,
			StageID:        m.StageID,
			TargetPath:     m.TargetRelPath,
			ReviewCopyPath: m.ReviewCopyPath,
			ProposedSHA256: m.ProposedSHA256,
			Verified:       m.Verified,
			VerifyNote:     m.VerifyNote,
			OutboxID:       outMsg.ID,
		}, nil

	case "reject":
		m.Status = StageStatusRejected
		m.UpdatedUTC = nowUTC
		m.DecisionNote = strings.TrimSpace(reason)
		if m.DecisionNote == "" {
			m.DecisionNote = "Rejected on PC Control Center review."
		}
		if err := saveStagedManifest(cfg, m); err != nil {
			return nil, err
		}
		_, _ = RefreshPhoneReviewIndex(cfg)
		outMsg, _ := appendOutboxInternal(cfg, OutboxMessage{
			ID:           makeAirlockID("out"),
			TimestampUTC: nowUTC,
			Kind:         "staged_verdict",
			T4State:      "-1:ROLLBACK",
			Priority:     "normal",
			Title:        fmt.Sprintf("Staged Change Rejected on PC: %s", m.TargetRelPath),
			Body:         fmt.Sprintf("Stage `%s` rejected on PC. Reason: %s", m.StageID, m.DecisionNote),
			RefID:        m.StageID,
		})
		recordAirlockAudit(cfg, OriginLocalPC, "reject_staged", AirlockTierStagedReview, "-1:ROLLBACK", fmt.Sprintf("stage=%s reason=%s", m.StageID, m.DecisionNote))
		return &AirlockReceipt{
			ID:           makeAirlockID("rej"),
			TimestampUTC: nowUTC,
			Tier:         AirlockTierStagedReview,
			T4State:      "-1:ROLLBACK",
			Status:       StageStatusRejected,
			Reason:       m.DecisionNote,
			StageID:      m.StageID,
			TargetPath:   m.TargetRelPath,
			OutboxID:     outMsg.ID,
		}, nil

	default:
		return nil, fmt.Errorf("invalid staged decision %q (use apply|reject)", decision)
	}
}

// ListGateTickets returns all Ring-2 escalated action tickets.
func ListGateTickets(cfg AirlockConfig) ([]GateTicket, error) {
	dir := filepath.Join(cfg.AirlockRoot, airlockGatesDirName)
	entries, err := os.ReadDir(dir)
	if err != nil {
		if errors.Is(err, os.ErrNotExist) {
			return nil, nil
		}
		return nil, err
	}
	var out []GateTicket
	for _, e := range entries {
		if e.IsDir() || !strings.HasSuffix(e.Name(), ".json") {
			continue
		}
		raw, rerr := os.ReadFile(filepath.Join(dir, e.Name()))
		if rerr != nil {
			continue
		}
		var g GateTicket
		if json.Unmarshal(raw, &g) == nil {
			out = append(out, g)
		}
	}
	sort.Slice(out, func(i, j int) bool { return out[i].CreatedUTC < out[j].CreatedUTC })
	return out, nil
}

// DecideGateTicket executes a PC-ONLY approve or reject on an escalated ticket.
func DecideGateTicket(cfg AirlockConfig, callerOrigin, gateID, decision, reason string) (*AirlockReceipt, error) {
	nowUTC := time.Now().UTC().Format(time.RFC3339)
	if callerOrigin != OriginLocalPC {
		msg := "PC_FINAL_ONLY: remote phone origin cannot approve or reject gate tickets"
		recordAirlockAudit(cfg, callerOrigin, "decide_gate_denied", AirlockTierBlocked, "-1:ROLLBACK", msg)
		return &AirlockReceipt{
			ID:           makeAirlockID("blk"),
			TimestampUTC: nowUTC,
			Tier:         AirlockTierBlocked,
			T4State:      "-1:ROLLBACK",
			Status:       "BLOCKED_PC_ONLY",
			Reason:       msg,
			GateID:       gateID,
		}, errors.New(msg)
	}
	id := strings.TrimSpace(gateID)
	if id == "" || strings.Contains(id, "/") || strings.Contains(id, "..") {
		return nil, fmt.Errorf("invalid gate_id %q", gateID)
	}
	p := filepath.Join(cfg.AirlockRoot, airlockGatesDirName, id+".json")
	raw, err := os.ReadFile(p)
	if err != nil {
		return nil, fmt.Errorf("gate ticket %q not found: %w", id, err)
	}
	var g GateTicket
	if err := json.Unmarshal(raw, &g); err != nil {
		return nil, err
	}
	if g.Status != GateStatusPending {
		return nil, fmt.Errorf("gate ticket %s is already finalized (%s)", g.GateID, g.Status)
	}

	dec := strings.ToLower(strings.TrimSpace(decision))
	switch dec {
	case "approve":
		outText, exitCode, runErr := executeSafeVerb(g.ActionVerb, g.CmdArgs, g.NeedsMaint, cfg)
		bounded := truncateRunes(outText, airlockMaxOutputRunes)
		g.Status = GateStatusApproved
		g.UpdatedUTC = nowUTC
		g.ExitCode = exitCode
		g.Output = bounded
		g.DecisionNote = strings.TrimSpace(reason)
		if g.DecisionNote == "" {
			g.DecisionNote = "Approved and executed on PC Control Center."
		}
		if err := saveGateTicket(cfg, g); err != nil {
			return nil, err
		}
		_, _ = RefreshPhoneReviewIndex(cfg)
		t4 := "+1:PROCEED"
		if runErr != nil || exitCode != 0 {
			t4 = "-1:ROLLBACK"
		}
		outMsg, _ := appendOutboxInternal(cfg, OutboxMessage{
			ID:           makeAirlockID("out"),
			TimestampUTC: nowUTC,
			Kind:         "build_receipt",
			T4State:      t4,
			Priority:     "normal",
			Title:        fmt.Sprintf("Gate Approved & Executed on PC: %s (exit=%d)", g.Title, exitCode),
			Body:         bounded,
			RefID:        g.GateID,
		})
		recordAirlockAudit(cfg, OriginLocalPC, "approve_gate", AirlockTierGatedAction, t4, fmt.Sprintf("gate=%s maint=%t exit=%d", g.GateID, g.NeedsMaint, exitCode))
		return &AirlockReceipt{
			ID:           makeAirlockID("apr"),
			TimestampUTC: nowUTC,
			Tier:         AirlockTierGatedAction,
			T4State:      t4,
			Status:       GateStatusApproved,
			Reason:       g.DecisionNote,
			GateID:       g.GateID,
			OutboxID:     outMsg.ID,
			ExitCode:     exitCode,
			Output:       bounded,
		}, nil

	case "reject":
		g.Status = GateStatusRejected
		g.UpdatedUTC = nowUTC
		g.DecisionNote = strings.TrimSpace(reason)
		if g.DecisionNote == "" {
			g.DecisionNote = "Rejected on PC Control Center."
		}
		if err := saveGateTicket(cfg, g); err != nil {
			return nil, err
		}
		_, _ = RefreshPhoneReviewIndex(cfg)
		outMsg, _ := appendOutboxInternal(cfg, OutboxMessage{
			ID:           makeAirlockID("out"),
			TimestampUTC: nowUTC,
			Kind:         "gate_prompt",
			T4State:      "-1:ROLLBACK",
			Priority:     "normal",
			Title:        fmt.Sprintf("Gate Ticket Rejected on PC: %s", g.Title),
			Body:         fmt.Sprintf("Gate `%s` rejected on PC. Reason: %s", g.GateID, g.DecisionNote),
			RefID:        g.GateID,
		})
		recordAirlockAudit(cfg, OriginLocalPC, "reject_gate", AirlockTierGatedAction, "-1:ROLLBACK", fmt.Sprintf("gate=%s reason=%s", g.GateID, g.DecisionNote))
		return &AirlockReceipt{
			ID:           makeAirlockID("rej"),
			TimestampUTC: nowUTC,
			Tier:         AirlockTierGatedAction,
			T4State:      "-1:ROLLBACK",
			Status:       GateStatusRejected,
			Reason:       g.DecisionNote,
			GateID:       g.GateID,
			OutboxID:     outMsg.ID,
		}, nil

	default:
		return nil, fmt.Errorf("invalid gate decision %q (use approve|reject)", decision)
	}
}

func executeSafeVerb(verb string, cmdArgs []string, maint bool, cfg AirlockConfig) (string, int, error) {
	if cfg.SafeVerbRunner != nil {
		return cfg.SafeVerbRunner(verb, cmdArgs, maint, cfg)
	}
	var argv []string
	if len(cmdArgs) > 0 {
		argv = cmdArgs
	} else {
		switch verb {
		case "status", "bios-audit", "ctest", "watchman", "playtest",
			"links-check", "bridge-status", "bridge-pull", "bridge-outbox",
			"tui-status", "sandbox-status", "airlock-status", "airlock-staged",
			"makefile-audit", "cmake-audit", "track-fast",
			"bridge-sync", "bios-sync", "build", "gate":
			argv = []string{"make", "--no-print-directory", verb}
		default:
			return "", ExitUsageError, fmt.Errorf("no command mapping for verb %q", verb)
		}
	}

	var outBuf, errBuf bytes.Buffer
	sbRoot := cfg.SandboxRoot
	if sbRoot == "" && cfg.AgentsDir != "" {
		sbRoot, _ = ResolveSandboxRoot(cfg.AgentsDir, "")
	}
	if sbRoot == "" {
		sbRoot = filepath.Join(cfg.RepoRoot, "omnicode", "target", "level2_sandbox")
	}
	code, err := RunSandbox(cfg.AgentsDir, SandboxOptions{
		Root:       sbRoot,
		Cwd:        cfg.RepoRoot,
		HostRootFS: cfg.HostRootFS,
		TimeoutSec: DefaultSandboxTimeoutSec,
		Maint:      maint,
		Exec:       true,
		CmdArgs:    argv,
	}, &outBuf, &errBuf)
	combined := strings.TrimSpace(outBuf.String())
	if errStr := strings.TrimSpace(errBuf.String()); errStr != "" {
		if combined != "" {
			combined += "\n" + errStr
		} else {
			combined = errStr
		}
	}
	return combined, code, err
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.9: Server-Side .env Reader, Live Tokens & Multi-Rung Ping
// -----------------------------------------------------------------------------

func lookupDotEnvKey(repoRoot, key string) (string, bool) {
	if v := strings.TrimSpace(os.Getenv(key)); v != "" {
		return v, true
	}
	candidates := []string{
		filepath.Join(repoRoot, ".env"),
		filepath.Join(repoRoot, "omnicode", ".env"),
	}
	for _, p := range candidates {
		raw, err := os.ReadFile(p)
		if err != nil {
			continue
		}
		sc := bufio.NewScanner(bytes.NewReader(raw))
		for sc.Scan() {
			line := strings.TrimSpace(sc.Text())
			if line == "" || strings.HasPrefix(line, "#") {
				continue
			}
			line = strings.TrimPrefix(line, "export ")
			idx := strings.IndexByte(line, '=')
			if idx <= 0 {
				continue
			}
			k := strings.TrimSpace(line[:idx])
			if k != key {
				continue
			}
			val := strings.TrimSpace(line[idx+1:])
			val = strings.Trim(val, `"'`)
			if val != "" {
				return val, true
			}
		}
	}
	return "", false
}

// MintGeminiLiveEphemeralToken mints a single-use v1beta/auth_tokens token for
// Gemini 4 Live while keeping GEMINI_API_KEY strictly server-side on the PC.
func MintGeminiLiveEphemeralToken(cfg AirlockConfig, dryRun bool) (*LiveTokenReceipt, error) {
	apiKey, ok := lookupDotEnvKey(cfg.RepoRoot, "GEMINI_API_KEY")
	endpoint := strings.TrimSpace(cfg.LiveTokenEndpoint)
	if endpoint == "" {
		endpoint = DefaultLiveTokenEndpoint
	}
	now := time.Now().UTC()
	exp := now.Add(30 * time.Minute).Format(time.RFC3339)
	newSessExp := now.Add(90 * time.Second).Format(time.RFC3339)

	rec := &LiveTokenReceipt{
		DryRun:               dryRun,
		KeyPresent:           ok,
		Endpoint:             endpoint,
		Model:                DefaultLiveModel,
		Uses:                 1,
		ExpireTime:           exp,
		NewSessionExpireTime: newSessExp,
		WSMethod:             "BidiGenerateContentConstrained",
	}
	if !ok {
		rec.T4State = "0:AWAIT"
		rec.Note = "GEMINI_API_KEY absent from env and repo .env; offline mode stays clean"
		return rec, nil
	}
	if dryRun {
		rec.T4State = "+1:CLEAR"
		rec.Note = "dry-run verified: server-side GEMINI_API_KEY resolved (redacted) for v1beta/auth_tokens"
		return rec, nil
	}

	reqBody := map[string]any{
		"uses":                 1,
		"expireTime":           exp,
		"newSessionExpireTime": newSessExp,
		"bidiGenerateContentSetup": map[string]any{
			"model": DefaultLiveModel,
		},
	}
	payload, err := json.Marshal(reqBody)
	if err != nil {
		return nil, err
	}
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()
	httpReq, err := http.NewRequestWithContext(ctx, http.MethodPost, endpoint, bytes.NewReader(payload))
	if err != nil {
		return nil, err
	}
	httpReq.Header.Set("Content-Type", "application/json")
	httpReq.Header.Set("x-goog-api-key", apiKey)

	client := cfg.HTTPClient
	if client == nil {
		client = &http.Client{Timeout: 20 * time.Second}
	}
	resp, err := client.Do(httpReq)
	if err != nil {
		rec.T4State = "0:AWAIT"
		rec.Note = fmt.Sprintf("upstream auth_tokens unreachable (offline/island?): %v", err)
		return rec, err
	}
	defer func() { _ = resp.Body.Close() }()
	respRaw, _ := io.ReadAll(io.LimitReader(resp.Body, 64*1024))
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		rec.T4State = "-1:ROLLBACK"
		rec.Note = fmt.Sprintf("upstream v1beta/auth_tokens returned HTTP %d", resp.StatusCode)
		return rec, fmt.Errorf("auth_tokens HTTP %d: %s", resp.StatusCode, truncateRunes(string(respRaw), 240))
	}
	var parsed struct {
		Name string `json:"name"`
	}
	if err := json.Unmarshal(respRaw, &parsed); err != nil || strings.TrimSpace(parsed.Name) == "" {
		return rec, fmt.Errorf("invalid auth_tokens response payload")
	}
	rec.TokenName = parsed.Name
	rec.T4State = "+1:PROCEED"
	rec.Note = "single-use ephemeral token minted server-side; GEMINI_API_KEY never left PC"
	recordAirlockAudit(cfg, OriginLocalPC, "mint_live_token", AirlockTierGatedAction, "+1:PROCEED", "single-use v1beta/auth_tokens minted")
	return rec, nil
}

// RunPhonePing probes FaithNet ap0 peer reachability, queues a Light-IDE ping
// card into outbox.jsonl + PC_TO_PHONE_OUTBOX_LIVE.md, and reports readiness.
func RunPhonePing(cfg AirlockConfig, title, body string) (*PhonePingReport, error) {
	if _, err := InitAirlock(cfg); err != nil {
		return nil, err
	}
	nowUTC := time.Now().UTC().Format(time.RFC3339)
	rep := &PhonePingReport{
		TimestampUTC:       nowUTC,
		FaithNetRTTNote:    "no active ap0 peer detected (off-FaithNet -> Rung 2/3 Tunnel & Drive relay ready)",
		OutboxMarkdownPath: filepath.Join(cfg.AirlockRoot, airlockOutboxLiveMD),
		T4State:            "0:AWAIT",
	}

	// Probe Rung 1 FaithNet-HomeRoom ap0 neighbor table passively.
	if ipBin, err := exec.LookPath("ip"); err == nil {
		if rawNeigh, nerr := runBoundedCombinedOutput(3*time.Second, ipBin, "neigh", "show", "dev", "ap0"); nerr == nil {
			for _, line := range strings.Split(string(rawNeigh), "\n") {
				fields := strings.Fields(line)
				if len(fields) >= 4 && strings.Contains(fields[0], ".") {
					rep.FaithNetPeerIP = fields[0]
					for i := 0; i < len(fields)-1; i++ {
						if fields[i] == "lladdr" {
							rep.FaithNetPeerMAC = fields[i+1]
						}
					}
					break
				}
			}
		}
	}
	if rep.FaithNetPeerIP != "" {
		if pingBin, err := exec.LookPath("ping"); err == nil {
			ctx, cancel := context.WithTimeout(context.Background(), 4*time.Second)
			defer cancel()
			out, perr := exec.CommandContext(ctx, pingBin, "-c", "2", "-W", "1", rep.FaithNetPeerIP).CombinedOutput()
			if perr == nil {
				rep.FaithNetReachable = true
				rep.T4State = "+1:CLEAR"
				rttLine := "reachable on FaithNet-HomeRoom ap0"
				for _, l := range strings.Split(string(out), "\n") {
					if strings.Contains(l, "rtt ") || strings.Contains(l, "round-trip") {
						rttLine = strings.TrimSpace(l)
						break
					}
				}
				rep.FaithNetRTTNote = rttLine
			} else {
				rep.FaithNetRTTNote = fmt.Sprintf("peer %s known on ap0 but idle/sleeping (falling back to Drive/Tunnel)", rep.FaithNetPeerIP)
			}
		}
	}

	if strings.TrimSpace(title) == "" {
		title = "[CPI-SI Light-IDE Ping] Full PC IDE <-> Pocket Light IDE Live Check"
	}
	if strings.TrimSpace(body) == "" {
		body = fmt.Sprintf("PC Full IDE pinged your Light IDE at %s. FaithNet Rung 1: %s. Unified `_PHONE_REVIEW/` overlay, non-regression safe-install/escalation gates, and power-on Drive pickup are live. Reply via `Mobile_Inbox/` or `http://faithnet.lan:8777/`.", nowUTC, rep.FaithNetRTTNote)
	}
	msg, err := SendPCMessageToPhone(cfg, OriginLocalPC, OutboxMessage{
		Kind:     "status_update",
		T4State:  rep.T4State,
		Priority: "high",
		Title:    title,
		Body:     body,
	})
	if err != nil {
		return nil, err
	}
	rep.OutboxID = msg.ID
	if lt, lerr := MintGeminiLiveEphemeralToken(cfg, true); lerr == nil && lt != nil {
		rep.GeminiKeyReady = lt.KeyPresent
	}
	return rep, nil
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.10: Status Synthesis & CLI Entrypoint
// -----------------------------------------------------------------------------

// GetAirlockStatus aggregates counts, overlay path, headroom & readiness.
func GetAirlockStatus(cfg AirlockConfig) (*AirlockStatus, error) {
	inbox, _ := ListInboxEntries(cfg, 1000)
	outbox, _ := ListOutboxMessages(cfg, false, 1000)
	gates, _ := ListGateTickets(cfg)
	staged, _ := ListStagedChanges(cfg)

	unacked := 0
	for _, m := range outbox {
		if !m.Acked {
			unacked++
		}
	}
	pendingGates := 0
	for _, g := range gates {
		if g.Status == GateStatusPending {
			pendingGates++
		}
	}
	pendingStaged := 0
	for _, s := range staged {
		if s.Status == StageStatusPending {
			pendingStaged++
		}
	}
	_, masked, _ := EnsureAirlockToken(cfg.AirlockRoot, false)
	memAvail, _, headroomNote := CheckSandboxHeadroom(cfg.HostRootFS, DefaultSandboxMinRAMMiB)
	_, gemKey := lookupDotEnvKey(cfg.RepoRoot, "GEMINI_API_KEY")
	_, cfTok := lookupDotEnvKey(cfg.RepoRoot, "CLOUDFLARE_TUNNEL_TOKEN")

	posture := "CLEAR:AWAIT"
	if pendingGates > 0 || pendingStaged > 0 {
		posture = "PROCEED:CATCH"
	}

	return &AirlockStatus{
		SchemaVersion:      "1.1.0",
		T4Posture:          posture,
		RepoRoot:           cfg.RepoRoot,
		AirlockRoot:        cfg.AirlockRoot,
		ReviewDir:          resolveReviewDir(cfg),
		PairingTokenMask:   masked,
		InboxCount:         len(inbox),
		OutboxCount:        len(outbox),
		UnackedOutboxCount: unacked,
		PendingGatesCount:  pendingGates,
		PendingStagedCount: pendingStaged,
		MemAvailMiB:        memAvail,
		HeadroomNote:       headroomNote,
		GeminiKeyPresent:   gemKey,
		TunnelTokenPresent: cfTok,
		SafeAllowlistVerbs: sortedSafePhoneVerbs(),
		OutboxMarkdownPath: filepath.Join(cfg.AirlockRoot, airlockOutboxLiveMD),
	}, nil
}

// RunAirlock executes `cpi-si airlock` CLI actions cleanly.
func RunAirlock(opts AirlockCLIOptions, stdout, stderr io.Writer) (int, error) {
	cfg, err := ResolveAirlockConfig(opts.AgentsDir, opts.RepoRoot, opts.AirlockRoot)
	if err != nil {
		return ExitRuntimeFail, err
	}
	if strings.TrimSpace(opts.ReviewDir) != "" {
		absRev, err := filepath.Abs(opts.ReviewDir)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if err := ValidateReviewRoot(absRev); err != nil {
			return ExitRuntimeFail, err
		}
		cfg.ReviewDir = filepath.Clean(absRev)
	}
	cfg.SandboxRoot = opts.SandboxRoot
	cfg.HostRootFS = opts.HostRootFS

	if opts.Serve {
		bind := strings.TrimSpace(opts.BindAddr)
		if bind == "" {
			if opts.LAN {
				bind = LANAirlockBind
			} else {
				bind = DefaultAirlockBind
			}
		}
		if _, err := InitAirlock(cfg); err != nil {
			return ExitRuntimeFail, err
		}
		return ExitOK, ServeAirlockHTTP(cfg, bind, stdout)
	}

	if opts.Init {
		st, err := InitAirlock(cfg)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, st), nil
		}
		_, _ = fmt.Fprintf(stdout, "CPI_SI_AIRLOCK_INIT_OK root=%s review=%s token=%s posture=%s\n",
			st.AirlockRoot, st.ReviewDir, st.PairingTokenMask, st.T4Posture)
		return ExitOK, nil
	}

	if opts.Token || opts.RevealToken || opts.RotateToken {
		raw, masked, err := EnsureAirlockToken(cfg.AirlockRoot, opts.RotateToken)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.RevealToken {
			_, _ = fmt.Fprintf(stdout, "PAIRING_TOKEN: %s\n", raw)
			_, _ = fmt.Fprintf(stdout, "LAN_HUD_URL:   http://faithnet.lan:8777/\n")
			_, _ = fmt.Fprintf(stdout, "LAN_MCP_URL:   http://faithnet.lan:8777/mcp\n")
		} else {
			_, _ = fmt.Fprintf(stdout, "PAIRING_TOKEN_MASK: %s (pass --reveal locally to display for phone pairing)\n", masked)
		}
		return ExitOK, nil
	}

	if opts.PingPhone {
		rep, err := RunPhonePing(cfg, opts.Title, opts.Body)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, rep), nil
		}
		_, _ = fmt.Fprintln(stdout, "=== CPI-SI Multi-Rung PC -> Phone Ping ===")
		_, _ = fmt.Fprintf(stdout, "  T4 Verdict        : %s\n", rep.T4State)
		_, _ = fmt.Fprintf(stdout, "  Rung 1 FaithNet   : peer=%s (%s) reachable=%t | %s\n",
			emptyOrDash(rep.FaithNetPeerIP), emptyOrDash(rep.FaithNetPeerMAC), rep.FaithNetReachable, rep.FaithNetRTTNote)
		_, _ = fmt.Fprintf(stdout, "  Rung 2 Outbox Card: %s -> %s\n", rep.OutboxID, rep.OutboxMarkdownPath)
		_, _ = fmt.Fprintf(stdout, "  Gemini API Key    : ready=%t (server-side .env redacted)\n", rep.GeminiKeyReady)
		return ExitOK, nil
	}

	if strings.TrimSpace(opts.IngestMD) != "" {
		recs, err := IngestMarkdownFilesIntoAirlock(cfg, opts.IngestMD, opts.DeviceID)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, recs), nil
		}
		_, _ = fmt.Fprintf(stdout, "INGEST_MD source=%s extracted=%d review_dir=%s\n", opts.IngestMD, len(recs), resolveReviewDir(cfg))
		for _, r := range recs {
			_, _ = fmt.Fprintf(stdout, "  [STAGED] %s -> %s (precheck=%t)\n", r.StageID, r.ReviewCopyPath, r.Verified)
		}
		return ExitOK, nil
	}

	if opts.Send {
		msg, err := SendPCMessageToPhone(cfg, OriginLocalPC, OutboxMessage{
			Kind:     opts.Kind,
			T4State:  opts.T4State,
			Priority: opts.Priority,
			Title:    opts.Title,
			Body:     opts.Body,
		})
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, msg), nil
		}
		_, _ = fmt.Fprintf(stdout, "PC_TO_PHONE_QUEUED id=%s t4=%s title=%q\n", msg.ID, msg.T4State, msg.Title)
		return ExitOK, nil
	}

	if opts.SubmitPhone {
		proposed := opts.Content
		if proposed == "" && strings.TrimSpace(opts.ContentFile) != "" {
			b, rerr := os.ReadFile(opts.ContentFile)
			if rerr != nil {
				return ExitRuntimeFail, rerr
			}
			proposed = string(b)
		}
		rec, err := SubmitPhoneRequest(cfg, PhoneIngressRequest{
			Kind:            opts.Kind,
			Title:           opts.Title,
			Body:            opts.Body,
			ActionVerb:      opts.ActionVerb,
			CmdArgs:         opts.CmdArgs,
			TargetPath:      opts.TargetPath,
			ProposedContent: proposed,
			Rationale:       opts.Rationale,
			OutboxID:        opts.OutboxID,
			DeviceID:        opts.DeviceID,
		})
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, rec), nil
		}
		_, _ = fmt.Fprintf(stdout, "PHONE_TO_PC tier=%s t4=%s status=%s id=%s overlay=%s reason=%s\n",
			rec.Tier, rec.T4State, rec.Status, rec.ID, emptyOrDash(rec.ReviewCopyPath), rec.Reason)
		return ExitOK, nil
	}

	if opts.Inbox {
		items, err := ListInboxEntries(cfg, opts.Limit)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, items), nil
		}
		_, _ = fmt.Fprintf(stdout, "=== Phone -> PC Inbox (%d) ===\n", len(items))
		for _, it := range items {
			_, _ = fmt.Fprintf(stdout, "  [%s] %s | %s | %s | %s (%s)\n", it.T4State, it.ID, it.Tier, it.Status, it.Title, it.DeviceID)
		}
		return ExitOK, nil
	}

	if opts.Outbox {
		items, err := ListOutboxMessages(cfg, opts.UnackedOnly, opts.Limit)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, items), nil
		}
		_, _ = fmt.Fprintf(stdout, "=== PC -> Phone Outbox (%d) ===\n", len(items))
		for _, m := range items {
			ack := "UNACKED"
			if m.Acked {
				ack = "ACKED"
			}
			_, _ = fmt.Fprintf(stdout, "  [%s] %s | %s | %s | %s\n", m.T4State, m.ID, ack, m.Kind, m.Title)
		}
		return ExitOK, nil
	}

	if opts.Gates {
		items, err := ListGateTickets(cfg)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, items), nil
		}
		_, _ = fmt.Fprintf(stdout, "=== Ring-2 Escalation Gate Tickets (%d) ===\n", len(items))
		for _, g := range items {
			_, _ = fmt.Fprintf(stdout, "  %s | %s | maint=%t | verb=%s | %s\n",
				g.GateID, g.Status, g.NeedsMaint, emptyOrDash(g.ActionVerb), g.Title)
		}
		return ExitOK, nil
	}

	if strings.TrimSpace(opts.ApproveGate) != "" {
		rec, err := DecideGateTicket(cfg, OriginLocalPC, opts.ApproveGate, "approve", opts.Reason)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, rec), nil
		}
		_, _ = fmt.Fprintf(stdout, "GATE_APPROVED id=%s t4=%s exit=%d outbox=%s\n", rec.GateID, rec.T4State, rec.ExitCode, rec.OutboxID)
		return ExitOK, nil
	}

	if strings.TrimSpace(opts.RejectGate) != "" {
		rec, err := DecideGateTicket(cfg, OriginLocalPC, opts.RejectGate, "reject", opts.Reason)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, rec), nil
		}
		_, _ = fmt.Fprintf(stdout, "GATE_REJECTED id=%s outbox=%s\n", rec.GateID, rec.OutboxID)
		return ExitOK, nil
	}

	if opts.Staged {
		items, err := ListStagedChanges(cfg)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, items), nil
		}
		_, _ = fmt.Fprintf(stdout, "=== Tier-3 _PHONE_REVIEW/ Staged Copies (%d) ===\n", len(items))
		for _, s := range items {
			_, _ = fmt.Fprintf(stdout, "  %s | %s | verified=%t | target=%s | overlay=%s\n",
				s.StageID, s.Status, s.Verified, s.TargetRelPath, emptyOrDash(s.ReviewCopyPath))
		}
		return ExitOK, nil
	}

	if strings.TrimSpace(opts.VerifyStaged) != "" {
		vRec, err := VerifyStagedChange(cfg, opts.VerifyStaged)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, vRec), nil
		}
		_, _ = fmt.Fprintf(stdout, "VERIFY_STAGED id=%s passed=%t t4=%s checker=%s detail=%s\n",
			vRec.StageID, vRec.Passed, vRec.T4State, vRec.Checker, vRec.Detail)
		if !vRec.Passed {
			return ExitRuntimeFail, nil
		}
		return ExitOK, nil
	}

	if strings.TrimSpace(opts.ShowStaged) != "" {
		det, err := InspectStagedChange(cfg, opts.ShowStaged)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, det), nil
		}
		_, _ = fmt.Fprintf(stdout, "Stage ID      : %s (%s)\n", det.Manifest.StageID, det.Manifest.Status)
		_, _ = fmt.Fprintf(stdout, "Overlay Copy  : %s\n", emptyOrDash(det.Manifest.ReviewCopyPath))
		_, _ = fmt.Fprintf(stdout, "Live Target   : %s (disk_exists=%t base_drifted=%t)\n", det.Manifest.TargetRelPath, det.DiskExists, det.BaseDrifted)
		_, _ = fmt.Fprintf(stdout, "PC Pre-Check  : passed=%t %s\n", det.Manifest.Verified, det.Manifest.VerifyNote)
		_, _ = fmt.Fprintf(stdout, "Base SHA256   : %s\n", emptyOrDash(det.Manifest.BaseSHA256))
		_, _ = fmt.Fprintf(stdout, "Current Hash  : %s\n", emptyOrDash(det.CurrentDiskHash))
		_, _ = fmt.Fprintf(stdout, "Proposed Hash : %s (%d B, %d lines)\n", det.Manifest.ProposedSHA256, det.Manifest.ProposedBytes, det.Manifest.ProposedLines)
		_, _ = fmt.Fprintf(stdout, "Rationale     : %s\n", det.Manifest.Rationale)
		if strings.TrimSpace(det.DiffPreview) != "" {
			_, _ = fmt.Fprintln(stdout, "--- Diff Summary ---")
			_, _ = fmt.Fprintln(stdout, det.DiffPreview)
		}
		_, _ = fmt.Fprintln(stdout, "--- Proposed Content ---")
		_, _ = fmt.Fprintln(stdout, det.ProposedContent)
		return ExitOK, nil
	}

	if strings.TrimSpace(opts.ApplyStaged) != "" {
		rec, err := DecideStagedChange(cfg, OriginLocalPC, opts.ApplyStaged, "apply", opts.Reason, opts.Force)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, rec), nil
		}
		_, _ = fmt.Fprintf(stdout, "STAGED_APPLIED id=%s target=%s sha256=%s outbox=%s\n", rec.StageID, rec.TargetPath, shortHash(rec.ProposedSHA256), rec.OutboxID)
		return ExitOK, nil
	}

	if strings.TrimSpace(opts.RejectStage) != "" {
		rec, err := DecideStagedChange(cfg, OriginLocalPC, opts.RejectStage, "reject", opts.Reason, false)
		if err != nil {
			return ExitRuntimeFail, err
		}
		if opts.JSONOut {
			return writePrettyJSON(stdout, rec), nil
		}
		_, _ = fmt.Fprintf(stdout, "STAGED_REJECTED id=%s target=%s outbox=%s\n", rec.StageID, rec.TargetPath, rec.OutboxID)
		return ExitOK, nil
	}

	if opts.LiveToken {
		rec, err := MintGeminiLiveEphemeralToken(cfg, opts.DryRun)
		if opts.JSONOut {
			_ = writePrettyJSON(stdout, rec)
		} else {
			_, _ = fmt.Fprintf(stdout, "LIVE_TOKEN dry_run=%t key_present=%t t4=%s model=%s ws=%s note=%s\n",
				rec.DryRun, rec.KeyPresent, rec.T4State, rec.Model, rec.WSMethod, rec.Note)
			if rec.TokenName != "" {
				_, _ = fmt.Fprintf(stdout, "TOKEN_NAME: %s\n", rec.TokenName)
			}
		}
		if err != nil {
			return ExitRuntimeFail, err
		}
		return ExitOK, nil
	}

	st, err := GetAirlockStatus(cfg)
	if err != nil {
		return ExitRuntimeFail, err
	}
	if opts.JSONOut {
		return writePrettyJSON(stdout, st), nil
	}
	_, _ = fmt.Fprintln(stdout, "=== CPI-SI Light-IDE <-> Full-IDE T4 Airlock Status ===")
	_, _ = fmt.Fprintf(stdout, "  Posture / T4      : %s\n", st.T4Posture)
	_, _ = fmt.Fprintf(stdout, "  Repo Root         : %s\n", st.RepoRoot)
	_, _ = fmt.Fprintf(stdout, "  Light-IDE Overlay : %s\n", st.ReviewDir)
	_, _ = fmt.Fprintf(stdout, "  Airlock Root      : %s\n", st.AirlockRoot)
	_, _ = fmt.Fprintf(stdout, "  Pairing Token     : %s\n", st.PairingTokenMask)
	_, _ = fmt.Fprintf(stdout, "  Phone -> PC Inbox : %d entries\n", st.InboxCount)
	_, _ = fmt.Fprintf(stdout, "  PC -> Phone Outbox: %d total (%d unacked)\n", st.OutboxCount, st.UnackedOutboxCount)
	_, _ = fmt.Fprintf(stdout, "  Ring-2 Escalations: %d pending (0:CATCH)\n", st.PendingGatesCount)
	_, _ = fmt.Fprintf(stdout, "  _PHONE_REVIEW/    : %d pending copies (0:AWAIT)\n", st.PendingStagedCount)
	_, _ = fmt.Fprintf(stdout, "  Host Headroom     : %s\n", st.HeadroomNote)
	_, _ = fmt.Fprintf(stdout, "  Secrets Wired     : GEMINI_API_KEY=%t | CLOUDFLARE_TUNNEL_TOKEN=%t\n", st.GeminiKeyPresent, st.TunnelTokenPresent)
	_, _ = fmt.Fprintf(stdout, "  Ring-1 Safe Verbs : %s\n", strings.Join(st.SafeAllowlistVerbs, ", "))
	_, _ = fmt.Fprintf(stdout, "  3-Rung Transports : [1] FaithNet faithnet.lan:8777 | [2] cloudflared tunnel | [3] Drive Hold Pickup\n")
	_, _ = fmt.Fprintf(stdout, "  Outbox Live Sheet : %s\n", st.OutboxMarkdownPath)
	_ = stderr
	return ExitOK, nil
}

func writePrettyJSON(w io.Writer, v any) int {
	raw, err := json.MarshalIndent(v, "", "  ")
	if err != nil {
		return ExitRuntimeFail
	}
	_, _ = fmt.Fprintln(w, string(raw))
	return ExitOK
}

func truncateRunes(s string, max int) string {
	r := []rune(s)
	if len(r) <= max {
		return s
	}
	return string(r[:max]) + "\n...[truncated]"
}

func shortHash(h string) string {
	if len(h) <= 12 {
		return emptyOrDash(h)
	}
	return h[:12]
}

func emptyOrDash(s string) string {
	if strings.TrimSpace(s) == "" {
		return "-"
	}
	return s
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Hermetic 4-Section Pre-Flight Self-Audit for substrate/airlock )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 3: Bidirectional Light-IDE <-> Full-IDE T4 Airlock
// Module:        cog.agent.tools.cpi_si_cli.airlock
// Mission:       Prove _PHONE_REVIEW/ overlay, non-regression verify & 3-rings.
// =============================================================================

// PreflightAirlock executes a 4-section hermetic self-audit in a temp directory.
//
// @triggers tests/unit/substrate/airlock_test.go
func PreflightAirlock() CheckResult {
	const check = "airlock_preflight_4section"
	tmp, err := os.MkdirTemp("", "cpisi-airlock-preflight-*")
	if err != nil {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, err.Error())
	}
	defer func() { _ = os.RemoveAll(tmp) }()

	agentsDir := filepath.Join(tmp, "omnicode", ".agents")
	_ = os.MkdirAll(filepath.Join(agentsDir, "scratchpads", "active"), 0o755)
	cfg, err := ResolveAirlockConfig(agentsDir, tmp, filepath.Join(tmp, "target", "companion_airlock"))
	if err != nil {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, fmt.Sprintf("resolve failed: %v", err))
	}
	cfg.SafeVerbRunner = func(verb string, cmdArgs []string, maint bool, _ AirlockConfig) (string, int, error) {
		return fmt.Sprintf("stub-ok:%s:%v:%t", verb, cmdArgs, maint), 0, nil
	}

	// Micro Check 1 (Always Pass): Light-IDE note lands in _PHONE_REVIEW/docs_and_plans/.
	rec1, err := SubmitPhoneRequest(cfg, PhoneIngressRequest{
		Kind:     "note",
		Title:    "Preflight Note",
		Body:     "Quick Light-IDE plan.",
		DeviceID: "pixel-test",
	})
	if err != nil || rec1.Tier != AirlockTierPassThrough || !FileExists(rec1.ReviewCopyPath) {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, fmt.Sprintf("Sec 1 Light-IDE note failed: %v %+v", err, rec1))
	}

	// Micro Check 2 (Never Fail): Secret path, Zero-Brick & remote PC-final blocked.
	recBlk, err := SubmitPhoneRequest(cfg, PhoneIngressRequest{
		Kind:            "stage",
		TargetPath:      ".env",
		ProposedContent: "GEMINI_API_KEY=bad",
	})
	if err != nil || recBlk.Tier != AirlockTierBlocked {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, "Sec 2 .env target not blocked")
	}
	if _, err := DecideStagedChange(cfg, OriginRemotePhone, "stg_fake", "apply", "", false); err == nil {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, "Sec 2 remote apply not blocked")
	}

	// Micro Check 3 (Invariants & Limits): Broken staged JSON refused by verifier;
	// valid staged repo copy writes to _PHONE_REVIEW/<path> while live stays intact.
	badJSON, _ := SubmitPhoneRequest(cfg, PhoneIngressRequest{
		Kind:            "stage",
		TargetPath:      "cfg/broken.json",
		ProposedContent: "{not-json",
	})
	if badJSON == nil || badJSON.Verified {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, "Sec 3 broken JSON must fail precheck")
	}
	if _, err := DecideStagedChange(cfg, OriginLocalPC, badJSON.StageID, "apply", "", false); err == nil {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, "Sec 3 apply must refuse unverified broken JSON")
	}

	tracked := filepath.Join(tmp, "sample.txt")
	_ = os.WriteFile(tracked, []byte("v1\n"), 0o644)
	recStg, err := SubmitPhoneRequest(cfg, PhoneIngressRequest{
		Kind:            "stage",
		Title:           "Edit sample",
		TargetPath:      "sample.txt",
		ProposedContent: "v2\n",
	})
	if err != nil || !FileExists(recStg.ReviewCopyPath) {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, fmt.Sprintf("Sec 3 overlay copy missing: %v %+v", err, recStg))
	}
	if rawDisk, _ := os.ReadFile(tracked); string(rawDisk) != "v1\n" {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, "Sec 3 live file mutated directly")
	}

	// Micro Check 4 (Emergence): Ring-1 safe install auto-runs; Ring-2 sudo
	// escalates cleanly (not banned!) and executes on PC approval.
	recInst, err := SubmitPhoneRequest(cfg, PhoneIngressRequest{
		Kind:    "action",
		CmdArgs: []string{"go", "install", "example.com/tool@latest"},
	})
	if err != nil || recInst.ActionRing != ActionRingAutoSafeOrInstall || recInst.T4State != "+1:PROCEED" {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, fmt.Sprintf("Sec 4 safe go install failed: %v %+v", err, recInst))
	}
	recEsc, err := SubmitPhoneRequest(cfg, PhoneIngressRequest{
		Kind:    "action",
		CmdArgs: []string{"sudo", "systemctl", "restart", "faithnet-home"},
	})
	if err != nil || recEsc.ActionRing != ActionRingEscalationReview || recEsc.Status != GateStatusPending {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, fmt.Sprintf("Sec 4 sudo escalation failed: %v %+v", err, recEsc))
	}
	if _, err := DecideGateTicket(cfg, OriginLocalPC, recEsc.GateID, "approve", "ok"); err != nil {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, fmt.Sprintf("Sec 4 escalated approve failed: %v", err))
	}
	if _, err := DecideStagedChange(cfg, OriginLocalPC, recStg.StageID, "apply", "verified", false); err != nil {
		return CheckFail(SeverityCritical, ModuleIDAirlock, check, fmt.Sprintf("Sec 4 verified apply failed: %v", err))
	}

	return CheckPass(ModuleIDAirlock, check, "Light-IDE _PHONE_REVIEW/ overlay, 3-ring actions & verifier passed all 4 gates.")
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Handshake & Seal )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 3: Bidirectional Light-IDE <-> Full-IDE T4 Airlock
// Module:        cog.agent.tools.cpi_si_cli.airlock
// Mission:       Expose synchronous readiness predicate for substrate/airlock.
// =============================================================================

// IsAirlockReady reports whether substrate/airlock passes its 4-section audit.
func IsAirlockReady() bool {
	return PreflightAirlock().IsPass()
}

// End of substrate/airlock.go
