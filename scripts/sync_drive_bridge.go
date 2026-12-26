// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Hardened 59-Target Workspace-to-Google-Drive Atomic WAL Bridge Conductor )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          scripts/sync_drive_bridge.go
// @id            root.scripts.sync_drive_bridge
// @layer         Layer 2: Workspace-Owned Sovereign Drive Sync & WAL Ratchet
// @archetype     operational | zero_dep_go_tool | resilient_wal_sync
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-16
// @updated       2026-12-25
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Living Bridge (59 Workspace Drive Targets + Atomic WAL)
// @role          SHA-256 Gated, Per-Tool Quota Probed, Exponential-Backoff Sync
// @maturity      Rev 5 Operational Hardening (Post-Interrupted-Sync Fire-Drill)
// @chassis       go1.26-stdlib | zero-external-deps | atomic-rename-wal
// @scale         O(N_targets=59) local SHA-256 scan; O(N_drifted) Drive writes
// @seams         in: scripts/drive_bridge_targets.json | out: target/drive_bridge_wal.json
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).
//                2. Independent per-tool GCP quota-project probe: activates
//                   gen-lang-client-0301097218 on gdrive (--quota_project_id)
//                   and gdocs (--project) separately with calm auto-fallback.
//                3. Atomic WAL ratchet (mutate -> write .tmp -> os.Rename)
//                   commits each target SHA-256 strictly AFTER remote success.
//                4. Includes KNOWLEDGE_PACK_MANIFEST.json in SHA-256 gating so
//                   repeat no-op runs perform strictly 0 remote uploads.
//                5. Never touches external protected ~/.gemini/config/bridge/.
// =============================================================================

package main

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Stdlib Imports, Constants, Data Models & Injectable Command Runner Contract )
// =============================================================================

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"sort"
	"strings"
	"syscall"
	"time"
)

const (
	defaultManifestRel   = "scripts/drive_bridge_targets.json"
	defaultMaxRetries    = 4
	expectedTargets      = 59
	pendingCreateDriveID = "PENDING_CREATE"
	walSchemaVersion     = "1.2.0"

	kindGDoc      = "gdoc"
	kindGDriveRaw = "gdrive_raw"

	quotaModeDedicated = "dedicated"
	quotaModeFallback  = "default_fallback"
	quotaModeOffline   = "offline"

	syncModeDeltaBatch = "delta_batch"
	syncModeFullImport = "full_import"
	syncModeDocCreate  = "doc_create"
	syncModeRawUpdate  = "raw_update"
	syncModeRawCreate  = "raw_create"
	syncModeBackfilled = "backfilled"

	maxDeltaEditSpans  = 6
	maxDeltaBatchBytes = 32 * 1024
	maxSingleSpanBytes = 16 * 1024
	quotaCacheTTL      = 6 * time.Hour

	timeoutReadonly     = 45 * time.Second
	timeoutGDocsBatch   = 90 * time.Second
	timeoutMutateUpload = 180 * time.Second
	timeoutLocalHelper  = 60 * time.Second
)

var defaultBackoffSchedule = []time.Duration{
	15 * time.Second,
	35 * time.Second,
	65 * time.Second,
}

type bridgeManifest struct {
	Metadata     json.RawMessage   `json:"_metadata,omitempty"`
	GCPProjectID string            `json:"gcp_project_id"`
	WALRelPath   string            `json:"wal_rel_path"`
	Folders      map[string]string `json:"folders"`
	Targets      []bridgeTarget    `json:"targets"`
}

type bridgeTarget struct {
	ID             string `json:"id"`
	Group          string `json:"group"`
	Kind           string `json:"kind"`
	LocalPath      string `json:"local_path"`
	DriveID        string `json:"drive_id"`
	ParentFolderID string `json:"parent_folder_id"`
	Title          string `json:"title,omitempty"`
}

type walSection struct {
	Key    string `json:"key"`
	SHA256 string `json:"sha256"`
	Bytes  int64  `json:"bytes"`
}

type walEntry struct {
	SHA256         string       `json:"sha256"`
	Bytes          int64        `json:"bytes"`
	UpdatedUTC     string       `json:"updated_utc"`
	QuotaMode      string       `json:"quota_mode"`
	DriveID        string       `json:"drive_id"`
	Group          string       `json:"group"`
	Kind           string       `json:"kind"`
	PreambleSHA256 string       `json:"preamble_sha256,omitempty"`
	Sections       []walSection `json:"sections,omitempty"`
	LastSyncMode   string       `json:"last_sync_mode,omitempty"`
	LastSentBytes  int64        `json:"last_sent_bytes,omitempty"`
}

type parsedSection struct {
	Key      string
	SHA256   string
	Bytes    int64
	Markdown string
}

type parsedDoc struct {
	IsKnowledgePack bool
	Sectionable     bool
	Preamble        string
	PreambleSHA256  string
	Sections        []parsedSection
}

type gdocStructureEl struct {
	Index      int    `json:"index"`
	Type       string `json:"type"`
	Text       string `json:"text"`
	Level      int    `json:"level"`
	StartIndex int    `json:"start_index"`
	EndIndex   int    `json:"end_index"`
}

type sectionEditSpan struct {
	DeleteStart     int
	DeleteEnd       int
	InsertAt        int
	AtDocEnd        bool
	InsertMD        string
	ChangedSections int
}

type gdocBatchOp struct {
	Op    string `json:"op"`
	Start int    `json:"start,omitempty"`
	End   int    `json:"end,omitempty"`
	Text  string `json:"text,omitempty"`
}

type targetSyncOutcome struct {
	Retries         int
	QuotaMode       string
	SyncMode        string
	SentBytes       int64
	ChangedSections int
	TotalSections   int
	CreatedDriveID  string
}

type walQuotaCache struct {
	ProjectID         string `json:"project_id"`
	GDriveDedicated   bool   `json:"gdrive_dedicated"`
	GDriveMode        string `json:"gdrive_mode"`
	GDriveNote        string `json:"gdrive_note,omitempty"`
	GDocsDedicated    bool   `json:"gdocs_dedicated"`
	GDocsMode         string `json:"gdocs_mode"`
	GDocsNote         string `json:"gdocs_note,omitempty"`
	GDocsActivationUL string `json:"gdocs_activation_url,omitempty"`
	ProbedUTC         string `json:"probed_utc"`
}

type bridgeWAL struct {
	SchemaVersion string              `json:"schema_version"`
	GCPProjectID  string              `json:"gcp_project_id"`
	UpdatedUTC    string              `json:"updated_utc"`
	QuotaCache    *walQuotaCache      `json:"quota_cache,omitempty"`
	Targets       map[string]walEntry `json:"targets"`
}

type quotaProbeResult struct {
	ProjectID         string
	GDriveDedicated   bool
	GDriveMode        string
	GDriveNote        string
	GDocsDedicated    bool
	GDocsMode         string
	GDocsNote         string
	GDocsActivationUL string
}

type syncStats struct {
	Total        int
	Synced       int
	Published    int
	DeltaPatched int
	FullImported int
	RawUpdated   int
	Backfilled   int
	Unchanged    int
	Drifted      int
	Missing      int
	Retries      int
	Failed       int
	SentBytes    int64
	CorpusBytes  int64
}

type cmdRunner func(dir string, name string, args ...string) (string, error)
type sleepFunc func(d time.Duration)

type syncEngine struct {
	repoRoot       string
	manifestPath   string
	manifest       bridgeManifest
	walPath        string
	runner         cmdRunner
	sleepFn        sleepFunc
	backoffs       []time.Duration
	maxRetries     int
	targetFilter   string
	fullImportOnly bool
	refreshLinks   bool
	out            io.Writer
	errOut         io.Writer
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Manifest/WAL I/O, Independent Quota Probe, Retry Backoff & Ratchet Sync )
// =============================================================================

func selectCommandTimeout(overrideTimeout time.Duration, name string, args []string) time.Duration {
	if overrideTimeout > 0 {
		return overrideTimeout
	}
	base := filepath.Base(name)
	if base == "gdrive" || base == "gdocs" {
		for _, a := range args {
			if a == "readonly" {
				return timeoutReadonly
			}
		}
		if base == "gdocs" {
			for _, a := range args {
				if a == "batch" {
					return timeoutGDocsBatch
				}
				if a == "import-md" {
					return timeoutMutateUpload
				}
			}
		}
		return timeoutMutateUpload
	}
	return timeoutLocalHelper
}

func newBoundedCmdRunner(overrideTimeout time.Duration) cmdRunner {
	return func(dir string, name string, args ...string) (string, error) {
		timeout := selectCommandTimeout(overrideTimeout, name, args)
		ctx, cancel := context.WithTimeout(context.Background(), timeout)
		defer cancel()
		cmd := exec.CommandContext(ctx, name, args...)
		if dir != "" {
			cmd.Dir = dir
		}
		cmd.SysProcAttr = &syscall.SysProcAttr{Setpgid: true}
		cmd.Cancel = func() error {
			if cmd.Process != nil {
				return syscall.Kill(-cmd.Process.Pid, syscall.SIGKILL)
			}
			return nil
		}
		cmd.WaitDelay = 2 * time.Second
		raw, err := cmd.CombinedOutput()
		if errors.Is(ctx.Err(), context.DeadlineExceeded) {
			return string(raw), fmt.Errorf("command timeout after %s (%s %s): %w",
				timeout, filepath.Base(name), strings.Join(args, " "), ctx.Err())
		}
		return string(raw), err
	}
}

func loadManifest(path string) (bridgeManifest, error) {
	raw, err := os.ReadFile(path)
	if err != nil {
		return bridgeManifest{}, fmt.Errorf("read manifest %s: %w", path, err)
	}
	var m bridgeManifest
	if err := json.Unmarshal(raw, &m); err != nil {
		return bridgeManifest{}, fmt.Errorf("parse manifest %s: %w", path, err)
	}
	if len(m.Targets) == 0 {
		return bridgeManifest{}, fmt.Errorf("manifest %s contains zero targets", path)
	}
	return m, nil
}

func saveManifestAtomic(path string, m bridgeManifest) error {
	if strings.TrimSpace(path) == "" {
		return nil
	}
	data, err := json.MarshalIndent(m, "", "  ")
	if err != nil {
		return fmt.Errorf("marshal manifest: %w", err)
	}
	data = append(data, '\n')
	tmpPath := path + ".tmp"
	if err := os.WriteFile(tmpPath, data, 0o644); err != nil {
		return fmt.Errorf("write manifest tmp %s: %w", tmpPath, err)
	}
	if err := os.Rename(tmpPath, path); err != nil {
		_ = os.Remove(tmpPath)
		return fmt.Errorf("atomic rename manifest %s: %w", path, err)
	}
	return nil
}

func loadWAL(path string, gcpProject string) (bridgeWAL, error) {
	w := bridgeWAL{
		SchemaVersion: walSchemaVersion,
		GCPProjectID:  gcpProject,
		Targets:       make(map[string]walEntry),
	}
	raw, err := os.ReadFile(path)
	if err != nil {
		if errors.Is(err, os.ErrNotExist) {
			return w, nil
		}
		return w, fmt.Errorf("read WAL %s: %w", path, err)
	}
	if err := json.Unmarshal(raw, &w); err != nil {
		return w, fmt.Errorf("parse WAL %s: %w", path, err)
	}
	if w.Targets == nil {
		w.Targets = make(map[string]walEntry)
	}
	if w.SchemaVersion == "" {
		w.SchemaVersion = walSchemaVersion
	}
	if w.GCPProjectID == "" {
		w.GCPProjectID = gcpProject
	}
	return w, nil
}

func saveWALAtomic(path string, w bridgeWAL) error {
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		return fmt.Errorf("mkdir WAL dir: %w", err)
	}
	w.UpdatedUTC = time.Now().UTC().Format(time.RFC3339)
	data, err := json.MarshalIndent(w, "", "  ")
	if err != nil {
		return fmt.Errorf("marshal WAL: %w", err)
	}
	data = append(data, '\n')
	tmpPath := path + ".tmp"
	if err := os.WriteFile(tmpPath, data, 0o644); err != nil {
		return fmt.Errorf("write WAL tmp %s: %w", tmpPath, err)
	}
	if err := os.Rename(tmpPath, path); err != nil {
		_ = os.Remove(tmpPath)
		return fmt.Errorf("atomic rename WAL %s: %w", path, err)
	}
	return nil
}

func fileSHA256(path string) (string, int64, error) {
	f, err := os.Open(path)
	if err != nil {
		return "", 0, err
	}
	defer f.Close()
	h := sha256.New()
	n, err := io.Copy(h, f)
	if err != nil {
		return "", 0, err
	}
	return hex.EncodeToString(h.Sum(nil)), n, nil
}

func isQuotaProjectDenied(out string) bool {
	lower := strings.ToLower(out)
	needles := []string{
		"has not been used in project",
		"service_disabled",
		"user_project_denied",
		"serviceusage.services.use",
		"quota project",
		"api is not enabled",
	}
	for _, needle := range needles {
		if strings.Contains(lower, needle) {
			return true
		}
	}
	return false
}

func isTransientError(out string, err error) bool {
	if err == nil {
		return false
	}
	combined := strings.ToLower(out + " " + err.Error())
	needles := []string{
		"rate_limit_exceeded",
		"ratelimitexceeded",
		"userratelimitexceeded",
		"quota exceeded",
		"error 429",
		"http 429",
		"429 too many requests",
		"error 502",
		"502 bad gateway",
		"bad gateway",
		"error 503",
		"503 service unavailable",
		"temporary failure",
		"connection reset",
		"i/o timeout",
		"deadline exceeded",
	}
	for _, needle := range needles {
		if strings.Contains(combined, needle) {
			return true
		}
	}
	return false
}

func (e *syncEngine) probeQuotaSupport(projectID string, offline bool) quotaProbeResult {
	res := quotaProbeResult{
		ProjectID:  projectID,
		GDriveMode: quotaModeFallback,
		GDocsMode:  quotaModeFallback,
	}
	if offline || strings.TrimSpace(projectID) == "" {
		res.GDriveMode = quotaModeOffline
		res.GDocsMode = quotaModeOffline
		res.GDriveNote = "offline or empty project ID; skipping live quota probe"
		res.GDocsNote = "offline or empty project ID; skipping live quota probe"
		return res
	}

	rootID := e.manifest.Folders["bridge_root"]
	if rootID == "" && len(e.manifest.Targets) > 0 {
		rootID = e.manifest.Targets[0].DriveID
	}
	if rootID != "" {
		out, err := e.runner(e.repoRoot, "gdrive", "readonly", "info", rootID, "--quota_project_id="+projectID)
		if err == nil {
			res.GDriveDedicated = true
			res.GDriveMode = quotaModeDedicated
			res.GDriveNote = fmt.Sprintf("drive.googleapis.com active on %s", projectID)
		} else if isQuotaProjectDenied(out) {
			res.GDriveDedicated = false
			res.GDriveMode = quotaModeFallback
			res.GDriveNote = fmt.Sprintf("drive.googleapis.com denied on %s; auto-fallback to default credentials", projectID)
		} else {
			res.GDriveDedicated = false
			res.GDriveMode = quotaModeFallback
			res.GDriveNote = fmt.Sprintf("gdrive probe non-zero (%v); auto-fallback to default credentials", err)
		}
	}

	firstDocID := ""
	for _, t := range e.manifest.Targets {
		if t.Kind == kindGDoc {
			firstDocID = t.DriveID
			break
		}
	}
	if firstDocID != "" {
		out, err := e.runner(e.repoRoot, "gdocs", "readonly", "info", firstDocID, "--project="+projectID)
		if err == nil {
			res.GDocsDedicated = true
			res.GDocsMode = quotaModeDedicated
			res.GDocsNote = fmt.Sprintf("docs.googleapis.com active on %s", projectID)
		} else if isQuotaProjectDenied(out) {
			res.GDocsDedicated = false
			res.GDocsMode = quotaModeFallback
			res.GDocsActivationUL = fmt.Sprintf("https://console.developers.google.com/apis/api/docs.googleapis.com/overview?project=%s", projectID)
			res.GDocsNote = fmt.Sprintf("docs.googleapis.com disabled on %s; auto-fallback to default credentials", projectID)
		} else {
			res.GDocsDedicated = false
			res.GDocsMode = quotaModeFallback
			res.GDocsNote = fmt.Sprintf("gdocs probe non-zero (%v); auto-fallback to default credentials", err)
		}
	}
	return res
}

func quotaToWALCache(q quotaProbeResult) *walQuotaCache {
	return &walQuotaCache{
		ProjectID:         q.ProjectID,
		GDriveDedicated:   q.GDriveDedicated,
		GDriveMode:        q.GDriveMode,
		GDriveNote:        q.GDriveNote,
		GDocsDedicated:    q.GDocsDedicated,
		GDocsMode:         q.GDocsMode,
		GDocsNote:         q.GDocsNote,
		GDocsActivationUL: q.GDocsActivationUL,
		ProbedUTC:         time.Now().UTC().Format(time.RFC3339),
	}
}

func (e *syncEngine) resolveQuotaWithWALCache(wal *bridgeWAL, projectID string, offline bool) (quotaProbeResult, bool) {
	if offline || strings.TrimSpace(projectID) == "" {
		return e.probeQuotaSupport(projectID, true), false
	}
	if wal.QuotaCache != nil && wal.QuotaCache.ProjectID == projectID {
		if probedAt, err := time.Parse(time.RFC3339, wal.QuotaCache.ProbedUTC); err == nil {
			age := time.Since(probedAt)
			if age >= 0 && age < quotaCacheTTL {
				c := wal.QuotaCache
				return quotaProbeResult{
					ProjectID:         c.ProjectID,
					GDriveDedicated:   c.GDriveDedicated,
					GDriveMode:        c.GDriveMode,
					GDriveNote:        c.GDriveNote + " (cached)",
					GDocsDedicated:    c.GDocsDedicated,
					GDocsMode:         c.GDocsMode,
					GDocsNote:         c.GDocsNote + " (cached)",
					GDocsActivationUL: c.GDocsActivationUL,
				}, false
			}
		}
	}
	q := e.probeQuotaSupport(projectID, false)
	wal.QuotaCache = quotaToWALCache(q)
	return q, true
}

func (e *syncEngine) filterTargets(group string) []bridgeTarget {
	out := make([]bridgeTarget, 0, len(e.manifest.Targets))
	for _, t := range e.manifest.Targets {
		if e.targetFilter != "" && t.ID != e.targetFilter {
			continue
		}
		if group != "" && group != "all" && t.Group != group {
			continue
		}
		out = append(out, t)
	}
	return out
}

func (e *syncEngine) ensurePreSyncArtifacts(skipPack bool, checkLinks bool) error {
	if !skipPack {
		runnerPath := filepath.Join(e.repoRoot, "omnicode", ".agents", "tools", "cpi-si", "runners", "run.sh")
		packOutDir := filepath.Join(e.repoRoot, "omnicode", "target", "knowledge_pack")
		if _, err := os.Stat(runnerPath); err == nil {
			_, _ = fmt.Fprintln(e.out, "[PRE-SYNC] refreshing Knowledge Packs via cpi-si pack (incremental atomic) ...")
			if out, err := e.runner(e.repoRoot, runnerPath, "pack", "--repo-root", e.repoRoot, "--out", packOutDir, "--max-kb", "1024"); err != nil {
				return fmt.Errorf("cpi-si pack failed: %v\n%s", err, strings.TrimSpace(out))
			}
		}
	}
	if checkLinks {
		if e.refreshLinks {
			_, _ = fmt.Fprintln(e.out, "[PRE-SYNC] refreshing & verifying .links/ static GitHub atlas via scripts/sync_links.go ...")
			if out, err := e.runner(e.repoRoot, "go", "run", "scripts/sync_links.go"); err != nil {
				return fmt.Errorf("scripts/sync_links.go failed: %v\n%s", err, strings.TrimSpace(out))
			}
			if out, err := e.runner(e.repoRoot, "go", "run", "scripts/sync_links.go", "--check"); err != nil {
				return fmt.Errorf("scripts/sync_links.go --check failed: %v\n%s", err, strings.TrimSpace(out))
			}
		} else {
			_, _ = fmt.Fprintln(e.out, "[PRE-SYNC] verifying .links/ static GitHub atlas read-only (pass --refresh-links to regenerate) ...")
			if out, err := e.runner(e.repoRoot, "go", "run", "scripts/sync_links.go", "--check"); err != nil {
				return fmt.Errorf("scripts/sync_links.go --check failed: %v\n%s", err, strings.TrimSpace(out))
			}
		}
	}
	return nil
}

func sha256HexStr(s string) string {
	sum := sha256.Sum256([]byte(s))
	return hex.EncodeToString(sum[:])
}

func toWALSections(parsed []parsedSection) []walSection {
	if len(parsed) == 0 {
		return nil
	}
	out := make([]walSection, len(parsed))
	for i, s := range parsed {
		out[i] = walSection{
			Key:    s.Key,
			SHA256: s.SHA256,
			Bytes:  s.Bytes,
		}
	}
	return out
}

// normalizeHeadingKey converts a Markdown H2 heading body (after "## ") to the
// plain text string produced by Google Docs `readonly structure --json`.
// Inline code spans (`...`) are preserved verbatim (keeping underscores and
// asterisks inside paths/tokens intact) while stripping outer backticks.
func normalizeHeadingKey(raw string) string {
	s := strings.TrimSpace(raw)
	s = strings.TrimRight(s, "#")
	s = strings.TrimSpace(s)

	var b strings.Builder
	b.Grow(len(s))

	for i := 0; i < len(s); {
		ch := s[i]
		// 1. Code span: emit contents verbatim without backticks.
		if ch == '`' {
			ticks := 1
			for i+ticks < len(s) && s[i+ticks] == '`' {
				ticks++
			}
			delim := s[i : i+ticks]
			if end := strings.Index(s[i+ticks:], delim); end >= 0 {
				b.WriteString(s[i+ticks : i+ticks+end])
				i += ticks + end + ticks
				continue
			}
			b.WriteByte(ch)
			i++
			continue
		}
		// 2. Backslash escape outside code span.
		if ch == '\\' && i+1 < len(s) {
			b.WriteByte(s[i+1])
			i += 2
			continue
		}
		// 3. Markdown link [label](url) -> normalized label.
		if ch == '[' {
			if closeBr := strings.IndexByte(s[i+1:], ']'); closeBr >= 0 {
				afterBr := i + 1 + closeBr + 1
				if afterBr < len(s) && s[afterBr] == '(' {
					if closePar := strings.IndexByte(s[afterBr+1:], ')'); closePar >= 0 {
						label := s[i+1 : i+1+closeBr]
						b.WriteString(normalizeHeadingKey(label))
						i = afterBr + 1 + closePar + 1
						continue
					}
				}
			}
		}
		// 4. Strong markers (** or __).
		if (ch == '*' || ch == '_') && i+1 < len(s) && s[i+1] == ch {
			i += 2
			continue
		}
		// 5. Single emphasis '*' (only when paired cleanly).
		if ch == '*' {
			if end := strings.IndexByte(s[i+1:], '*'); end > 0 && s[i+1] != ' ' {
				b.WriteString(normalizeHeadingKey(s[i+1 : i+1+end]))
				i += 1 + end + 1
				continue
			}
		}
		// 6. Single emphasis '_' strictly at word boundaries (preserve intra-word _).
		if ch == '_' {
			prevBoundary := (i == 0 || s[i-1] == ' ' || s[i-1] == '(')
			if prevBoundary && i+1 < len(s) && s[i+1] != ' ' {
				if end := strings.IndexByte(s[i+1:], '_'); end > 0 {
					afterEnd := i + 1 + end + 1
					nextBoundary := (afterEnd == len(s) || s[afterEnd] == ' ' || s[afterEnd] == ')' || s[afterEnd] == ',' || s[afterEnd] == '.' || s[afterEnd] == ':')
					if nextBoundary {
						b.WriteString(normalizeHeadingKey(s[i+1 : i+1+end]))
						i = afterEnd
						continue
					}
				}
			}
		}
		b.WriteByte(ch)
		i++
	}
	return strings.TrimSpace(b.String())
}

func scanMarkdownFence(lineNoNL string, fenceChar byte, fenceLen int) (byte, int, bool) {
	trimmed := lineNoNL
	spaces := 0
	for spaces < len(trimmed) && spaces < 3 && trimmed[spaces] == ' ' {
		spaces++
	}
	rest := trimmed[spaces:]
	if len(rest) < 3 {
		return fenceChar, fenceLen, false
	}
	ch := rest[0]
	if ch != '`' && ch != '~' {
		return fenceChar, fenceLen, false
	}
	count := 0
	for count < len(rest) && rest[count] == ch {
		count++
	}
	if count < 3 {
		return fenceChar, fenceLen, false
	}
	tail := rest[count:]
	if fenceChar == 0 {
		// CommonMark: backtick fence info string cannot contain backticks.
		if ch == '`' && strings.ContainsRune(tail, '`') {
			return 0, 0, false
		}
		return ch, count, true
	}
	if ch == fenceChar && count >= fenceLen && strings.TrimSpace(tail) == "" {
		return 0, 0, true
	}
	return fenceChar, fenceLen, false
}

func parseMarkdownSections(raw string) parsedDoc {
	norm := strings.ReplaceAll(raw, "\r\n", "\n")
	lines := strings.SplitAfter(norm, "\n")

	// Pass 1: Detect whether this document is a multi-source Knowledge Pack.
	isKP := false
	inComment := false
	var fenceChar byte
	fenceLen := 0
	for _, line := range lines {
		noNL := strings.TrimRight(line, "\n")
		if fenceChar == 0 {
			if inComment {
				if strings.Contains(noNL, "-->") {
					inComment = false
				}
				continue
			}
			if openIdx := strings.Index(noNL, "<!--"); openIdx >= 0 {
				if !strings.Contains(noNL[openIdx+4:], "-->") {
					inComment = true
				}
				continue
			}
		}
		newFC, newFL, toggled := scanMarkdownFence(noNL, fenceChar, fenceLen)
		if toggled {
			fenceChar, fenceLen = newFC, newFL
			continue
		}
		if fenceChar != 0 {
			continue
		}
		if strings.HasPrefix(noNL, "## Source: ") {
			isKP = true
			break
		}
	}

	// Pass 2: Split into Preamble + ordered sections.
	doc := parsedDoc{IsKnowledgePack: isKP}
	var preambleBuf strings.Builder
	var curKey string
	var curBuf strings.Builder
	inSection := false

	flushSection := func() {
		if !inSection {
			return
		}
		md := curBuf.String()
		doc.Sections = append(doc.Sections, parsedSection{
			Key:      curKey,
			SHA256:   sha256HexStr(md),
			Bytes:    int64(len(md)),
			Markdown: md,
		})
		curBuf.Reset()
	}

	inComment = false
	fenceChar = 0
	fenceLen = 0
	for _, line := range lines {
		noNL := strings.TrimRight(line, "\n")
		isBoundary := false
		if fenceChar == 0 {
			if inComment {
				if strings.Contains(noNL, "-->") {
					inComment = false
				}
			} else if openIdx := strings.Index(noNL, "<!--"); openIdx >= 0 {
				if !strings.Contains(noNL[openIdx+4:], "-->") {
					inComment = true
				}
			} else {
				newFC, newFL, toggled := scanMarkdownFence(noNL, fenceChar, fenceLen)
				if toggled {
					fenceChar, fenceLen = newFC, newFL
				} else if isKP {
					isBoundary = strings.HasPrefix(noNL, "## Source: ")
				} else {
					isBoundary = strings.HasPrefix(noNL, "## ") && !strings.HasPrefix(noNL, "###")
				}
			}
		} else {
			newFC, newFL, toggled := scanMarkdownFence(noNL, fenceChar, fenceLen)
			if toggled {
				fenceChar, fenceLen = newFC, newFL
			}
		}

		if isBoundary {
			flushSection()
			inSection = true
			curKey = normalizeHeadingKey(strings.TrimPrefix(noNL, "## "))
			curBuf.WriteString(line)
			continue
		}
		if inSection {
			curBuf.WriteString(line)
		} else {
			preambleBuf.WriteString(line)
		}
	}
	flushSection()

	doc.Preamble = preambleBuf.String()
	doc.PreambleSHA256 = sha256HexStr(doc.Preamble)

	// Section-delta requires >= 1 section and strictly unique non-empty keys.
	if len(doc.Sections) > 0 {
		seen := make(map[string]bool, len(doc.Sections))
		unique := true
		for _, sec := range doc.Sections {
			if sec.Key == "" || seen[sec.Key] {
				unique = false
				break
			}
			seen[sec.Key] = true
		}
		doc.Sectionable = unique
	}
	return doc
}

func extractRemoteSectionAnchors(els []gdocStructureEl, isKnowledgePack bool) ([]gdocStructureEl, int) {
	if len(els) == 0 {
		return nil, 0
	}
	docEnd := els[len(els)-1].EndIndex
	var anchors []gdocStructureEl
	for _, el := range els {
		if el.Type != "HEADING" || el.Level != 2 {
			continue
		}
		text := strings.TrimSpace(el.Text)
		if isKnowledgePack {
			if !strings.HasPrefix(text, "Source: ") {
				continue
			}
		}
		el.Text = text
		anchors = append(anchors, el)
	}
	return anchors, docEnd
}

func buildSectionDiffSpans(prev []walSection, cur []parsedSection, remoteAnchors []gdocStructureEl, docEnd int) ([]sectionEditSpan, int64, int, bool) {
	k := len(prev)
	m := len(cur)
	if k == 0 || m == 0 || len(remoteAnchors) != k || docEnd < 2 {
		return nil, 0, 0, false
	}

	rStart := make([]int, k)
	rEnd := make([]int, k)
	for i := 0; i < k; i++ {
		if strings.TrimSpace(remoteAnchors[i].Text) != prev[i].Key {
			return nil, 0, 0, false
		}
		rStart[i] = remoteAnchors[i].StartIndex
		if i+1 < k {
			rEnd[i] = remoteAnchors[i+1].StartIndex
		} else {
			rEnd[i] = docEnd - 1
		}
		if rStart[i] < 1 || rEnd[i] <= rStart[i] {
			return nil, 0, 0, false
		}
	}

	// Standard DP LCS over section keys.
	dp := make([][]int, k+1)
	for i := range dp {
		dp[i] = make([]int, m+1)
	}
	for i := k - 1; i >= 0; i-- {
		for j := m - 1; j >= 0; j-- {
			if prev[i].Key == cur[j].Key {
				dp[i][j] = dp[i+1][j+1] + 1
			} else if dp[i+1][j] >= dp[i][j+1] {
				dp[i][j] = dp[i+1][j]
			} else {
				dp[i][j] = dp[i][j+1]
			}
		}
	}

	type anchorPair struct{ r, l int }
	var anchors []anchorPair
	for i, j := 0, 0; i < k && j < m; {
		if prev[i].Key == cur[j].Key {
			anchors = append(anchors, anchorPair{r: i, l: j})
			i++
			j++
		} else if dp[i+1][j] >= dp[i][j+1] {
			i++
		} else {
			j++
		}
	}

	var spans []sectionEditSpan
	var sentBytes int64
	changedSections := 0

	emitGap := func(r0, r1, l0, l1 int) {
		if r0 == r1 && l0 == l1 {
			return
		}
		var sb strings.Builder
		for idx := l0; idx < l1; idx++ {
			sb.WriteString(cur[idx].Markdown)
		}
		insMD := sb.String()
		chCount := r1 - r0
		if l1-l0 > chCount {
			chCount = l1 - l0
		}
		changedSections += chCount
		if len(insMD) > 0 {
			sentBytes += int64(len(insMD))
		} else {
			sentBytes += 64
		}

		if r0 < r1 {
			spans = append(spans, sectionEditSpan{
				DeleteStart:     rStart[r0],
				DeleteEnd:       rEnd[r1-1],
				InsertAt:        rStart[r0],
				AtDocEnd:        r1 == k,
				InsertMD:        insMD,
				ChangedSections: chCount,
			})
			return
		}
		// Pure insertion (r0 == r1).
		if r0 < k {
			spans = append(spans, sectionEditSpan{
				InsertAt:        rStart[r0],
				AtDocEnd:        false,
				InsertMD:        insMD,
				ChangedSections: chCount,
			})
		} else {
			spans = append(spans, sectionEditSpan{
				InsertAt:        docEnd - 1,
				AtDocEnd:        true,
				InsertMD:        insMD,
				ChangedSections: chCount,
			})
		}
	}

	prevR, prevL := 0, 0
	for _, a := range anchors {
		emitGap(prevR, a.r, prevL, a.l)
		if prev[a.r].SHA256 != cur[a.l].SHA256 {
			md := cur[a.l].Markdown
			changedSections++
			sentBytes += int64(len(md))
			spans = append(spans, sectionEditSpan{
				DeleteStart:     rStart[a.r],
				DeleteEnd:       rEnd[a.r],
				InsertAt:        rStart[a.r],
				AtDocEnd:        a.r == k-1,
				InsertMD:        md,
				ChangedSections: 1,
			})
		}
		prevR = a.r + 1
		prevL = a.l + 1
	}
	emitGap(prevR, k, prevL, m)

	// Sort strictly bottom-up (highest UTF-16 index first) so no edit shifts
	// the indices of any subsequent edit in the batch.
	sort.SliceStable(spans, func(i, j int) bool {
		if spans[i].InsertAt != spans[j].InsertAt {
			return spans[i].InsertAt > spans[j].InsertAt
		}
		return spans[i].DeleteEnd > spans[j].DeleteEnd
	})

	return spans, sentBytes, changedSections, true
}

// sanitizeMarkdownForGDocsBatch prepares a Markdown section payload for
// `gdocs mutate batch` ("op": "markdown"):
//  1. Strips HTML comments (`<!-- ... -->`) outside code fences so Rev-5
//     metadata comment walls match `import-md` output and never misparse
//     `===` / `---` banners as Setext headings.
//  2. Rewrites diagram code-fence language tags (`mermaid`, `dot`, `graphviz`,
//     `sequence-diagram`, `sequence`) to `text` so `gdocs mutate batch` does
//     not emit unregistered internal `"insert-dot"` batch ops while preserving
//     100% of diagram source text verbatim for Gemini Notebook.
//  3. Wraps standalone `$$` display-math blocks outside fences into `text`
//     fences so math blocks stay searchable and never emit image-render ops.
func sanitizeMarkdownForGDocsBatch(md string) string {
	norm := strings.ReplaceAll(md, "\r\n", "\n")
	lines := strings.SplitAfter(norm, "\n")

	var out strings.Builder
	out.Grow(len(norm))

	inComment := false
	inDisplayMath := false
	var fenceChar byte
	fenceLen := 0

	for _, line := range lines {
		hasNL := strings.HasSuffix(line, "\n")
		noNL := strings.TrimSuffix(line, "\n")
		nl := ""
		if hasNL {
			nl = "\n"
		}

		if fenceChar != 0 {
			newFC, newFL, toggled := scanMarkdownFence(noNL, fenceChar, fenceLen)
			if toggled {
				fenceChar, fenceLen = newFC, newFL
			}
			out.WriteString(line)
			continue
		}

		if inDisplayMath {
			if strings.TrimSpace(noNL) == "$$" {
				out.WriteString("```" + nl)
				inDisplayMath = false
				continue
			}
			out.WriteString(line)
			continue
		}

		if inComment {
			if endIdx := strings.Index(noNL, "-->"); endIdx >= 0 {
				inComment = false
				after := strings.TrimSpace(noNL[endIdx+3:])
				if after != "" {
					out.WriteString(after + nl)
				}
			}
			continue
		}

		if openIdx := strings.Index(noNL, "<!--"); openIdx >= 0 {
			before := noNL[:openIdx]
			rest := noNL[openIdx+4:]
			if closeRel := strings.Index(rest, "-->"); closeRel >= 0 {
				combined := before + rest[closeRel+3:]
				if strings.TrimSpace(combined) != "" {
					out.WriteString(combined + nl)
				}
				continue
			}
			if strings.TrimSpace(before) != "" {
				out.WriteString(strings.TrimRight(before, " \t") + nl)
			}
			inComment = true
			continue
		}

		if strings.TrimSpace(noNL) == "$$" {
			out.WriteString("```text" + nl)
			inDisplayMath = true
			continue
		}

		if newFC, newFL, toggled := scanMarkdownFence(noNL, 0, 0); toggled {
			fenceChar, fenceLen = newFC, newFL
			spaces := 0
			for spaces < len(noNL) && spaces < 3 && noNL[spaces] == ' ' {
				spaces++
			}
			info := strings.TrimSpace(noNL[spaces+newFL:])
			lang := ""
			if fields := strings.Fields(info); len(fields) > 0 {
				lang = strings.ToLower(fields[0])
			}
			switch lang {
			case "mermaid", "dot", "graphviz", "sequence-diagram", "sequence":
				out.WriteString(noNL[:spaces+newFL] + "text" + nl)
			default:
				out.WriteString(line)
			}
			continue
		}

		out.WriteString(line)
	}
	if inDisplayMath {
		out.WriteString("```\n")
	}
	return out.String()
}

func compileSectionBatchOps(spans []sectionEditSpan) []gdocBatchOp {
	ops := make([]gdocBatchOp, 0, len(spans)*2)
	for _, sp := range spans {
		hasDel := sp.DeleteEnd > sp.DeleteStart
		if hasDel {
			ops = append(ops, gdocBatchOp{
				Op:    "delete-range",
				Start: sp.DeleteStart,
				End:   sp.DeleteEnd,
			})
		}
		if sp.InsertMD != "" {
			sanitized := sanitizeMarkdownForGDocsBatch(sp.InsertMD)
			trimmed := strings.TrimRight(sanitized, "\n")
			var mdText string
			if !sp.AtDocEnd {
				mdText = trimmed + "\n\n"
			} else if hasDel {
				mdText = trimmed + "\n"
			} else {
				// Pure append at docEnd - 1 after existing trailing element.
				mdText = "\n" + trimmed + "\n"
			}
			ops = append(ops, gdocBatchOp{
				Op:    "markdown",
				Start: sp.InsertAt,
				Text:  mdText,
			})
		}
	}
	return ops
}

func (e *syncEngine) fetchGDocStructure(docID string, quota *quotaProbeResult, label string) ([]gdocStructureEl, int, string, error) {
	retries := 0
	attempts := e.maxRetries
	if attempts < 1 {
		attempts = 1
	}
	for attempt := 1; attempt <= attempts; attempt++ {
		args := []string{"readonly", "structure", docID, "--json"}
		mode := quotaModeFallback
		if quota.GDocsDedicated && quota.ProjectID != "" {
			args = append(args, "--project="+quota.ProjectID)
			mode = quotaModeDedicated
		}
		out, err := e.runner(e.repoRoot, "gdocs", args...)
		if err == nil {
			var els []gdocStructureEl
			if jerr := json.Unmarshal([]byte(strings.TrimSpace(out)), &els); jerr != nil {
				return nil, retries, mode, fmt.Errorf("parse structure JSON for %s: %w", label, jerr)
			}
			return els, retries, mode, nil
		}
		if isQuotaProjectDenied(out) && quota.GDocsDedicated {
			quota.GDocsDedicated = false
			quota.GDocsMode = quotaModeFallback
			continue
		}
		if isTransientError(out, err) && attempt < attempts {
			retries++
			e.sleepFn(e.backoffDelay(attempt, label))
			continue
		}
		return nil, retries, mode, fmt.Errorf("gdocs readonly structure %s failed: %v (%s)", label, err, strings.TrimSpace(out))
	}
	return nil, retries, quotaModeFallback, fmt.Errorf("gdocs readonly structure %s exhausted retries", label)
}

func (e *syncEngine) tryMutateGDocDelta(label string, docID string, cur parsedDoc, prevSections []walSection, totalBytes int64, quota *quotaProbeResult) (targetSyncOutcome, bool) {
	var outcome targetSyncOutcome
	outcome.TotalSections = len(cur.Sections)

	els, r1, mode, err := e.fetchGDocStructure(docID, quota, label+"_pre")
	outcome.Retries += r1
	outcome.QuotaMode = mode
	if err != nil {
		_, _ = fmt.Fprintf(e.out, "[DELTA-FALLBACK] %s: structure probe failed (%v); using fast import-md\n", label, err)
		return outcome, false
	}

	remoteAnchors, docEnd := extractRemoteSectionAnchors(els, cur.IsKnowledgePack)
	spans, sentBytes, changedSections, ok := buildSectionDiffSpans(prevSections, cur.Sections, remoteAnchors, docEnd)
	if !ok {
		_, _ = fmt.Fprintf(e.out, "[DELTA-FALLBACK] %s: remote H2 anchor mismatch (remote=%d prev=%d); using fast import-md\n",
			label, len(remoteAnchors), len(prevSections))
		return outcome, false
	}
	if len(spans) == 0 {
		return outcome, false
	}
	var maxSpanBytes int64
	for _, sp := range spans {
		if n := int64(len(sp.InsertMD)); n > maxSpanBytes {
			maxSpanBytes = n
		}
	}
	if len(spans) > maxDeltaEditSpans || sentBytes > maxDeltaBatchBytes ||
		maxSpanBytes > maxSingleSpanBytes || (totalBytes > 0 && sentBytes*2 >= totalBytes) {
		_, _ = fmt.Fprintf(e.out, "[DELTA-SKIP] %s: %d spans, %d/%d sections (%dB/%dB, max_span=%dB); using single fast import-md\n",
			label, len(spans), changedSections, len(cur.Sections), sentBytes, totalBytes, maxSpanBytes)
		return outcome, false
	}

	ops := compileSectionBatchOps(spans)
	opsJSON, err := json.MarshalIndent(ops, "", "  ")
	if err != nil {
		return outcome, false
	}
	tmpFile, err := os.CreateTemp("", "omni-gdocs-delta-*.json")
	if err != nil {
		return outcome, false
	}
	tmpPath := tmpFile.Name()
	defer os.Remove(tmpPath)
	if _, err := tmpFile.Write(append(opsJSON, '\n')); err != nil {
		_ = tmpFile.Close()
		return outcome, false
	}
	if err := tmpFile.Close(); err != nil {
		return outcome, false
	}

	// Execute gdocs mutate batch with retry and quota auto-downgrade.
	attempts := e.maxRetries
	if attempts < 1 {
		attempts = 1
	}
	batchOK := false
	var lastBatchErr string
	for attempt := 1; attempt <= attempts; attempt++ {
		args := []string{"mutate", "batch", docID, "-f", tmpPath, "--auto-fit-tables=false"}
		if quota.GDocsDedicated && quota.ProjectID != "" {
			args = append(args, "--project="+quota.ProjectID)
			outcome.QuotaMode = quotaModeDedicated
		} else {
			outcome.QuotaMode = quotaModeFallback
		}
		out, runErr := e.runner(e.repoRoot, "gdocs", args...)
		if runErr == nil {
			batchOK = true
			break
		}
		if isQuotaProjectDenied(out) && quota.GDocsDedicated {
			quota.GDocsDedicated = false
			quota.GDocsMode = quotaModeFallback
			continue
		}
		if isTransientError(out, runErr) && attempt < attempts {
			outcome.Retries++
			e.sleepFn(e.backoffDelay(attempt, label+"_batch"))
			continue
		}
		lastBatchErr = fmt.Sprintf("%v (%s)", runErr, strings.TrimSpace(out))
		break
	}
	if !batchOK {
		_, _ = fmt.Fprintf(e.out, "[DELTA-FALLBACK] %s: mutate batch failed (%s); falling back to fast import-md\n", label, lastBatchErr)
		return outcome, false
	}

	// Mandatory post-patch structural verification: confirm remote H2 anchors
	// match cur.Sections 1:1 before committing WAL.
	postEls, r2, postMode, postErr := e.fetchGDocStructure(docID, quota, label+"_post")
	outcome.Retries += r2
	if postMode != "" {
		outcome.QuotaMode = postMode
	}
	if postErr != nil {
		_, _ = fmt.Fprintf(e.out, "[DELTA-FALLBACK] %s: post-patch verify failed (%v); self-healing via fast import-md\n", label, postErr)
		return outcome, false
	}
	postAnchors, _ := extractRemoteSectionAnchors(postEls, cur.IsKnowledgePack)
	if len(postAnchors) != len(cur.Sections) {
		_, _ = fmt.Fprintf(e.out, "[DELTA-FALLBACK] %s: post-patch anchor count drift (remote=%d want=%d); self-healing via fast import-md\n",
			label, len(postAnchors), len(cur.Sections))
		return outcome, false
	}
	for i := range cur.Sections {
		if strings.TrimSpace(postAnchors[i].Text) != cur.Sections[i].Key {
			_, _ = fmt.Fprintf(e.out, "[DELTA-FALLBACK] %s: post-patch anchor[%d] mismatch (got %q want %q); self-healing via fast import-md\n",
				label, i, postAnchors[i].Text, cur.Sections[i].Key)
			return outcome, false
		}
	}

	outcome.SyncMode = syncModeDeltaBatch
	outcome.SentBytes = sentBytes
	outcome.ChangedSections = changedSections
	return outcome, true
}

func (e *syncEngine) backoffDelay(attempt int, targetID string) time.Duration {
	idx := attempt - 1
	if idx < 0 {
		idx = 0
	}
	if idx >= len(e.backoffs) {
		idx = len(e.backoffs) - 1
	}
	base := e.backoffs[idx]
	// Deterministic 0..3s jitter scaled proportionally for fast unit tests.
	if base < time.Second {
		return base
	}
	var sum int
	for i := 0; i < len(targetID); i++ {
		sum += int(targetID[i])
	}
	jitterSec := (sum + attempt) % 4
	return base + time.Duration(jitterSec)*time.Second
}

func (e *syncEngine) mutateTargetWithRetry(t bridgeTarget, absPath string, rawSize int64, parsed parsedDoc, prev walEntry, hasPrev bool, force bool, quota *quotaProbeResult) (targetSyncOutcome, error) {
	var outcome targetSyncOutcome
	outcome.TotalSections = len(parsed.Sections)

	// Attempt surgical section-delta batch patch first for Google Docs when
	// prior section hashes exist and preamble is unchanged.
	if t.Kind == kindGDoc && t.DriveID != pendingCreateDriveID && !e.fullImportOnly && !force && hasPrev && parsed.Sectionable &&
		len(prev.Sections) > 0 && prev.PreambleSHA256 != "" && prev.PreambleSHA256 == parsed.PreambleSHA256 {
		deltaOut, ok := e.tryMutateGDocDelta(t.ID, t.DriveID, parsed, prev.Sections, rawSize, quota)
		outcome.Retries += deltaOut.Retries
		if ok {
			deltaOut.Retries = outcome.Retries
			return deltaOut, nil
		}
	}

	attempts := e.maxRetries
	if attempts < 1 {
		attempts = 1
	}

	for attempt := 1; attempt <= attempts; attempt++ {
		var bin string
		var args []string
		var mode string
		var syncMode string

		switch t.Kind {
		case kindGDriveRaw:
			bin = "gdrive"
			if t.DriveID == pendingCreateDriveID {
				if strings.TrimSpace(t.ParentFolderID) == "" {
					return outcome, fmt.Errorf("target %s has %s without parent_folder_id", t.ID, pendingCreateDriveID)
				}
				syncMode = syncModeRawCreate
				args = []string{"mutate", "upload", absPath, "--parent", t.ParentFolderID, "--json"}
			} else {
				syncMode = syncModeRawUpdate
				args = []string{"mutate", "update", t.DriveID, absPath}
			}
			if quota.GDriveDedicated && quota.ProjectID != "" {
				args = append(args, "--quota_project_id="+quota.ProjectID)
				mode = quotaModeDedicated
			} else {
				mode = quotaModeFallback
			}
		case kindGDoc:
			bin = "gdocs"
			if t.DriveID == pendingCreateDriveID {
				if strings.TrimSpace(t.ParentFolderID) == "" {
					return outcome, fmt.Errorf("target %s has %s without parent_folder_id", t.ID, pendingCreateDriveID)
				}
				syncMode = syncModeDocCreate
				args = []string{
					"mutate", "import-md", absPath,
					"--folder", t.ParentFolderID,
					"--title", t.Title,
					"--pageless=true",
					"--render-diagrams=false",
					"--render-math=false",
					"--auto-fit-tables=false",
					"--polish-layout=false",
					"--json",
				}
			} else {
				syncMode = syncModeFullImport
				args = []string{
					"mutate", "import-md", absPath,
					"--update", t.DriveID,
					"--title", t.Title,
					"--pageless=true",
					"--render-diagrams=false",
					"--render-math=false",
					"--auto-fit-tables=false",
					"--polish-layout=false",
				}
			}
			if quota.GDocsDedicated && quota.ProjectID != "" {
				args = append(args, "--project="+quota.ProjectID)
				mode = quotaModeDedicated
			} else {
				mode = quotaModeFallback
			}
		default:
			return outcome, fmt.Errorf("unsupported target kind %q for %s", t.Kind, t.ID)
		}

		out, err := e.runner(e.repoRoot, bin, args...)
		if err == nil {
			if syncMode == syncModeRawCreate || syncMode == syncModeDocCreate {
				newID := extractAnyDriveID(out)
				if newID == "" {
					return outcome, fmt.Errorf("could not parse uploaded Drive ID for %s from: %s", t.ID, strings.TrimSpace(out))
				}
				outcome.CreatedDriveID = newID
			}
			outcome.QuotaMode = mode
			outcome.SyncMode = syncMode
			outcome.SentBytes = rawSize
			outcome.ChangedSections = len(parsed.Sections)
			return outcome, nil
		}

		// Live quota auto-downgrade if dedicated billing is revoked mid-run.
		if isQuotaProjectDenied(out) {
			if t.Kind == kindGDriveRaw && quota.GDriveDedicated {
				quota.GDriveDedicated = false
				quota.GDriveMode = quotaModeFallback
				_, _ = fmt.Fprintf(e.out, "[QUOTA] %s: gdrive quota denied mid-run; retrying with default credentials\n", t.ID)
				continue
			}
			if t.Kind == kindGDoc && quota.GDocsDedicated {
				quota.GDocsDedicated = false
				quota.GDocsMode = quotaModeFallback
				_, _ = fmt.Fprintf(e.out, "[QUOTA] %s: gdocs quota denied mid-run; retrying with default credentials\n", t.ID)
				continue
			}
		}

		if isTransientError(out, err) && attempt < attempts {
			outcome.Retries++
			delay := e.backoffDelay(attempt, t.ID)
			_, _ = fmt.Fprintf(e.out, "[RETRY %d/%d] %s (%s): transient Drive/Docs error; waiting %s before retry\n",
				attempt, attempts-1, t.ID, t.Kind, delay)
			e.sleepFn(delay)
			continue
		}

		return outcome, fmt.Errorf("%s %s failed after attempt %d/%d: %v\n%s",
			bin, t.ID, attempt, attempts, err, strings.TrimSpace(out))
	}

	return outcome, fmt.Errorf("target %s exhausted retries", t.ID)
}

func (e *syncEngine) runStatus(group string, skipPack bool, offline bool, quotaProject string) (syncStats, error) {
	if !skipPack {
		manifestFile := filepath.Join(e.repoRoot, "omnicode", "target", "knowledge_pack", "KNOWLEDGE_PACK_MANIFEST.json")
		if _, err := os.Stat(manifestFile); errors.Is(err, os.ErrNotExist) {
			if err := e.ensurePreSyncArtifacts(false, false); err != nil {
				return syncStats{}, err
			}
		}
	}

	wal, err := loadWAL(e.walPath, quotaProject)
	if err != nil {
		return syncStats{}, err
	}
	quota := e.probeQuotaSupport(quotaProject, offline)
	targets := e.filterTargets(group)

	stats := syncStats{Total: len(targets)}
	type groupCount struct {
		total, synced, drifted, missing int
	}
	byGroup := make(map[string]*groupCount)
	var driftedIDs []string
	var missingIDs []string

	for _, t := range targets {
		gc, ok := byGroup[t.Group]
		if !ok {
			gc = &groupCount{}
			byGroup[t.Group] = gc
		}
		gc.total++

		absPath := filepath.Join(e.repoRoot, filepath.FromSlash(t.LocalPath))
		sum, _, err := fileSHA256(absPath)
		if err != nil {
			gc.missing++
			stats.Missing++
			missingIDs = append(missingIDs, t.ID)
			continue
		}
		prev, ok := wal.Targets[t.ID]
		if ok && prev.SHA256 == sum {
			gc.synced++
			stats.Synced++
		} else {
			gc.drifted++
			stats.Drifted++
			driftedIDs = append(driftedIDs, t.ID)
		}
	}

	_, _ = fmt.Fprintf(e.out, "=== OmniCode Hardened %d-Target Drive Bridge Status ===\n", len(e.manifest.Targets))
	_, _ = fmt.Fprintf(e.out, "  Repo Root   : %s\n", e.repoRoot)
	_, _ = fmt.Fprintf(e.out, "  WAL Path    : %s\n", e.walPath)
	_, _ = fmt.Fprintf(e.out, "  GCP Project : %s\n", quotaProject)
	_, _ = fmt.Fprintf(e.out, "  gdrive Quota: %s (%s)\n", quota.GDriveMode, quota.GDriveNote)
	_, _ = fmt.Fprintf(e.out, "  gdocs  Quota: %s (%s)\n", quota.GDocsMode, quota.GDocsNote)
	if quota.GDocsActivationUL != "" {
		_, _ = fmt.Fprintf(e.out, "  gdocs Enable: %s\n", quota.GDocsActivationUL)
	}
	_, _ = fmt.Fprintf(e.out, "  Totals      : %d targets (%d sha256-synced, %d drifted, %d missing_local)\n",
		stats.Total, stats.Synced, stats.Drifted, stats.Missing)

	groups := make([]string, 0, len(byGroup))
	for g := range byGroup {
		groups = append(groups, g)
	}
	sort.Strings(groups)
	for _, g := range groups {
		gc := byGroup[g]
		_, _ = fmt.Fprintf(e.out, "    - %-15s : %2d total | %2d synced | %2d drifted | %2d missing\n",
			g, gc.total, gc.synced, gc.drifted, gc.missing)
	}
	if len(driftedIDs) > 0 {
		_, _ = fmt.Fprintf(e.out, "  Drifted IDs : %s\n", strings.Join(driftedIDs, ", "))
	}
	if len(missingIDs) > 0 {
		_, _ = fmt.Fprintf(e.out, "  Missing IDs : %s\n", strings.Join(missingIDs, ", "))
	}
	return stats, nil
}

func (e *syncEngine) runSeedWAL(group string, skipPack bool, offline bool, quotaProject string) (syncStats, error) {
	if !skipPack {
		if err := e.ensurePreSyncArtifacts(false, false); err != nil {
			return syncStats{}, err
		}
	}
	quota := e.probeQuotaSupport(quotaProject, offline)
	if !offline {
		rootID := e.manifest.Folders["bridge_root"]
		args := []string{"readonly", "info", rootID}
		if quota.GDriveDedicated && quotaProject != "" {
			args = append(args, "--quota_project_id="+quotaProject)
		}
		if out, err := e.runner(e.repoRoot, "gdrive", args...); err != nil {
			return syncStats{}, fmt.Errorf("bridge_root live check failed before --seed-wal: %v\n%s", err, strings.TrimSpace(out))
		}
	}

	wal, err := loadWAL(e.walPath, quotaProject)
	if err != nil {
		return syncStats{}, err
	}
	targets := e.filterTargets(group)
	stats := syncStats{Total: len(targets)}
	now := time.Now().UTC().Format(time.RFC3339)

	for _, t := range targets {
		absPath := filepath.Join(e.repoRoot, filepath.FromSlash(t.LocalPath))
		sum, size, err := fileSHA256(absPath)
		if err != nil {
			stats.Missing++
			_, _ = fmt.Fprintf(e.errOut, "[SEED-WARN] missing local file for %s: %s\n", t.ID, t.LocalPath)
			continue
		}
		qMode := quota.GDriveMode
		var preambleSHA string
		var secs []walSection
		if t.Kind == kindGDoc {
			qMode = quota.GDocsMode
			if rawBytes, rerr := os.ReadFile(absPath); rerr == nil {
				parsed := parseMarkdownSections(string(rawBytes))
				if parsed.Sectionable {
					preambleSHA = parsed.PreambleSHA256
					secs = toWALSections(parsed.Sections)
				}
			}
		}
		wal.Targets[t.ID] = walEntry{
			SHA256:         sum,
			Bytes:          size,
			UpdatedUTC:     now,
			QuotaMode:      qMode,
			DriveID:        t.DriveID,
			Group:          t.Group,
			Kind:           t.Kind,
			PreambleSHA256: preambleSHA,
			Sections:       secs,
			LastSyncMode:   syncModeBackfilled,
			LastSentBytes:  0,
		}
		stats.Synced++
	}

	if err := saveWALAtomic(e.walPath, wal); err != nil {
		return stats, err
	}
	_, _ = fmt.Fprintf(e.out, "[SEED-WAL] seeded=%d missing=%d wal=%s gdrive_quota=%s gdocs_quota=%s\n",
		stats.Synced, stats.Missing, e.walPath, quota.GDriveMode, quota.GDocsMode)
	if stats.Missing > 0 {
		return stats, fmt.Errorf("seed-wal encountered %d missing local targets", stats.Missing)
	}
	return stats, nil
}

func (e *syncEngine) runSync(group string, dryRun bool, skipPack bool, offline bool, force bool, quotaProject string) (syncStats, error) {
	if !skipPack {
		if err := e.ensurePreSyncArtifacts(false, !dryRun); err != nil {
			return syncStats{}, err
		}
	}
	wal, err := loadWAL(e.walPath, quotaProject)
	if err != nil {
		return syncStats{}, err
	}
	targets := e.filterTargets(group)
	stats := syncStats{Total: len(targets)}

	type driftedTarget struct {
		target  bridgeTarget
		absPath string
		sum     string
		size    int64
		prev    walEntry
		hasPrev bool
	}
	drifted := make([]driftedTarget, 0, len(targets))
	walDirty := false

	// Phase 1: Local SHA-256 scan against atomic WAL before making any network calls.
	for _, t := range targets {
		absPath := filepath.Join(e.repoRoot, filepath.FromSlash(t.LocalPath))
		sum, size, err := fileSHA256(absPath)
		if err != nil {
			stats.Missing++
			_, _ = fmt.Fprintf(e.errOut, "[MISSING] %s -> %s (%v)\n", t.ID, t.LocalPath, err)
			continue
		}
		prev, ok := wal.Targets[t.ID]
		if !force && ok && prev.SHA256 == sum {
			stats.Unchanged++
			// Zero-network transparent section-hash backfill for already-synced Docs.
			if !dryRun && t.Kind == kindGDoc && len(prev.Sections) == 0 {
				if rawBytes, rerr := os.ReadFile(absPath); rerr == nil {
					parsed := parseMarkdownSections(string(rawBytes))
					if parsed.Sectionable {
						prev.PreambleSHA256 = parsed.PreambleSHA256
						prev.Sections = toWALSections(parsed.Sections)
						if prev.LastSyncMode == "" {
							prev.LastSyncMode = syncModeBackfilled
						}
						wal.Targets[t.ID] = prev
						wal.SchemaVersion = walSchemaVersion
						walDirty = true
						stats.Backfilled++
					}
				}
			}
			continue
		}
		drifted = append(drifted, driftedTarget{
			target:  t,
			absPath: absPath,
			sum:     sum,
			size:    size,
			prev:    prev,
			hasPrev: ok,
		})
	}

	// Fast-path exit when every selected target matches WAL locally: 0 remote RPCs.
	if len(drifted) == 0 && !dryRun {
		if walDirty {
			if err := saveWALAtomic(e.walPath, wal); err != nil {
				return stats, fmt.Errorf("WAL atomic commit failed after section backfill: %w", err)
			}
		}
		_, _ = fmt.Fprintf(e.out, "[BRIDGE] mode=sync targets=%d unchanged=%d (0-drift local WAL fast-path; 0 remote calls)\n",
			len(targets), stats.Unchanged)
		_, _ = fmt.Fprintf(e.out, "[SYNC] done: published=0 (delta=0 full_doc=0 raw=0) backfilled=%d unchanged=%d retries=0 missing=%d failed=0 sent_bytes=0 corpus_bytes=0\n",
			stats.Backfilled, stats.Unchanged, stats.Missing)
		return stats, nil
	}

	var quota quotaProbeResult
	if dryRun {
		quota = e.probeQuotaSupport(quotaProject, true)
	} else {
		var quotaDirty bool
		quota, quotaDirty = e.resolveQuotaWithWALCache(&wal, quotaProject, offline)
		if quotaDirty {
			walDirty = true
		}
	}

	_, _ = fmt.Fprintf(e.out, "[BRIDGE] mode=%s targets=%d drifted=%d gdrive_quota=%s gdocs_quota=%s\n",
		map[bool]string{true: "dry-run", false: "sync"}[dryRun],
		len(targets), len(drifted), quota.GDriveMode, quota.GDocsMode)

	// Shortest-Job-First: commit small manifests/readmes to WAL before large packets.
	sort.SliceStable(drifted, func(i, j int) bool {
		return drifted[i].size < drifted[j].size
	})

	for _, d := range drifted {
		t := d.target
		absPath := d.absPath
		sum := d.sum
		size := d.size
		prev := d.prev
		ok := d.hasPrev

		var parsed parsedDoc
		if t.Kind == kindGDoc {
			if rawBytes, rerr := os.ReadFile(absPath); rerr == nil {
				parsed = parseMarkdownSections(string(rawBytes))
			}
		}

		if dryRun {
			stats.Drifted++
			modeHint := t.Kind
			actionVerb := "update"
			destLabel := t.DriveID
			if t.DriveID == pendingCreateDriveID {
				actionVerb = "create"
				destLabel = "parent:" + t.ParentFolderID
			}
			if t.Kind == kindGDoc && t.DriveID != pendingCreateDriveID && !e.fullImportOnly && !force && ok && parsed.Sectionable &&
				len(prev.Sections) > 0 && prev.PreambleSHA256 == parsed.PreambleSHA256 {
				modeHint = "gdoc:delta"
			}
			_, _ = fmt.Fprintf(e.out, "[DRY-RUN] would %s %-24s (%-10s) %s -> %s (%d B)\n",
				actionVerb, t.ID, modeHint, t.LocalPath, destLabel, size)
			continue
		}

		prevGDriveDed := quota.GDriveDedicated
		prevGDocsDed := quota.GDocsDedicated
		outcome, err := e.mutateTargetWithRetry(t, absPath, size, parsed, prev, ok, force, &quota)
		if quota.GDriveDedicated != prevGDriveDed || quota.GDocsDedicated != prevGDocsDed {
			wal.QuotaCache = quotaToWALCache(quota)
			walDirty = true
		}
		stats.Retries += outcome.Retries
		if err != nil {
			stats.Failed++
			if walDirty {
				_ = saveWALAtomic(e.walPath, wal)
			}
			return stats, fmt.Errorf("sync stopped at %s (published=%d unchanged=%d): %w",
				t.ID, stats.Published, stats.Unchanged, err)
		}

		if outcome.CreatedDriveID != "" {
			t.DriveID = outcome.CreatedDriveID
			for mi := range e.manifest.Targets {
				if e.manifest.Targets[mi].ID == t.ID {
					e.manifest.Targets[mi].DriveID = outcome.CreatedDriveID
					break
				}
			}
			if err := saveManifestAtomic(e.manifestPath, e.manifest); err != nil {
				stats.Failed++
				return stats, fmt.Errorf("manifest atomic commit failed after creating %s: %w", t.ID, err)
			}
		}

		var preambleSHA string
		var walSecs []walSection
		if t.Kind == kindGDoc && parsed.Sectionable {
			preambleSHA = parsed.PreambleSHA256
			walSecs = toWALSections(parsed.Sections)
		}
		wal.SchemaVersion = walSchemaVersion
		wal.Targets[t.ID] = walEntry{
			SHA256:         sum,
			Bytes:          size,
			UpdatedUTC:     time.Now().UTC().Format(time.RFC3339),
			QuotaMode:      outcome.QuotaMode,
			DriveID:        t.DriveID,
			Group:          t.Group,
			Kind:           t.Kind,
			PreambleSHA256: preambleSHA,
			Sections:       walSecs,
			LastSyncMode:   outcome.SyncMode,
			LastSentBytes:  outcome.SentBytes,
		}
		if err := saveWALAtomic(e.walPath, wal); err != nil {
			stats.Failed++
			return stats, fmt.Errorf("WAL atomic commit failed after mutating %s: %w", t.ID, err)
		}
		walDirty = false
		stats.Published++
		stats.SentBytes += outcome.SentBytes
		stats.CorpusBytes += size
		switch outcome.SyncMode {
		case syncModeDeltaBatch:
			stats.DeltaPatched++
			savedPct := 0.0
			if size > 0 {
				savedPct = (1.0 - float64(outcome.SentBytes)/float64(size)) * 100.0
				if savedPct < 0 {
					savedPct = 0
				}
			}
			_, _ = fmt.Fprintf(e.out, "[DELTA ] %-24s (gdoc       | %s) sections=%d/%d sent=%dB/%dB (saved %.1f%%) sha=%s\n",
				t.ID, outcome.QuotaMode, outcome.ChangedSections, outcome.TotalSections, outcome.SentBytes, size, savedPct, sum[:12])
		case syncModeFullImport:
			stats.FullImported++
			_, _ = fmt.Fprintf(e.out, "[SYNCED] %-24s (gdoc:fast  | %s) sha=%s bytes=%d\n",
				t.ID, outcome.QuotaMode, sum[:12], size)
		case syncModeDocCreate:
			stats.FullImported++
			_, _ = fmt.Fprintf(e.out, "[CREATE] %-24s (gdoc:fast  | %s) drive_id=%s sha=%s bytes=%d\n",
				t.ID, outcome.QuotaMode, t.DriveID, sum[:12], size)
		case syncModeRawCreate:
			stats.RawUpdated++
			_, _ = fmt.Fprintf(e.out, "[CREATE] %-24s (%-10s | %s) drive_id=%s sha=%s bytes=%d\n",
				t.ID, t.Kind, outcome.QuotaMode, t.DriveID, sum[:12], size)
		default:
			stats.RawUpdated++
			_, _ = fmt.Fprintf(e.out, "[SYNCED] %-24s (%-10s | %s) sha=%s bytes=%d\n",
				t.ID, t.Kind, outcome.QuotaMode, sum[:12], size)
		}
	}

	if walDirty {
		if err := saveWALAtomic(e.walPath, wal); err != nil {
			return stats, fmt.Errorf("WAL atomic commit failed after section backfill: %w", err)
		}
	}

	if dryRun {
		_, _ = fmt.Fprintf(e.out, "[DRY-RUN] done: drifted=%d unchanged=%d missing=%d\n",
			stats.Drifted, stats.Unchanged, stats.Missing)
	} else {
		_, _ = fmt.Fprintf(e.out, "[SYNC] done: published=%d (delta=%d full_doc=%d raw=%d) backfilled=%d unchanged=%d retries=%d missing=%d failed=%d sent_bytes=%d corpus_bytes=%d\n",
			stats.Published, stats.DeltaPatched, stats.FullImported, stats.RawUpdated, stats.Backfilled, stats.Unchanged, stats.Retries, stats.Missing, stats.Failed, stats.SentBytes, stats.CorpusBytes)
	}
	return stats, nil
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Offline 4-Section Deterministic Self-Test Harness & Manifest Integrity Gate )
// =============================================================================

func runSelfTest(realRepoRoot string, realManifestPath string, out io.Writer) error {
	tmpRoot, err := os.MkdirTemp("", "omni-drive-bridge-selftest-*")
	if err != nil {
		return fmt.Errorf("mkdirtemp: %w", err)
	}
	defer os.RemoveAll(tmpRoot)

	// Prepare 6 synthetic files sized strictly ascending (t1 < t2 < t3 < t4 < t5 < t6)
	// so Shortest-Job-First runs t1_doc -> t2_manifest -> t3_grammar -> t4_links -> t5_pending -> t6_pending_doc.
	files := map[string]string{
		"pack/01.md":                        "# Pack 01\nhi\n",
		"pack/KNOWLEDGE_PACK_MANIFEST.json": "{\"coordinate\":\"0.2.0-dev\",\"pack_count\":7}\n",
		"lang/GRAMMAR.md":                   "# Grammar\nA <--! B\n# Balanced ternary rule specs\n",
		"links/README.md":                   "# Links\nstatic raw github urls for atlas index and sync\n",
		"links/batch_new_p2.txt":            "https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/AGENTS.md\n",
		"pack/06_part02.md":                 "# Pack 06 Part 2\nSplit knowledge pack document validating PENDING_CREATE Google Doc import-md --folder support.\n",
	}
	for rel, body := range files {
		full := filepath.Join(tmpRoot, filepath.FromSlash(rel))
		if err := os.MkdirAll(filepath.Dir(full), 0o755); err != nil {
			return err
		}
		if err := os.WriteFile(full, []byte(body), 0o644); err != nil {
			return err
		}
	}

	synthManifest := bridgeManifest{
		GCPProjectID: "gen-lang-client-0301097218",
		WALRelPath:   "target/wal.json",
		Folders:      map[string]string{"bridge_root": "ROOT_FAKE"},
		Targets: []bridgeTarget{
			{ID: "t1_doc", Group: "knowledge_docs", Kind: kindGDoc, LocalPath: "pack/01.md", DriveID: "DOC_1", Title: "Pack 01"},
			{ID: "t2_manifest", Group: "knowledge_raw", Kind: kindGDriveRaw, LocalPath: "pack/KNOWLEDGE_PACK_MANIFEST.json", DriveID: "RAW_MAN"},
			{ID: "t3_grammar", Group: "lang_ref_docs", Kind: kindGDoc, LocalPath: "lang/GRAMMAR.md", DriveID: "DOC_G", Title: "GRAMMAR"},
			{ID: "t4_links", Group: "links_root", Kind: kindGDriveRaw, LocalPath: "links/README.md", DriveID: "RAW_L"},
			{ID: "t5_pending", Group: "links_batches", Kind: kindGDriveRaw, LocalPath: "links/batch_new_p2.txt", DriveID: pendingCreateDriveID, ParentFolderID: "FLD_BATCHES"},
			{ID: "t6_pending_doc", Group: "knowledge_docs", Kind: kindGDoc, LocalPath: "pack/06_part02.md", DriveID: pendingCreateDriveID, ParentFolderID: "FLD_DOCS", Title: "Pack 06 Part 2"},
		},
	}
	synthManifestPath := filepath.Join(tmpRoot, "manifest.json")
	if err := saveManifestAtomic(synthManifestPath, synthManifest); err != nil {
		return err
	}

	// Section 1 + 2 + 3: Mock runner testing:
	// - gdrive dedicated quota succeeds while gdocs returns SERVICE_DISABLED -> clean per-tool fallback;
	// - mid-flight hard failure on t2_manifest (first pass) preserves t1_doc in WAL;
	// - resume pass simulates 403 RATE_LIMIT_EXCEEDED once on t3_grammar, retries and succeeds,
	//   and auto-creates t5_pending (NEW_RAW_55555) & t6_pending_doc (NEW_DOC_66666) persisting manifest.json;
	// - third pass proves 0-upload idempotency including KNOWLEDGE_PACK_MANIFEST.json.
	failT2Once := true
	rateLimitT3Once := true
	var calls []string
	var gdriveSawQuota, gdocsSawNoQuota, sawPendingUpload, sawPendingDocCreate bool

	mockRunner := func(_ string, name string, args ...string) (string, error) {
		joined := name + " " + strings.Join(args, " ")
		calls = append(calls, joined)
		if name == "gdrive" && len(args) >= 2 && args[0] == "readonly" {
			return "Name: BigHouse_Living_Bridge\n", nil
		}
		if name == "gdocs" && len(args) >= 2 && args[0] == "readonly" {
			return "Error 403: Google Docs API has not been used in project gen-lang-client-0301097218 before or it is disabled", errors.New("exit 1")
		}
		if name == "gdrive" && len(args) >= 3 && args[0] == "mutate" {
			if strings.Contains(joined, "--quota_project_id=gen-lang-client-0301097218") {
				gdriveSawQuota = true
			}
			if args[1] == "upload" && strings.Contains(joined, "--parent FLD_BATCHES") {
				sawPendingUpload = true
				return `{"id":"NEW_RAW_55555"}`, nil
			}
			if args[2] == "RAW_MAN" && failT2Once {
				failT2Once = false
				return "simulated power interrupt", errors.New("sigint")
			}
			return "updated ok", nil
		}
		if name == "gdocs" && len(args) >= 3 && args[0] == "mutate" {
			if !strings.Contains(joined, "--project=") {
				gdocsSawNoQuota = true
			}
			if strings.Contains(joined, "--folder FLD_DOCS") && strings.Contains(joined, "--json") {
				sawPendingDocCreate = true
				return `{"documentId":"NEW_DOC_66666"}`, nil
			}
			if strings.Contains(joined, "--update DOC_G") && rateLimitT3Once {
				rateLimitT3Once = false
				return "googleapi: Error 403: RATE_LIMIT_EXCEEDED", errors.New("exit 1")
			}
			return "imported ok", nil
		}
		return "", fmt.Errorf("unexpected mock cmd: %s", joined)
	}

	var logBuf strings.Builder
	eng := &syncEngine{
		repoRoot:     tmpRoot,
		manifestPath: synthManifestPath,
		manifest:     synthManifest,
		walPath:      filepath.Join(tmpRoot, "target", "wal.json"),
		runner:       mockRunner,
		sleepFn:      func(_ time.Duration) {},
		backoffs:     []time.Duration{time.Millisecond, time.Millisecond, time.Millisecond},
		maxRetries:   4,
		out:          &logBuf,
		errOut:       &logBuf,
	}

	// Pass 1: Expect interrupt at t2_manifest after committing t1_doc.
	st1, err := eng.runSync("all", false, true, false, false, synthManifest.GCPProjectID)
	if err == nil || st1.Published != 1 {
		return fmt.Errorf("[SEC 2] expected interrupt after 1 commit, got pub=%d err=%v", st1.Published, err)
	}
	wal1, err := loadWAL(eng.walPath, synthManifest.GCPProjectID)
	if err != nil || len(wal1.Targets) != 1 || wal1.Targets["t1_doc"].SHA256 == "" {
		return fmt.Errorf("[SEC 2] WAL after interrupt mismatch: %+v err=%v", wal1.Targets, err)
	}

	// Pass 2: Resume strictly skips t1_doc, commits t2..t6, retries 403 once on t3_grammar,
	// and mints NEW_RAW_55555 & NEW_DOC_66666 into manifest.json for t5_pending & t6_pending_doc.
	st2, err := eng.runSync("all", false, true, false, false, synthManifest.GCPProjectID)
	if err != nil || st2.Unchanged != 1 || st2.Published != 5 || st2.Retries != 1 {
		return fmt.Errorf("[SEC 3] resume mismatch: st=%+v err=%v", st2, err)
	}
	if !gdriveSawQuota || !gdocsSawNoQuota || !sawPendingUpload || !sawPendingDocCreate {
		return fmt.Errorf("[SEC 3] per-tool quota/pending-create failed: gdrive=%v gdocs=%v pendingRaw=%v pendingDoc=%v", gdriveSawQuota, gdocsSawNoQuota, sawPendingUpload, sawPendingDocCreate)
	}
	reloadedM, err := loadManifest(synthManifestPath)
	if err != nil || reloadedM.Targets[4].DriveID != "NEW_RAW_55555" || reloadedM.Targets[5].DriveID != "NEW_DOC_66666" {
		return fmt.Errorf("[SEC 3] PENDING_CREATE DriveID not persisted to manifest: %+v err=%v", reloadedM.Targets, err)
	}

	// Pass 3: Full idempotency (0 uploads AND 0 remote calls via pre-network WAL fast-path).
	beforeCalls := len(calls)
	st3, err := eng.runSync("all", false, true, false, false, synthManifest.GCPProjectID)
	if err != nil || st3.Published != 0 || st3.Unchanged != 6 {
		return fmt.Errorf("[SEC 1] idempotency pass mismatch: st=%+v err=%v", st3, err)
	}
	if len(calls) != beforeCalls {
		return fmt.Errorf("[SEC 1] expected 0 remote calls on 0-drift sync, got %d: %v", len(calls)-beforeCalls, calls[beforeCalls:])
	}

	// Section 4: Real manifest structural, repo-path & 1:1 .links/batches check.
	realM, err := loadManifest(realManifestPath)
	if err != nil {
		return fmt.Errorf("[SEC 4] real manifest load failed: %w", err)
	}
	if len(realM.Targets) != expectedTargets {
		return fmt.Errorf("[SEC 4] expected %d targets in %s, got %d", expectedTargets, realManifestPath, len(realM.Targets))
	}
	seenIDs := make(map[string]bool, len(realM.Targets))
	seenDrivePairs := make(map[string]bool, len(realM.Targets))
	seenLocalPaths := make(map[string]bool, len(realM.Targets))
	hasManifestTarget := false
	for _, t := range realM.Targets {
		if strings.TrimSpace(t.ID) == "" || strings.TrimSpace(t.DriveID) == "" || strings.TrimSpace(t.LocalPath) == "" {
			return fmt.Errorf("[SEC 4] incomplete target entry: %+v", t)
		}
		if seenIDs[t.ID] {
			return fmt.Errorf("[SEC 4] duplicate target ID: %s", t.ID)
		}
		seenIDs[t.ID] = true
		seenLocalPaths[filepath.ToSlash(t.LocalPath)] = true
		if t.DriveID == pendingCreateDriveID {
			if (t.Kind != kindGDriveRaw && t.Kind != kindGDoc) || strings.TrimSpace(t.ParentFolderID) == "" {
				return fmt.Errorf("[SEC 4] %s requires kind=%s|%s and parent_folder_id on %s", pendingCreateDriveID, kindGDriveRaw, kindGDoc, t.ID)
			}
		} else {
			pairKey := t.Kind + ":" + t.DriveID
			if seenDrivePairs[pairKey] {
				return fmt.Errorf("[SEC 4] duplicate Drive ID in kind: %s", pairKey)
			}
			seenDrivePairs[pairKey] = true
		}
		if t.Kind != kindGDoc && t.Kind != kindGDriveRaw {
			return fmt.Errorf("[SEC 4] invalid kind %q on %s", t.Kind, t.ID)
		}
		if t.Kind == kindGDoc && strings.TrimSpace(t.Title) == "" {
			return fmt.Errorf("[SEC 4] missing gdoc title on %s", t.ID)
		}
		if strings.HasSuffix(t.LocalPath, "KNOWLEDGE_PACK_MANIFEST.json") {
			hasManifestTarget = true
		}
		// Non-generated tracked files (.agents/ and .links/) must exist on disk.
		if !strings.HasPrefix(t.LocalPath, "omnicode/target/") {
			abs := filepath.Join(realRepoRoot, filepath.FromSlash(t.LocalPath))
			if _, err := os.Stat(abs); err != nil {
				return fmt.Errorf("[SEC 4] tracked local_path missing on disk for %s: %s", t.ID, t.LocalPath)
			}
		}
	}
	if !hasManifestTarget {
		return fmt.Errorf("[SEC 4] KNOWLEDGE_PACK_MANIFEST.json missing from targets manifest")
	}
	// Verify 1:1 that every .links/batches/*.txt file on disk is registered in drive_bridge_targets.json.
	batchesDir := filepath.Join(realRepoRoot, ".links", "batches")
	if bEntries, bErr := os.ReadDir(batchesDir); bErr == nil {
		for _, be := range bEntries {
			if be.IsDir() || !strings.HasSuffix(be.Name(), ".txt") {
				continue
			}
			relBatch := ".links/batches/" + be.Name()
			if !seenLocalPaths[relBatch] {
				return fmt.Errorf("[SEC 4] .links batch on disk missing from drive_bridge_targets.json: %s", relBatch)
			}
		}
	}

	// Section 5: Offline pull-inbox mirror idempotency & already-staged deduplication.
	sweepTmp := filepath.Join(tmpRoot, "sweep_inbox")
	activeTmp := filepath.Join(tmpRoot, "active_scratch")
	if err := os.MkdirAll(sweepTmp, 0o755); err != nil {
		return err
	}
	if err := os.MkdirAll(activeTmp, 0o755); err != nil {
		return err
	}
	if err := os.WriteFile(filepath.Join(sweepTmp, "INDEX.md"), []byte("# Index\n"), 0o644); err != nil {
		return err
	}
	if err := os.WriteFile(filepath.Join(sweepTmp, "2026-12-17-capture-alpha-1a2b3c4d.md"), []byte("# Alpha\n"), 0o644); err != nil {
		return err
	}
	if err := os.WriteFile(filepath.Join(sweepTmp, "2026-12-17-capture-beta-9z8y7x6w.md"), []byte("# Beta\n"), 0o644); err != nil {
		return err
	}
	if err := os.WriteFile(filepath.Join(activeTmp, "2026-12-17_already_beta.md"), []byte("Source: 9z8y7x6w\n"), 0o644); err != nil {
		return err
	}
	var pullLog strings.Builder
	pst1, err := mirrorSweptInbox(sweepTmp, activeTmp, false, &pullLog)
	if err != nil || pst1.SweptFiles != 2 || pst1.Mirrored != 1 || pst1.AlreadyStaged != 1 {
		return fmt.Errorf("[SEC 5] pull-inbox mirror pass 1 mismatch: st=%+v err=%v", pst1, err)
	}
	pst2, err := mirrorSweptInbox(sweepTmp, activeTmp, false, &pullLog)
	if err != nil || pst2.Mirrored != 0 || pst2.Unchanged != 1 || pst2.AlreadyStaged != 1 {
		return fmt.Errorf("[SEC 5] pull-inbox mirror pass 2 idempotency mismatch: st=%+v err=%v", pst2, err)
	}

	// Section 6: Offline push-outbox create -> idempotent skip -> update-in-place.
	outboxDir := filepath.Join(tmpRoot, "omnicode", "target", "companion_airlock")
	if err := os.MkdirAll(outboxDir, 0o755); err != nil {
		return err
	}
	outboxSrc := filepath.Join(outboxDir, "PC_TO_PHONE_OUTBOX_LIVE.md")
	if err := os.WriteFile(outboxSrc, []byte("# Outbox v1\n"), 0o644); err != nil {
		return err
	}
	var outboxUploads, outboxUpdates, docCreates, docUpdates int
	var outboxGDocsSawQuota bool
	outboxRunner := func(_ string, name string, args ...string) (string, error) {
		joined := name + " " + strings.Join(args, " ")
		if name == "gdrive" && strings.Contains(joined, "readonly info") {
			return "Name: BigHouse_Living_Bridge\n", nil
		}
		if name == "gdocs" && strings.Contains(joined, "readonly info") {
			return "Title: Pack 01\n", nil
		}
		if name == "gdrive" && strings.Contains(joined, "readonly ls") {
			return `[]`, nil
		}
		if name == "gdrive" && strings.Contains(joined, "mutate mkdir") {
			return "Created folder: Mobile_Outbox (ID: FLD_OUTBOX_12345)\n", nil
		}
		if name == "gdrive" && strings.Contains(joined, "mutate upload") {
			outboxUploads++
			return "Uploaded file: 01_PC_to_Phone_Outbox_Live.md (ID: FILE_OUTBOX_12345)\n", nil
		}
		if name == "gdrive" && strings.Contains(joined, "mutate update") {
			outboxUpdates++
			return `{"id":"FILE_OUTBOX_12345"}`, nil
		}
		if name == "gdocs" && strings.Contains(joined, "mutate import-md") {
			if strings.Contains(joined, "--project="+synthManifest.GCPProjectID) {
				outboxGDocsSawQuota = true
			}
			if strings.Contains(joined, "--update") {
				docUpdates++
				return `{"documentId":"DOC_SIGNAL_12345"}`, nil
			}
			docCreates++
			return `{"documentId":"DOC_SIGNAL_12345"}`, nil
		}
		return "", fmt.Errorf("unexpected outbox mock cmd: %s", joined)
	}
	var outboxLog strings.Builder
	obEng := &syncEngine{
		repoRoot:   tmpRoot,
		manifest:   synthManifest,
		walPath:    filepath.Join(tmpRoot, "target", "wal.json"),
		runner:     outboxRunner,
		sleepFn:    func(_ time.Duration) {},
		backoffs:   []time.Duration{time.Millisecond},
		maxRetries: 2,
		out:        &outboxLog,
		errOut:     &outboxLog,
	}
	if _, err := obEng.runPushOutbox(false, false, synthManifest.GCPProjectID); err != nil || outboxUploads != 1 || outboxUpdates != 0 || docCreates != 1 || docUpdates != 0 || !outboxGDocsSawQuota {
		return fmt.Errorf("[SEC 6] push-outbox pass 1 create failed: uploads=%d updates=%d docCreates=%d docUpdates=%d gdocsQuota=%t err=%v", outboxUploads, outboxUpdates, docCreates, docUpdates, outboxGDocsSawQuota, err)
	}
	if _, err := obEng.runPushOutbox(false, false, synthManifest.GCPProjectID); err != nil || outboxUploads != 1 || outboxUpdates != 0 || docCreates != 1 || docUpdates != 0 {
		return fmt.Errorf("[SEC 6] push-outbox pass 2 idempotency failed: uploads=%d updates=%d docCreates=%d docUpdates=%d err=%v", outboxUploads, outboxUpdates, docCreates, docUpdates, err)
	}
	if err := os.WriteFile(outboxSrc, []byte("# Outbox v2\n"), 0o644); err != nil {
		return err
	}
	if _, err := obEng.runPushOutbox(false, false, synthManifest.GCPProjectID); err != nil || outboxUploads != 1 || outboxUpdates != 1 || docCreates != 1 || docUpdates != 1 {
		return fmt.Errorf("[SEC 6] push-outbox pass 3 in-place update failed: uploads=%d updates=%d docCreates=%d docUpdates=%d err=%v", outboxUploads, outboxUpdates, docCreates, docUpdates, err)
	}

	// Section 7: Markdown section parser (HTML comments + code-fence immunity,
	// code-span heading normalization) & LCS bottom-up diff compiler (>85% savings).
	bigBody := strings.Repeat("Verified sovereign systems line for incremental section testing.\n", 80)
	kpSampleV1 := strings.Join([]string{
		"# OmniCode Knowledge Packet: Test Plans",
		"",
		"- **Category:** `plans_and_offshoots`",
		"- **Coordinate:** `v0.1.3-dev`",
		"",
		"---",
		"",
		"<!--",
		"## Source: `should_be_ignored_inside_html_comment.md`",
		"-->",
		"",
		"## Source: `agents/plans/alpha_plan.md`",
		"",
		"```markdown",
		"## Source: `fake_heading_inside_code_fence.md`",
		"```",
		"",
		bigBody,
		"---",
		"",
		"## Source: `agents/plans/beta_plan.md`",
		"",
		"Beta original line.",
		"",
		"---",
		"",
		"## Source: `agents/plans/gamma_plan.md`",
		"",
		bigBody,
		"---",
		"",
		"## Source: `agents/plans/delta_plan.md`",
		"",
		bigBody,
		"---",
		"",
	}, "\n")
	pV1 := parseMarkdownSections(kpSampleV1)
	if !pV1.IsKnowledgePack || !pV1.Sectionable || len(pV1.Sections) != 4 {
		return fmt.Errorf("[SEC 7] KP parse mismatch: isKP=%v sectionable=%v len=%d", pV1.IsKnowledgePack, pV1.Sectionable, len(pV1.Sections))
	}
	if pV1.Sections[0].Key != "Source: agents/plans/alpha_plan.md" || pV1.Sections[3].Key != "Source: agents/plans/delta_plan.md" {
		return fmt.Errorf("[SEC 7] code-span heading normalization failed: %q / %q", pV1.Sections[0].Key, pV1.Sections[3].Key)
	}
	// Verify single-file H2 heading normalization with code spans, links & bold.
	if got := normalizeHeadingKey("5. **Polarity**, [T4 Lattice](x.md) and `(1:NULL)` _Singularity_"); got != "5. Polarity, T4 Lattice and (1:NULL) Singularity" {
		return fmt.Errorf("[SEC 7] normalizeHeadingKey mismatch: got %q", got)
	}
	kpSampleV2 := strings.Replace(kpSampleV1, "Beta original line.", "Beta updated incrementally!", 1) +
		"## Source: `agents/plans/epsilon_plan.md`\n\nAppended tail section.\n\n---\n"
	pV2 := parseMarkdownSections(kpSampleV2)
	if len(pV2.Sections) != 5 {
		return fmt.Errorf("[SEC 7] KP v2 expected 5 sections, got %d", len(pV2.Sections))
	}
	synthRemote := []gdocStructureEl{
		{Index: 1, Type: "HEADING", Level: 1, Text: "OmniCode Knowledge Packet: Test Plans", StartIndex: 1, EndIndex: 40},
		{Index: 2, Type: "HEADING", Level: 2, Text: "Source: agents/plans/alpha_plan.md", StartIndex: 100, EndIndex: 140},
		{Index: 3, Type: "HEADING", Level: 2, Text: "Source: agents/plans/beta_plan.md", StartIndex: 5200, EndIndex: 5240},
		{Index: 4, Type: "HEADING", Level: 2, Text: "Source: agents/plans/gamma_plan.md", StartIndex: 5400, EndIndex: 5440},
		{Index: 5, Type: "HEADING", Level: 2, Text: "Source: agents/plans/delta_plan.md", StartIndex: 10500, EndIndex: 10540},
		{Index: 6, Type: "HORIZONTAL_RULE", Text: "---", StartIndex: 15600, EndIndex: 15602},
	}
	rAnchors, docEnd := extractRemoteSectionAnchors(synthRemote, true)
	spans, sentBytes, chSecs, ok := buildSectionDiffSpans(toWALSections(pV1.Sections), pV2.Sections, rAnchors, docEnd)
	if !ok || len(spans) != 2 || chSecs != 2 {
		return fmt.Errorf("[SEC 7] diff spans mismatch: ok=%v spans=%d chSecs=%d", ok, len(spans), chSecs)
	}
	// Bottom-up order: tail append (InsertAt=15601) must precede middle replace (InsertAt=5200).
	if spans[0].InsertAt <= spans[1].InsertAt || spans[0].InsertAt != 15601 || spans[1].InsertAt != 5200 {
		return fmt.Errorf("[SEC 7] bottom-up ordering failed: span0=%+v span1=%+v", spans[0], spans[1])
	}
	if sentBytes*6 >= int64(len(kpSampleV2)) {
		return fmt.Errorf("[SEC 7] expected >85%% payload savings, got sent=%d/%d", sentBytes, len(kpSampleV2))
	}
	compiledOps := compileSectionBatchOps(spans)
	if len(compiledOps) != 3 || compiledOps[0].Op != "markdown" || compiledOps[1].Op != "delete-range" || compiledOps[2].Op != "markdown" {
		return fmt.Errorf("[SEC 7] compiled batch ops mismatch: %+v", compiledOps)
	}
	// Verify sanitizeMarkdownForGDocsBatch neutralizes diagram fences & HTML comments
	// while keeping diagram source and nested markdown-fence examples verbatim.
	dirtyBatchMD := strings.Join([]string{
		"<!--",
		"========================================",
		"BLOCK 1: METADATA BLOCK",
		"========================================",
		"-->",
		"## Source: `agents/plans/example.md`",
		"",
		"```mermaid",
		"flowchart LR",
		"    A --> B",
		"```",
		"",
		"```dot",
		"digraph G { A -> B; }",
		"```",
		"",
		"```graphviz",
		"graph H { X -- Y; }",
		"```",
		"",
		"```sequence-diagram",
		"Alice->Bob: Hi",
		"```",
		"",
		"$$",
		"E = mc^2",
		"$$",
		"",
		"~~~~markdown",
		"```mermaid",
		"nested_example_stays_untouched",
		"```",
		"~~~~",
		"",
	}, "\n")
	sanitized := sanitizeMarkdownForGDocsBatch(dirtyBatchMD)
	if strings.Contains(sanitized, "BLOCK 1: METADATA BLOCK") || strings.Contains(sanitized, "<!--") {
		return fmt.Errorf("[SEC 7] HTML comment leaked into batch markdown: %s", sanitized)
	}
	if strings.Contains(sanitized, "```dot\n") || strings.Contains(sanitized, "```graphviz\n") || strings.Contains(sanitized, "```sequence-diagram\n") {
		return fmt.Errorf("[SEC 7] diagram fence tag not neutralized: %s", sanitized)
	}
	if !strings.Contains(sanitized, "flowchart LR\n    A --> B\n") || !strings.Contains(sanitized, "```text\nE = mc^2\n```") {
		return fmt.Errorf("[SEC 7] diagram/math source lost during sanitization: %s", sanitized)
	}
	if !strings.Contains(sanitized, "~~~~markdown\n```mermaid\nnested_example_stays_untouched\n```\n~~~~") {
		return fmt.Errorf("[SEC 7] outer nested markdown fence was altered: %s", sanitized)
	}

	// Section 8: End-to-end mocked delta_batch + post-verify + mismatch auto-heal fallback.
	deltaDocPath := filepath.Join(tmpRoot, "pack", "delta_kp.md")
	if err := os.WriteFile(deltaDocPath, []byte(kpSampleV1), 0o644); err != nil {
		return err
	}
	deltaManifest := bridgeManifest{
		GCPProjectID: "gen-lang-client-0301097218",
		WALRelPath:   "target/delta_wal.json",
		Folders:      map[string]string{"bridge_root": "ROOT_FAKE"},
		Targets: []bridgeTarget{
			{ID: "kp_delta", Group: "knowledge_docs", Kind: kindGDoc, LocalPath: "pack/delta_kp.md", DriveID: "DOC_DELTA", Title: "Delta KP"},
		},
	}
	remoteLiveEls := synthRemote
	var deltaBatchCalls, deltaFullImportCalls int
	var sawLosslessFlags, sawNoAutoFitBatch bool
	deltaRunner := func(_ string, name string, args ...string) (string, error) {
		joined := name + " " + strings.Join(args, " ")
		if name == "gdrive" && strings.Contains(joined, "readonly info") {
			return "Name: BigHouse_Living_Bridge\n", nil
		}
		if name == "gdocs" && strings.Contains(joined, "readonly info") {
			return "Title: Delta KP\n", nil
		}
		if name == "gdocs" && strings.Contains(joined, "readonly structure") {
			rawJSON, _ := json.Marshal(remoteLiveEls)
			return string(rawJSON), nil
		}
		if name == "gdocs" && strings.Contains(joined, "mutate batch") {
			deltaBatchCalls++
			if strings.Contains(joined, "--auto-fit-tables=false") {
				sawNoAutoFitBatch = true
			}
			// Simulate remote Doc updating to 5 headings (including epsilon).
			remoteLiveEls = append(append([]gdocStructureEl{}, synthRemote[:5]...),
				gdocStructureEl{Index: 6, Type: "HEADING", Level: 2, Text: "Source: agents/plans/epsilon_plan.md", StartIndex: 15602, EndIndex: 15645},
				gdocStructureEl{Index: 7, Type: "HORIZONTAL_RULE", Text: "---", StartIndex: 15700, EndIndex: 15702},
			)
			return "Batch executed ok", nil
		}
		if name == "gdocs" && strings.Contains(joined, "mutate import-md") {
			deltaFullImportCalls++
			if strings.Contains(joined, "--render-diagrams=false") &&
				strings.Contains(joined, "--render-math=false") &&
				strings.Contains(joined, "--auto-fit-tables=false") &&
				strings.Contains(joined, "--polish-layout=false") {
				sawLosslessFlags = true
			}
			return "imported ok", nil
		}
		return "", fmt.Errorf("unexpected delta mock cmd: %s", joined)
	}
	var deltaLog strings.Builder
	deltaEng := &syncEngine{
		repoRoot:   tmpRoot,
		manifest:   deltaManifest,
		walPath:    filepath.Join(tmpRoot, "target", "delta_wal.json"),
		runner:     deltaRunner,
		sleepFn:    func(_ time.Duration) {},
		backoffs:   []time.Duration{time.Millisecond},
		maxRetries: 2,
		out:        &deltaLog,
		errOut:     &deltaLog,
	}
	// Pass 8A: Initial fast lossless import populates WAL Sections.
	st8a, err := deltaEng.runSync("all", false, true, false, false, deltaManifest.GCPProjectID)
	if err != nil || st8a.FullImported != 1 || !sawLosslessFlags {
		return fmt.Errorf("[SEC 8] initial fast import failed: st=%+v lossless=%v err=%v", st8a, sawLosslessFlags, err)
	}
	// Pass 8B: Small edit triggers delta_batch with 0 import-md calls.
	if err := os.WriteFile(deltaDocPath, []byte(kpSampleV2), 0o644); err != nil {
		return err
	}
	st8b, err := deltaEng.runSync("all", false, true, false, false, deltaManifest.GCPProjectID)
	if err != nil || st8b.DeltaPatched != 1 || deltaBatchCalls != 1 || deltaFullImportCalls != 1 || !sawNoAutoFitBatch {
		return fmt.Errorf("[SEC 8] delta_batch pass failed: st=%+v batch=%d full=%d noAutoFit=%v err=%v log=%s",
			st8b, deltaBatchCalls, deltaFullImportCalls, sawNoAutoFitBatch, err, deltaLog.String())
	}
	// Pass 8C: External heading scramble triggers automatic self-healing fallback to fast import-md.
	remoteLiveEls = []gdocStructureEl{
		{Index: 1, Type: "HEADING", Level: 2, Text: "Source: manually_renamed_outside_bridge.md", StartIndex: 100, EndIndex: 150},
		{Index: 2, Type: "HORIZONTAL_RULE", Text: "---", StartIndex: 200, EndIndex: 202},
	}
	kpSampleV3 := strings.Replace(kpSampleV2, "Beta updated incrementally!", "Beta v3 after external drift", 1)
	if err := os.WriteFile(deltaDocPath, []byte(kpSampleV3), 0o644); err != nil {
		return err
	}
	st8c, err := deltaEng.runSync("all", false, true, false, false, deltaManifest.GCPProjectID)
	if err != nil || st8c.FullImported != 1 || deltaFullImportCalls != 2 {
		return fmt.Errorf("[SEC 8] mismatch auto-heal fallback failed: st=%+v full=%d err=%v", st8c, deltaFullImportCalls, err)
	}

	// Section 9: Hang-up & caching wisdom (PGID timeout kill, >32 KiB delta cap,
	// WAL QuotaCache TTL reuse across drifted runs, and Shortest-Job-First upload order).
	// 9A: Bounded PGID subprocess timeout kills child process group within < 1s.
	pgidStart := time.Now()
	boundedRunner := newBoundedCmdRunner(150 * time.Millisecond)
	_, timeoutErr := boundedRunner(tmpRoot, "sh", "-c", "sleep 30")
	pgidElapsed := time.Since(pgidStart)
	if !errors.Is(timeoutErr, context.DeadlineExceeded) || pgidElapsed > 2*time.Second {
		return fmt.Errorf("[SEC 9A] bounded PGID timeout failed: err=%v elapsed=%s", timeoutErr, pgidElapsed)
	}

	// 9B: >32 KiB single-section edit (<50% of doc) skips gdocs mutate batch -> import-md.
	largePad := strings.Repeat("Sovereign bedrock architectural invariant telemetry record line.\n", 650) // ~41 KiB
	hugeDocV1 := strings.Join([]string{
		"# OmniCode Knowledge Packet: Huge Test",
		"",
		"- **Category:** `plans_and_offshoots`",
		"- **Coordinate:** `v0.2.0-dev`",
		"",
		"---",
		"",
		"## Source: `agents/plans/sec_a.md`",
		"",
		largePad,
		"---",
		"",
		"## Source: `agents/plans/sec_b.md`",
		"",
		"Small initial B.",
		"",
		"---",
		"",
		"## Source: `agents/plans/sec_c.md`",
		"",
		largePad,
		"---",
		"",
		"## Source: `agents/plans/sec_d.md`",
		"",
		largePad,
		"---",
		"",
	}, "\n")
	hugeDocV2 := strings.Replace(hugeDocV1, "Small initial B.", largePad, 1)
	hugeDocPath := filepath.Join(tmpRoot, "pack", "huge_delta.md")
	if err := os.WriteFile(hugeDocPath, []byte(hugeDocV1), 0o644); err != nil {
		return err
	}
	hugeRemote := []gdocStructureEl{
		{Index: 1, Type: "HEADING", Level: 1, Text: "OmniCode Knowledge Packet: Huge Test", StartIndex: 1, EndIndex: 40},
		{Index: 2, Type: "HEADING", Level: 2, Text: "Source: agents/plans/sec_a.md", StartIndex: 100, EndIndex: 135},
		{Index: 3, Type: "HEADING", Level: 2, Text: "Source: agents/plans/sec_b.md", StartIndex: 42000, EndIndex: 42035},
		{Index: 4, Type: "HEADING", Level: 2, Text: "Source: agents/plans/sec_c.md", StartIndex: 42100, EndIndex: 42135},
		{Index: 5, Type: "HEADING", Level: 2, Text: "Source: agents/plans/sec_d.md", StartIndex: 84000, EndIndex: 84035},
		{Index: 6, Type: "HORIZONTAL_RULE", Text: "---", StartIndex: 126000, EndIndex: 126002},
	}
	var sec9BatchCalls, sec9ImportCalls, sec9ReadonlyInfoCalls int
	var sec9UploadOrder []string
	sec9SmallPath := filepath.Join(tmpRoot, "pack", "sjf_small.txt")
	sec9LargePath := filepath.Join(tmpRoot, "pack", "sjf_large.txt")
	if err := os.WriteFile(sec9SmallPath, []byte("small-10B\n"), 0o644); err != nil {
		return err
	}
	if err := os.WriteFile(sec9LargePath, []byte(strings.Repeat("large-payload-line\n", 30)), 0o644); err != nil {
		return err
	}
	sec9Manifest := bridgeManifest{
		GCPProjectID: "gen-lang-client-0301097218",
		WALRelPath:   "target/sec9_wal.json",
		Folders:      map[string]string{"bridge_root": "ROOT_FAKE"},
		Targets: []bridgeTarget{
			{ID: "large_first_in_manifest", Group: "knowledge_raw", Kind: kindGDriveRaw, LocalPath: "pack/sjf_large.txt", DriveID: "RAW_LARGE"},
			{ID: "small_second_in_manifest", Group: "knowledge_raw", Kind: kindGDriveRaw, LocalPath: "pack/sjf_small.txt", DriveID: "RAW_SMALL"},
			{ID: "huge_doc", Group: "knowledge_docs", Kind: kindGDoc, LocalPath: "pack/huge_delta.md", DriveID: "DOC_HUGE", Title: "Huge KP"},
		},
	}
	sec9Runner := func(_ string, name string, args ...string) (string, error) {
		joined := name + " " + strings.Join(args, " ")
		if strings.Contains(joined, "readonly info") {
			sec9ReadonlyInfoCalls++
			return "OK\n", nil
		}
		if name == "gdocs" && strings.Contains(joined, "readonly structure") {
			rawJSON, _ := json.Marshal(hugeRemote)
			return string(rawJSON), nil
		}
		if name == "gdocs" && strings.Contains(joined, "mutate batch") {
			sec9BatchCalls++
			return "Batch ok", nil
		}
		if name == "gdocs" && strings.Contains(joined, "mutate import-md") {
			sec9ImportCalls++
			sec9UploadOrder = append(sec9UploadOrder, "DOC_HUGE")
			return "imported ok", nil
		}
		if name == "gdrive" && strings.Contains(joined, "mutate update") && len(args) >= 3 {
			sec9UploadOrder = append(sec9UploadOrder, args[2])
			return "updated ok", nil
		}
		return "", fmt.Errorf("unexpected sec9 mock cmd: %s", joined)
	}
	var sec9Log strings.Builder
	sec9Eng := &syncEngine{
		repoRoot:   tmpRoot,
		manifest:   sec9Manifest,
		walPath:    filepath.Join(tmpRoot, "target", "sec9_wal.json"),
		runner:     sec9Runner,
		sleepFn:    func(_ time.Duration) {},
		backoffs:   []time.Duration{time.Millisecond},
		maxRetries: 2,
		out:        &sec9Log,
		errOut:     &sec9Log,
	}
	// Pass 9.1: SJF uploads RAW_SMALL (10B) before RAW_LARGE (570B) before DOC_HUGE (~120KiB).
	st9a, err := sec9Eng.runSync("all", false, true, false, false, sec9Manifest.GCPProjectID)
	if err != nil || st9a.Published != 3 {
		return fmt.Errorf("[SEC 9E] SJF pass 1 failed: st=%+v err=%v", st9a, err)
	}
	if len(sec9UploadOrder) != 3 || sec9UploadOrder[0] != "RAW_SMALL" || sec9UploadOrder[1] != "RAW_LARGE" || sec9UploadOrder[2] != "DOC_HUGE" {
		return fmt.Errorf("[SEC 9E] SJF order mismatch: got %v want [RAW_SMALL RAW_LARGE DOC_HUGE]", sec9UploadOrder)
	}
	if sec9ReadonlyInfoCalls != 2 {
		return fmt.Errorf("[SEC 9D] expected 2 initial quota probes, got %d", sec9ReadonlyInfoCalls)
	}
	// Pass 9.2: Edit huge_doc (>32 KiB section change) -> QuotaCache skips repeat readonly probes
	// AND >32 KiB cap skips mutate batch directly into import-md!
	if err := os.WriteFile(hugeDocPath, []byte(hugeDocV2), 0o644); err != nil {
		return err
	}
	st9b, err := sec9Eng.runSync("all", false, true, false, false, sec9Manifest.GCPProjectID)
	if err != nil || st9b.FullImported != 1 || sec9BatchCalls != 0 || sec9ImportCalls != 2 {
		return fmt.Errorf("[SEC 9B] >32KiB delta cap failed: st=%+v batch=%d import=%d err=%v log=%s",
			st9b, sec9BatchCalls, sec9ImportCalls, err, sec9Log.String())
	}
	if sec9ReadonlyInfoCalls != 2 {
		return fmt.Errorf("[SEC 9D] WAL QuotaCache did not reuse quota probe (calls=%d want=2)", sec9ReadonlyInfoCalls)
	}

	_, _ = fmt.Fprintf(out, "[SELF-TEST] PASS 9/9 (idempotent=0-calls, wal-ratchet=1->5, pending-create=OK, retry-403+per-tool-quota=OK, manifest=%d/%d targets, pull-inbox=OK, push-outbox=OK, section-parser+lcs-diff=OK, delta-batch+auto-heal=OK, pgid-timeout+32KiB-cap+quota-cache+sjf=OK)\n",
		len(realM.Targets), expectedTargets)
	return nil
}

type pullInboxStats struct {
	SweptFiles     int
	Mirrored       int
	Unchanged      int
	AlreadyStaged  int
	ExtractedFiles int
	DestPaths      []string
}

func sanitizeInboxFilename(name string) string {
	base := strings.TrimSuffix(filepath.Base(name), filepath.Ext(name))
	var b strings.Builder
	prevUnderscore := false
	for _, r := range strings.ToLower(base) {
		isAlnum := (r >= 'a' && r <= 'z') || (r >= '0' && r <= '9')
		if isAlnum {
			b.WriteRune(r)
			prevUnderscore = false
		} else if !prevUnderscore && b.Len() > 0 {
			b.WriteByte('_')
			prevUnderscore = true
		}
	}
	slug := strings.Trim(b.String(), "_")
	if slug == "" {
		slug = "capture"
	}
	if !strings.HasPrefix(slug, "mobile_inbox_") {
		slug = "mobile_inbox_" + slug
	}
	return slug + ".md"
}

func extractShortDriveToken(fileName string) string {
	base := strings.TrimSuffix(filepath.Base(fileName), filepath.Ext(fileName))
	idx := strings.LastIndexByte(base, '-')
	if idx < 0 || idx+1 >= len(base) {
		return ""
	}
	tok := base[idx+1:]
	if len(tok) >= 7 && len(tok) <= 12 {
		return tok
	}
	return ""
}

func mirrorSweptInbox(sweepDir string, activeDir string, force bool, out io.Writer) (pullInboxStats, error) {
	var st pullInboxStats
	entries, err := os.ReadDir(sweepDir)
	if err != nil {
		if errors.Is(err, os.ErrNotExist) {
			return st, nil
		}
		return st, fmt.Errorf("read sweep dir %s: %w", sweepDir, err)
	}
	if err := os.MkdirAll(activeDir, 0o755); err != nil {
		return st, fmt.Errorf("mkdir %s: %w", activeDir, err)
	}

	// Build a corpus of existing scratchpad contents to avoid duplicating already-triaged captures.
	existingBody := make(map[string]string)
	if activeEntries, err := os.ReadDir(activeDir); err == nil {
		for _, ae := range activeEntries {
			if ae.IsDir() || !strings.HasSuffix(strings.ToLower(ae.Name()), ".md") {
				continue
			}
			if raw, err := os.ReadFile(filepath.Join(activeDir, ae.Name())); err == nil {
				existingBody[ae.Name()] = string(raw)
			}
		}
	}

	sort.Slice(entries, func(i, j int) bool { return entries[i].Name() < entries[j].Name() })
	for _, e := range entries {
		if e.IsDir() {
			continue
		}
		name := e.Name()
		if name == "INDEX.md" || strings.HasPrefix(name, ".") || !strings.HasSuffix(strings.ToLower(name), ".md") {
			continue
		}
		st.SweptFiles++
		srcPath := filepath.Join(sweepDir, name)
		rawBytes, err := os.ReadFile(srcPath)
		if err != nil {
			return st, fmt.Errorf("read swept file %s: %w", srcPath, err)
		}
		destName := sanitizeInboxFilename(name)
		destPath := filepath.Join(activeDir, destName)

		// Skip duplicate if another triaged scratchpad already carries this Drive ID token.
		tok := extractShortDriveToken(name)
		if !force && tok != "" {
			stagedElsewhere := ""
			for exName, exText := range existingBody {
				if exName != destName && strings.Contains(exText, tok) {
					stagedElsewhere = exName
					break
				}
			}
			if stagedElsewhere != "" {
				st.AlreadyStaged++
				_, _ = fmt.Fprintf(out, "  [STAGED] %s (already triaged in %s)\n", name, stagedElsewhere)
				continue
			}
		}

		payload := rawBytes
		if !strings.Contains(string(rawBytes), "Airlock Gate:") {
			hdr := fmt.Sprintf("<!-- Pulled via make bridge-pull | Airlock Gate: 0:AWAIT | Source: %s -->\n\n", name)
			payload = append([]byte(hdr), rawBytes...)
		}
		sum := sha256.Sum256(payload)
		newHex := hex.EncodeToString(sum[:])

		if !force {
			if prev, err := os.ReadFile(destPath); err == nil {
				prevSum := sha256.Sum256(prev)
				if hex.EncodeToString(prevSum[:]) == newHex {
					st.Unchanged++
					st.DestPaths = append(st.DestPaths, destPath)
					_, _ = fmt.Fprintf(out, "  [SAME  ] %s -> %s\n", name, destName)
					continue
				}
			}
		}
		tmpPath := destPath + ".tmp"
		if err := os.WriteFile(tmpPath, payload, 0o644); err != nil {
			return st, fmt.Errorf("write %s: %w", tmpPath, err)
		}
		if err := os.Rename(tmpPath, destPath); err != nil {
			_ = os.Remove(tmpPath)
			return st, fmt.Errorf("rename %s: %w", destPath, err)
		}
		st.Mirrored++
		st.DestPaths = append(st.DestPaths, destPath)
		_, _ = fmt.Fprintf(out, "  [PULL  ] %s -> omnicode/.agents/scratchpads/active/%s\n", name, destName)
	}
	return st, nil
}

func (e *syncEngine) runPullInbox(force bool, offline bool) (pullInboxStats, error) {
	homeDir, err := os.UserHomeDir()
	if err != nil {
		return pullInboxStats{}, fmt.Errorf("resolve home dir: %w", err)
	}
	_, _ = fmt.Fprintln(e.out, "=== Big House Mobile Inbox Pull (0:AWAIT Airlock) ===")
	if !offline {
		agyBridge := filepath.Join(homeDir, ".local", "bin", "agy-bridge")
		if _, statErr := os.Stat(agyBridge); statErr != nil {
			agyBridge = "agy-bridge"
		}
		args := []string{"pull-inbox"}
		if force {
			args = append(args, "--force")
		}
		attempts := e.maxRetries
		if attempts < 1 {
			attempts = 1
		}
		var lastOut string
		var lastErr error
		for attempt := 1; attempt <= attempts; attempt++ {
			outText, runErr := e.runner(e.repoRoot, agyBridge, args...)
			lastOut = outText
			lastErr = runErr
			if runErr == nil {
				if strings.TrimSpace(outText) != "" {
					_, _ = fmt.Fprintln(e.out, strings.TrimSpace(outText))
				}
				break
			}
			if isTransientError(outText, runErr) && attempt < attempts {
				delay := e.backoffDelay(attempt, "pull_inbox")
				_, _ = fmt.Fprintf(e.out, "[RETRY %d/%d] agy-bridge pull-inbox hit transient quota/network error; waiting %s\n",
					attempt, attempts-1, delay)
				e.sleepFn(delay)
				continue
			}
			break
		}
		if lastErr != nil {
			if strings.TrimSpace(lastOut) != "" {
				_, _ = fmt.Fprintln(e.errOut, strings.TrimSpace(lastOut))
			}
			return pullInboxStats{}, fmt.Errorf("agy-bridge pull-inbox failed: %w", lastErr)
		}
	} else {
		_, _ = fmt.Fprintln(e.out, "  [OFFLINE] Skipping remote agy-bridge pull-inbox; mirroring cached handoffs/mobile-inbox/")
	}

	sweepDir := filepath.Join(homeDir, ".gemini", "config", "handoffs", "mobile-inbox")
	activeDir := filepath.Join(e.repoRoot, "omnicode", ".agents", "scratchpads", "active")
	st, err := mirrorSweptInbox(sweepDir, activeDir, force, e.out)
	if err != nil {
		return st, err
	}
	// Auto-extract any Light-IDE fenced scripts or modified repo copies (`file:<path>`)
	// into unified `_PHONE_REVIEW/<path>` without touching live workspace files.
	airlockRunner := filepath.Join(e.repoRoot, "omnicode", ".agents", "tools", "cpi-si", "runners", "run.sh")
	agentsDir := filepath.Join(e.repoRoot, "omnicode", ".agents")
	if _, statErr := os.Stat(airlockRunner); statErr == nil && len(st.DestPaths) > 0 {
		for _, mdPath := range st.DestPaths {
			ingOut, ingErr := e.runner(e.repoRoot, airlockRunner, "airlock",
				"--agents-dir", agentsDir,
				"--ingest-md", mdPath,
				"--device-id", "mobile-inbox")
			if ingErr != nil {
				_, _ = fmt.Fprintf(e.errOut, "  [INGEST-WARN] %s: %v\n", filepath.Base(mdPath), ingErr)
				continue
			}
			for _, line := range strings.Split(strings.TrimSpace(ingOut), "\n") {
				if strings.Contains(line, "[STAGED]") {
					st.ExtractedFiles++
					_, _ = fmt.Fprintf(e.out, "  %s\n", strings.TrimSpace(line))
				}
			}
		}
	}
	_, _ = fmt.Fprintf(e.out, "BRIDGE_PULL swept=%d mirrored=%d unchanged=%d already_staged=%d extracted_to_phone_review=%d VERDICT: +1:PROCEED\n",
		st.SweptFiles, st.Mirrored, st.Unchanged, st.AlreadyStaged, st.ExtractedFiles)
	return st, nil
}

type driveOutboxState struct {
	FolderID       string       `json:"folder_id"`
	FileID         string       `json:"file_id"`
	FileName       string       `json:"file_name"`
	SignalDocID    string       `json:"signal_doc_id,omitempty"`
	SignalDocTitle string       `json:"signal_doc_title,omitempty"`
	SHA256         string       `json:"sha256"`
	PreambleSHA256 string       `json:"preamble_sha256,omitempty"`
	Sections       []walSection `json:"sections,omitempty"`
	LastSyncMode   string       `json:"last_sync_mode,omitempty"`
	LastSentBytes  int64        `json:"last_sent_bytes,omitempty"`
	UpdatedUTC     string       `json:"updated_utc"`
}

func extractDriveIDByName(raw string, targetName string) string {
	trimmed := strings.TrimSpace(raw)
	if trimmed == "" {
		return ""
	}
	type item struct {
		ID   string `json:"id"`
		Name string `json:"name"`
	}
	var arr []item
	if json.Unmarshal([]byte(trimmed), &arr) == nil {
		for _, it := range arr {
			if strings.EqualFold(strings.TrimSpace(it.Name), targetName) && strings.TrimSpace(it.ID) != "" {
				return strings.TrimSpace(it.ID)
			}
		}
	}
	var obj struct {
		ID    string `json:"id"`
		Name  string `json:"name"`
		Files []item `json:"files"`
	}
	if json.Unmarshal([]byte(trimmed), &obj) == nil {
		if strings.TrimSpace(obj.ID) != "" && (targetName == "" || strings.EqualFold(strings.TrimSpace(obj.Name), targetName)) {
			return strings.TrimSpace(obj.ID)
		}
		for _, it := range obj.Files {
			if strings.EqualFold(strings.TrimSpace(it.Name), targetName) && strings.TrimSpace(it.ID) != "" {
				return strings.TrimSpace(it.ID)
			}
		}
	}
	// Fallback table parsing (`ID   Name   Type ...`).
	for _, line := range strings.Split(trimmed, "\n") {
		fields := strings.Fields(line)
		if len(fields) >= 2 && strings.EqualFold(fields[1], targetName) && len(fields[0]) >= 12 {
			return fields[0]
		}
	}
	return ""
}

func extractAnyDriveID(raw string) string {
	trimmed := strings.TrimSpace(raw)
	var obj struct {
		ID           string `json:"id"`
		DocumentID   string `json:"documentId"`
		DocumentIDSn string `json:"document_id"`
		FileID       string `json:"file_id"`
	}
	if json.Unmarshal([]byte(trimmed), &obj) == nil {
		for _, c := range []string{obj.ID, obj.DocumentID, obj.DocumentIDSn, obj.FileID} {
			if strings.TrimSpace(c) != "" {
				return strings.TrimSpace(c)
			}
		}
	}
	// Handle Google Docs URL `/document/d/<ID>` if printed in human text.
	if idx := strings.Index(trimmed, "/document/d/"); idx >= 0 {
		rest := trimmed[idx+len("/document/d/"):]
		end := strings.IndexAny(rest, "/? \t\r\n)\"'")
		if end < 0 {
			end = len(rest)
		}
		if cand := strings.TrimSpace(rest[:end]); len(cand) >= 10 {
			return cand
		}
	}
	// Handle inline `Created folder: Mobile_Outbox (ID: 1QIvt...)` or `ID: ...` text output.
	for _, line := range strings.Split(trimmed, "\n") {
		idx := strings.Index(line, "ID:")
		if idx < 0 {
			idx = strings.Index(strings.ToLower(line), "id:")
		}
		if idx >= 0 {
			rest := strings.TrimSpace(line[idx+3:])
			rest = strings.TrimRight(rest, ").,;\"'")
			fields := strings.Fields(rest)
			if len(fields) > 0 {
				cand := strings.Trim(fields[0], "().,;\"'")
				if len(cand) >= 10 {
					return cand
				}
			}
		}
	}
	return ""
}

func (e *syncEngine) runGDocsWithRetry(subArgs []string, label string) (string, error) {
	attempts := e.maxRetries
	if attempts < 1 {
		attempts = 1
	}
	var lastOut string
	var lastErr error
	for attempt := 1; attempt <= attempts; attempt++ {
		outText, runErr := e.runner(e.repoRoot, "gdocs", subArgs...)
		lastOut = outText
		lastErr = runErr
		if runErr == nil {
			return outText, nil
		}
		if isTransientError(outText, runErr) && attempt < attempts {
			delay := e.backoffDelay(attempt, label)
			_, _ = fmt.Fprintf(e.out, "[RETRY %d/%d] gdocs %s hit transient error; waiting %s\n", attempt, attempts-1, label, delay)
			e.sleepFn(delay)
			continue
		}
		break
	}
	return lastOut, lastErr
}

func (e *syncEngine) runGDriveWithRetry(quotaArgs []string, subArgs []string, label string) (string, error) {
	fullArgs := append(append([]string{}, quotaArgs...), subArgs...)
	attempts := e.maxRetries
	if attempts < 1 {
		attempts = 1
	}
	var lastOut string
	var lastErr error
	for attempt := 1; attempt <= attempts; attempt++ {
		outText, runErr := e.runner(e.repoRoot, "gdrive", fullArgs...)
		lastOut = outText
		lastErr = runErr
		if runErr == nil {
			return outText, nil
		}
		if isTransientError(outText, runErr) && attempt < attempts {
			delay := e.backoffDelay(attempt, label)
			_, _ = fmt.Fprintf(e.out, "[RETRY %d/%d] gdrive %s hit transient error; waiting %s\n", attempt, attempts-1, label, delay)
			e.sleepFn(delay)
			continue
		}
		break
	}
	return lastOut, lastErr
}

func (e *syncEngine) runPushOutbox(force bool, offline bool, quotaProj string) (driveOutboxState, error) {
	airlockDir := filepath.Join(e.repoRoot, "omnicode", "target", "companion_airlock")
	if err := os.MkdirAll(airlockDir, 0o700); err != nil {
		return driveOutboxState{}, err
	}
	srcPath := filepath.Join(airlockDir, "PC_TO_PHONE_OUTBOX_LIVE.md")
	if _, err := os.Stat(srcPath); errors.Is(err, os.ErrNotExist) {
		seed := "# CPI-SI PC-to-Phone Outbox Live Sheet\n\n- **Status:** `CLEAR:AWAIT` (initialized)\n"
		if err := os.WriteFile(srcPath, []byte(seed), 0o644); err != nil {
			return driveOutboxState{}, err
		}
	}
	raw, err := os.ReadFile(srcPath)
	if err != nil {
		return driveOutboxState{}, err
	}
	sum := sha256.Sum256(raw)
	curHash := hex.EncodeToString(sum[:])

	statePath := filepath.Join(airlockDir, "drive_outbox_state.json")
	var state driveOutboxState
	if rawSt, rerr := os.ReadFile(statePath); rerr == nil {
		_ = json.Unmarshal(rawSt, &state)
	}
	if state.FileName == "" {
		state.FileName = "01_PC_to_Phone_Outbox_Live.md"
	}
	if state.SignalDocTitle == "" {
		state.SignalDocTitle = "00_PC_to_Phone_Live_Signal"
	}

	_, _ = fmt.Fprintln(e.out, "=== Big House PC -> Phone Outbox Drive Relay (Mobile_Outbox) ===")
	if offline {
		_, _ = fmt.Fprintf(e.out, "  [OFFLINE] local outbox sha256=%s file_id=%s signal_doc_id=%s VERDICT: 0:AWAIT\n",
			curHash[:12], state.FileID, state.SignalDocID)
		return state, nil
	}
	if !force && state.FileID != "" && state.SignalDocID != "" && state.SHA256 == curHash {
		if len(state.Sections) == 0 {
			parsed := parseMarkdownSections(string(raw))
			if parsed.Sectionable {
				state.PreambleSHA256 = parsed.PreambleSHA256
				state.Sections = toWALSections(parsed.Sections)
				if state.LastSyncMode == "" {
					state.LastSyncMode = syncModeBackfilled
				}
				stBytes, _ := json.MarshalIndent(state, "", "  ")
				tmpState := statePath + ".tmp"
				if werr := os.WriteFile(tmpState, append(stBytes, '\n'), 0o600); werr == nil {
					_ = os.Rename(tmpState, statePath)
				}
			}
		}
		_, _ = fmt.Fprintf(e.out, "BRIDGE_OUTBOX unchanged=1 folder_id=%s file_id=%s signal_doc_id=%s sha256=%s VERDICT: +1:PROCEED\n",
			state.FolderID, state.FileID, state.SignalDocID, curHash[:12])
		return state, nil
	}

	bridgeRoot := strings.TrimSpace(e.manifest.Folders["bridge_root"])
	if bridgeRoot == "" {
		return state, errors.New("bridge_root missing in drive_bridge_targets.json")
	}
	var quotaArgs []string
	var gdocsQuotaArgs []string
	if strings.TrimSpace(quotaProj) != "" {
		if _, perr := e.runner(e.repoRoot, "gdrive", "--quota_project_id="+quotaProj, "readonly", "info", bridgeRoot); perr == nil {
			quotaArgs = []string{"--quota_project_id=" + quotaProj}
		}
		probeDocID := strings.TrimSpace(state.SignalDocID)
		if probeDocID == "" {
			for _, t := range e.manifest.Targets {
				if t.Kind == kindGDoc && strings.TrimSpace(t.DriveID) != "" {
					probeDocID = strings.TrimSpace(t.DriveID)
					break
				}
			}
		}
		if probeDocID != "" {
			if _, derr := e.runner(e.repoRoot, "gdocs", "readonly", "info", probeDocID, "--project="+quotaProj); derr == nil {
				gdocsQuotaArgs = []string{"--project=" + quotaProj}
			}
		}
	}

	if state.FolderID == "" {
		lsOut, err := e.runGDriveWithRetry(quotaArgs, []string{"readonly", "ls", bridgeRoot, "--json"}, "ls_bridge_root")
		if err != nil {
			return state, fmt.Errorf("list bridge_root: %w (%s)", err, strings.TrimSpace(lsOut))
		}
		state.FolderID = extractDriveIDByName(lsOut, "Mobile_Outbox")
		if state.FolderID == "" {
			mkOut, err := e.runGDriveWithRetry(quotaArgs, []string{"mutate", "mkdir", "Mobile_Outbox", "--parent", bridgeRoot, "--json"}, "mkdir_mobile_outbox")
			if err != nil {
				return state, fmt.Errorf("create Mobile_Outbox folder: %w (%s)", err, strings.TrimSpace(mkOut))
			}
			state.FolderID = extractAnyDriveID(mkOut)
			if state.FolderID == "" {
				return state, fmt.Errorf("could not parse created Mobile_Outbox folder ID from: %s", strings.TrimSpace(mkOut))
			}
			_, _ = fmt.Fprintf(e.out, "  [MKDIR ] Mobile_Outbox -> %s\n", state.FolderID)
		} else {
			_, _ = fmt.Fprintf(e.out, "  [FOUND ] Mobile_Outbox -> %s\n", state.FolderID)
		}
	}

	stagedCopy := filepath.Join(airlockDir, state.FileName)
	if err := os.WriteFile(stagedCopy, raw, 0o644); err != nil {
		return state, err
	}

	if state.FileID == "" || state.SignalDocID == "" {
		lsOut, err := e.runGDriveWithRetry(quotaArgs, []string{"readonly", "ls", state.FolderID, "--json"}, "ls_mobile_outbox")
		if err == nil {
			if state.FileID == "" {
				state.FileID = extractDriveIDByName(lsOut, state.FileName)
			}
			if state.SignalDocID == "" {
				state.SignalDocID = extractDriveIDByName(lsOut, state.SignalDocTitle)
			}
		}
	}

	action := "updated"
	if state.FileID == "" {
		upOut, err := e.runGDriveWithRetry(quotaArgs, []string{"mutate", "upload", stagedCopy, "--parent", state.FolderID, "--mime-type", "text/markdown", "--json"}, "upload_outbox")
		if err != nil {
			return state, fmt.Errorf("upload %s: %w (%s)", state.FileName, err, strings.TrimSpace(upOut))
		}
		state.FileID = extractAnyDriveID(upOut)
		if state.FileID == "" {
			return state, fmt.Errorf("could not parse uploaded outbox file ID from: %s", strings.TrimSpace(upOut))
		}
		action = "created"
	} else {
		upOut, err := e.runGDriveWithRetry(quotaArgs, []string{"mutate", "update", state.FileID, stagedCopy, "--mime-type", "text/markdown"}, "update_outbox")
		if err != nil {
			return state, fmt.Errorf("update %s (%s): %w (%s)", state.FileName, state.FileID, err, strings.TrimSpace(upOut))
		}
	}

	// Sync companion native Google Doc `00_PC_to_Phone_Live_Signal` so Gemini
	// Mobile App & Workspace Scheduled Tasks can read & comment natively.
	parsedOutbox := parseMarkdownSections(string(raw))
	docAction := "updated"
	docSyncMode := syncModeFullImport
	docSentBytes := int64(len(raw))
	if state.SignalDocID == "" {
		createArgs := append([]string{
			"mutate", "import-md", stagedCopy,
			"--folder", state.FolderID,
			"--title", state.SignalDocTitle,
			"--pageless=true",
			"--render-diagrams=false",
			"--render-math=false",
			"--auto-fit-tables=false",
			"--polish-layout=false",
			"--json",
		}, gdocsQuotaArgs...)
		docOut, err := e.runGDocsWithRetry(createArgs, "create_signal_doc")
		if err != nil {
			return state, fmt.Errorf("create native doc %s: %w (%s)", state.SignalDocTitle, err, strings.TrimSpace(docOut))
		}
		state.SignalDocID = extractAnyDriveID(docOut)
		if state.SignalDocID == "" {
			return state, fmt.Errorf("could not parse created signal doc ID from: %s", strings.TrimSpace(docOut))
		}
		docAction = "created"
	} else {
		deltaUsed := false
		if !e.fullImportOnly && !force && parsedOutbox.Sectionable && len(state.Sections) > 0 &&
			state.PreambleSHA256 != "" && state.PreambleSHA256 == parsedOutbox.PreambleSHA256 {
			obQuota := quotaProbeResult{
				ProjectID:      quotaProj,
				GDocsDedicated: len(gdocsQuotaArgs) > 0,
				GDocsMode:      quotaModeFallback,
			}
			if obQuota.GDocsDedicated {
				obQuota.GDocsMode = quotaModeDedicated
			}
			if dOut, ok := e.tryMutateGDocDelta("signal_doc", state.SignalDocID, parsedOutbox, state.Sections, int64(len(raw)), &obQuota); ok {
				deltaUsed = true
				docAction = "delta_patched"
				docSyncMode = syncModeDeltaBatch
				docSentBytes = dOut.SentBytes
			}
		}
		if !deltaUsed {
			updateArgs := append([]string{
				"mutate", "import-md", stagedCopy,
				"--update", state.SignalDocID,
				"--title", state.SignalDocTitle,
				"--pageless=true",
				"--render-diagrams=false",
				"--render-math=false",
				"--auto-fit-tables=false",
				"--polish-layout=false",
				"--json",
			}, gdocsQuotaArgs...)
			docOut, err := e.runGDocsWithRetry(updateArgs, "update_signal_doc")
			if err != nil {
				return state, fmt.Errorf("update native doc %s (%s): %w (%s)", state.SignalDocTitle, state.SignalDocID, err, strings.TrimSpace(docOut))
			}
		}
	}

	state.SHA256 = curHash
	if parsedOutbox.Sectionable {
		state.PreambleSHA256 = parsedOutbox.PreambleSHA256
		state.Sections = toWALSections(parsedOutbox.Sections)
	} else {
		state.PreambleSHA256 = ""
		state.Sections = nil
	}
	state.LastSyncMode = docSyncMode
	state.LastSentBytes = docSentBytes
	state.UpdatedUTC = time.Now().UTC().Format(time.RFC3339)
	stBytes, _ := json.MarshalIndent(state, "", "  ")
	tmpState := statePath + ".tmp"
	if err := os.WriteFile(tmpState, append(stBytes, '\n'), 0o600); err != nil {
		return state, err
	}
	if err := os.Rename(tmpState, statePath); err != nil {
		return state, err
	}
	_, _ = fmt.Fprintf(e.out, "BRIDGE_OUTBOX action=%s doc_action=%s folder_id=%s file_id=%s signal_doc_id=%s sha256=%s VERDICT: +1:PROCEED\n",
		action, docAction, state.FolderID, state.FileID, state.SignalDocID, curHash[:12])
	return state, nil
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( CLI Flag Entrypoint & Deterministic Exit Status )
// =============================================================================

func detectRepoRoot(explicit string) (string, error) {
	if strings.TrimSpace(explicit) != "" {
		return filepath.Abs(explicit)
	}
	cwd, err := os.Getwd()
	if err != nil {
		return "", err
	}
	cur := cwd
	for i := 0; i < 6; i++ {
		cand := filepath.Join(cur, defaultManifestRel)
		if _, err := os.Stat(cand); err == nil {
			return cur, nil
		}
		parent := filepath.Dir(cur)
		if parent == cur {
			break
		}
		cur = parent
	}
	return "", fmt.Errorf("could not locate %s upward from %s", defaultManifestRel, cwd)
}

func main() {
	statusFlag := flag.Bool("status", false, "Show Drive bridge WAL sync status and per-tool quota posture")
	dryRunFlag := flag.Bool("dry-run", false, "Show which Drive targets would be mutated without calling gdrive/gdocs mutate")
	seedWALFlag := flag.Bool("seed-wal", false, "Seed atomic WAL with current local SHA-256 digests after verifying Drive reachability")
	syncFlag := flag.Bool("sync", false, "Execute hardened Drive WAL sync with per-tool quota probe & exponential backoff")
	pullInboxFlag := flag.Bool("pull-inbox", false, "Pull Google Drive Mobile_Inbox via agy-bridge and mirror new 0:AWAIT captures to scratchpads/active")
	pushOutboxFlag := flag.Bool("push-outbox", false, "Push PC_TO_PHONE_OUTBOX_LIVE.md to Google Drive BigHouse_Living_Bridge/Mobile_Outbox in-place")
	selfTestFlag := flag.Bool("self-test", false, "Run offline 9-section self-test harness and validate bridge target manifest")
	skipPackFlag := flag.Bool("skip-pack", false, "Skip pre-sync cpi-si pack and .links/ check")
	refreshLinksFlag := flag.Bool("refresh-links", false, "Regenerate .links/ static GitHub atlas before sync (default false: read-only check)")
	cmdTimeoutFlag := flag.Duration("cmd-timeout", 0, "Override subprocess timeout (default 0: tiered 45s/90s/180s with PGID kill)")
	offlineFlag := flag.Bool("offline", false, "Skip live readonly GCP quota probes")
	forceFlag := flag.Bool("force", false, "Force mutation even when local SHA-256 matches WAL")
	fullImportFlag := flag.Bool("full-import", false, "Bypass incremental Google Docs section-delta patching and use fast lossless import-md")
	groupFlag := flag.String("group", "all", "Optional target group filter (all|knowledge_docs|knowledge_raw|lang_ref_docs|lang_ref_raw|links_root|links_batches)")
	targetFlag := flag.String("target", "", "Optional single target ID filter (e.g. kp_doc_01)")
	quotaProjFlag := flag.String("quota-project", "", "Override GCP quota project ID (default from scripts/drive_bridge_targets.json)")
	maxRetriesFlag := flag.Int("max-retries", defaultMaxRetries, "Maximum attempts per target on transient 403/429/502/503 errors")
	manifestFlag := flag.String("manifest", "", "Override path to drive_bridge_targets.json")
	walFlag := flag.String("wal", "", "Override path to atomic WAL JSON file")
	repoRootFlag := flag.String("repo-root", "", "Override OmniCode repository root")
	flag.Parse()

	repoRoot, err := detectRepoRoot(*repoRootFlag)
	if err != nil {
		fmt.Fprintf(os.Stderr, "[BRIDGE-ERR] %v\n", err)
		os.Exit(1)
	}
	manifestPath := *manifestFlag
	if manifestPath == "" {
		manifestPath = filepath.Join(repoRoot, defaultManifestRel)
	}

	if *selfTestFlag {
		if err := runSelfTest(repoRoot, manifestPath, os.Stdout); err != nil {
			fmt.Fprintf(os.Stderr, "[SELF-TEST] FAIL: %v\n", err)
			os.Exit(1)
		}
		return
	}

	m, err := loadManifest(manifestPath)
	if err != nil {
		fmt.Fprintf(os.Stderr, "[BRIDGE-ERR] %v\n", err)
		os.Exit(1)
	}

	quotaProj := strings.TrimSpace(*quotaProjFlag)
	if quotaProj == "" {
		quotaProj = m.GCPProjectID
	}
	walPath := strings.TrimSpace(*walFlag)
	if walPath == "" {
		walPath = filepath.Join(repoRoot, filepath.FromSlash(m.WALRelPath))
	}

	eng := &syncEngine{
		repoRoot:       repoRoot,
		manifestPath:   manifestPath,
		manifest:       m,
		walPath:        walPath,
		runner:         newBoundedCmdRunner(*cmdTimeoutFlag),
		sleepFn:        time.Sleep,
		backoffs:       defaultBackoffSchedule,
		maxRetries:     *maxRetriesFlag,
		targetFilter:   strings.TrimSpace(*targetFlag),
		fullImportOnly: *fullImportFlag,
		refreshLinks:   *refreshLinksFlag,
		out:            os.Stdout,
		errOut:         os.Stderr,
	}

	actionCount := 0
	for _, b := range []bool{*statusFlag, *dryRunFlag, *seedWALFlag, *syncFlag, *pullInboxFlag, *pushOutboxFlag} {
		if b {
			actionCount++
		}
	}
	if actionCount > 1 {
		fmt.Fprintln(os.Stderr, "[BRIDGE-ERR] specify at most one of --status, --dry-run, --seed-wal, --sync, --pull-inbox, or --push-outbox")
		os.Exit(2)
	}

	switch {
	case *pushOutboxFlag:
		if _, err := eng.runPushOutbox(*forceFlag, *offlineFlag, quotaProj); err != nil {
			fmt.Fprintf(os.Stderr, "[BRIDGE-ERR] %v\n", err)
			os.Exit(1)
		}
	case *pullInboxFlag:
		if _, err := eng.runPullInbox(*forceFlag, *offlineFlag); err != nil {
			fmt.Fprintf(os.Stderr, "[BRIDGE-ERR] %v\n", err)
			os.Exit(1)
		}
	case *seedWALFlag:
		if _, err := eng.runSeedWAL(*groupFlag, *skipPackFlag, *offlineFlag, quotaProj); err != nil {
			fmt.Fprintf(os.Stderr, "[BRIDGE-ERR] %v\n", err)
			os.Exit(1)
		}
	case *dryRunFlag:
		if _, err := eng.runSync(*groupFlag, true, *skipPackFlag, *offlineFlag, *forceFlag, quotaProj); err != nil {
			fmt.Fprintf(os.Stderr, "[BRIDGE-ERR] %v\n", err)
			os.Exit(1)
		}
	case *syncFlag:
		if _, err := eng.runSync(*groupFlag, false, *skipPackFlag, *offlineFlag, *forceFlag, quotaProj); err != nil {
			fmt.Fprintf(os.Stderr, "[BRIDGE-ERR] %v\n", err)
			os.Exit(1)
		}
	default:
		if _, err := eng.runStatus(*groupFlag, *skipPackFlag, *offlineFlag, quotaProj); err != nil {
			fmt.Fprintf(os.Stderr, "[BRIDGE-ERR] %v\n", err)
			os.Exit(1)
		}
	}
}

// End of scripts/sync_drive_bridge.go
