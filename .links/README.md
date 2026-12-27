<!--
================================================================================
BLOCK 1: METADATA BLOCK
( Static GitHub Visual Atlas & Gemini Notebook Ingestion Directory )
================================================================================
@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@file          .links/README.md
@id            root.links.readme
@layer         Root Seam-to-Web/Mobile Visual Bridge (.links/ Static Atlas)
@archetype     navigation_atlas | operational | notebooklm_bridge
@version       0.1.3-dev
@coordinate    13% of Cycle 0 toward 1.0.0
@interface_rev Rev 5
@created       2026-12-14
@updated       2026-12-22
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode + FaithNet + Tenebris-and-Lux + Gemini Notebook Bridge
@role          Supply RFC-3986 Static GitHub URLs & Visual Maps for NotebookLM
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).
               2. Generated deterministically by `go run scripts/sync_links.go`.
               3. Zero secrets (.env*), zero scripture.rs/cipher.rs, zero 0-byte batch errors.
================================================================================
-->

# OmniCode `.links/` -- Static GitHub Visual Atlas for Gemini Notebook & Mobile/Web

## Block 2 (Opening): Why Static `raw.githubusercontent.com` Links Matter

Gemini Notebook (`notebook.google.com`) ingests web URLs **statically**, not dynamically:
- GitHub folder pages (`github.com/.../tree/master/...`) are client-rendered UI views and are **not** crawled recursively.
- GitHub file pages (`github.com/.../blob/master/...`) wrap source inside GitHub HTML chrome (best for **human mobile/web reading**).
- **`raw.githubusercontent.com`** serves pure static UTF-8 source directly (best for **Gemini Notebook -> Add Sources -> Website URLs**).
- OmniCode uses paths with special characters (`<TRACK 0> : {Silicon, Boot & Hardware Probes}`, `![.agents]`), so every URL here is strictly **RFC-3986 percent-encoded**, and `0`-byte Pass-2 `0:AWAIT` placeholders + binary PDFs are kept out of `.links/batches/*.txt` so batch pastes never error on empty sources.

```mermaid
flowchart LR
    SEAMS["Local Seams<br/>Track 0 C/ASM/Rust + Track 7 + .agents/"] --> SYNC["scripts/sync_links.go<br/>0-Dep Go Generator"]
    SYNC --> LINKS[".links/ Visual Atlas<br/>RFC-3986 Raw + Web URLs"]
    LINKS --> GH["GitHub origin/master<br/>Novaking34/OmniCode_Framework"]
    GH -->|"Static Raw Batches (<=45/file)"| NB["Gemini Notebook<br/>notebook.google.com"]
    GH -->|"AGENTS.md + environment.json"| REM["Antigravity Mobile & Remote Agents<br/>Cloud Sandbox + Codespaces"]
    GH -->|"Static Raw + Blob Links"| MOB["Gemini Chat Last-Stop Gem<br/>Mobile & Web Reader"]
    SEAMS -->|"sync_drive_bridge / agy-bridge"| DRV["Google Drive<br/>BigHouse_Living_Bridge"]
    DRV -->|"Auto-Syncing Native Docs"| NB
    DRV -->|"Docs 07/08 + Mobile_Outbox"| MOB
    MOB -->|"00_Mobile_Inbox_Live (0:AWAIT)"| SEAMS
```

## Block 3 (Body): Coverage Snapshot, Domain Atlases & Paste-Ready Batches

- **Repository:** `https://github.com/Novaking34/OmniCode_Framework` (branch `master`)
- **Mounted Submodules:** `FaithNet` (`master` @ `de59075ad9b5`) · `Tenebris-and-Lux` (`main` @ `a080a2f63cb3`)
- **Inventory:** `2100` tracked files (`1929` non-empty UTF-8, `113` `0`-byte `0:AWAIT` stubs, `58` binary PDFs/assets) | `1045` clean-room UTF-8 files | `25` paste batches (`<= 45` URLs each)

### 3.1 Domain Visual Atlases (Human Web/Mobile + Mermaid Diagrams)

| Atlas File | Coverage | Static Links |
| :--- | :--- | :--- |
| `.links/README.md` | This hub, ecosystem Mermaid diagram, Golden Core paste block & Gemini Chat Last-Stop links | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/README.md) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/README.md) |
| `.links/01_clean_room_track0_bedrock.md` | Track 0 7-Floor Include House, 103/103 active headers, 0 stubs, 307 valves (196 clamps), 19 error shards (599 codes) & 117-probe CTest | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/01_clean_room_track0_bedrock.md) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/01_clean_room_track0_bedrock.md) |
| `.links/02_clean_room_track7_and_build_house.md` | AGENTS.md, .agents/environment.json, Remote/Codespaces bootstrap, Makefiles, 7-Floor CMake House, Open-Source-Era Go substrate, docs/ & Track 7 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/02_clean_room_track7_and_build_house.md) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/02_clean_room_track7_and_build_house.md) |
| `.links/03_portable_bios_and_living_language.md` | Canonical omnicode/.agents/ BIOS, 4 language pillars (SYNTAX/KEYWORD/TERMINOLOGY/GRAMMAR), 6 games, 16 skills & Go cpi-si | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/03_portable_bios_and_living_language.md) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/03_portable_bios_and_living_language.md) |
| `.links/04_legacy_root_tracks_and_manuals.md` | Root manifests, Stage-0/1 root Tracks 0..5 & docs/notebooklm/ PDF manuals | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/04_legacy_root_tracks_and_manuals.md) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/04_legacy_root_tracks_and_manuals.md) |
| `.links/05_sovereign_submodules_faithnet_and_tenebris.md` | FaithNet (Go FNP/1) & Tenebris-and-Lux (Cornerstone C23/C11) static GitHub atlases | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/05_sovereign_submodules_faithnet_and_tenebris.md) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/05_sovereign_submodules_faithnet_and_tenebris.md) |
| `.links/ALL_CLEANROOM_RAW_URLS.txt` | Flat newline list of all non-empty UTF-8 clean-room + root harness raw URLs | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/ALL_CLEANROOM_RAW_URLS.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/ALL_CLEANROOM_RAW_URLS.txt) |
| `.links/ALL_TRACKED_RAW_URLS.txt` | Flat newline list of 100% of non-empty UTF-8 tracked repo raw URLs | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/ALL_TRACKED_RAW_URLS.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/ALL_TRACKED_RAW_URLS.txt) |
| `.links/MANIFEST.json` | Machine-readable deterministic SHA-256 manifest of all batches & generated files | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/MANIFEST.json) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/MANIFEST.json) |

### 3.2 Paste-Ready Gemini Notebook Static URL Batches (`<= 45` URLs Each)

Open any `.txt` batch below, copy all lines (`Ctrl+A`, `Ctrl+C`), and paste directly into **Gemini Notebook -> Add Sources -> Website**:

| Batch File | Focus | URLs | Links |
| :--- | :--- | ---: | :--- |
| `.links/batches/batch_00_golden_core_40.txt` | Golden Core Visual Overview (Whole Big House) | 43 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_00_golden_core_40.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_00_golden_core_40.txt) |
| `.links/batches/batch_01_track0_manifests_data_config_p1.txt` | Track 0 Manifests, Config Valves, Error Shards & Data Contracts (Part 1) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_01_track0_manifests_data_config_p1.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_01_track0_manifests_data_config_p1.txt) |
| `.links/batches/batch_01_track0_manifests_data_config_p2.txt` | Track 0 Manifests, Config Valves, Error Shards & Data Contracts (Part 2) | 6 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_01_track0_manifests_data_config_p2.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_01_track0_manifests_data_config_p2.txt) |
| `.links/batches/batch_02_track0_headers_floors_0_to_2.txt` | Track 0 Active C/ASM Headers (Floors 0..2C) | 29 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_02_track0_headers_floors_0_to_2.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_02_track0_headers_floors_0_to_2.txt) |
| `.links/batches/batch_03_track0_headers_floors_3_to_6_and_verify_p1.txt` | Track 0 Active C/ASM Headers (Floors 3..6), C Probes & Verify Tripwires (Part 1) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_03_track0_headers_floors_3_to_6_and_verify_p1.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_03_track0_headers_floors_3_to_6_and_verify_p1.txt) |
| `.links/batches/batch_03_track0_headers_floors_3_to_6_and_verify_p2.txt` | Track 0 Active C/ASM Headers (Floors 3..6), C Probes & Verify Tripwires (Part 2) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_03_track0_headers_floors_3_to_6_and_verify_p2.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_03_track0_headers_floors_3_to_6_and_verify_p2.txt) |
| `.links/batches/batch_03_track0_headers_floors_3_to_6_and_verify_p3.txt` | Track 0 Active C/ASM Headers (Floors 3..6), C Probes & Verify Tripwires (Part 3) | 19 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_03_track0_headers_floors_3_to_6_and_verify_p3.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_03_track0_headers_floors_3_to_6_and_verify_p3.txt) |
| `.links/batches/batch_04_track0_rust_mirrors_p1.txt` | Track 0 Rust Bedrock Mirrors & System/Integrated Suites (Part 1) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_04_track0_rust_mirrors_p1.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_04_track0_rust_mirrors_p1.txt) |
| `.links/batches/batch_04_track0_rust_mirrors_p2.txt` | Track 0 Rust Bedrock Mirrors & System/Integrated Suites (Part 2) | 14 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_04_track0_rust_mirrors_p2.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_04_track0_rust_mirrors_p2.txt) |
| `.links/batches/batch_05_build_house_vscode_and_track7_p1.txt` | Makefiles, .vscode/, 7-Floor CMake House & Track 7 Validator/Conductor (Part 1) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_05_build_house_vscode_and_track7_p1.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_05_build_house_vscode_and_track7_p1.txt) |
| `.links/batches/batch_05_build_house_vscode_and_track7_p2.txt` | Makefiles, .vscode/, 7-Floor CMake House & Track 7 Validator/Conductor (Part 2) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_05_build_house_vscode_and_track7_p2.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_05_build_house_vscode_and_track7_p2.txt) |
| `.links/batches/batch_05_build_house_vscode_and_track7_p3.txt` | Makefiles, .vscode/, 7-Floor CMake House & Track 7 Validator/Conductor (Part 3) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_05_build_house_vscode_and_track7_p3.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_05_build_house_vscode_and_track7_p3.txt) |
| `.links/batches/batch_05_build_house_vscode_and_track7_p4.txt` | Makefiles, .vscode/, 7-Floor CMake House & Track 7 Validator/Conductor (Part 4) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_05_build_house_vscode_and_track7_p4.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_05_build_house_vscode_and_track7_p4.txt) |
| `.links/batches/batch_05_build_house_vscode_and_track7_p5.txt` | Makefiles, .vscode/, 7-Floor CMake House & Track 7 Validator/Conductor (Part 5) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_05_build_house_vscode_and_track7_p5.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_05_build_house_vscode_and_track7_p5.txt) |
| `.links/batches/batch_05_build_house_vscode_and_track7_p6.txt` | Makefiles, .vscode/, 7-Floor CMake House & Track 7 Validator/Conductor (Part 6) | 33 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_05_build_house_vscode_and_track7_p6.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_05_build_house_vscode_and_track7_p6.txt) |
| `.links/batches/batch_06_omnicode_library_docs.txt` | OmniCode 5-Volume Library & Architecture AsciiDoc Specs | 27 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_06_omnicode_library_docs.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_06_omnicode_library_docs.txt) |
| `.links/batches/batch_07_bios_language_games_and_skills_p1.txt` | Portable Cognitive BIOS (omnicode/.agents/) & Living Language Pillars (Part 1) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_07_bios_language_games_and_skills_p1.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_07_bios_language_games_and_skills_p1.txt) |
| `.links/batches/batch_07_bios_language_games_and_skills_p2.txt` | Portable Cognitive BIOS (omnicode/.agents/) & Living Language Pillars (Part 2) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_07_bios_language_games_and_skills_p2.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_07_bios_language_games_and_skills_p2.txt) |
| `.links/batches/batch_07_bios_language_games_and_skills_p3.txt` | Portable Cognitive BIOS (omnicode/.agents/) & Living Language Pillars (Part 3) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_07_bios_language_games_and_skills_p3.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_07_bios_language_games_and_skills_p3.txt) |
| `.links/batches/batch_07_bios_language_games_and_skills_p4.txt` | Portable Cognitive BIOS (omnicode/.agents/) & Living Language Pillars (Part 4) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_07_bios_language_games_and_skills_p4.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_07_bios_language_games_and_skills_p4.txt) |
| `.links/batches/batch_07_bios_language_games_and_skills_p5.txt` | Portable Cognitive BIOS (omnicode/.agents/) & Living Language Pillars (Part 5) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_07_bios_language_games_and_skills_p5.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_07_bios_language_games_and_skills_p5.txt) |
| `.links/batches/batch_07_bios_language_games_and_skills_p6.txt` | Portable Cognitive BIOS (omnicode/.agents/) & Living Language Pillars (Part 6) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_07_bios_language_games_and_skills_p6.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_07_bios_language_games_and_skills_p6.txt) |
| `.links/batches/batch_07_bios_language_games_and_skills_p7.txt` | Portable Cognitive BIOS (omnicode/.agents/) & Living Language Pillars (Part 7) | 14 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_07_bios_language_games_and_skills_p7.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_07_bios_language_games_and_skills_p7.txt) |
| `.links/batches/batch_08_submodules_faithnet_and_tenebris_p1.txt` | Mounted Sovereign Submodules (FaithNet Go FNP/1 & Cornerstone C23 Engine) (Part 1) | 45 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_08_submodules_faithnet_and_tenebris_p1.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_08_submodules_faithnet_and_tenebris_p1.txt) |
| `.links/batches/batch_08_submodules_faithnet_and_tenebris_p2.txt` | Mounted Sovereign Submodules (FaithNet Go FNP/1 & Cornerstone C23 Engine) (Part 2) | 42 | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_08_submodules_faithnet_and_tenebris_p2.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_08_submodules_faithnet_and_tenebris_p2.txt) |

### 3.3 Instant Copy-Paste: Golden Core (`batch_00_golden_core_40.txt`)

```text
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/README.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/AGENTS.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.agents/environment.json
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/scripts/agy_cloud_setup.sh
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/Makefile
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/Makefile
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.gitmodules
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.vscode/settings.json
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.vscode/tasks.json
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/docs/SYNTAX.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/docs/KEYWORD.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/docs/GRAMMAR.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/.agents/README.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/.agents/language/reference/TERMINOLOGY.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/.agents/language/language_living_charter.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/.agents/identity/profiles/silas_oren/profile.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/.agents/identity/profiles/silas_oren/journals/journal_029_playing_with_semantics_glass_dome_eden_and_posture_tooling.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/.agents/games/playing_with_semantics.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/.agents/plans/active/omnicode_v1_clean_room_runway.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/.agents/scratchpads/active/stage2_track0_headers_wave.md
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/cmake/registry.toml
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/cmake/toolchain.cmake
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/cmake/track_0/headers.cmake
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/cmake/track_0/config_seam.cmake
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/cmake/track_0/asm_probes.cmake
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/cmake/track_0/probe_matrix.cmake
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/TRACK.adoc
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/CMakeLists.txt
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/cmake.slate
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/include/registry.toml
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/include/error_codes.toml
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/config/bedrock_config/bedrock_config.toml
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/include/bedrock/bedrock.h
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/include/bedrock/prelude.h
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/include/bedrock/capabilities/types.h
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/include/bedrock/capabilities/envelope.h
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/include/bedrock/capabilities/bus.h
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/verify/tripwires/playtest_abi.rs
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%200%3E%20%3A%20%7BSilicon%2C%20Boot%20%26%20Hardware%20Probes%7D/verify/tripwires/watchman.rs
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%207%3E%20%3A%20%7BToolchain%2C%20Validation%2C%20Ops%20%26%20Publishing%7D/TRACK.adoc
https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/%3CTRACK%207%3E%20%3A%20%7BToolchain%2C%20Validation%2C%20Ops%20%26%20Publishing%7D/infra/omni/cmd/omni/main.go
https://raw.githubusercontent.com/Novaking34/FaithNet/master/README.md
https://raw.githubusercontent.com/Novaking34/Tenebris-and-Lux/main/README.md
```

### 3.4 Gemini Chat (`Silas Oren -- Big House Last Stop` Gem) & Omni-Surface Bootstrap Links

Paste any of these static `raw.githubusercontent.com` anchor URLs into **Gemini Chat (`Silas Oren -- Big House Last Stop` Gem)**, **Gemini Mobile**, or **Antigravity Remote** to restore identical identity, chassis bounds, and active frontier context on any surface:

| Anchor | Role in Gemini Chat / Mobile Continuity | Static Links |
| :--- | :--- | :--- |
| `AGENTS.md` | Full 5-Block Agent Operating Contract, MIN/IDEAL/MAX Matrix & 5-Rung Ladder | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/AGENTS.md) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/AGENTS.md) |
| `.agents/environment.json` | 5-Block Antigravity Remote Agents Sandbox & Chassis Calibration Spec | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.agents/environment.json) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.agents/environment.json) |
| `scripts/agy_cloud_setup.sh` | 5-Block Cloud/Workstation MIN/IDEAL/MAX Silicon Probe & Toolchain Calibrator | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/scripts/agy_cloud_setup.sh) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/scripts/agy_cloud_setup.sh) |
| `.links/README.md` | Static GitHub Visual Atlas Hub & Gemini Notebook Batch Index | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/README.md) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/README.md) |
| `.links/batches/batch_00_golden_core_40.txt` | Single-Paste Golden Core Raw URL Batch for Fresh Notebooks | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/.links/batches/batch_00_golden_core_40.txt) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/.links/batches/batch_00_golden_core_40.txt) |
| `omnicode/.agents/identity/profiles/silas_oren/profile.md` | Silas Oren Voice, Posture & Covenant Partnered Intelligence Profile | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/.agents/identity/profiles/silas_oren/profile.md) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/omnicode/.agents/identity/profiles/silas_oren/profile.md) |
| `omnicode/.agents/scratchpads/active/stage2_track0_headers_wave.md` | Live Track 0 Wave Frontier Ledger (Waves A..D Complete -> Post-Wave-D Polish) | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/.agents/scratchpads/active/stage2_track0_headers_wave.md) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/omnicode/.agents/scratchpads/active/stage2_track0_headers_wave.md) |
| `omnicode/.agents/language/reference/TERMINOLOGY.md` | OmniCode Living Language & Double-Rail State Canon | [Raw](https://raw.githubusercontent.com/Novaking34/OmniCode_Framework/master/omnicode/.agents/language/reference/TERMINOLOGY.md) · [Web](https://github.com/Novaking34/OmniCode_Framework/blob/master/omnicode/.agents/language/reference/TERMINOLOGY.md) |

- **Paired Live Drive Bridge Surfaces:** `BigHouse_Living_Bridge/` Native Docs `01..08` (especially Doc `07` Skills/Bridge & Doc `08` Visual Repo Atlas), `00_Mobile_Inbox_Live` (`0:AWAIT` mobile-to-PC capture), and `Mobile_Outbox/00_PC_to_Phone_Live_Signal` (PC-to-phone wake sheet).
- **Sync Command (Online Workstation):** `make -C omnicode bridge-sync` (or `go run scripts/sync_drive_bridge.go --sync`) updates changed Drive Docs/Raw Packs/Batches atomically via SHA-256 WAL.

## Block 4 (Audit): Deterministic Refresh & Zero-Drift Verification

```bash
# Regenerate .links/ from live git index (0-dep Go, <0.2s)
go run scripts/sync_links.go

# Verify 1:1 zero-drift parity (exits 0 on clean match)
go run scripts/sync_links.go --check
```

## Block 5 (Closing): Bridge Invariant & Seal

- Every raw URL in `.links/batches/*.txt` points to a non-empty UTF-8 tracked file with strict RFC-3986 encoding.
- Private files (`.env*`, `scripture.rs`, `cipher.rs`, `_INCOMING/`, `target/`, `build/`) are hard-excluded.
- Pair static `.links/` URLs with `agy-bridge publish` (`BigHouse_Living_Bridge/` native Google Docs `01..08`) so Gemini Notebook combines live auto-syncing docs with direct source-code snapshots.
- **Status:** `LINKS_ATLAS_SEALED (+1:PROCEED)`
