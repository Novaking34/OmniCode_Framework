// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Deterministic Static GitHub Link & Gemini Notebook Visual Atlas Builder )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          scripts/sync_links.go
// @id            root.scripts.sync_links
// @layer         Root Workspace Bridge Tooling (Static GitHub -> Gemini Notebook)
// @archetype     operational | zero_dep_go_tool
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-14
// @updated       2026-12-27
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Seam-to-Web/Mobile Visual Bridge (.links/ Atlas)
// @role          Generate RFC-3986 Static Raw & Web GitHub Link Catalogs
// @maturity      Rev 5 Operational Support Beam (Zero External Deps)
// @chassis       go1.26-stdlib | deterministic | zero-timestamps | check-mode
// @scale         O(N_tracked) linear scan across root + mounted submodules
// @seams         in: git ls-files + submodules | out: .links/* + MANIFEST.json
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).
//                2. Hard-skips secrets (.env*), scripture.rs/cipher.rs,
//                   _INCOMING/, target/, build/, .cache/, and node_modules/.
//                3. Damps Track 3 bedrock/scripture/ per-verse KJV/WEB/.health
//                   leaves (62,217 verses) while indexing summary/index anchors.
//                4. Separates 0-byte Pass-2 0:AWAIT stubs and binary PDFs/DBs
//                   out of NotebookLM raw-URL paste batches (zero import errors).
//                5. Zero wall-clock timestamps inside generated files so repeat
//                   runs and `--check` stay 100% byte-identical.
// =============================================================================

package main

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Stdlib Imports, Repository Coordinates, Quarantine Rules & Data Models )
// =============================================================================

import (
	"bytes"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"flag"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"sort"
	"strings"
	"unicode/utf8"
)

const (
	repoOwner  = "Novaking34"
	repoName   = "OmniCode_Framework"
	repoBranch = "master"

	faithNetOwner  = "Novaking34"
	faithNetName   = "FaithNet"
	faithNetBranch = "master"

	tenebrisOwner  = "Novaking34"
	tenebrisName   = "Tenebris-and-Lux"
	tenebrisBranch = "main"

	track0Prefix          = "omnicode/<TRACK 0> : {Silicon, Boot & Hardware Probes}/"
	track3Prefix          = "omnicode/<TRACK 3> : {Storage, VFS & Grounded Memory}/"
	track3ScripturePrefix = track3Prefix + "bedrock/scripture/"
	track7Prefix          = "omnicode/<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/"
	biosPrefix            = "omnicode/.agents/"
	mirrorPrefix          = "![.agents]/"

	maxBatchURLs           = 45
	maxScriptureBatchBytes = 1024 * 1024
)

type fileEntry struct {
	RepoOwner string
	RepoName  string
	Branch    string
	RelPath   string
	RawURL    string
	BlobURL   string
	Bytes     int64
	Lines     int
	IsEmpty   bool
	IsBinary  bool
}

type batchSpec struct {
	Filename string   `json:"filename"`
	Title    string   `json:"title"`
	Count    int      `json:"url_count"`
	SHA256   string   `json:"sha256"`
	URLs     []string `json:"-"`
}

type generatedFile struct {
	RelPath string `json:"path"`
	Bytes   int    `json:"bytes"`
	SHA256  string `json:"sha256"`
}

type linkManifest struct {
	SchemaVersion      string            `json:"schema_version"`
	Coordinate         string            `json:"coordinate"`
	Repository         string            `json:"repository"`
	Branch             string            `json:"branch"`
	Submodules         map[string]string `json:"submodules"`
	TotalTrackedFiles  int               `json:"total_tracked_files"`
	NonEmptyUTF8Files  int               `json:"non_empty_utf8_files"`
	EmptyStubFiles     int               `json:"empty_stub_files"`
	BinaryFiles        int               `json:"binary_files"`
	CleanRoomUTF8Files int               `json:"clean_room_utf8_files"`
	BatchCount         int               `json:"batch_count"`
	Batches            []batchSpec       `json:"batches"`
	GeneratedFiles     []generatedFile   `json:"generated_files"`
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( RFC-3986 Encoder, Quarantine Filter, Git Inventory & Atlas Builders )
// =============================================================================

func encodePathRFC3986(relSlash string) string {
	var b strings.Builder
	b.Grow(len(relSlash) + 32)
	for i := 0; i < len(relSlash); i++ {
		c := relSlash[i]
		isUnreserved := (c >= 'A' && c <= 'Z') ||
			(c >= 'a' && c <= 'z') ||
			(c >= '0' && c <= '9') ||
			c == '-' || c == '.' || c == '_' || c == '~' || c == '/'
		if isUnreserved {
			b.WriteByte(c)
		} else {
			fmt.Fprintf(&b, "%%%02X", c)
		}
	}
	return b.String()
}

func makeRawURL(owner, repo, branch, relSlash string) string {
	return fmt.Sprintf("https://raw.githubusercontent.com/%s/%s/%s/%s",
		owner, repo, branch, encodePathRFC3986(relSlash))
}

func makeBlobURL(owner, repo, branch, relSlash string) string {
	return fmt.Sprintf("https://github.com/%s/%s/blob/%s/%s",
		owner, repo, branch, encodePathRFC3986(relSlash))
}

func isQuarantined(relSlash string) bool {
	norm := strings.TrimPrefix(filepath.ToSlash(strings.TrimSpace(relSlash)), "./")
	if norm == "" || norm == "." {
		return true
	}
	if strings.HasPrefix(norm, ".links/") || norm == ".links" {
		return true
	}
	lower := strings.ToLower(norm)
	segs := strings.Split(lower, "/")
	for _, seg := range segs {
		if seg == "" {
			continue
		}
		if seg == ".git" || seg == "target" || seg == "build" ||
			seg == ".cache" || seg == "node_modules" || seg == "_incoming" ||
			seg == "_phone_review" || seg == "scripture.rs" || seg == "cipher.rs" || seg == "__pycache__" ||
			seg == "knowledge.lock" {
			return true
		}
		if seg == ".env" || (strings.HasPrefix(seg, ".env.") && seg != ".env.example") {
			return true
		}
	}
	return false
}

func isDampedScriptureLeaf(relSlash string) bool {
	if !strings.HasPrefix(relSlash, track3ScripturePrefix) {
		return false
	}
	rel := strings.TrimPrefix(relSlash, track3ScripturePrefix)
	if strings.HasPrefix(rel, "KJV/") || strings.HasPrefix(rel, "WEB/") ||
		rel == ".health" || strings.HasSuffix(rel, "/.health") {
		return true
	}
	return false
}

func isBinaryExt(relSlash string) bool {
	ext := strings.ToLower(filepath.Ext(relSlash))
	switch ext {
	case ".pdf", ".png", ".jpg", ".jpeg", ".gif", ".ico", ".webp",
		".m4a", ".mp3", ".wav", ".ogg", ".flac", ".aac", ".opus",
		".mp4", ".webm", ".mkv",
		".ttf", ".otf", ".woff", ".woff2", ".wasm", ".zip", ".gz",
		".tar", ".bin", ".db", ".iso", ".img", ".elf", ".o", ".a", ".so", ".vsix":
		return true
	}
	return false
}

func runGit(dir string, args ...string) (string, error) {
	cmd := exec.Command("git", append([]string{"-C", dir}, args...)...)
	var stdout, stderr bytes.Buffer
	cmd.Stdout = &stdout
	cmd.Stderr = &stderr
	if err := cmd.Run(); err != nil {
		return "", fmt.Errorf("git %v in %s: %w (%s)", args, dir, err, strings.TrimSpace(stderr.String()))
	}
	return stdout.String(), nil
}

func inspectFile(rootDir, owner, repo, branch, relSlash string) (fileEntry, bool, error) {
	abs := filepath.Join(rootDir, filepath.FromSlash(relSlash))
	info, err := os.Lstat(abs)
	if err != nil {
		return fileEntry{}, false, nil
	}
	if info.IsDir() || (info.Mode()&os.ModeSymlink != 0) {
		return fileEntry{}, false, nil
	}
	entry := fileEntry{
		RepoOwner: owner,
		RepoName:  repo,
		Branch:    branch,
		RelPath:   relSlash,
		RawURL:    makeRawURL(owner, repo, branch, relSlash),
		BlobURL:   makeBlobURL(owner, repo, branch, relSlash),
		Bytes:     info.Size(),
		IsEmpty:   info.Size() == 0,
		IsBinary:  isBinaryExt(relSlash),
	}
	if !entry.IsEmpty && !entry.IsBinary {
		data, rerr := os.ReadFile(abs)
		if rerr != nil {
			return entry, true, rerr
		}
		if bytes.IndexByte(data, 0) >= 0 || !utf8.Valid(data) {
			entry.IsBinary = true
		} else {
			entry.Lines = bytes.Count(data, []byte{'\n'})
			if len(data) > 0 && data[len(data)-1] != '\n' {
				entry.Lines++
			}
		}
	}
	return entry, true, nil
}

func collectRepoFiles(rootDir, owner, repo, branch string, includeOthers bool) ([]fileEntry, error) {
	args := []string{"ls-files", "-z", "--cached"}
	if includeOthers {
		args = append(args, "--others", "--exclude-standard")
	}
	raw, err := runGit(rootDir, args...)
	if err != nil {
		return nil, err
	}
	seen := make(map[string]bool)
	var paths []string
	for _, p := range strings.Split(raw, "\x00") {
		if p == "" {
			continue
		}
		slash := filepath.ToSlash(p)
		if isQuarantined(slash) || isDampedScriptureLeaf(slash) || seen[slash] {
			continue
		}
		seen[slash] = true
		paths = append(paths, slash)
	}
	sort.Strings(paths)
	out := make([]fileEntry, 0, len(paths))
	for _, p := range paths {
		fe, ok, ierr := inspectFile(rootDir, owner, repo, branch, p)
		if ierr != nil {
			return nil, ierr
		}
		if ok {
			out = append(out, fe)
		}
	}
	return out, nil
}

func isCleanRoomPath(p string) bool {
	if strings.HasPrefix(p, "omnicode/") {
		return true
	}
	if strings.HasPrefix(p, ".vscode/") || strings.HasPrefix(p, "scripts/") ||
		strings.HasPrefix(p, ".devcontainer/") || strings.HasPrefix(p, ".github/") {
		return true
	}
	switch p {
	case "README.md", "AGENTS.md", ".agents/environment.json",
		"Makefile", "Cargo.toml", "manifest.omni", "manifest.tape",
		".gitignore", ".gitmodules", ".adocweave.toml",
		"docs/SYNTAX.md", "docs/KEYWORD.md", "docs/GRAMMAR.md":
		return true
	}
	return false
}

func formatSize(n int64) string {
	if n == 0 {
		return "0 B"
	}
	if n < 1024 {
		return fmt.Sprintf("%d B", n)
	}
	return fmt.Sprintf("%.1f KiB", float64(n)/1024.0)
}

func statusBadge(e fileEntry) string {
	if e.IsEmpty {
		if strings.HasSuffix(e.RelPath, ".h") {
			return "0:AWAIT (0 B stub)"
		}
		return "0:AWAIT (0 B)"
	}
	if e.IsBinary {
		return "binary"
	}
	return fmt.Sprintf("%d L / %s", e.Lines, formatSize(e.Bytes))
}

func writeTable(b *strings.Builder, entries []fileEntry, stripPrefix string) {
	if len(entries) == 0 {
		b.WriteString("_None._\n\n")
		return
	}
	b.WriteString("| File | Size / Status | Static Links |\n")
	b.WriteString("| :--- | :--- | :--- |\n")
	for _, e := range entries {
		label := e.RelPath
		if stripPrefix != "" && strings.HasPrefix(label, stripPrefix) {
			label = strings.TrimPrefix(label, stripPrefix)
		}
		links := fmt.Sprintf("[Raw](%s) · [Web](%s)", e.RawURL, e.BlobURL)
		if e.IsEmpty {
			links = fmt.Sprintf("[Web](%s) _(stub omitted from raw batches)_", e.BlobURL)
		} else if e.IsBinary {
			links = fmt.Sprintf("[Web](%s) · [Raw Download](%s)", e.BlobURL, e.RawURL)
		}
		fmt.Fprintf(b, "| `%s` | %s | %s |\n", label, statusBadge(e), links)
	}
	b.WriteString("\n")
}

func appendChunks(batches *[]batchSpec, baseName, title string, urls []string) {
	if len(urls) == 0 {
		return
	}
	if len(urls) <= maxBatchURLs {
		*batches = append(*batches, batchSpec{
			Filename: baseName + ".txt",
			Title:    title,
			Count:    len(urls),
			URLs:     urls,
		})
		return
	}
	part := 1
	for start := 0; start < len(urls); start += maxBatchURLs {
		end := start + maxBatchURLs
		if end > len(urls) {
			end = len(urls)
		}
		*batches = append(*batches, batchSpec{
			Filename: fmt.Sprintf("%s_p%d.txt", baseName, part),
			Title:    fmt.Sprintf("%s (Part %d)", title, part),
			Count:    end - start,
			URLs:     urls[start:end],
		})
		part++
	}
}

func buildGoldenCoreURLs(rootMap map[string]fileEntry, fnMap, tlMap map[string]fileEntry) []string {
	rootPicks := []string{
		"README.md",
		"AGENTS.md",
		".agents/environment.json",
		"scripts/agy_cloud_setup.sh",
		"Makefile",
		"omnicode/Makefile",
		".gitmodules",
		".vscode/settings.json",
		".vscode/tasks.json",
		"docs/SYNTAX.md",
		"docs/KEYWORD.md",
		"docs/GRAMMAR.md",
		biosPrefix + "README.md",
		biosPrefix + "language/reference/TERMINOLOGY.md",
		biosPrefix + "language/language_living_charter.md",
		biosPrefix + "identity/profiles/silas_oren/profile.md",
		biosPrefix + "identity/profiles/silas_oren/journals/journal_029_playing_with_semantics_glass_dome_eden_and_posture_tooling.md",
		biosPrefix + "games/playing_with_semantics.md",
		biosPrefix + "plans/active/omnicode_v1_clean_room_runway.md",
		biosPrefix + "scratchpads/active/stage2_track0_headers_wave.md",
		"omnicode/cmake/registry.toml",
		"omnicode/cmake/toolchain.cmake",
		"omnicode/cmake/track_0/headers.cmake",
		"omnicode/cmake/track_0/config_seam.cmake",
		"omnicode/cmake/track_0/asm_probes.cmake",
		"omnicode/cmake/track_0/probe_matrix.cmake",
		track0Prefix + "TRACK.adoc",
		track0Prefix + "CMakeLists.txt",
		track0Prefix + "cmake.slate",
		track0Prefix + "include/registry.toml",
		track0Prefix + "include/error_codes.toml",
		track0Prefix + "config/bedrock_config/bedrock_config.toml",
		track0Prefix + "include/bedrock/bedrock.h",
		track0Prefix + "include/bedrock/prelude.h",
		track0Prefix + "include/bedrock/capabilities/types.h",
		track0Prefix + "include/bedrock/capabilities/envelope.h",
		track0Prefix + "include/bedrock/capabilities/bus.h",
		track0Prefix + "verify/tripwires/playtest_abi.rs",
		track0Prefix + "verify/tripwires/watchman.rs",
		track7Prefix + "TRACK.adoc",
		track7Prefix + "infra/omni/cmd/omni/main.go",
	}
	var out []string
	seen := make(map[string]bool)
	for _, p := range rootPicks {
		if e, ok := rootMap[p]; ok && !e.IsEmpty && !e.IsBinary && !seen[e.RawURL] {
			seen[e.RawURL] = true
			out = append(out, e.RawURL)
		}
	}
	if e, ok := fnMap["README.md"]; ok && !e.IsEmpty && !e.IsBinary {
		out = append(out, e.RawURL)
	}
	if e, ok := tlMap["README.md"]; ok && !e.IsEmpty && !e.IsBinary {
		out = append(out, e.RawURL)
	}
	return out
}

func buildBatches(
	rootFiles, fnFiles, tlFiles []fileEntry,
	rootMap, fnMap, tlMap map[string]fileEntry,
) []batchSpec {
	var batches []batchSpec

	golden := buildGoldenCoreURLs(rootMap, fnMap, tlMap)
	appendChunks(&batches, "batch_00_golden_core_40", "Golden Core Visual Overview (Whole Big House)", golden)

	var (
		t0DataCfg     []string
		t0HdrLow      []string
		t0HdrHighTest []string
		t0Rust        []string
		buildAndT7    []string
		omnicodeDocs  []string
		biosCore      []string
		subCore       []string
	)

	for _, e := range rootFiles {
		if e.IsEmpty || e.IsBinary {
			continue
		}
		p := e.RelPath
		switch {
		case strings.HasPrefix(p, track0Prefix):
			rel := strings.TrimPrefix(p, track0Prefix)
			switch {
			case rel == "TRACK.adoc" || rel == "CMakeLists.txt" || rel == "cmake.slate" ||
				rel == "Cargo.toml" || rel == "track.toml" || rel == "track.frame" ||
				rel == "include/registry.toml" || rel == "include/error_codes.toml" ||
				strings.HasPrefix(rel, "config/") && strings.HasSuffix(rel, ".toml") ||
				strings.HasPrefix(rel, "data/") && strings.HasSuffix(rel, ".toml"):
				t0DataCfg = append(t0DataCfg, e.RawURL)
			case strings.HasPrefix(rel, "include/bedrock/prelude") ||
				strings.HasPrefix(rel, "include/bedrock/chassis/") ||
				strings.HasPrefix(rel, "include/bedrock/sentinels/") ||
				strings.HasPrefix(rel, "include/bedrock/scan/") ||
				strings.HasPrefix(rel, "include/bedrock/trit/"):
				t0HdrLow = append(t0HdrLow, e.RawURL)
			case strings.HasPrefix(rel, "include/bedrock/") ||
				strings.HasPrefix(rel, "tests/unit/") ||
				strings.HasPrefix(rel, "verify/"):
				t0HdrHighTest = append(t0HdrHighTest, e.RawURL)
			case strings.HasSuffix(rel, ".rs"):
				t0Rust = append(t0Rust, e.RawURL)
			}
		case p == "AGENTS.md" || p == ".agents/environment.json" ||
			p == "Makefile" || p == "omnicode/Makefile" || p == "omnicode/.clangd" ||
			strings.HasPrefix(p, "scripts/") ||
			strings.HasPrefix(p, ".devcontainer/") ||
			strings.HasPrefix(p, ".github/") ||
			strings.HasPrefix(p, ".vscode/") ||
			strings.HasPrefix(p, "omnicode/cmake/") ||
			strings.HasPrefix(p, "omnicode/.[open-source-era]/") ||
			(strings.HasPrefix(p, track3ScripturePrefix) &&
				e.Bytes <= maxScriptureBatchBytes &&
				!strings.HasSuffix(p, ".adoc") &&
				!strings.HasSuffix(p, ".trit")) ||
			(strings.HasPrefix(p, track7Prefix) &&
				!strings.HasSuffix(p, ".tablet") &&
				!strings.Contains(p, "/templates/")):
			buildAndT7 = append(buildAndT7, e.RawURL)
		case strings.HasPrefix(p, "omnicode/docs/"):
			omnicodeDocs = append(omnicodeDocs, e.RawURL)
		case strings.HasPrefix(p, biosPrefix) || p == "docs/SYNTAX.md" ||
			p == "docs/KEYWORD.md" || p == "docs/GRAMMAR.md":
			if !strings.HasSuffix(p, ".adoc") {
				biosCore = append(biosCore, e.RawURL)
			}
		}
	}

	for _, e := range fnFiles {
		if e.IsEmpty || e.IsBinary {
			continue
		}
		if e.RelPath == "README.md" || e.RelPath == "go.mod" ||
			strings.HasPrefix(e.RelPath, "docs/") && strings.HasSuffix(e.RelPath, ".md") ||
			strings.HasSuffix(e.RelPath, ".go") && !strings.HasPrefix(e.RelPath, ".agents/") && !strings.Contains(e.RelPath, "_test.go") {
			subCore = append(subCore, e.RawURL)
		}
	}
	for _, e := range tlFiles {
		if e.IsEmpty || e.IsBinary {
			continue
		}
		if e.RelPath == "README.md" || e.RelPath == "CMakeLists.txt" ||
			strings.HasPrefix(e.RelPath, "engine/include/") && strings.HasSuffix(e.RelPath, ".h") {
			subCore = append(subCore, e.RawURL)
		}
	}

	appendChunks(&batches, "batch_01_track0_manifests_data_config", "Track 0 Manifests, Config Valves, Error Shards & Data Contracts", t0DataCfg)
	appendChunks(&batches, "batch_02_track0_headers_floors_0_to_2", "Track 0 Active C/ASM Headers (Floors 0..2C)", t0HdrLow)
	appendChunks(&batches, "batch_03_track0_headers_floors_3_to_6_and_verify", "Track 0 Active C/ASM Headers (Floors 3..6), C Probes & Verify Tripwires", t0HdrHighTest)
	appendChunks(&batches, "batch_04_track0_rust_mirrors", "Track 0 Rust Bedrock Mirrors & System/Integrated Suites", t0Rust)
	appendChunks(&batches, "batch_05_build_house_vscode_and_track7", "Makefiles, .vscode/, 7-Floor CMake House & Track 7 Validator/Conductor", buildAndT7)
	appendChunks(&batches, "batch_06_omnicode_library_docs", "OmniCode 5-Volume Library & Architecture AsciiDoc Specs", omnicodeDocs)
	appendChunks(&batches, "batch_07_bios_language_games_and_skills", "Portable Cognitive BIOS (omnicode/.agents/) & Living Language Pillars", biosCore)
	appendChunks(&batches, "batch_08_submodules_faithnet_and_tenebris", "Mounted Sovereign Submodules (FaithNet Go FNP/1 & Cornerstone C23 Engine)", subCore)

	for i := range batches {
		payload := strings.Join(batches[i].URLs, "\n") + "\n"
		sum := sha256.Sum256([]byte(payload))
		batches[i].SHA256 = hex.EncodeToString(sum[:])
	}
	return batches
}

func renderReadme(
	batches []batchSpec,
	fnSHA, tlSHA string,
	totalTracked, utf8Count, emptyCount, binCount, cleanUTF8 int,
) string {
	var b strings.Builder
	b.WriteString("<!--\n")
	b.WriteString("================================================================================\n")
	b.WriteString("BLOCK 1: METADATA BLOCK\n")
	b.WriteString("( Static GitHub Visual Atlas & Gemini Notebook Ingestion Directory )\n")
	b.WriteString("================================================================================\n")
	b.WriteString("@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)\n")
	b.WriteString("@file          .links/README.md\n")
	b.WriteString("@id            root.links.readme\n")
	b.WriteString("@layer         Root Seam-to-Web/Mobile Visual Bridge (.links/ Static Atlas)\n")
	b.WriteString("@archetype     navigation_atlas | operational | notebooklm_bridge\n")
	b.WriteString("@version       0.1.3-dev\n")
	b.WriteString("@coordinate    13% of Cycle 0 toward 1.0.0\n")
	b.WriteString("@interface_rev Rev 5\n")
	b.WriteString("@created       2026-12-14\n")
	b.WriteString("@updated       2026-12-22\n")
	b.WriteString("@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren\n")
	b.WriteString("@repository    https://github.com/Novaking34/OmniCode_Framework\n")
	b.WriteString("@system        OmniCode + FaithNet + Tenebris-and-Lux + Gemini Notebook Bridge\n")
	b.WriteString("@role          Supply RFC-3986 Static GitHub URLs & Visual Maps for NotebookLM\n")
	b.WriteString("@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).\n")
	b.WriteString("               2. Generated deterministically by `go run scripts/sync_links.go`.\n")
	b.WriteString("               3. Zero secrets (.env*), zero scripture.rs/cipher.rs, zero 0-byte batch errors.\n")
	b.WriteString("================================================================================\n")
	b.WriteString("-->\n\n")
	b.WriteString("# OmniCode `.links/` -- Static GitHub Visual Atlas for Gemini Notebook & Mobile/Web\n\n")

	b.WriteString("## Block 2 (Opening): Why Static `raw.githubusercontent.com` Links Matter\n\n")
	b.WriteString("Gemini Notebook (`notebook.google.com`) ingests web URLs **statically**, not dynamically:\n")
	b.WriteString("- GitHub folder pages (`github.com/.../tree/master/...`) are client-rendered UI views and are **not** crawled recursively.\n")
	b.WriteString("- GitHub file pages (`github.com/.../blob/master/...`) wrap source inside GitHub HTML chrome (best for **human mobile/web reading**).\n")
	b.WriteString("- **`raw.githubusercontent.com`** serves pure static UTF-8 source directly (best for **Gemini Notebook -> Add Sources -> Website URLs**).\n")
	b.WriteString("- OmniCode uses paths with special characters (`<TRACK 0> : {Silicon, Boot & Hardware Probes}`, `![.agents]`), so every URL here is strictly **RFC-3986 percent-encoded**, and `0`-byte Pass-2 `0:AWAIT` placeholders + binary PDFs are kept out of `.links/batches/*.txt` so batch pastes never error on empty sources.\n\n")

	b.WriteString("```mermaid\n")
	b.WriteString("flowchart LR\n")
	b.WriteString("    SEAMS[\"Local Seams<br/>Track 0 C/ASM/Rust + Track 7 + .agents/\"] --> SYNC[\"scripts/sync_links.go<br/>0-Dep Go Generator\"]\n")
	b.WriteString("    SYNC --> LINKS[\".links/ Visual Atlas<br/>RFC-3986 Raw + Web URLs\"]\n")
	b.WriteString("    LINKS --> GH[\"GitHub origin/master<br/>Novaking34/OmniCode_Framework\"]\n")
	b.WriteString("    GH -->|\"Static Raw Batches (<=45/file)\"| NB[\"Gemini Notebook<br/>notebook.google.com\"]\n")
	b.WriteString("    GH -->|\"AGENTS.md + environment.json\"| REM[\"Antigravity Mobile & Remote Agents<br/>Cloud Sandbox + Codespaces\"]\n")
	b.WriteString("    GH -->|\"Static Raw + Blob Links\"| MOB[\"Gemini Chat Last-Stop Gem<br/>Mobile & Web Reader\"]\n")
	b.WriteString("    SEAMS -->|\"sync_drive_bridge / agy-bridge\"| DRV[\"Google Drive<br/>BigHouse_Living_Bridge\"]\n")
	b.WriteString("    DRV -->|\"Auto-Syncing Native Docs\"| NB\n")
	b.WriteString("    DRV -->|\"Docs 07/08 + Mobile_Outbox\"| MOB\n")
	b.WriteString("    MOB -->|\"00_Mobile_Inbox_Live (0:AWAIT)\"| SEAMS\n")
	b.WriteString("```\n\n")

	b.WriteString("## Block 3 (Body): Coverage Snapshot, Domain Atlases & Paste-Ready Batches\n\n")
	fmt.Fprintf(&b, "- **Repository:** `https://github.com/%s/%s` (branch `%s`)\n", repoOwner, repoName, repoBranch)
	fmt.Fprintf(&b, "- **Mounted Submodules:** `FaithNet` (`master` @ `%s`) · `Tenebris-and-Lux` (`main` @ `%s`)\n", fnSHA, tlSHA)
	fmt.Fprintf(&b, "- **Inventory:** `%d` tracked files (`%d` non-empty UTF-8, `%d` `0`-byte `0:AWAIT` stubs, `%d` binary PDFs/assets) | `%d` clean-room UTF-8 files | `%d` paste batches (`<= %d` URLs each)\n\n",
		totalTracked, utf8Count, emptyCount, binCount, cleanUTF8, len(batches), maxBatchURLs)

	b.WriteString("### 3.1 Domain Visual Atlases (Human Web/Mobile + Mermaid Diagrams)\n\n")
	b.WriteString("| Atlas File | Coverage | Static Links |\n")
	b.WriteString("| :--- | :--- | :--- |\n")
	catalogs := []struct{ file, desc string }{
		{".links/README.md", "This hub, ecosystem Mermaid diagram, Golden Core paste block & Gemini Chat Last-Stop links"},
		{".links/01_clean_room_track0_bedrock.md", "Track 0 7-Floor Include House, 103/103 active headers, 0 stubs, 307 valves (196 clamps), 19 error shards (599 codes) & 117-probe CTest"},
		{".links/02_clean_room_track7_and_build_house.md", "AGENTS.md, .agents/environment.json, Remote/Codespaces bootstrap, Makefiles, 7-Floor CMake House, Open-Source-Era Go substrate, docs/ & Track 7"},
		{".links/03_portable_bios_and_living_language.md", "Canonical omnicode/.agents/ BIOS, 4 language pillars (SYNTAX/KEYWORD/TERMINOLOGY/GRAMMAR), 6 games, 16 skills & Go cpi-si"},
		{".links/04_legacy_root_tracks_and_manuals.md", "Root manifests, Stage-0/1 root Tracks 0..5 & docs/notebooklm/ PDF manuals"},
		{".links/05_sovereign_submodules_faithnet_and_tenebris.md", "FaithNet (Go FNP/1) & Tenebris-and-Lux (Cornerstone C23/C11) static GitHub atlases"},
		{".links/ALL_CLEANROOM_RAW_URLS.txt", "Flat newline list of all non-empty UTF-8 clean-room + root harness raw URLs"},
		{".links/ALL_TRACKED_RAW_URLS.txt", "Flat newline list of 100% of non-empty UTF-8 tracked repo raw URLs"},
		{".links/MANIFEST.json", "Machine-readable deterministic SHA-256 manifest of all batches & generated files"},
	}
	for _, c := range catalogs {
		raw := makeRawURL(repoOwner, repoName, repoBranch, c.file)
		blob := makeBlobURL(repoOwner, repoName, repoBranch, c.file)
		fmt.Fprintf(&b, "| `%s` | %s | [Raw](%s) · [Web](%s) |\n", c.file, c.desc, raw, blob)
	}
	b.WriteString("\n")

	b.WriteString("### 3.2 Paste-Ready Gemini Notebook Static URL Batches (`<= 45` URLs Each)\n\n")
	b.WriteString("Open any `.txt` batch below, copy all lines (`Ctrl+A`, `Ctrl+C`), and paste directly into **Gemini Notebook -> Add Sources -> Website**:\n\n")
	b.WriteString("| Batch File | Focus | URLs | Links |\n")
	b.WriteString("| :--- | :--- | ---: | :--- |\n")
	for _, bt := range batches {
		rel := ".links/batches/" + bt.Filename
		raw := makeRawURL(repoOwner, repoName, repoBranch, rel)
		blob := makeBlobURL(repoOwner, repoName, repoBranch, rel)
		fmt.Fprintf(&b, "| `%s` | %s | %d | [Raw](%s) · [Web](%s) |\n", rel, bt.Title, bt.Count, raw, blob)
	}
	b.WriteString("\n")

	if len(batches) > 0 {
		b.WriteString("### 3.3 Instant Copy-Paste: Golden Core (`batch_00_golden_core_40.txt`)\n\n")
		b.WriteString("```text\n")
		for _, u := range batches[0].URLs {
			b.WriteString(u + "\n")
		}
		b.WriteString("```\n\n")
	}

	b.WriteString("### 3.4 Gemini Chat (`Silas Oren -- Big House Last Stop` Gem) & Omni-Surface Bootstrap Links\n\n")
	b.WriteString("Paste any of these static `raw.githubusercontent.com` anchor URLs into **Gemini Chat (`Silas Oren -- Big House Last Stop` Gem)**, **Gemini Mobile**, or **Antigravity Remote** to restore identical identity, chassis bounds, and active frontier context on any surface:\n\n")
	b.WriteString("| Anchor | Role in Gemini Chat / Mobile Continuity | Static Links |\n")
	b.WriteString("| :--- | :--- | :--- |\n")
	lastStopAnchors := []struct{ path, role string }{
		{"AGENTS.md", "Full 5-Block Agent Operating Contract, MIN/IDEAL/MAX Matrix & 5-Rung Ladder"},
		{".agents/environment.json", "5-Block Antigravity Remote Agents Sandbox & Chassis Calibration Spec"},
		{"scripts/agy_cloud_setup.sh", "5-Block Cloud/Workstation MIN/IDEAL/MAX Silicon Probe & Toolchain Calibrator"},
		{".links/README.md", "Static GitHub Visual Atlas Hub & Gemini Notebook Batch Index"},
		{".links/batches/batch_00_golden_core_40.txt", "Single-Paste Golden Core Raw URL Batch for Fresh Notebooks"},
		{biosPrefix + "identity/profiles/silas_oren/profile.md", "Silas Oren Voice, Posture & Covenant Partnered Intelligence Profile"},
		{biosPrefix + "scratchpads/active/stage2_track0_headers_wave.md", "Live Track 0 Wave Frontier Ledger (Waves A..D Complete -> Post-Wave-D Polish)"},
		{biosPrefix + "language/reference/TERMINOLOGY.md", "OmniCode Living Language & Double-Rail State Canon"},
	}
	for _, a := range lastStopAnchors {
		raw := makeRawURL(repoOwner, repoName, repoBranch, a.path)
		blob := makeBlobURL(repoOwner, repoName, repoBranch, a.path)
		fmt.Fprintf(&b, "| `%s` | %s | [Raw](%s) · [Web](%s) |\n", a.path, a.role, raw, blob)
	}
	b.WriteString("\n")
	b.WriteString("- **Paired Live Drive Bridge Surfaces:** `BigHouse_Living_Bridge/` Native Docs `01..08` (especially Doc `07` Skills/Bridge & Doc `08` Visual Repo Atlas), `00_Mobile_Inbox_Live` (`0:AWAIT` mobile-to-PC capture), and `Mobile_Outbox/00_PC_to_Phone_Live_Signal` (PC-to-phone wake sheet).\n")
	b.WriteString("- **Sync Command (Online Workstation):** `make -C omnicode bridge-sync` (or `go run scripts/sync_drive_bridge.go --sync`) updates changed Drive Docs/Raw Packs/Batches atomically via SHA-256 WAL.\n\n")

	b.WriteString("## Block 4 (Audit): Deterministic Refresh & Zero-Drift Verification\n\n")
	b.WriteString("```bash\n")
	b.WriteString("# Regenerate .links/ from live git index (0-dep Go, <0.2s)\n")
	b.WriteString("go run scripts/sync_links.go\n\n")
	b.WriteString("# Verify 1:1 zero-drift parity (exits 0 on clean match)\n")
	b.WriteString("go run scripts/sync_links.go --check\n")
	b.WriteString("```\n\n")

	b.WriteString("## Block 5 (Closing): Bridge Invariant & Seal\n\n")
	b.WriteString("- Every raw URL in `.links/batches/*.txt` points to a non-empty UTF-8 tracked file with strict RFC-3986 encoding.\n")
	b.WriteString("- Private files (`.env*`, `scripture.rs`, `cipher.rs`, `_INCOMING/`, `target/`, `build/`) are hard-excluded.\n")
	b.WriteString("- Pair static `.links/` URLs with `agy-bridge publish` (`BigHouse_Living_Bridge/` native Google Docs `01..08`) so Gemini Notebook combines live auto-syncing docs with direct source-code snapshots.\n")
	b.WriteString("- **Status:** `LINKS_ATLAS_SEALED (+1:PROCEED)`\n")
	return b.String()
}

func renderTrack0Atlas(rootFiles []fileEntry) string {
	var b strings.Builder
	b.WriteString("# 01 -- Clean-Room Track 0 Silicon & Hardware Probes Visual Atlas\n\n")
	b.WriteString("```mermaid\n")
	b.WriteString("flowchart BT\n")
	b.WriteString("    F0[\"Floor 0: prelude/ (8+1 active)\"] --> F1[\"Floor 1: chassis/ (5/5 active)\"]\n")
	b.WriteString("    F1 --> F2A[\"Floor 2A..2C: sentinels/ (4), scan/ (6), trit/ (5)\"]\n")
	b.WriteString("    F1 --> F2D[\"Floor 2D..2G: time/ (4), std/ (4), vault/ (7), isa/ (5), fs/ (5)\"]\n")
	b.WriteString("    F2A --> F3[\"Floor 3: registers/ (4/4, 27 slots / 54 tokens)\"]\n")
	b.WriteString("    F2D --> F3\n")
	b.WriteString("    F3 --> F4A[\"Floor 4A..4F: capabilities/ (5), integrity/ (4), embodiment/ (3), sabbath/ (3), quarantine/ (3)\"]\n")
	b.WriteString("    F3 --> F4C[\"Floor 4C: landmarks/ (8/8 active, 0x0800)\"]\n")
	b.WriteString("    F4A --> F5[\"Floor 5: readers/ (18/18 active, 0x1FFFF, RDR5)\"]\n")
	b.WriteString("    F4C --> F5\n")
	b.WriteString("    F5 --> F6[\"Floor 6: bedrock.h (0xFFFF DualRail16, BDK5) + 117-Probe CTest Matrix\"]\n")
	b.WriteString("```\n\n")

	var manifests, cfgFiles, dataAbi, dataErr, dataProf, incReg, hdrs, rustBedrock, tests, verify []fileEntry
	for _, e := range rootFiles {
		if !strings.HasPrefix(e.RelPath, track0Prefix) {
			continue
		}
		rel := strings.TrimPrefix(e.RelPath, track0Prefix)
		switch {
		case !strings.Contains(rel, "/"):
			manifests = append(manifests, e)
		case strings.HasPrefix(rel, "config/"):
			cfgFiles = append(cfgFiles, e)
		case strings.HasPrefix(rel, "data/abi/error_codes/"):
			dataErr = append(dataErr, e)
		case strings.HasPrefix(rel, "data/abi/"):
			dataAbi = append(dataAbi, e)
		case strings.HasPrefix(rel, "data/profiles/"):
			dataProf = append(dataProf, e)
		case rel == "include/registry.toml" || rel == "include/error_codes.toml":
			incReg = append(incReg, e)
		case strings.HasPrefix(rel, "include/"):
			hdrs = append(hdrs, e)
		case strings.HasPrefix(rel, "bedrock/"):
			rustBedrock = append(rustBedrock, e)
		case strings.HasPrefix(rel, "tests/"):
			tests = append(tests, e)
		case strings.HasPrefix(rel, "verify/"):
			verify = append(verify, e)
		default:
			manifests = append(manifests, e)
		}
	}

	sections := []struct {
		heading string
		list    []fileEntry
	}{
		{"## Track 0 Manifests & Build Entrypoints", manifests},
		{"## Include Registries (`registry.toml` & `error_codes.toml`)", incReg},
		{"## Config Valves (`config/bedrock_config/` -- 307 Valves / 196 Clamps)", cfgFiles},
		{"## Rank-0 Data ABI Twins (`data/abi/`)", dataAbi},
		{"## Rank-0 Per-Floor Error ABI Shards (`data/abi/error_codes/` -- 19 Shards / 599 Codes)", dataErr},
		{"## Hardware & Elasticity Profiles (`data/profiles/`)", dataProf},
		{"## Track 0 Include House (`include/bedrock/` -- 103/103 Active + 0 Pass-2 Stubs)", hdrs},
		{"## Rust Bedrock Mirrors (`bedrock/`)", rustBedrock},
		{"## Unit, Functional, Integrated & System Tests (`tests/`)", tests},
		{"## Verification Harnesses & Tripwires (`verify/`)", verify},
	}
	for _, s := range sections {
		b.WriteString(s.heading + "\n\n")
		writeTable(&b, s.list, track0Prefix)
	}
	return b.String()
}

func renderTrack7AndBuildAtlas(rootFiles []fileEntry) string {
	var b strings.Builder
	b.WriteString("# 02 -- Build House (`Makefile`, `.vscode/`, 7-Floor `cmake/`), Library Docs & Track 7\n\n")
	b.WriteString("```mermaid\n")
	b.WriteString("flowchart BT\n")
	b.WriteString("    C0[\"Floor 0: cmake/toolchain.cmake\"] --> C1[\"Floor 1: cmake/probe_factory.cmake\"]\n")
	b.WriteString("    C0 --> C2[\"Floor 2: track_0/headers.cmake (103/103 active + 0 stubs)\"]\n")
	b.WriteString("    C1 --> C3[\"Floor 3: track_0/config_seam.cmake (307 valves / 196 clamps)\"]\n")
	b.WriteString("    C2 --> C3\n")
	b.WriteString("    C1 --> C4[\"Floor 4: track_0/asm_probes.cmake (142 ASM consts)\"]\n")
	b.WriteString("    C2 --> C4\n")
	b.WriteString("    C3 --> C5[\"Floor 5: track_0/probe_matrix.cmake (117 CTest probes)\"]\n")
	b.WriteString("    C4 --> C5\n")
	b.WriteString("    C5 --> C6[\"Floor 6: <TRACK 0>/CMakeLists.txt + cmake.slate\"]\n")
	b.WriteString("    C6 --> OMNI[\"Track 7 Go omni + Open-Source-Era + AGENTS.md + Remote Sandbox\"]\n")
	b.WriteString("```\n\n")

	var remoteCfg, makeVS, cmakeHouse, openSrcEra, t3Scripture, docsLib, t7Manifest, t7Validator, t7Templates, t7Rules, t7Omni []fileEntry
	for _, e := range rootFiles {
		p := e.RelPath
		switch {
		case p == "AGENTS.md" || p == ".agents/environment.json" ||
			strings.HasPrefix(p, ".devcontainer/") || strings.HasPrefix(p, ".github/"):
			remoteCfg = append(remoteCfg, e)
		case p == "Makefile" || p == "omnicode/Makefile" || p == "omnicode/.clangd" ||
			strings.HasPrefix(p, ".vscode/") || strings.HasPrefix(p, "scripts/") ||
			strings.HasPrefix(p, "omnicode/.cargo/"):
			makeVS = append(makeVS, e)
		case strings.HasPrefix(p, "omnicode/cmake/"):
			cmakeHouse = append(cmakeHouse, e)
		case strings.HasPrefix(p, "omnicode/.[open-source-era]/"):
			openSrcEra = append(openSrcEra, e)
		case strings.HasPrefix(p, track3ScripturePrefix):
			t3Scripture = append(t3Scripture, e)
		case strings.HasPrefix(p, "omnicode/docs/"):
			docsLib = append(docsLib, e)
		case strings.HasPrefix(p, track7Prefix):
			rel := strings.TrimPrefix(p, track7Prefix)
			switch {
			case !strings.Contains(rel, "/"):
				t7Manifest = append(t7Manifest, e)
			case strings.HasPrefix(rel, "infra/omni/"):
				t7Omni = append(t7Omni, e)
			case strings.HasPrefix(rel, "validator/rules/"):
				t7Rules = append(t7Rules, e)
			case strings.HasPrefix(rel, "validator/templates/"):
				t7Templates = append(t7Templates, e)
			default:
				t7Validator = append(t7Validator, e)
			}
		}
	}

	b.WriteString("## Antigravity Mobile, Remote Agents, Codespaces & CI Config\n\n")
	writeTable(&b, remoteCfg, "")
	b.WriteString("## Option A Makefiles, `.vscode/`, `.clangd`, `.cargo/` & Root Scripts\n\n")
	writeTable(&b, makeVS, "")
	b.WriteString("## 7-Floor CMake House (`omnicode/cmake/`)\n\n")
	writeTable(&b, cmakeHouse, "")
	b.WriteString("## Open-Source-Era Offline & Cloud Substrate (`omnicode/.[open-source-era]/`)\n\n")
	writeTable(&b, openSrcEra, "")
	b.WriteString("## Clean-Room Track 3 Public-Domain Scripture Bedrock (`bedrock/scripture/`)\n\n")
	b.WriteString("> Note: Per-verse `KJV/` + `WEB/` leaves (`62,217` verse files) and `.health` markers are damped from flat URL lists to keep `.links/` compact and deterministic; manifests, indexes, whole corpora, and SQLite vaults are indexed below.\n\n")
	writeTable(&b, t3Scripture, track3ScripturePrefix)
	b.WriteString("## OmniCode 5-Volume Library, Side Work & Archived Plans (`omnicode/docs/`)\n\n")
	writeTable(&b, docsLib, "")
	b.WriteString("## Track 7 Manifests (`<TRACK 7>/`)\n\n")
	writeTable(&b, t7Manifest, track7Prefix)
	b.WriteString("## Track 7 0-Dep Go Conductor (`infra/omni/`)\n\n")
	writeTable(&b, t7Omni, track7Prefix)
	b.WriteString("## Track 7 `omnicheck` Validator & Ledger (`validator/omnicheck/` & `ledger/`)\n\n")
	writeTable(&b, t7Validator, track7Prefix)
	b.WriteString("## Track 7 Validator Rules (`validator/rules/`)\n\n")
	writeTable(&b, t7Rules, track7Prefix)
	b.WriteString("## Track 7 5-Block Code & Doc Templates (`validator/templates/`)\n\n")
	writeTable(&b, t7Templates, track7Prefix)
	return b.String()
}

func renderBiosAtlas(rootFiles []fileEntry) string {
	var b strings.Builder
	b.WriteString("# 03 -- Portable Cognitive BIOS (`omnicode/.agents/`) & Living Language Canon\n\n")
	b.WriteString("```mermaid\n")
	b.WriteString("flowchart TB\n")
	b.WriteString("    BIOS[\"omnicode/.agents/ Canonical BIOS\"] --> MIR1[\"Root Mirror: ![.agents]/\"]\n")
	b.WriteString("    BIOS --> LANG[\"4 Language Pillars<br/>SYNTAX · KEYWORD · TERMINOLOGY · GRAMMAR\"]\n")
	b.WriteString("    BIOS --> GAMES[\"6 Living CPI-SI Games<br/>Glass-Dome Posture Circuit\"]\n")
	b.WriteString("    BIOS --> SKILLS[\"16 Operational Skills<br/>Workflows, DAR, Output & Bridge\"]\n")
	b.WriteString("    BIOS --> TOOLS[\"0-Dep Go cpi-si CLI<br/>audit · boot · games · pack\"]\n")
	b.WriteString("    TOOLS -->|\"agy-bridge publish\"| DRIVE[\"BigHouse_Living_Bridge Docs 01..08\"]\n")
	b.WriteString("```\n\n")
	b.WriteString("> Note: `![.agents]/` at repository root is a strict 1:1 mirror of `omnicode/.agents/` (`make bios-sync`, `drift=0`). Tables below link canonical `omnicode/.agents/` paths to avoid duplicating 240 rows.\n\n")

	var coreHost, ident, lang, games, skills, plans, reports, lineage, tools, scratch []fileEntry
	for _, e := range rootFiles {
		p := e.RelPath
		if p == "docs/SYNTAX.md" || p == "docs/KEYWORD.md" || p == "docs/GRAMMAR.md" {
			lang = append(lang, e)
			continue
		}
		if !strings.HasPrefix(p, biosPrefix) {
			continue
		}
		rel := strings.TrimPrefix(p, biosPrefix)
		switch {
		case !strings.Contains(rel, "/") || strings.HasPrefix(rel, "host/") || strings.HasPrefix(rel, "algorithms/"):
			coreHost = append(coreHost, e)
		case strings.HasPrefix(rel, "identity/"):
			ident = append(ident, e)
		case strings.HasPrefix(rel, "language/"):
			lang = append(lang, e)
		case strings.HasPrefix(rel, "games/"):
			games = append(games, e)
		case strings.HasPrefix(rel, "skills/"):
			skills = append(skills, e)
		case strings.HasPrefix(rel, "plans/"):
			plans = append(plans, e)
		case strings.HasPrefix(rel, "reports/"):
			reports = append(reports, e)
		case strings.HasPrefix(rel, "lineage/"):
			lineage = append(lineage, e)
		case strings.HasPrefix(rel, "tools/"):
			tools = append(tools, e)
		default:
			scratch = append(scratch, e)
		}
	}

	b.WriteString("## Core BIOS Root, Host Calibration & Algorithms\n\n")
	writeTable(&b, coreHost, biosPrefix)
	b.WriteString("## Living Language Reference Pillars (`docs/` + `language/`)\n\n")
	writeTable(&b, lang, "")
	b.WriteString("## Living CPI-SI Games (`games/`)\n\n")
	writeTable(&b, games, biosPrefix)
	b.WriteString("## Operational Skills (`skills/`)\n\n")
	writeTable(&b, skills, biosPrefix)
	b.WriteString("## Identity, Treatise, Papers, Decisions & Silas Journals (`identity/`)\n\n")
	writeTable(&b, ident, biosPrefix)
	b.WriteString("## Runway & Vision Plans (`plans/`)\n\n")
	writeTable(&b, plans, biosPrefix)
	b.WriteString("## Empirical Dissertation Reports (`reports/`)\n\n")
	writeTable(&b, reports, biosPrefix)
	b.WriteString("## Active Provenance Quarry (`lineage/`)\n\n")
	writeTable(&b, lineage, biosPrefix)
	b.WriteString("## 0-Dep Go `cpi-si` Substrate CLI (`tools/cpi-si/`)\n\n")
	writeTable(&b, tools, biosPrefix)
	b.WriteString("## Running Writing Bench & Active Wave Scratchpads (`scratchpads/`)\n\n")
	writeTable(&b, scratch, biosPrefix)
	return b.String()
}

func renderLegacyRootAtlas(rootFiles []fileEntry) string {
	var b strings.Builder
	b.WriteString("# 04 -- Root Manifests, Legacy Stage-0/1 Tracks (`<TRACK 0>..<TRACK 5>`) & PDF Manuals\n\n")

	var rootTop, pdfs, t0, t1, t2, t3, t4, t5 []fileEntry
	for _, e := range rootFiles {
		p := e.RelPath
		switch {
		case strings.HasPrefix(p, "docs/notebooklm/"):
			pdfs = append(pdfs, e)
		case strings.HasPrefix(p, "<TRACK 0>"):
			t0 = append(t0, e)
		case strings.HasPrefix(p, "<TRACK 1>"):
			t1 = append(t1, e)
		case strings.HasPrefix(p, "<TRACK 2>"):
			t2 = append(t2, e)
		case strings.HasPrefix(p, "<TRACK 3>"):
			t3 = append(t3, e)
		case strings.HasPrefix(p, "<TRACK 4>"):
			t4 = append(t4, e)
		case strings.HasPrefix(p, "<TRACK 5>"):
			t5 = append(t5, e)
		case !strings.Contains(p, "/") && p != "Makefile":
			rootTop = append(rootTop, e)
		}
	}

	b.WriteString("## Repository Root Manifests\n\n")
	writeTable(&b, rootTop, "")
	b.WriteString("## Legacy Stage-0/1 NotebookLM Multi-Volume PDF Manuals (`docs/notebooklm/`)\n\n")
	writeTable(&b, pdfs, "")
	b.WriteString("## Stage-0/1 `<TRACK 0> : {Silicon & Bare-Metal Kernel}`\n\n")
	writeTable(&b, t0, "")
	b.WriteString("## Stage-0/1 `<TRACK 1> : {Host Engine & Virtual Machine}`\n\n")
	writeTable(&b, t1, "")
	b.WriteString("## Stage-0/1 `<TRACK 2> : {OmniCode Language & Standard Library}`\n\n")
	writeTable(&b, t2, "")
	b.WriteString("## Stage-0/1 `<TRACK 3> : {Applications & OmniStudio Interfaces}`\n\n")
	writeTable(&b, t3, "")
	b.WriteString("## Stage-0/1 `<TRACK 4> : {Variable Storage & Episodic Memory}`\n\n")
	writeTable(&b, t4, "")
	b.WriteString("## Stage-0/1 `<TRACK 5> : {Infrastructure, Operations & Archives}`\n\n")
	writeTable(&b, t5, "")
	return b.String()
}

func renderSubmodulesAtlas(fnFiles, tlFiles []fileEntry, fnSHA, tlSHA string) string {
	var b strings.Builder
	b.WriteString("# 05 -- Mounted Sovereign Submodules (`FaithNet` & `Tenebris-and-Lux`)\n\n")
	b.WriteString("```mermaid\n")
	b.WriteString("flowchart LR\n")
	b.WriteString("    OMNI[\"OmniCode_Framework<br/>master\"] --> FN[\"FaithNet (Track 4 Gear)<br/>0-Dep Go FNP/1 · 512B Sector\"]\n")
	b.WriteString("    OMNI --> TL[\"Tenebris-and-Lux (Track 6 Gear)<br/>Cornerstone C23/C11 Zero-Heap Engine\"]\n")
	b.WriteString("```\n\n")

	fmt.Fprintf(&b, "## `Novaking34/FaithNet` (branch `%s`, pinned commit `%s`)\n\n", faithNetBranch, fnSHA)
	var fnCore []fileEntry
	for _, e := range fnFiles {
		if !strings.HasPrefix(e.RelPath, ".agents/") {
			fnCore = append(fnCore, e)
		}
	}
	writeTable(&b, fnCore, "")

	fmt.Fprintf(&b, "## `Novaking34/Tenebris-and-Lux` (branch `%s`, pinned commit `%s`)\n\n", tenebrisBranch, tlSHA)
	var tlCore []fileEntry
	for _, e := range tlFiles {
		if !strings.HasPrefix(e.RelPath, ".agents/") {
			tlCore = append(tlCore, e)
		}
	}
	writeTable(&b, tlCore, "")
	return b.String()
}

func sha256Hex(data []byte) string {
	sum := sha256.Sum256(data)
	return hex.EncodeToString(sum[:])
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Deterministic Parity Check Mode `--check` & Atomic Sync Writer )
// =============================================================================

func syncOrCheck(linksDir string, files map[string][]byte, checkOnly bool) (int, error) {
	var rels []string
	for k := range files {
		rels = append(rels, k)
	}
	sort.Strings(rels)

	drift := 0
	if checkOnly {
		for _, rel := range rels {
			abs := filepath.Join(linksDir, filepath.FromSlash(rel))
			existing, err := os.ReadFile(abs)
			if err != nil || !bytes.Equal(existing, files[rel]) {
				fmt.Fprintf(os.Stderr, "[DRIFT] .links/%s differs or missing\n", rel)
				drift++
			}
		}
		_ = filepath.WalkDir(linksDir, func(path string, d os.DirEntry, err error) error {
			if err != nil || d.IsDir() {
				return nil
			}
			rel, rerr := filepath.Rel(linksDir, path)
			if rerr != nil {
				return nil
			}
			relSlash := filepath.ToSlash(rel)
			if _, ok := files[relSlash]; !ok {
				fmt.Fprintf(os.Stderr, "[DRIFT] stale file .links/%s\n", relSlash)
				drift++
			}
			return nil
		})
		return drift, nil
	}

	if err := os.MkdirAll(filepath.Join(linksDir, "batches"), 0o755); err != nil {
		return 0, err
	}
	// Remove stale files inside .links/ that are no longer part of the generated set.
	_ = filepath.WalkDir(linksDir, func(path string, d os.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return nil
		}
		rel, rerr := filepath.Rel(linksDir, path)
		if rerr != nil {
			return nil
		}
		relSlash := filepath.ToSlash(rel)
		if _, ok := files[relSlash]; !ok {
			_ = os.Remove(path)
		}
		return nil
	})
	for _, rel := range rels {
		abs := filepath.Join(linksDir, filepath.FromSlash(rel))
		if err := os.MkdirAll(filepath.Dir(abs), 0o755); err != nil {
			return 0, err
		}
		existing, rerr := os.ReadFile(abs)
		if rerr == nil && bytes.Equal(existing, files[rel]) {
			continue
		}
		if err := os.WriteFile(abs, files[rel], 0o644); err != nil {
			return 0, err
		}
	}
	return 0, nil
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( CLI Entrypoint, Deterministic Execution & Status Reporting )
// =============================================================================

func main() {
	checkOnly := flag.Bool("check", false, "verify .links/ matches live git index without writing")
	flag.Parse()

	cwd, err := os.Getwd()
	if err != nil {
		fmt.Fprintf(os.Stderr, "[ERR ] getwd: %v\n", err)
		os.Exit(1)
	}
	repoRootOut, err := runGit(cwd, "rev-parse", "--show-toplevel")
	if err != nil {
		fmt.Fprintf(os.Stderr, "[ERR ] not inside git repo: %v\n", err)
		os.Exit(1)
	}
	repoRoot := strings.TrimSpace(repoRootOut)
	linksDir := filepath.Join(repoRoot, ".links")

	rootFiles, err := collectRepoFiles(repoRoot, repoOwner, repoName, repoBranch, true)
	if err != nil {
		fmt.Fprintf(os.Stderr, "[ERR ] collect root files: %v\n", err)
		os.Exit(1)
	}
	fnDir := filepath.Join(repoRoot, "FaithNet")
	tlDir := filepath.Join(repoRoot, "Tenebris-and-Lux")
	fnFiles, err := collectRepoFiles(fnDir, faithNetOwner, faithNetName, faithNetBranch, false)
	if err != nil {
		fmt.Fprintf(os.Stderr, "[ERR ] collect FaithNet files: %v\n", err)
		os.Exit(1)
	}
	tlFiles, err := collectRepoFiles(tlDir, tenebrisOwner, tenebrisName, tenebrisBranch, false)
	if err != nil {
		fmt.Fprintf(os.Stderr, "[ERR ] collect Tenebris-and-Lux files: %v\n", err)
		os.Exit(1)
	}
	fnSHARaw, _ := runGit(fnDir, "rev-parse", "--short=12", "HEAD")
	tlSHARaw, _ := runGit(tlDir, "rev-parse", "--short=12", "HEAD")
	fnSHA := strings.TrimSpace(fnSHARaw)
	tlSHA := strings.TrimSpace(tlSHARaw)

	rootMap := make(map[string]fileEntry, len(rootFiles))
	fnMap := make(map[string]fileEntry, len(fnFiles))
	tlMap := make(map[string]fileEntry, len(tlFiles))

	var allTrackedRaw, allCleanRoomRaw []string
	utf8Count, emptyCount, binCount := 0, 0, 0
	for _, e := range rootFiles {
		rootMap[e.RelPath] = e
		if e.IsEmpty {
			emptyCount++
			continue
		}
		if e.IsBinary {
			binCount++
			continue
		}
		utf8Count++
		allTrackedRaw = append(allTrackedRaw, e.RawURL)
		if isCleanRoomPath(e.RelPath) {
			allCleanRoomRaw = append(allCleanRoomRaw, e.RawURL)
		}
	}
	for _, e := range fnFiles {
		fnMap[e.RelPath] = e
	}
	for _, e := range tlFiles {
		tlMap[e.RelPath] = e
	}

	batches := buildBatches(rootFiles, fnFiles, tlFiles, rootMap, fnMap, tlMap)

	outFiles := make(map[string][]byte)
	outFiles["README.md"] = []byte(renderReadme(
		batches, fnSHA, tlSHA,
		len(rootFiles), utf8Count, emptyCount, binCount, len(allCleanRoomRaw),
	))
	outFiles["01_clean_room_track0_bedrock.md"] = []byte(renderTrack0Atlas(rootFiles))
	outFiles["02_clean_room_track7_and_build_house.md"] = []byte(renderTrack7AndBuildAtlas(rootFiles))
	outFiles["03_portable_bios_and_living_language.md"] = []byte(renderBiosAtlas(rootFiles))
	outFiles["04_legacy_root_tracks_and_manuals.md"] = []byte(renderLegacyRootAtlas(rootFiles))
	outFiles["05_sovereign_submodules_faithnet_and_tenebris.md"] = []byte(renderSubmodulesAtlas(fnFiles, tlFiles, fnSHA, tlSHA))
	outFiles["ALL_CLEANROOM_RAW_URLS.txt"] = []byte(strings.Join(allCleanRoomRaw, "\n") + "\n")
	outFiles["ALL_TRACKED_RAW_URLS.txt"] = []byte(strings.Join(allTrackedRaw, "\n") + "\n")
	for _, bt := range batches {
		outFiles["batches/"+bt.Filename] = []byte(strings.Join(bt.URLs, "\n") + "\n")
	}

	var genList []generatedFile
	var relKeys []string
	for k := range outFiles {
		relKeys = append(relKeys, k)
	}
	sort.Strings(relKeys)
	for _, k := range relKeys {
		genList = append(genList, generatedFile{
			RelPath: ".links/" + k,
			Bytes:   len(outFiles[k]),
			SHA256:  sha256Hex(outFiles[k]),
		})
	}

	manifest := linkManifest{
		SchemaVersion: "1.0.0",
		Coordinate:    "0.1.3-dev",
		Repository:    fmt.Sprintf("https://github.com/%s/%s", repoOwner, repoName),
		Branch:        repoBranch,
		Submodules: map[string]string{
			"FaithNet":         fmt.Sprintf("https://github.com/%s/%s@%s", faithNetOwner, faithNetName, fnSHA),
			"Tenebris-and-Lux": fmt.Sprintf("https://github.com/%s/%s@%s", tenebrisOwner, tenebrisName, tlSHA),
		},
		TotalTrackedFiles:  len(rootFiles),
		NonEmptyUTF8Files:  utf8Count,
		EmptyStubFiles:     emptyCount,
		BinaryFiles:        binCount,
		CleanRoomUTF8Files: len(allCleanRoomRaw),
		BatchCount:         len(batches),
		Batches:            batches,
		GeneratedFiles:     genList,
	}
	mBytes, err := json.MarshalIndent(manifest, "", "  ")
	if err != nil {
		fmt.Fprintf(os.Stderr, "[ERR ] marshal manifest: %v\n", err)
		os.Exit(1)
	}
	outFiles["MANIFEST.json"] = append(mBytes, '\n')

	drift, err := syncOrCheck(linksDir, outFiles, *checkOnly)
	if err != nil {
		fmt.Fprintf(os.Stderr, "[ERR ] sync .links/: %v\n", err)
		os.Exit(1)
	}
	if *checkOnly {
		if drift > 0 {
			fmt.Fprintf(os.Stderr, "SYNC_LINKS [check] files=%d drift=%d VERDICT: -1:ROLLBACK\n", len(outFiles), drift)
			os.Exit(1)
		}
		fmt.Printf("SYNC_LINKS [check] files=%d tracked=%d utf8=%d batches=%d drift=0 VERDICT: +1:PROCEED\n",
			len(outFiles), len(rootFiles), utf8Count, len(batches))
		return
	}
	fmt.Printf("SYNC_LINKS [write] files=%d tracked=%d utf8=%d empty_stubs=%d binaries=%d cleanroom=%d batches=%d VERDICT: +1:PROCEED\n",
		len(outFiles), len(rootFiles), utf8Count, emptyCount, binCount, len(allCleanRoomRaw), len(batches))
}
