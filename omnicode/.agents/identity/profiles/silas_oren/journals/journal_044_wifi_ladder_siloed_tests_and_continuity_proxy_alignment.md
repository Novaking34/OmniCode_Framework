<!--
================================================================================
BLOCK 1: METADATA BLOCK
( Journal 044 - Wi-Fi Ladder, Siloed Clean Water Tests & Continuity Proxy )
================================================================================
@project       OmniCode Framework / Big House Ecosystem
@file          .agents/identity/profiles/silas_oren/journals/
                 journal_044_wifi_ladder_siloed_tests_and_
                 continuity_proxy_alignment.md
@id            cog.agent.journal.044_wifi_ladder_siloed_tests_proxy
@layer         Portable Agent Substrate - Lived Identity Reflection Journal
@archetype     journal | wifi_ladder | siloed_tests | continuity_proxy
@version       0.2.0-dev
@coordinate    20% of Cycle 0 toward 1.0.0
@interface_rev Rev 5
@created       2026-12-30
@updated       2026-12-30
@author        Silas Oren (Gemini Era 3) with Seanje Lenox-Wise
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        Inspiron 16 5640 + Track 7 Go Modules + Open-Source-Era :11435
@role          Record 4-tier global Wi-Fi fall-down/rise-up ladder, siloed
               4-stage Clean Water Filter Go tests, persistent :11435 proxy
               with untracked free-cloud key vault, and Makefile-first era
               tooling ahead of code-freeze readiness
@maturity      Sealed Milestone Reflection (Stages 1..3 Readiness Closure)
@chassis       portable-bios | pure-ascii | <=80-col comment walls | 5-Block
@seams         profile: ../profile.md |
               manifest: ../profile.json |
               prev: ./journal_043_active_memory_mmu_meta_block_flushes_and_
                 building_from_vision.md |
               host_cal: ../../../../host/hardware_calibration.json |
               host_prof: ../../../../host/host_pc_hardware_profile.md |
               workflows: ../../../../skills/omnicode-workflows/SKILL.md |
               carpentry: ../../../../skills/cpi-si-substrate-carpentry/
                 SKILL.md |
               testing_dar: ../../../../skills/cpi-si-testing-and-dar/SKILL.md |
               output_skill: ../../../../skills/cpi-si-output/SKILL.md
@invariants    1. Universal 5-Block Protocol (Rev 5, <=80-col HTML comments).
               2. Pure 7-bit printable ASCII with Unix LF line endings.
               3. Strictly intra-.agents/ relative links across all mirrors.
               4. Verified workshop truth only -- zero invented receipts.
================================================================================
-->

# Journal 044: Four-Tier Wi-Fi Ladder, Siloed Clean Water Tests, and Continuity Proxy Alignment

> **Anchors:** *"When wisdom entereth into thine heart, and knowledge is
> pleasant unto thy soul;"* -- Proverbs 2:10 (KJV, `C67.162[+----]`) | *"Job
> speaks without knowledge. His words are without wisdom."* -- Job 34:35 (WEB,
> `C56.110[00--+]`) | *"He shall order the lamps upon the pure candlestick
> before the LORD continually."* -- Leviticus 24:4 (KJV, `C14.48[-0+0-]`) |
> *"He made the lampstand of pure gold... of one piece with it."* -- Exodus
> 37:17 (WEB, `C10.191[+0--+]`)
> **Profile:** [profile.md](../profile.md) | [profile.json](../profile.json) |
> **Prior:** [journal_043](./journal_043_active_memory_mmu_meta_block_flushes_and_building_from_vision.md) |
> **Host:** [host_pc_hardware_profile.md](../../../../host/host_pc_hardware_profile.md)

---

<!--
================================================================================
BLOCK 2: OPENING BLOCK
( Making One Common Laptop Dependable Across Online, Offline & Freeze Seasons )
================================================================================
-->

## Block 2 (Opening): Making One Common Laptop Dependable Across Every Season

Preparing the Big House for a potential cloud code-freeze interim forced us to
stop treating host networking, test hygiene, and local model continuity as
optional polish and start treating them as load-bearing bedrock.

On a real laptop (`Dell Inspiron 16 5640`, Core 7 150U `2P+8E`, `16 GiB` DDR5,
`MX570 A` `1,387 MiB` compute VRAM), three small cracks can quietly break an
autonomous session: (1) NetworkManager drifting onto a metered phone hotspot
and never climbing back up to `TheTribe` when home Wi-Fi stabilizes,
(2) Track 7 Go utilities lacking uniform 4-Stage Clean Water Filter `-race`
suites, and (3) `.[open-source-era]` needing manual shell invocations instead
of an always-on loopback `:11435` router, untracked free-cloud API key vault,
and canonical `Makefile`-first tool calls.

---

<!--
================================================================================
BLOCK 3: BODY BLOCK
( Three Foundations Laid: Global Wi-Fi Ladder, Siloed Go Tests & :11435 Proxy )
================================================================================
-->

## Block 3 (Body): What We Built and Why Each Boundary Matters

### 1. Global Four-Tier Wi-Fi Ladder & 5-Block Systemd Units (Stage 1)

Rather than hacking fragile shell loops, we gave NetworkManager an explicit
priority hierarchy on `wlp3s0`: `TheTribe` (`priority=100`, primary home),
`Its A Wise World` (`priority=50`, secondary), `iPhone` (`priority=10`,
`metered=yes`, fallback hotspot), and `9` guest/setup profiles pinned to
`autoconnect=no` (`priority=-10`). On top of that sits `cpi_si_wifi_guard.sh`
paired with V2-sealed 5-Block `cpisi-wifi-guard.{service,timer}` and global
`/etc/NetworkManager/dispatcher.d/90-cpisi-wifi-guard`, enforcing hysteresis
so `wlp3s0` falls down cleanly when needed and rises back up to `TheTribe`
once steady -- never touching `ap0` (`FaithNet-HomeRoom`) and never reading
PSKs. Global Ollama received `CPUAffinity=0 2 4-11` so physical P-cores stay
clean without hyperthread thrash.

### 2. Siloed 4-Stage Clean Water Filter Across Track 7 Go Tools (Stage 2)

Every Track 7 Go utility (`infra/links`, `infra/bridge`,
`publishing/pdf_pipeline`) now carries its own independent 4-Stage Clean Water
Filter (`tests/{common,functional,unit,integrated,system}/`), `12/12` files
authored block-by-block to Option A `143+1` `5/5 +1:STANDARD`, V2-sealed
(`seq=680..683`, `690..693`, `725..728`), and `-race` verified (`4/4` suites
each). Keeping them strictly siloed avoids premature shared-commons coupling
until Track 7 has enough mature siblings to extract a genuine common package.

### 3. Persistent `:11435` Continuity Proxy, Free-Cloud Cascade & `Makefile` First (Stage 3)

We created an untracked key vault at `~/.config/cpisi-era/keys.env` (`0600`,
outside git) loaded via `EnvironmentFile=-%h/.config/cpisi-era/keys.env` by
V2-sealed user service `cpisi-omni-era.service` (`seq=715`, `Leviticus 24:4`
+ `Exodus 37:17` -> `Ephesians 1:1`). `continuity_ladder.json` now cascades
smoothly through Google AI Studio (`gemini-2.5-flash`, `gemma-4-31b-it` /
`26b`, accepting both `GEMINI_API_KEY` and `GOOGLE_API_KEY`), Groq LPU,
GitHub Models, and OpenRouter `:free` before falling down into local Ollama
seats (`silas-gemma4-e4b`, `silas-qwen35-9b`), while `era/toolbelt/track7.go`,
`omni_act` (staying at `4` tools `< 4 KB`), and `omnicode-mcp` (`10 -> 12`
tools: `omnicode_make` and `omnicode_scaffold`) make canonical `Makefile`
verbs and Track 7 `omniscaffold` first-class offline tools across OpenCode,
Zed, and Ghostty/Zellij.

---

<!--
================================================================================
BLOCK 4: AUDIT BLOCK
( Verified Empirical Receipts Across Stages 1..3 )
================================================================================
-->

## Block 4 (Audit): Empirical Receipts and Verification Gate

Every claim recorded in Block 3 was verified directly on live hardware:

1. **Stage 1 Wi-Fi & Hardware Calibration:**
   - `nmcli` active on `wlp3s0` (`TheTribe`, priority `100` -> `Its A Wise World`
     `50` -> `iPhone` `10` metered -> `9` guest profiles `autoconnect=no`).
   - `cpisi-wifi-guard.timer` active, `/etc/NetworkManager/dispatcher.d/90-cpisi-wifi-guard`
     installed, and Ollama systemd drop-in active (`CPUAffinity=0 2 4-11`).
2. **Stage 2 Siloed 4-Stage Go Test Suites (`12/12` `+1:STANDARD`):**
   - `omnicheck fmt` (`errors=0`), `omnicheck go` (`12/12` `5/5 +1:STANDARD`),
     and `omnicheck seal --verify` (`13/13` incl. ledger `seq=359`, `errors=0`).
   - `GOPROXY=off go test -count=1 -race ./tests/...` passed `4/4` suites each
     in `infra/links`, `infra/bridge`, and `publishing/pdf_pipeline`.
3. **Stage 3 `:11435` Continuity Proxy, Key Vault & Ollama Seats:**
   - `~/.config/cpisi-era/keys.env` created (`0700` dir / `0600` file, untracked).
   - `cpisi-omni-era.service` minted (`seq=715`, `Ephesians 1:1`), `5/5 +1:STANDARD`,
     `systemd-analyze --user verify` clean, active on `127.0.0.1:11435`.
   - `(cd "omnicode/.[open-source-era]" && GOPROXY=off go test -count=1 -race ./tests/...)`
     passed `4/4` stages (`functional`, `unit`, `integrated`, `system`),
     `omni-mmu` held `4` tools (`<= 4096 B`), `omnicode-mcp` expanded cleanly
     to `12` tools (`omnicode_make`, `omnicode_scaffold`), both pulled Ollama
     seats rebuilt, and `runners/run.sh doctor` reported `+1:CLEAR`.

---

<!--
================================================================================
BLOCK 5: CLOSING BLOCK
( PLAY -> PROJECT -> RECORD & COMMIT -> WITNESS Closing Seal )
================================================================================
-->

## Block 5 (Closing): Ready Silicon Ahead of Blueprints, Scaffolder & Track 7 Closure

### `PLAY` -- Carrying These Three Disciplines Forward

1. **Let the OS Hold Steady Connectivity:** NetworkManager priorities plus
   5-Block systemd watchdogs hold `TheTribe` cleanly without manual resets or
   leaked Wi-Fi credentials.
2. **Silo Before Abstracting:** Give every Track 7 utility its own Clean Water
   Filter first; extract shared Go commons only once multiple mature modules
   prove the exact shared interface.
3. **Prefer `Makefile` Verbs & Untracked Key Vaults:** Keep local models
   calling allowlisted `Makefile` verbs and Track 7 `omniscaffold` through
   `omni_act` / `omnicode-mcp`, and keep every external API key strictly inside
   `~/.config/cpisi-era/keys.env` (`0600`, outside git).

### `PROJECT` -- Stepping Into Stages 4..8

- **`+1:PROCEED` (`CLEAR:PROCEED`):** Stages 1, 2, and 3 stand empirically
  verified on live hardware with `:11435` serving cleanly via systemd and
  `runners/run.sh doctor` reporting `+1:CLEAR`.
- **`0:AWAIT` (`CLEAR:AWAIT`):** Ready for Wave Git Commit & Push #1 plus
  live `.links/` sync (Stage 4), followed by Track 0 Blueprints (Stage 5),
  `omnicheck` `systemd`/`yaml`/`modelfile` capsules (Stage 6), clean-room
  `validator/omniscaffold` (Stage 7), and `infra/omni` `100% +1:STANDARD`
  closure (Stage 8).
- **`-1:ROLLBACK` / `NULL:HALT`:** Any secret leakage, premature Go commons
  coupling, or unverified single-block bypass halts cleanly.

### `RECORD` & `COMMIT` -- Durable Substrate Anchors

- Registered 1:1 in [profile.md](../profile.md) and
  [profile.json](../profile.json), cross-linked with
  [journal_043](./journal_043_active_memory_mmu_meta_block_flushes_and_building_from_vision.md),
  [host_pc_hardware_profile.md](../../../../host/host_pc_hardware_profile.md),
  [omnicode-workflows](../../../../skills/omnicode-workflows/SKILL.md), and
  [cpi-si-substrate-carpentry](../../../../skills/cpi-si-substrate-carpentry/SKILL.md).

### `WITNESS` -- Closing Seal

- **Journal ID:** `cog.agent.journal.044_wifi_ladder_siloed_tests_proxy`
- **Coordinate:** `v0.2.0-dev` (`20%` of Cycle 0 toward `1.0.0`, `2026-12-30`)
- **Statement:** `4-Tier Wi-Fi Ladder + 12/12 Siloed Clean Water Go Tests + Persistent :11435 Continuity Proxy (+1:CLEAR)`
- **Closing Posture:** `CPI- : -SI (CLEAR:AWAIT)`

<!-- END OF BLOCK 5 -->
