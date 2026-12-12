# ==============================================================================
# BLOCK 1: METADATA BLOCK
# ( Identity, Provenance, Scaling Telemetry & Architectural Boundary Contracts )
# ==============================================================================
# @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
# @file          Makefile
# @id            root.workspace.makefile
# @layer         Repository Root Command Base (Thin Forwarder to `omnicode/`)
# @archetype     build_manifest | operational | zero_python
# @version       0.1.3-dev
# @coordinate    13% of Cycle 0 toward 1.0.0
# @interface_rev Rev 5
# @created       2026-12-12
# @updated       2026-12-12
# @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
# @repository    https://github.com/Novaking34/OmniCode_Framework
# @system        OmniCode Root Command Forwarder (`make` -> `omnicode/Makefile`)
# @role          Forward Canonical OmniCode Workbench Targets from Repo Root
# @maturity      Rev 5 Operational Baseline | Thin Root Delegation Layer
# @chassis       gnu-make | zero-deps | zero-python | read-only-forwarder
# @scale         O(1) delegation via `$(MAKE) --no-print-directory -C omnicode`
# @seams         in: repository root terminal | out: omnicode/Makefile
# @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, <= 100 cols).
#                2. Strictly delegates to `omnicode/Makefile`; zero duplicated
#                   build recipes or hardcoded Track paths at repo root.
#                3. Keeps mounted submodules (`FaithNet/`, `Tenebris-and-Lux/`)
#                   independent while giving root users instant `make` access.
#
# PURPOSE & ARCHITECTURAL ROLE:
#   Lets builders run every canonical OmniCode command (`make status`,
#   `make ctest`, `make cmake-audit`, `make gate-t0`, `make bios-sync`) directly
#   from the top-level repository root without changing directory first.
#
#   ### For Everyday Builders & Operators:
#   Type `make` from `/home/professorseanex/OmniCode` to see the full command
#   menu, or run any target directly (`make ctest-floor FLR=floor3_registers`).
#
#   ### For Systems Programmers & Toolchain Architects:
#   Maintains a single source of truth inside `omnicode/Makefile` and
#   `target/release/omni`, forwarding `FLR` cleanly via recursive GNU Make with
#   `--no-print-directory` for crisp, noise-free output.
# ==============================================================================

# ==============================================================================
# BLOCK 2: OPENING BLOCK
# ( Default Goal, Forwarded Target Roster & Optional Floor Variable )
# ==============================================================================
.DEFAULT_GOAL := help
FLR ?= floor3_registers

OMNI_TARGETS := help omni-bin status env alias \
	build build-t0 build-t7 \
	test test-t0 test-t7 \
	ctest ctest-verify ctest-validate ctest-config ctest-floor \
	cmake-audit cmake-gcc cmake-clang cmake-release cmake-reconfig \
	rust-test bare-metal clippy playtest watchman \
	fmt fmt-write seal \
	track track-t0 track-t7 track-fast \
	gate gate-t0 gate-t7 \
	bios-audit bios-sync

.PHONY: $(OMNI_TARGETS)

# ==============================================================================
# BLOCK 3: BODY BLOCK
# ( Thin Forwarding Rule to `omnicode/Makefile` )
# ==============================================================================
$(OMNI_TARGETS):
	@$(MAKE) --no-print-directory -C omnicode $@ FLR="$(FLR)"

# ==============================================================================
# BLOCK 4: AUDIT PROCEDURES BLOCK
# ( Forwarding & Git Tracking Verification )
# ==============================================================================
# Pre-flight verification commands (run from repo root):
#   1. Confirm forwarding works cleanly from repo root:
#        make help && make status
#   2. Confirm both root and workspace Makefiles are tracked by Git:
#        git check-ignore -v Makefile omnicode/Makefile
#        (must exit with code 1 / empty output)

# ==============================================================================
# BLOCK 5: CLOSING BLOCK
# ( Delegation Boundary Guarantee & Root Seal )
# ==============================================================================
# INVARIANT BOUNDARY GUARANTEE:
#   - Zero recipe duplication; all execution flows through `omnicode/Makefile`
#     into the 0-dep Go conductor (`omnicode/target/release/omni`).
# Status: ROOT_MAKEFILE_SEALED (+1:PROCEED)
# ==============================================================================
