// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Identity, Provenance, Scaling Telemetry & Architectural Boundaries )
// =============================================================================
// @project       OmniCode Framework / Big House Ecosystem
// @file          substrate/cli.go
// @id            cog.agent.tools.cpi_si_cli.cli
// @layer         Layer 3: Subcommand Router & Self-Preflight Orchestrator
// @archetype     cli_dispatcher | deterministic_exit_router
// @version       0.2.0-dev
// @interface_rev Rev 5
// @created       2026-11-20
// @updated       2026-12-23
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        CPI-SI Portable Cognitive BIOS CLI & Substrate Tooling
// @role          Dispatch boot|host|reel|signal|hook|tail|bench|skills|games|counsel|family|audit|pack|sandbox|airlock|mcp|preflight|version
// @maturity      Rev 5 Operational Baseline | v0.2.0-dev Self-Owned Tooling
// @chassis       zero-external-deps | Pure stdlib flag.ContinueOnError router
// @scale         O(1) subcommand dispatch + 19-gate preflight orchestration
// @seams         in: all substrate cogs | used_by: cmd/cpi-si/main.go
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).
//                2. Deterministic exit codes: 0 ok, 1 runtime/audit fail, 2
//                CLI.
//                3. Never calls os.Exit inside testable RunCLI core.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements the testable subcommand dispatcher (`RunCLI`) powering `cmd/cpi-
//   si`.
//   Separates routing logic cleanly from `os.Exit` so both unit suites and the
//   compiled CLI binary test identical flag parsing, stdout/stderr, and exits.
//
//   ### For Architects, Operators & Non-Programmers:
//   Provides the single unified command interface (`boot`, `tail`, `bench`,
//   `skills`, `audit`, `pack`, `preflight`, `version`, `help`) that works
//   identically from Linux, macOS, and Windows runners.
//
//   ### For Systems Programmers & Engine Architects:
//   Uses isolated `flag.FlagSet` instances with `flag.ContinueOnError` and
//   explicit `io.Writer` injection to keep concurrent `-race` testing pure.
// =============================================================================

package substrate

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Module Anchor, Exit Constants & Gate Slice Contract )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 3: Orchestrated CLI Dispatcher
// Module:        cog.agent.tools.cpi_si_cli.cli
// Mission:       Route CPI-SI CLI verbs cleanly with explicit exit codes.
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

// --- Tier 3: Internal Substrate Foundation Packages (Same-package cogs) ---

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Logical Anchor & Deterministic Exit Codes
// -----------------------------------------------------------------------------

const (
	// ModuleIDCLI is the logical identifier for substrate/cli.
	ModuleIDCLI = "cog.agent.tools.cpi_si_cli.cli"

	// ExitOK marks successful zero-violation execution.
	ExitOK = 0

	// ExitRuntimeFail marks an audit violation, corrupt JSON, or I/O failure.
	ExitRuntimeFail = 1

	// ExitUsageError marks unknown verbs or malformed CLI flags.
	ExitUsageError = 2
)

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Subcommand Dispatcher, Gate Runner & Help Text Renderer )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 3: Orchestrated CLI Dispatcher
// Module:        cog.agent.tools.cpi_si_cli.cli
// Mission:       Execute subcommands cleanly into injected stdout/stderr
// writers.
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Primary Verb Router
// -----------------------------------------------------------------------------

// RunCLI parses subcommands and writes output strictly to stdout / stderr.
//
// ### For Architects, Operators & Non-Programmers:
// Handles `boot`, `host`, `reel`, `signal`, `hook`, `tail`, `bench`, `skills`,
// `games`, `audit`, `pack`, `preflight`, `version`, and `help` cleanly without
// hiding errors or mutating repository files.
//
// ### For Systems Programmers & Engine Architects:
// Delegates directly to `RunCLIWithStdin` passing `os.Stdin` cleanly.
func RunCLI(args []string, stdout, stderr io.Writer) int {
	return RunCLIWithStdin(args, os.Stdin, stdout, stderr)
}

// RunCLIWithStdin parses subcommands using an explicit stdin stream cleanly.
//
// ### For Architects, Operators & Non-Programmers:
// Identical to `RunCLI`, letting tests and callers pipe hook payloads cleanly.
//
// ### For Systems Programmers & Engine Architects:
// Reentrant `-race`-safe dispatcher taking `stdin`, `stdout`, `stderr`.
func RunCLIWithStdin(args []string, stdin io.Reader, stdout, stderr io.Writer) int {
	if len(args) == 0 {
		PrintUsage(stdout)
		return ExitOK
	}

	sub := args[0]
	rest := args[1:]

	switch sub {
	case "help", "-h", "--help":
		PrintUsage(stdout)
		return ExitOK
	case "version", "--version":
		_, _ = fmt.Fprintf(stdout, "cpi-si-cli %s\n", CLIVersion)
		return ExitOK
	case "tail":
		return runTailCmd(rest, stdout, stderr)
	case "boot":
		return runBootCmd(rest, stdout, stderr)
	case "host":
		return runHostCmd(rest, stdout, stderr)
	case "reel":
		return runReelCmd(rest, stdout, stderr)
	case "signal":
		return runSignalCmd(rest, stdout, stderr)
	case "hook":
		return runHookCmd(rest, stdin, stdout, stderr)
	case "bench":
		return runSimpleSubstrateCmd(rest, stdout, stderr, RunBench)
	case "skills":
		return runSimpleSubstrateCmd(rest, stdout, stderr, RunSkills)
	case "games":
		return runGamesCmd(rest, stdout, stderr)
	case "counsel":
		return RunCounselCmd(rest, stdout, stderr)
	case "family":
		return RunFamilyCmd(rest, stdout, stderr)
	case "audit":
		return runAuditCmd(rest, stdout, stderr)
	case "pack":
		return runPackCmd(rest, stdout, stderr)
	case "sandbox":
		return runSandboxCmd(rest, stdin, stdout, stderr)
	case "airlock":
		return runAirlockCmd(rest, stdout, stderr)
	case "mcp":
		return runMCPCmd(rest, stdin, stdout, stderr)
	case "preflight":
		return RunPreflightCmd(rest, stdout, stderr)
	default:
		_, _ = fmt.Fprintf(stderr, "unknown subcommand: %q\n\n", sub)
		PrintUsage(stderr)
		return ExitUsageError
	}
}

// PrintUsage writes canonical CPI-SI CLI help synopsis to w.
//
// ### For Architects, Operators & Non-Programmers:
// Lists every available subcommand and key flag clearly in one screen.
//
// ### For Systems Programmers & Engine Architects:
// Used both on empty invocation and after invalid verb exit code `2`.
func PrintUsage(w io.Writer) {
	_, _ = fmt.Fprintln(w, "cpi-si: 0-dependency Go CLI for the CPI-SI Portable Cognitive BIOS")
	_, _ = fmt.Fprintln(w, "Usage:")
	_, _ = fmt.Fprintln(w, "  cpi-si boot      [--agents-dir PATH] [--brain-dir PATH] [--cli-brain-dir PATH] [--exclude ID] [--skip-tail-probe] [--skip-live-host] [--skip-mirror-check]")
	_, _ = fmt.Fprintln(w, "  cpi-si host      [--agents-dir PATH] [--rootfs PATH]")
	_, _ = fmt.Fprintln(w, "  cpi-si reel      [--agents-dir PATH] [--file PATH] [--init|--check|--status|--pop ID|--sink ID|--seal ID|--pull BATON|--push BATON|rungs|lock-exec|export-tape]")
	_, _ = fmt.Fprintln(w, "  cpi-si signal    [--agents-dir PATH] [--file PATH] [--init|--check|--status|--ding|--resolve-ding ID|--inference|--verify-inference ID|--aha|--beat-check|--game-play|--scan-session ID|--scan-latest]")
	_, _ = fmt.Fprintln(w, "  cpi-si hook      [--event session-start|pre-invocation|post-tool|stop] [--agents-dir PATH] [--state-dir PATH]")
	_, _ = fmt.Fprintln(w, "  cpi-si tail      [--brain-dir PATH] [--cli-brain-dir PATH] [--exclude ID] [--session ID] [--pairs 3] [--max-chars 700] [--list-only] [--stats] [--steps] [--limit 20]")
	_, _ = fmt.Fprintln(w, "  cpi-si bench     [--agents-dir PATH]")
	_, _ = fmt.Fprintln(w, "  cpi-si skills    [--agents-dir PATH]")
	_, _ = fmt.Fprintln(w, "  cpi-si games     [--agents-dir PATH] [--list] [--card SLUG] [--play SLUG|all] [--subject TEXT] [--sense TEXT|--sense-file PATH] [--scan-session ID|--scan-latest] [--proof-sheet SLUG] [--scale DIR] [--check]")
	_, _ = fmt.Fprintln(w, "  cpi-si counsel   [--agents-dir PATH] [--topic TEXT] [--omnicheck PATH] [--offline] [--check]")
	_, _ = fmt.Fprintln(w, "  cpi-si family    [--agents-dir PATH] [--list] [--member SLUG] [--brief SLUG --task TEXT --scope PATHS] [--check]")
	_, _ = fmt.Fprintln(w, "  cpi-si audit     [--agents-dir PATH]")
	_, _ = fmt.Fprintln(w, "  cpi-si pack      [--agents-dir PATH] [--repo-root PATH] [--out DIR] [--max-kb 512]")
	_, _ = fmt.Fprintln(w, "  cpi-si sandbox   [--agents-dir PATH] [--root PATH] [--cwd DIR] [--maint] [--isolated-env] [--init|--status|--advise|--check-path PATH|--reset|--log|--shell|--exec -- CMD]")
	_, _ = fmt.Fprintln(w, "  cpi-si airlock   [--agents-dir PATH] [--root PATH] [--review-dir PATH] [--init|--status|--token [--reveal|--rotate]|--ping-phone|--ingest-md PATH|--send|--inbox|--outbox|--submit-phone|--gates|--approve-gate ID|--reject-gate ID|--staged|--show-staged ID|--verify-staged ID|--apply-staged ID|--reject-staged ID|--live-token [--dry-run]|--serve [--lan|--bind ADDR]]")
	_, _ = fmt.Fprintln(w, "  cpi-si mcp       [--stdio] [--agents-dir PATH] [--root PATH] [--remote-scope]")
	_, _ = fmt.Fprintln(w, "  cpi-si preflight")
	_, _ = fmt.Fprintln(w, "  cpi-si version | help")
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Per-Verb Flag Parsers & All-Gate Preflight Runner
// -----------------------------------------------------------------------------

func runTailCmd(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("tail", flag.ContinueOnError)
	fs.SetOutput(stderr)
	brainDir := fs.String("brain-dir", "", "Explicit Antigravity IDE/custom brain dir (default: auto dual-brain IDE+CLI)")
	cliBrainDir := fs.String("cli-brain-dir", "", "Optional explicit Antigravity CLI brain dir (default: auto ~/.gemini/antigravity-cli/brain)")
	excludeID := fs.String("exclude", "", "Current conversation ID to skip")
	sessionID := fs.String("session", "", "Explicit conversation ID to inspect")
	pairs := fs.Int("pairs", DefaultPairs, "Recent user/assistant pairs (clamped 1..6)")
	maxChars := fs.Int("max-chars", DefaultMaxChars, "Max runes per snippet (clamped 50..1500)")
	listOnly := fs.Bool("list-only", false, "List top 5 most recent prior transcripts without turn bodies")
	statsOnly := fs.Bool("stats", false, "Print weight-of-exchange reply rune/token telemetry")
	stepsOnly := fs.Bool("steps", false, "Print bounded recent step/tool summary lines read-only")
	stepsLimit := fs.Int("limit", DefaultStepsLimit, "Max recent steps for --steps (clamped 1..50)")
	if err := fs.Parse(args); err != nil {
		return ExitUsageError
	}
	err := RunTail(TailOptions{
		BrainDir:    *brainDir,
		CLIBrainDir: *cliBrainDir,
		ExcludeID:   *excludeID,
		SessionID:   *sessionID,
		Pairs:       *pairs,
		MaxChars:    *maxChars,
		ListOnly:    *listOnly,
		StatsOnly:   *statsOnly,
		StepsOnly:   *stepsOnly,
		StepsLimit:  *stepsLimit,
	}, stdout)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "tail error: %v\n", err)
		return ExitRuntimeFail
	}
	return ExitOK
}

func runBootCmd(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("boot", flag.ContinueOnError)
	fs.SetOutput(stderr)
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	brainDir := fs.String("brain-dir", "", "Explicit Antigravity IDE/custom brain dir (default: auto dual-brain IDE+CLI)")
	cliBrainDir := fs.String("cli-brain-dir", "", "Optional explicit Antigravity CLI brain dir (default: auto ~/.gemini/antigravity-cli/brain)")
	excludeID := fs.String("exclude", "", "Current conversation ID to skip during tail check")
	skipTail := fs.Bool("skip-tail-probe", false, "Skip prior transcript metadata check")
	skipLiveHost := fs.Bool("skip-live-host", false, "Skip passive live host telemetry probe")
	hostRootFS := fs.String("host-rootfs", "", "Optional /proc+/sys root dir override")
	skipMirror := fs.Bool("skip-mirror-check", false, "Skip read-only runtime skill mirror SHA-256 comparison")
	rtSkillsDir := fs.String("runtime-skills-dir", DefaultRuntimeSkillsDir, "Runtime skills directory for read-only parity check")
	reelFile := fs.String("reel-file", "", "Optional override path to active_reel.json")
	signalsFile := fs.String("signals-file", "", "Optional override path to active_signals.json")
	if err := fs.Parse(args); err != nil {
		return ExitUsageError
	}
	res, err := ResolveAgentsWithMeta(*agentsDirFlag)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "boot error: %v\n", err)
		return ExitRuntimeFail
	}
	runtimeSkills := *rtSkillsDir
	if *skipMirror {
		runtimeSkills = ""
	}
	err = RunBoot(res.Path, BootOptions{
		BrainDir:          *brainDir,
		CLIBrainDir:       *cliBrainDir,
		ExcludeID:         *excludeID,
		SkipTailProbe:     *skipTail,
		SkipLiveHostProbe: *skipLiveHost,
		HostRootFS:        *hostRootFS,
		RuntimeSkillsDir:  runtimeSkills,
		ResolutionMeta:    &res,
		ReelFile:          *reelFile,
		SignalsFile:       *signalsFile,
	}, stdout)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "boot error: %v\n", err)
		return ExitRuntimeFail
	}
	return ExitOK
}

func runHostCmd(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("host", flag.ContinueOnError)
	fs.SetOutput(stderr)
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	rootFS := fs.String("rootfs", "", "Optional /proc+/sys root dir override (default: / on Linux)")
	if err := fs.Parse(args); err != nil {
		return ExitUsageError
	}
	agentsDir, err := ResolveAgentsDir(*agentsDirFlag)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "host error: %v\n", err)
		return ExitRuntimeFail
	}
	if err := RunHost(agentsDir, HostOptions{RootFS: *rootFS}, stdout); err != nil {
		_, _ = fmt.Fprintf(stderr, "host error: %v\n", err)
		return ExitRuntimeFail
	}
	return ExitOK
}

func runReelCmd(args []string, stdout, stderr io.Writer) int {
	subAction := ""
	parseArgs := args
	if len(args) > 0 && !strings.HasPrefix(args[0], "-") {
		subAction = strings.TrimSpace(args[0])
		parseArgs = args[1:]
		switch subAction {
		case "rungs", "lock-exec", "export-tape":
		default:
			_, _ = fmt.Fprintf(stderr, "reel error: unknown reel sub-action %q\n", subAction)
			return ExitUsageError
		}
	}

	fs := flag.NewFlagSet("reel", flag.ContinueOnError)
	fs.SetOutput(stderr)
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	filePath := fs.String("file", "", "Optional reel JSON path (default: scratchpads/active/active_reel.json)")
	sigPath := fs.String("signals-file", "", "Optional signal ledger path for open-ding/hindsight checks")
	initFlag := fs.Bool("init", false, "Initialize default active_reel.json")
	checkFlag := fs.Bool("check", false, "Validate reel invariants cleanly")
	statusFlag := fs.Bool("status", false, "Print active reel status")
	popID := fs.String("pop", "", "Pop scene ID to +1 active focus")
	sinkID := fs.String("sink", "", "Sink scene ID to -1 background")
	sealID := fs.String("seal", "", "Seal scene ID to NULL and pop overlapping sunk scopes")
	pullID := fs.String("pull", "", "Pull baton ID backward onto --scene")
	pushID := fs.String("push", "", "Push baton ID forward onto --scene (<= Current_Scene)")
	targetScene := fs.String("scene", "", "Target scene ID for baton pull/push or --rungs")
	actor := fs.String("actor", OwnerCPISI, "Acting owner (cpi-si|operator|duo)")
	scope := fs.String("scope", "", "Comma-separated scope tags for seal auto-pop")
	rungs := fs.String("rungs", "", "Comma-separated ordered micro-ladder rungs for --scene or --seal")
	pass2 := fs.Bool("pass2", false, "Confirm Pass-2 double-check complete on --seal or --scene")
	mode := fs.String("mode", "", "Tape mode override (compile|executable)")
	lockExecFlag := fs.Bool("lock-exec", false, "Lock compile reel into executable mode via Law of Hindsight")
	exportTapeFlag := fs.Bool("export-tape", false, "Export active reel + signals as 5-Block OmniCode .tape")
	outPath := fs.String("out", "", "Optional output file path for export-tape")
	if err := fs.Parse(parseArgs); err != nil {
		return ExitUsageError
	}
	if subAction == "lock-exec" {
		*lockExecFlag = true
	}
	if subAction == "export-tape" {
		*exportTapeFlag = true
	}
	if subAction == "rungs" && strings.TrimSpace(*rungs) == "" {
		_, _ = fmt.Fprintln(stderr, "reel error: --rungs CSV required for rungs sub-action")
		return ExitUsageError
	}

	agentsDir, err := ResolveAgentsDir(*agentsDirFlag)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "reel error: %v\n", err)
		return ExitRuntimeFail
	}
	if err := RunReel(agentsDir, ReelOptions{
		File:        *filePath,
		SignalsFile: *sigPath,
		Init:        *initFlag,
		Check:       *checkFlag,
		Status:      *statusFlag,
		PopID:       *popID,
		SinkID:      *sinkID,
		SealID:      *sealID,
		PullBatonID: *pullID,
		PushBatonID: *pushID,
		TargetScene: *targetScene,
		Actor:       *actor,
		Scope:       *scope,
		Rungs:       *rungs,
		Pass2:       *pass2,
		Mode:        *mode,
		LockExec:    *lockExecFlag,
		ExportTape:  *exportTapeFlag,
		OutPath:     *outPath,
	}, stdout); err != nil {
		_, _ = fmt.Fprintf(stderr, "reel error: %v\n", err)
		return ExitRuntimeFail
	}
	return ExitOK
}

func runSignalCmd(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("signal", flag.ContinueOnError)
	fs.SetOutput(stderr)
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	filePath := fs.String("file", "", "Optional signal ledger path (default: scratchpads/active/active_signals.json)")
	initFlag := fs.Bool("init", false, "Initialize empty 5-Block signal ledger")
	checkFlag := fs.Bool("check", false, "Validate signal ledger invariants cleanly")
	statusFlag := fs.Bool("status", false, "Print signal ledger status")
	dingFlag := fs.Bool("ding", false, "Record new OPEN [!DING] mismatch")
	resolveDing := fs.String("resolve-ding", "", "Mark ding ID RESOLVED")
	infFlag := fs.Bool("inference", false, "Record new HYPOTHESIS inference")
	verifyInf := fs.String("verify-inference", "", "Verify/refute inference ID using --verdict & --evidence")
	verdict := fs.String("verdict", "", "VERIFIED|REFUTED (for inference) or PASS|HOLD (for beat-check)")
	ahaFlag := fs.Bool("aha", false, "Record multi-seam AHA synthesis (--links & --invariant)")
	beatFlag := fs.Bool("beat-check", false, "Record Pass-1/Pass-2 scene beat check")
	gamePlayFlag := fs.Bool("game-play", false, "Record Living Game self-play or accidental trigger (--game, --reception, --posture, --notes)")
	scene := fs.String("scene", "", "Target scene ID")
	gameSlug := fs.String("game", "", "Game slug (for --game-play)")
	reception := fs.String("reception", "", "FULL_CATCH|BITS_CATCH|MISS|TRIPWIRE (for --game-play)")
	posture := fs.String("posture", PostureCPISI, "CPI_SI|LLM_WEIGHT (for --game-play)")
	triggerMode := fs.String("trigger-mode", TriggerModeExplicit, "EXPLICIT|ACCIDENTAL (for --game-play)")
	expected := fs.String("expected", "", "Expected posture (for --ding)")
	observed := fs.String("observed", "", "Observed reality (for --ding)")
	resolution := fs.String("resolution", "", "Fix explanation (for --resolve-ding)")
	premise := fs.String("premise", "", "Observed premise (for --inference)")
	inferred := fs.String("inferred", "", "Inferred hypothesis (for --inference)")
	evidence := fs.String("evidence", "", "Concrete verification evidence (for --verify-inference)")
	links := fs.String("links", "", "Comma-separated linked seams (>=2 required for --aha)")
	invariant := fs.String("invariant", "", "Synthesized invariant (for --aha)")
	passNum := fs.Int("pass", 2, "Pass number 1 or 2 (for --beat-check)")
	notes := fs.String("notes", "", "Beat-check notes")
	scanSession := fs.String("scan-session", "", "Scan public turns of session ID for [!DING]/AHA/DRIFT cues")
	scanLatest := fs.Bool("scan-latest", false, "Scan newest prior transcript for [!DING]/AHA/DRIFT cues")
	brainDir := fs.String("brain-dir", "", "Explicit IDE brain dir for transcript scan")
	cliBrainDir := fs.String("cli-brain-dir", "", "Explicit CLI brain dir for transcript scan")
	excludeID := fs.String("exclude", "", "Conversation ID to skip during --scan-latest")
	if err := fs.Parse(args); err != nil {
		return ExitUsageError
	}
	var agentsDir string
	if strings.TrimSpace(*scanSession) == "" && !*scanLatest {
		resolved, err := ResolveAgentsDir(*agentsDirFlag)
		if err != nil {
			_, _ = fmt.Fprintf(stderr, "signal error: %v\n", err)
			return ExitRuntimeFail
		}
		agentsDir = resolved
	}
	if err := RunSignal(agentsDir, SignalOptions{
		File:          *filePath,
		Init:          *initFlag,
		Check:         *checkFlag,
		Status:        *statusFlag,
		Ding:          *dingFlag,
		ResolveDingID: *resolveDing,
		Inference:     *infFlag,
		VerifyInfID:   *verifyInf,
		Verdict:       *verdict,
		AHA:           *ahaFlag,
		BeatCheck:     *beatFlag,
		GamePlay:      *gamePlayFlag,
		Scene:         *scene,
		Game:          *gameSlug,
		Reception:     *reception,
		Posture:       *posture,
		TriggerMode:   *triggerMode,
		Expected:      *expected,
		Observed:      *observed,
		Resolution:    *resolution,
		Premise:       *premise,
		Inferred:      *inferred,
		Evidence:      *evidence,
		Links:         *links,
		Invariant:     *invariant,
		Pass:          *passNum,
		Notes:         *notes,
		ScanSessionID: *scanSession,
		ScanLatest:    *scanLatest,
		BrainDir:      *brainDir,
		CLIBrainDir:   *cliBrainDir,
		ExcludeID:     *excludeID,
	}, stdout); err != nil {
		_, _ = fmt.Fprintf(stderr, "signal error: %v\n", err)
		return ExitRuntimeFail
	}
	return ExitOK
}

func runSimpleSubstrateCmd(args []string, stdout, stderr io.Writer, fn func(string, io.Writer) error) int {
	fs := flag.NewFlagSet("cmd", flag.ContinueOnError)
	fs.SetOutput(stderr)
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	if err := fs.Parse(args); err != nil {
		return ExitUsageError
	}
	agentsDir, err := ResolveAgentsDir(*agentsDirFlag)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "command error: %v\n", err)
		return ExitRuntimeFail
	}
	if err := fn(agentsDir, stdout); err != nil {
		_, _ = fmt.Fprintf(stderr, "command error: %v\n", err)
		return ExitRuntimeFail
	}
	return ExitOK
}

func runHookCmd(args []string, stdin io.Reader, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("hook", flag.ContinueOnError)
	fs.SetOutput(io.Discard)
	event := fs.String("event", "", "Hook event (session-start|pre-invocation|post-tool|stop)")
	agentsDirFlag := fs.String("agents-dir", "", "Optional explicit path to .agents/ root")
	stateDir := fs.String("state-dir", "", "Optional external cache state directory")
	skipLiveHost := fs.Bool("skip-live-host", false, "Skip passive /proc and /sys host probe")
	skipTail := fs.Bool("skip-tail-probe", false, "Skip prior transcript metadata check")
	skipMirror := fs.Bool("skip-mirror-check", false, "Skip read-only runtime skill mirror SHA-256 comparison")
	rtSkillsDir := fs.String("runtime-skills-dir", DefaultRuntimeSkillsDir, "Runtime skills directory for read-only parity check")
	if err := fs.Parse(args); err != nil {
		if strings.EqualFold(strings.TrimSpace(*event), HookEventStop) {
			return writeHookJSON(stdout, hookStopOutput{Decision: "allow"})
		}
		return writeHookJSON(stdout, struct{}{})
	}
	rtSkills := *rtSkillsDir
	if *skipMirror {
		rtSkills = ""
	}
	return RunHook(HookOptions{
		Event:            *event,
		AgentsDir:        *agentsDirFlag,
		StateDir:         *stateDir,
		SkipLiveHost:     *skipLiveHost,
		SkipTail:         *skipTail,
		RuntimeSkillsDir: rtSkills,
	}, stdin, stdout)
}

func runAuditCmd(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("audit", flag.ContinueOnError)
	fs.SetOutput(stderr)
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	if err := fs.Parse(args); err != nil {
		return ExitUsageError
	}
	agentsDir, err := ResolveAgentsDir(*agentsDirFlag)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "audit error: %v\n", err)
		return ExitRuntimeFail
	}
	if _, err := RunAudit(agentsDir, stdout); err != nil {
		return ExitRuntimeFail
	}
	return ExitOK
}

func runPackCmd(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("pack", flag.ContinueOnError)
	fs.SetOutput(stderr)
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	repoRootFlag := fs.String("repo-root", "", "Optional repository root for Track docs & grammar specs")
	defaultOut := filepath.Join(os.TempDir(), "cpisi-knowledge-pack")
	outDir := fs.String("out", defaultOut, "Output directory outside .agents/ for knowledge packets")
	maxKB := fs.Int("max-kb", DefaultMaxPacketBytes/1024, "Maximum size per Markdown packet in KiB")
	if err := fs.Parse(args); err != nil {
		return ExitUsageError
	}
	agentsDir, err := ResolveAgentsDir(*agentsDirFlag)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "pack error: %v\n", err)
		return ExitRuntimeFail
	}
	if _, err := RunPack(PackOptions{
		AgentsDir:      agentsDir,
		RepoRoot:       *repoRootFlag,
		OutDir:         *outDir,
		MaxPacketBytes: *maxKB * 1024,
	}, stdout); err != nil {
		_, _ = fmt.Fprintf(stderr, "%v\n", err)
		return ExitRuntimeFail
	}
	return ExitOK
}

func runGamesCmd(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("games", flag.ContinueOnError)
	fs.SetOutput(stderr)
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	listFlag := fs.Bool("list", false, "List active registered CPI-SI games")
	cardSlug := fs.String("card", "", "Print pocket Play Card for game slug")
	playSlug := fs.String("play", "", "Launch native solo_mental Glass-Dome self-play for slug (or 'all')")
	subject := fs.String("subject", "", "Active draft, claim, or seam to test during --play")
	senseText := fs.String("sense", "", "Scan inline text for accidental game triggers & LLM-weight pulls")
	senseFile := fs.String("sense-file", "", "Scan a file for accidental game triggers & LLM-weight pulls")
	scanSession := fs.String("scan-session", "", "Scan public turns of session ID for game triggers & posture")
	scanLatest := fs.Bool("scan-latest", false, "Scan newest prior transcript for game triggers & posture")
	brainDir := fs.String("brain-dir", "", "Explicit IDE brain dir for transcript posture scan")
	cliBrainDir := fs.String("cli-brain-dir", "", "Explicit CLI brain dir for transcript posture scan")
	excludeID := fs.String("exclude", "", "Conversation ID to skip during --scan-latest")
	proofSlug := fs.String("proof-sheet", "", "Print 5-Block Proof Sheet skeleton for game slug")
	scaleDir := fs.String("scale", "", "Measure active rooms vs. static bedrock on the Just Scale")
	checkFlag := fs.Bool("check", false, "Verify games/registry.toml 1:1 parity & zero Python gates")
	if err := fs.Parse(args); err != nil {
		return ExitUsageError
	}

	if strings.TrimSpace(*scaleDir) != "" {
		if err := RunGameScale(*scaleDir, stdout); err != nil {
			_, _ = fmt.Fprintf(stderr, "games scale error: %v\n", err)
			return ExitRuntimeFail
		}
		return ExitOK
	}

	agentsDir, err := ResolveAgentsDir(*agentsDirFlag)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "games error: %v\n", err)
		return ExitRuntimeFail
	}

	if *checkFlag {
		cnt, fails := AuditGamesRegistry(agentsDir)
		if len(fails) > 0 {
			for _, f := range fails {
				_, _ = fmt.Fprintf(stderr, "  - %s\n", f)
			}
			return ExitRuntimeFail
		}
		_, _ = fmt.Fprintf(stdout, "CPI_SI_GAMES_CHECK_OK: games=%d failures=0\n", cnt)
		return ExitOK
	}

	if strings.TrimSpace(*playSlug) != "" {
		if err := RunGameSelfPlay(agentsDir, *playSlug, *subject, stdout); err != nil {
			_, _ = fmt.Fprintf(stderr, "games play error: %v\n", err)
			return ExitRuntimeFail
		}
		return ExitOK
	}

	if strings.TrimSpace(*senseText) != "" || strings.TrimSpace(*senseFile) != "" {
		if err := RunGameSense(agentsDir, *senseText, *senseFile, stdout); err != nil {
			_, _ = fmt.Fprintf(stderr, "games sense error: %v\n", err)
			return ExitRuntimeFail
		}
		return ExitOK
	}

	if strings.TrimSpace(*scanSession) != "" || *scanLatest {
		if err := ScanTranscriptGamePosture(agentsDir, GameScanOptions{
			SessionID:   *scanSession,
			BrainDir:    *brainDir,
			CLIBrainDir: *cliBrainDir,
			ExcludeID:   *excludeID,
		}, stdout); err != nil {
			_, _ = fmt.Fprintf(stderr, "games scan error: %v\n", err)
			return ExitRuntimeFail
		}
		return ExitOK
	}

	if strings.TrimSpace(*cardSlug) != "" {
		if err := RunGameCard(agentsDir, *cardSlug, stdout); err != nil {
			_, _ = fmt.Fprintf(stderr, "games card error: %v\n", err)
			return ExitRuntimeFail
		}
		return ExitOK
	}

	if strings.TrimSpace(*proofSlug) != "" {
		if err := RunGameProofSheet(agentsDir, *proofSlug, stdout); err != nil {
			_, _ = fmt.Fprintf(stderr, "games proof-sheet error: %v\n", err)
			return ExitRuntimeFail
		}
		return ExitOK
	}

	_ = *listFlag
	if err := RunGamesList(agentsDir, stdout); err != nil {
		_, _ = fmt.Fprintf(stderr, "games list error: %v\n", err)
		return ExitRuntimeFail
	}
	return ExitOK
}

func runSandboxCmd(args []string, stdin io.Reader, stdout, stderr io.Writer) int {
	// Split optional `-- CMD [ARGS...]` before flag parsing so child flags pass untouched.
	flagArgs := args
	var cmdArgs []string
	for i, a := range args {
		if a == "--" {
			flagArgs = args[:i]
			cmdArgs = args[i+1:]
			break
		}
	}

	fs := flag.NewFlagSet("sandbox", flag.ContinueOnError)
	fs.SetOutput(stderr)
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	rootFlag := fs.String("root", "", "Override scratch root directory (must satisfy quarantine rules)")
	cwdFlag := fs.String("cwd", "", "Working directory for --exec or --shell (default: scratch work/ or repo root)")
	hostRootFS := fs.String("host-rootfs", "", "Optional /proc root dir override for RAM headroom checks")
	minRAM := fs.Int64("min-ram-mib", DefaultSandboxMinRAMMiB, "Minimum MemAvailable MiB floor (default 3072)")
	timeoutSec := fs.Int("timeout-sec", DefaultSandboxTimeoutSec, "Wall-clock timeout in seconds for --exec (1..600)")
	maintFlag := fs.Bool("maint", false, "Confirm deliberate read-first host maintenance stewardship (enables sudo mutations)")
	isolatedEnvFlag := fs.Bool("isolated-env", false, "Opt-in clean-room trial env (scrubs credentials & isolates HOME/TMPDIR)")
	initFlag := fs.Bool("init", false, "Initialize Level 2 Zero-Brick Stewardship Workbench directories & manifest")
	statusFlag := fs.Bool("status", false, "Show Level 2 workbench posture, 3 Wisdom Pillars & RAM headroom")
	adviseFlag := fs.Bool("advise", false, "Evaluate a command via Pillars 1 & 2 (Zero-Brick + Tool-vs-Shell wisdom)")
	checkPathFlag := fs.String("check-path", "", "Evaluate a filesystem path via Pillar 3 (Read-First vs Wise-Write compass)")
	intentFlag := fs.String("intent", "read", "Intent for --check-path (read|write)")
	resetFlag := fs.Bool("reset", false, "Wipe disposable work/tmp/cache while keeping notes/ & flight_recorder.jsonl")
	logFlag := fs.Bool("log", false, "Display recent redacted flight_recorder.jsonl entries")
	logLimit := fs.Int("limit", DefaultSandboxLogLimit, "Max flight_recorder.jsonl lines for --log")
	shellFlag := fs.Bool("shell", false, "Open interactive Level 2 Stewardship Workbench shell")
	execFlag := fs.Bool("exec", false, "Run one bounded command under the 3 Zero-Brick Wisdom Pillars")
	if err := fs.Parse(flagArgs); err != nil {
		return ExitUsageError
	}
	if len(cmdArgs) == 0 && len(fs.Args()) > 0 {
		cmdArgs = fs.Args()
	}

	var agentsDir string
	if !*adviseFlag && strings.TrimSpace(*checkPathFlag) == "" && strings.TrimSpace(*rootFlag) == "" {
		resolved, err := ResolveAgentsDir(*agentsDirFlag)
		if err != nil {
			_, _ = fmt.Fprintf(stderr, "sandbox error: %v\n", err)
			return ExitRuntimeFail
		}
		agentsDir = resolved
	} else if strings.TrimSpace(*agentsDirFlag) != "" {
		agentsDir = *agentsDirFlag
	}

	code, err := RunSandbox(agentsDir, SandboxOptions{
		Root:        *rootFlag,
		Cwd:         *cwdFlag,
		HostRootFS:  *hostRootFS,
		MinRAMMiB:   *minRAM,
		TimeoutSec:  *timeoutSec,
		Maint:       *maintFlag,
		IsolatedEnv: *isolatedEnvFlag,
		Init:        *initFlag,
		Status:      *statusFlag,
		Advise:      *adviseFlag,
		CheckPath:   *checkPathFlag,
		Intent:      *intentFlag,
		Reset:       *resetFlag,
		Log:         *logFlag,
		LogLimit:    *logLimit,
		Shell:       *shellFlag,
		Exec:        *execFlag,
		CmdArgs:     cmdArgs,
		Stdin:       stdin,
	}, stdout, stderr)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "sandbox error: %v\n", err)
		if code == ExitOK {
			return ExitRuntimeFail
		}
		return code
	}
	return code
}

func runAirlockCmd(args []string, stdout, stderr io.Writer) int {
	flagArgs := args
	var cmdArgs []string
	for i, a := range args {
		if a == "--" {
			flagArgs = args[:i]
			cmdArgs = args[i+1:]
			break
		}
	}

	fs := flag.NewFlagSet("airlock", flag.ContinueOnError)
	fs.SetOutput(stderr)
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	repoRootFlag := fs.String("repo-root", "", "Explicit path to workspace repository root")
	rootFlag := fs.String("root", "", "Override companion_airlock runtime directory")
	reviewDirFlag := fs.String("review-dir", "", "Override unified _PHONE_REVIEW/ overlay directory")
	sandboxRootFlag := fs.String("sandbox-root", "", "Override Level 2 sandbox directory")
	hostRootFS := fs.String("host-rootfs", "", "Optional /proc root dir override")
	initFlag := fs.Bool("init", false, "Initialize companion airlock directories, token & outbox sheet")
	statusFlag := fs.Bool("status", false, "Show bidirectional Phone <-> PC airlock status")
	jsonFlag := fs.Bool("json", false, "Emit structured JSON output")
	tokenFlag := fs.Bool("token", false, "Show masked pairing token fingerprint")
	revealFlag := fs.Bool("reveal", false, "Reveal raw pairing token locally for phone setup")
	rotateFlag := fs.Bool("rotate", false, "Rotate pairing token secret")
	sendFlag := fs.Bool("send", false, "Send a PC -> Phone card into the outbox")
	inboxFlag := fs.Bool("inbox", false, "List recent Phone -> PC inbox entries")
	outboxFlag := fs.Bool("outbox", false, "List recent PC -> Phone outbox cards")
	unackedFlag := fs.Bool("unacked", false, "Filter --outbox to unacknowledged cards only")
	submitPhoneFlag := fs.Bool("submit-phone", false, "Submit a simulated/scripted Phone -> PC request")
	ingestMDFlag := fs.String("ingest-md", "", "Extract fenced script/file blocks from Drive Mobile_Inbox markdown into _PHONE_REVIEW/")
	gatesFlag := fs.Bool("gates", false, "List Tier-2B pending & historical gate tickets")
	approveGate := fs.String("approve-gate", "", "PC-FINAL: approve and execute gate ticket ID via Level 2 sandbox")
	rejectGate := fs.String("reject-gate", "", "PC-FINAL: reject pending gate ticket ID")
	stagedFlag := fs.Bool("staged", false, "List Tier-3 staged incoming phone changes")
	showStaged := fs.String("show-staged", "", "Inspect staged change manifest, base_sha256 drift & content")
	verifyStaged := fs.String("verify-staged", "", "PC-ONLY: verify staged _PHONE_REVIEW/ copy syntax & conflict markers")
	applyStaged := fs.String("apply-staged", "", "PC-FINAL: apply staged change ID to disk (verified + base_sha256 locked)")
	rejectStaged := fs.String("reject-staged", "", "PC-FINAL: reject staged change ID")
	forceFlag := fs.Bool("force", false, "PC-FINAL override for base_sha256 drift on --apply-staged")
	liveTokenFlag := fs.Bool("live-token", false, "Mint single-use Gemini 4 Live ephemeral token server-side")
	pingPhoneFlag := fs.Bool("ping-phone", false, "Probe FaithNet Rung 1 peer RTT and queue a Light-IDE ping card")
	dryRunFlag := fs.Bool("dry-run", false, "Offline dry-run check for --live-token")
	serveFlag := fs.Bool("serve", false, "Serve bidirectional HTTP REST API, Mobile HUD & remote /mcp")
	bindAddr := fs.String("bind", "", "Explicit listen address (default 127.0.0.1:8777 or 0.0.0.0:8777 with --lan)")
	lanFlag := fs.Bool("lan", false, "Bind 0.0.0.0:8777 for FaithNet-HomeRoom LAN (faithnet.lan:8777)")
	limit := fs.Int("limit", airlockDefaultLimit, "Max entries for --inbox / --outbox")
	kind := fs.String("kind", "", "Request/card kind (note|query|ack|action|stage or chat_message|status_update|gate_prompt|build_receipt)")
	title := fs.String("title", "", "Title or headline")
	body := fs.String("body", "", "Message body text")
	t4State := fs.String("t4", "", "Explicit T4 state tag for --send")
	priority := fs.String("priority", "normal", "Outbox priority (normal|high)")
	actionVerb := fs.String("verb", "", "Action verb for --submit-phone --kind action")
	targetPath := fs.String("target-path", "", "Repo-relative target path for --submit-phone --kind stage")
	content := fs.String("content", "", "Inline proposed file content for --kind stage")
	contentFile := fs.String("content-file", "", "Read proposed file content from local file")
	rationale := fs.String("rationale", "", "Rationale for gated action or staged change")
	deviceID := fs.String("device-id", "cli-phone", "Device label for --submit-phone")
	outboxID := fs.String("outbox-id", "", "Outbox message ID for --kind ack")
	reason := fs.String("reason", "", "Decision rationale for approve/reject/apply")
	if err := fs.Parse(flagArgs); err != nil {
		return ExitUsageError
	}
	if len(cmdArgs) == 0 && len(fs.Args()) > 0 {
		cmdArgs = fs.Args()
	}

	agentsDir := strings.TrimSpace(*agentsDirFlag)
	if agentsDir == "" {
		if resolved, err := ResolveAgentsDir(""); err == nil {
			agentsDir = resolved
		}
	}

	code, err := RunAirlock(AirlockCLIOptions{
		AgentsDir:    agentsDir,
		RepoRoot:     *repoRootFlag,
		AirlockRoot:  *rootFlag,
		ReviewDir:    *reviewDirFlag,
		SandboxRoot:  *sandboxRootFlag,
		HostRootFS:   *hostRootFS,
		Init:         *initFlag,
		Status:       *statusFlag,
		JSONOut:      *jsonFlag,
		Token:        *tokenFlag,
		RevealToken:  *revealFlag,
		RotateToken:  *rotateFlag,
		Send:         *sendFlag,
		Inbox:        *inboxFlag,
		Outbox:       *outboxFlag,
		UnackedOnly:  *unackedFlag,
		SubmitPhone:  *submitPhoneFlag,
		IngestMD:     *ingestMDFlag,
		Gates:        *gatesFlag,
		ApproveGate:  *approveGate,
		RejectGate:   *rejectGate,
		Staged:       *stagedFlag,
		ShowStaged:   *showStaged,
		VerifyStaged: *verifyStaged,
		ApplyStaged:  *applyStaged,
		RejectStage:  *rejectStaged,
		Force:        *forceFlag,
		LiveToken:    *liveTokenFlag,
		PingPhone:    *pingPhoneFlag,
		DryRun:       *dryRunFlag,
		Serve:        *serveFlag,
		BindAddr:     *bindAddr,
		LAN:          *lanFlag,
		Limit:        *limit,
		Kind:         *kind,
		Title:        *title,
		Body:         *body,
		T4State:      *t4State,
		Priority:     *priority,
		ActionVerb:   *actionVerb,
		TargetPath:   *targetPath,
		Content:      *content,
		ContentFile:  *contentFile,
		Rationale:    *rationale,
		DeviceID:     *deviceID,
		OutboxID:     *outboxID,
		Reason:       *reason,
		CmdArgs:      cmdArgs,
	}, stdout, stderr)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "airlock error: %v\n", err)
		if code == ExitOK {
			return ExitRuntimeFail
		}
		return code
	}
	return code
}

func runMCPCmd(args []string, stdin io.Reader, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("mcp", flag.ContinueOnError)
	fs.SetOutput(stderr)
	stdioFlag := fs.Bool("stdio", true, "Serve MCP JSON-RPC 2.0 over stdin/stdout")
	agentsDirFlag := fs.String("agents-dir", "", "Explicit path to .agents/ root")
	repoRootFlag := fs.String("repo-root", "", "Explicit path to repository root")
	rootFlag := fs.String("root", "", "Override companion_airlock runtime directory")
	remoteScope := fs.Bool("remote-scope", false, "Run Stdio server restricted to remote_phone MCP scope (7 tools)")
	if err := fs.Parse(args); err != nil {
		return ExitUsageError
	}
	_ = *stdioFlag
	agentsDir := strings.TrimSpace(*agentsDirFlag)
	if agentsDir == "" {
		if resolved, err := ResolveAgentsDir(""); err == nil {
			agentsDir = resolved
		}
	}
	cfg, err := ResolveAirlockConfig(agentsDir, *repoRootFlag, *rootFlag)
	if err != nil {
		_, _ = fmt.Fprintf(stderr, "mcp error: %v\n", err)
		return ExitRuntimeFail
	}
	origin := OriginLocalPC
	if *remoteScope {
		origin = OriginRemotePhone
	}
	if err := ServeMCPStdio(cfg, origin, stdin, stdout); err != nil {
		_, _ = fmt.Fprintf(stderr, "mcp error: %v\n", err)
		return ExitRuntimeFail
	}
	return ExitOK
}

// RunPreflightCmd executes all 19 substrate Block 4 self-audit cogs cleanly.
//
// ### For Architects, Operators & Non-Programmers:
// Runs every module's built-in 4-section self-audit (`types`, `paths`, `host`,
// `signals`, `reel`, `hooks`, `tail`, `bench`, `skills`, `games`, `counsel`,
// `family`, `boot`, `audit`, `pack`, `sandbox`, `airlock`, `bridge_mcp`, `cli`)
// in under a second and prints a clear 19/19 summary.
//
// ### For Systems Programmers & Engine Architects:
// Rejects extraneous flags via FlagSet cleanly, invokes every Block 4 gate
// once, and returns `ExitRuntimeFail` if any CheckResult fails `IsPass()`.
func RunPreflightCmd(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("preflight", flag.ContinueOnError)
	fs.SetOutput(stderr)
	if err := fs.Parse(args); err != nil {
		return ExitUsageError
	}

	checks := []func() CheckResult{
		PreflightTypes,
		PreflightPaths,
		PreflightHost,
		PreflightSignals,
		PreflightReel,
		PreflightHooks,
		PreflightTail,
		PreflightBench,
		PreflightSkills,
		PreflightGames,
		PreflightCounsel,
		PreflightFamily,
		PreflightBoot,
		PreflightAudit,
		PreflightPack,
		PreflightSandbox,
		PreflightAirlock,
		PreflightBridgeMCP,
		PreflightCLI,
	}

	passed := 0
	for _, fn := range checks {
		res := fn()
		_, _ = fmt.Fprintln(stdout, res.FormatLine())
		if res.IsPass() {
			passed++
		}
	}
	_, _ = fmt.Fprintf(stdout, "PREFLIGHT_SUMMARY: %d/%d Block 4 gates passed\n", passed, len(checks))
	if passed != len(checks) {
		return ExitRuntimeFail
	}
	return ExitOK
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Contract Verification Cogs & Pre-Flight Validation Tripwires )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 3: Orchestrated CLI Dispatcher
// Module:        cog.agent.tools.cpi_si_cli.cli
// Mission:       4-section self-audit proving exit codes 0, 2, and help
// routing.
// =============================================================================

// PreflightCLI executes a 4-section pre-flight self-audit for substrate/cli.
//
// @triggers tests/unit/substrate/cli_test.go
//
// ### For Architects, Operators & Non-Programmers:
// Checks in memory that empty args, `version`, invalid verbs, and bad flags
// each produce their exact expected exit code cleanly.
//
// ### For Systems Programmers & Engine Architects:
// Avoids recursion into `RunPreflightCmd`; inspects `ExitOK` and
// `ExitUsageError`
// contracts cleanly via `bytes.Buffer`.
func PreflightCLI() CheckResult {
	const check = "cli_preflight_4section"

	// Micro Check 1 (Always Pass): Empty args & version return ExitOK cleanly.
	var out, errBuf bytes.Buffer
	if code := RunCLI(nil, &out, &errBuf); code != ExitOK || !strings.Contains(out.String(), "Usage:") {
		return CheckFail(SeverityCritical, ModuleIDCLI, check, fmt.Sprintf("Sec 1 help exit mismatch: %d", code))
	}
	out.Reset()
	if code := RunCLI([]string{"version"}, &out, &errBuf); code != ExitOK || !strings.Contains(out.String(), CLIVersion) {
		return CheckFail(SeverityCritical, ModuleIDCLI, check, fmt.Sprintf("Sec 1 version exit mismatch: %d", code))
	}

	// Micro Check 2 (Never Fail): Unknown verb returns ExitUsageError (2).
	out.Reset()
	errBuf.Reset()
	if code := RunCLI([]string{"bogus-verb"}, &out, &errBuf); code != ExitUsageError {
		return CheckFail(SeverityCritical, ModuleIDCLI, check, fmt.Sprintf("Sec 2 unknown verb expected 2, got %d", code))
	}

	// Micro Check 3 (Invariants & Limits): Malformed flag returns ExitUsageError
	// (2).
	out.Reset()
	errBuf.Reset()
	if code := RunCLI([]string{"tail", "--unknown-flag"}, &out, &errBuf); code != ExitUsageError {
		return CheckFail(SeverityCritical, ModuleIDCLI, check, fmt.Sprintf("Sec 3 bad flag expected 2, got %d", code))
	}

	// Micro Check 4 (Emergence): PrintUsage advertises every live subcommand.
	out.Reset()
	PrintUsage(&out)
	usage := out.String()
	for _, verb := range []string{"boot", "host", "reel", "signal", "hook", "tail", "bench", "skills", "games", "counsel", "family", "audit", "pack", "sandbox", "airlock", "mcp", "preflight", "version"} {
		if !strings.Contains(usage, verb) {
			return CheckFail(SeverityCritical, ModuleIDCLI, check, fmt.Sprintf("Sec 4 PrintUsage missing verb %q", verb))
		}
	}

	return CheckPass(ModuleIDCLI, check, "CLI dispatcher & exit-code matrix passed all 4 micro gates.")
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Handshake & Seal )
// =============================================================================
// Engine:        CPI-SI Portable Cognitive BIOS Tooling (cpi-si-cli)
// Stratum:       Layer 3: Orchestrated CLI Dispatcher
// Module:        cog.agent.tools.cpi_si_cli.cli
// Mission:       Expose synchronous readiness predicate for substrate/cli.
// =============================================================================

// IsCLIReady reports whether substrate/cli passes its 4-section self-audit.
//
// ### For Architects, Operators & Non-Programmers:
// Confirms the full CPI-SI command dispatcher is ready for binary launch.
//
// ### For Systems Programmers & Engine Architects:
// Calls `PreflightCLI().IsPass()`.
func IsCLIReady() bool {
	return PreflightCLI().IsPass()
}

// End of substrate/cli.go
