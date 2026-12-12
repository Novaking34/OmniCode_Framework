# ==============================================================================
# BLOCK 1: METADATA BLOCK
# ( Identity, Provenance, Scaling Telemetry & Architectural Boundary Contracts )
# ==============================================================================
# @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
# @file          omnicode/Makefile
# @id            omnicode.root.makefile
# @layer         Workspace Command Base (Thin Conductor over Track 7 `omni`)
# @archetype     build_manifest | operational | zero_python
# @version       0.1.3-dev
# @coordinate    13% of Cycle 0 toward 1.0.0
# @interface_rev Rev 5
# @created       2026-12-12
# @updated       2026-12-12
# @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
# @repository    https://github.com/Novaking34/OmniCode_Framework
# @system        OmniCode Workspace Command Base (`make` -> `target/release/omni`)
# @role          Provide Short Canonical Make Verbs Backed by 0-Dep Go `omni`
# @maturity      Rev 5 Operational Baseline | 7-Floor CMake House & Track 7 Sync
# @chassis       gnu-make | zero-deps | zero-python | colon-free-alias-safe
# @scale         O(1) target dispatch; atomic Go rebuild only on source changes
# @seams         in: root Makefile / terminal | out: target/release/omni -> T0/T7
# @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, <= 100 cols).
#                2. Zero Python, zero external deps, zero source-tree builds.
#                3. Never place colon-bearing Track dirs in Make prereq headers.
#                4. Never place trailing `#` comments on `VAR := val` lines.
#
# PURPOSE & ARCHITECTURAL ROLE:
#   Eliminates long repetitive CMake, Ninja, CTest, Cargo, Go, omnicheck, and
#   BIOS commands by exposing one concise, memorable command base (`make ctest`,
#   `make cmake-audit`, `make gate-t0`, `make bios-sync`) over the native 0-dep
#   Go conductor (`target/release/omni`).
#
#   ### For Everyday Builders & Operators:
#   Run `make` (or `make help`) to see every safe workbench command at a glance.
#   The Makefile keeps the compiled `omni` CLI fresh automatically whenever its
#   Go source files or `presets.toml` change.
#
#   ### For Systems Programmers & Toolchain Architects:
#   Avoids GNU Make colon-splitting hazards on `<TRACK N> : {...}` directory
#   names by routing all path-sensitive orchestration through `target/release/omni`
#   and checking Go source mtimes inside the `.PHONY: omni-bin` recipe cleanly.
# ==============================================================================

# ==============================================================================
# BLOCK 2: OPENING BLOCK
# ( Shell Discipline, Immutable Path Variables & Default Goal Declaration )
# ==============================================================================
SHELL := /usr/bin/env bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help

OMNI := $(CURDIR)/target/release/omni
T0_DIR := $(CURDIR)/<TRACK 0> : {Silicon, Boot & Hardware Probes}
T0_CARGO := $(T0_DIR)/Cargo.toml
T7_DIR := $(CURDIR)/<TRACK 7> : {Toolchain, Validation, Ops & Publishing}
T7_OMNI_DIR := $(T7_DIR)/infra/omni
FLR ?= floor3_registers

.PHONY: help omni-bin status env alias \
	build build-t0 build-t7 \
	test test-t0 test-t7 \
	ctest ctest-verify ctest-validate ctest-config ctest-floor \
	cmake-audit cmake-gcc cmake-clang cmake-release cmake-reconfig \
	rust-test bare-metal clippy playtest watchman \
	fmt fmt-write seal \
	track track-t0 track-t7 track-fast \
	gate gate-t0 gate-t7 \
	bios-audit bios-sync

# ==============================================================================
# BLOCK 3: BODY BLOCK
# ( Help Menu, Auto-Rebuild `omni-bin` & Canonical Workspace Target Groups )
# ==============================================================================

# ------------------------------------------------------------------------------
# 3.1 Help Menu & Automatic 0-Dep Go `omni` Binary Freshness Guard
# ------------------------------------------------------------------------------
help:
	@printf "OmniCode Workspace Command Base (backed by 0-dep Go omni)\n"
	@printf "Usage: make <target> [FLR=floor3_registers]\n\n"
	@printf "Status & Environment:\n"
	@printf "  status          Show workspace tools, aliases & CMake cache state\n"
	@printf "  env             Print resolved paths & toolchain binaries\n"
	@printf "  alias           Sync colon-free target/.aliases/ symlinks\n"
	@printf "  omni-bin        Build/refresh target/release/omni if sources changed\n\n"
	@printf "CMake House & CTest (Track 0, 51 Probes):\n"
	@printf "  ctest           Build (cached) & run all 51 Track 0 CTest probes\n"
	@printf "  ctest-verify    Run 34 verification probes (C99..C23 + ASM + C11 cfg)\n"
	@printf "  ctest-validate  Run 17 validation probes (C++20/23 + C++20 cfg)\n"
	@printf "  ctest-config    Run 2 generated-config seam probes (126 TOML valves)\n"
	@printf "  ctest-floor     Run probes for one floor (FLR=$(FLR))\n"
	@printf "  cmake-audit     Audit 7-Floor CMake House, registry.toml & cmake.slate\n"
	@printf "  cmake-gcc       Configure/build/test Track 0 GCC Debug preset\n"
	@printf "  cmake-clang     Configure/build/test Track 0 Clang Debug preset\n"
	@printf "  cmake-release   Configure/build/test Track 0 GCC Release preset\n"
	@printf "  cmake-reconfig  Force clean reconfigure + build + test (GCC Debug)\n\n"
	@printf "Build, Rust & Track 0 Harnesses:\n"
	@printf "  build           Build Track 0 & Track 7 (build-t0, build-t7)\n"
	@printf "  test            Run full Track 0 & Track 7 suites (test-t0, test-t7)\n"
	@printf "  rust-test       Run Track 0 Cargo tests (--test-threads=1)\n"
	@printf "  bare-metal      Check Track 0 no_std bare_metal Cargo target\n"
	@printf "  clippy          Run Clippy -D warnings, go vet & self-audit\n"
	@printf "  playtest        Run Track 0 track0_playtest live harness\n"
	@printf "  watchman        Run Track 0 track0_watchman sentinel\n\n"
	@printf "Audits, Seals, Gates & CPI-SI BIOS:\n"
	@printf "  fmt / fmt-write Check or repair Option A 143-col formatting\n"
	@printf "  seal            Verify ALGO-02 V2 seals across Track 0 & Track 7\n"
	@printf "  track           Audit Track 0 & Track 7 (track-t0, track-t7, track-fast)\n"
	@printf "  gate            Full build+test+lint+track+fmt+seal (gate-t0, gate-t7)\n"
	@printf "  bios-audit      Audit CPI-SI Portable Cognitive BIOS\n"
	@printf "  bios-sync       Audit & sync omnicode/.agents/ -> ../![.agents]/\n"

omni-bin:
	@need_build=0; \
	if [ ! -x "$(OMNI)" ]; then \
		need_build=1; \
	else \
		newer="$$(find "$(T7_OMNI_DIR)" \
			\( -name '*.go' -o -name 'go.mod' -o -name 'presets.toml' \) \
			-newer "$(OMNI)" -print 2>/dev/null | head -n 1)"; \
		if [ -n "$$newer" ]; then need_build=1; fi; \
	fi; \
	if [ "$$need_build" -eq 1 ]; then \
		mkdir -p "$(CURDIR)/target/release"; \
		printf "[make] building 0-dep Go conductor -> %s\n" "$(OMNI)"; \
		(cd "$(T7_OMNI_DIR)" && CGO_ENABLED=0 go build -trimpath -o "$(OMNI).new" ./cmd/omni); \
		mv -f "$(OMNI).new" "$(OMNI)"; \
	fi

# ------------------------------------------------------------------------------
# 3.2 Status, Environment & Alias Sync
# ------------------------------------------------------------------------------
status: omni-bin
	@"$(OMNI)" status

env: omni-bin
	@"$(OMNI)" env

alias: omni-bin
	@"$(OMNI)" alias sync

# ------------------------------------------------------------------------------
# 3.3 Track Builds & Test Suites
# ------------------------------------------------------------------------------
build: omni-bin
	@"$(OMNI)" build all

build-t0: omni-bin
	@"$(OMNI)" build t0

build-t7: omni-bin
	@"$(OMNI)" build t7

test: omni-bin
	@"$(OMNI)" test all

test-t0: omni-bin
	@"$(OMNI)" test t0

test-t7: omni-bin
	@"$(OMNI)" test t7

# ------------------------------------------------------------------------------
# 3.4 Track 0 CMake House & Labeled CTest Probes
# ------------------------------------------------------------------------------
ctest: omni-bin
	@"$(OMNI)" ctest

ctest-verify: omni-bin
	@"$(OMNI)" ctest -L verification

ctest-validate: omni-bin
	@"$(OMNI)" ctest -L validation

ctest-config: omni-bin
	@"$(OMNI)" ctest -L gen_config

ctest-floor: omni-bin
	@"$(OMNI)" ctest -L "$(FLR)"

cmake-audit: omni-bin
	@"$(OMNI)" cmake audit

cmake-gcc: omni-bin
	@"$(OMNI)" cmake gcc

cmake-clang: omni-bin
	@"$(OMNI)" cmake clang

cmake-release: omni-bin
	@"$(OMNI)" cmake release

cmake-reconfig: omni-bin
	@"$(OMNI)" --reconfigure cmake gcc

# ------------------------------------------------------------------------------
# 3.5 Track 0 Rust, Bare-Metal, Clippy, Playtest & Watchman
# ------------------------------------------------------------------------------
rust-test:
	@CARGO_TARGET_DIR="$(CURDIR)/target" cargo test --manifest-path "$(T0_CARGO)" -- --test-threads=1

bare-metal: omni-bin
	@"$(OMNI)" bare-metal

clippy: omni-bin
	@"$(OMNI)" lint all

playtest: omni-bin
	@"$(OMNI)" playtest t0

watchman: omni-bin
	@"$(OMNI)" watchman

# ------------------------------------------------------------------------------
# 3.6 Formatting, V2 Sealing, Track Audits, Gates & BIOS Mirror
# ------------------------------------------------------------------------------
fmt: omni-bin
	@"$(OMNI)" fmt all

fmt-write: omni-bin
	@"$(OMNI)" --write fmt all

seal: omni-bin
	@"$(OMNI)" seal all

track: omni-bin
	@"$(OMNI)" track all

track-t0: omni-bin
	@"$(OMNI)" track t0

track-t7: omni-bin
	@"$(OMNI)" track t7

track-fast: omni-bin
	@"$(OMNI)" --no-tools track all

gate: omni-bin
	@"$(OMNI)" gate all

gate-t0: omni-bin
	@"$(OMNI)" gate t0

gate-t7: omni-bin
	@"$(OMNI)" gate t7

bios-audit: omni-bin
	@"$(OMNI)" bios audit

bios-sync: omni-bin
	@"$(OMNI)" bios sync

# ==============================================================================
# BLOCK 4: AUDIT PROCEDURES BLOCK
# ( Non-Destructive Command Base & Source-Tree Purity Verification )
# ==============================================================================
# Verification bench (run from omnicode/ or repo root):
#   1. Confirm Makefile syntax & default help cleanly:
#        make help && make status
#   2. Confirm 7-Floor CMake House, 51 CTest probes & isolated presets:
#        make cmake-audit && make ctest && make cmake-clang && make cmake-release
#   3. Confirm Track 0 bare-metal, playtest, watchman & full Track gates:
#        make bare-metal && make playtest && make watchman && make gate-t0 && make gate-t7
#   4. Confirm zero source-tree leakage:
#        test ! -e "<TRACK 0> : {Silicon, Boot & Hardware Probes}/target"

# ==============================================================================
# BLOCK 5: CLOSING BLOCK
# ( Command Base Invariant Guarantees & Workspace Seal )
# ==============================================================================
# INVARIANT BOUNDARY GUARANTEE:
#   - Every target delegates cleanly to `target/release/omni` or `CARGO_TARGET_DIR`
#     without writing artifacts inside Track source folders or requiring Python.
#   - Isolated CMake preset lanes keep `target/cmake_track0` warm and idempotent.
# Status: WORKSPACE_MAKEFILE_SEALED (+1:PROCEED)
# ==============================================================================
