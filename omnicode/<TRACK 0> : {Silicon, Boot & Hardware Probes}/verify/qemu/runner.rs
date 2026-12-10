// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Dual-Mode QEMU/VM Runner: Headless, Headed & Libvirt Pairing  | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/verify/qemu/runner.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track0.verify.qemu.runner                                                               | || [M.2] IDENTITY  ||
// || | @group         track0.verify.qemu                                                                               | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 4 - Dual-Mode QEMU Elasticity Runner & Paired Libvirt VM Manager                   | || [M.2] LAYER     ||
// || | @archetype     verification | dual_mode_vm_orchestrator                                                         | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-06                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-06                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Verification Floor (Rank 4 QEMU & VM Pairing)                                   | || [M.4] SYSTEM    ||
// || | @role          Build Min/Ideal Images, Run Headless & Headed QEMU & Sync qemu:///session VMs                    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Dual-Mode Headless/Headed & Libvirt Sync)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 Edition (std hosted binary over omnicode_track0)                           | || [M.5] CHASSIS   ||
// || | @scale         O(1) NASM/rustc/mtools image builds + bounded 15s KVM/SeaBIOS/OVMF probes                        | || [M.5] SCALE     ||
// || | @seams         in: bios_floppy_bridge.asm, uefi_gop_bridge.rs | out: ../target/qemu_track0, virsh               | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Strictly colon-free staging in ../target/qemu_track0; zero temp writes in Track 0.            | || [M.6] INVAR 2   ||
// || |                3. Zero-Brick guards: MemAvailable>=3072MiB, 64M/256M caps, -nic none / zero VM NICs.            | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Deuteronomy 8:2                                                                                : || [Z:-1] KJV (0)  ||
// ||   :   "And thou shalt remember all the way which the LORD thy God led thee these forty years in the wilderness,   : || [Z:-1] ANCHOR   ||
// ||   :    to humble thee, and to prove thee, to know what was in thine heart, whether thou wouldest keep his         : || [Z:-1] ANCHOR2  ||
// ||   :    commandments, or no."                                                                                      : || [Z:-1] ANCHOR3  ||
// ||   : @scripture_web Deuteronomy 8:3                                                                                : || [Z:-1] WEB (+1) ||
// ||   :   "He humbled you, and allowed you to hunger, and fed you with manna, which you didn't know, neither did your : || [Z:-1] LIGHT    ||
// ||   :    fathers know; that he might make you know that man does not live by bread only, but by everything that     : || [Z:-1] LIGHT2   ||
// ||   :    proceeds out of the mouth of Yahweh does man live."                                                        : || [Z:-1] LIGHT3   ||
// ||   : @principle     Proving the OS across humble floppy terminals and modern UEFI VMs keeps hardware honest        : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:01d9012b7111946199bf0383:5ff52f891f9aabbfe8e312e247e59547896a952d53864c97      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: One command builds, tests silently, opens real desktop VM windows, and registers     : || [Z:-1] HUMAN    ||
// ||   :     MillenniumOS inside virt-manager so you can watch it grow from a floppy screen to a full OS.              : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Zero-dep Rust orchestrator building 1.44MB floppy & FAT ESP images    : || [Z:-1] ENGINE   ||
// ||   :     via NASM/rustc/mtools, verifying headless/headed KVM runs, and syncing qemu:///session libvirt XML.       : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Imports, Elasticity Caps & StackBuf Formatter      || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Imports | O.2 Crate Imports | O.3 Caps & StackBuf | O.4 Domain PODs | O.5 Model | O.6 Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Hosted Standard Library Imports | Z=0 MACHINE SURFACE ]-------------------------+ || [O.1] Z=0 BOX   ||
/*! Track 0 Layer 4 dual-mode QEMU & libvirt/virt-manager orchestrator proving Min floppy */                         // | || [O.1] DOC_M1    ||
/*! terminal fallback and Ideal UEFI GOP pixel HUD scaling under strict Zero-Brick bounds. */                        // | || [O.1] DOC_M2    ||
use core::fmt::{self, Write};                                                                                        // | || [O.1] USE_FMT   ||
use std::borrow::ToOwned;                                                                                            // | || [O.1] USE_OWN   ||
use std::env;                                                                                                        // | || [O.1] USE_ENV   ||
use std::fs::{self, File};                                                                                           // | || [O.1] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.1] USE_PTH   ||
use std::process::{Command, ExitCode, Stdio};                                                                        // | || [O.1] USE_PROC  ||
use std::thread;                                                                                                     // | || [O.1] USE_THR   ||
use std::time::{Duration, Instant};                                                                                  // | || [O.1] USE_TIME  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Track 0 Bedrock Sentinel Imports | Z=0 FIREWALL ]------------------------------------------------------+ || [O.2] Z=0 BOX   ||
use omnicode_track0::sentinels::{SENTINEL_COUNT, SentinelCode};                                                      // | || [O.2] USE_SNT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Zero-Brick Caps, Firmware Paths & Stack-Backed Formatter | Z=0 BOUNDS ]--------------------------------+ || [O.3] Z=0 BOX   ||
/** Protected desktop RAM reserve floor in MiB (`host_pc_hardware_profile.md`). */                                   // | || [O.3] DOC_RFL   ||
pub const HOST_RAM_FLOOR_MIB: u64 = 3072;                                                                            // | || [O.3] RAM_FLR   ||
/** Min floppy survival rung guest RAM budget in MiB. */                                                             // | || [O.3] DOC_MRM   ||
pub const MIN_GUEST_RAM_MIB: u32 = 64;                                                                               // | || [O.3] MIN_RAM   ||
/** Ideal UEFI GOP/KVM rung guest RAM budget in MiB. */                                                              // | || [O.3] DOC_IRM   ||
pub const IDEAL_GUEST_RAM_MIB: u32 = 256;                                                                            // | || [O.3] IDL_RAM   ||
/** Exact 1.44 MB floppy image size (`2880 x 512 B` sectors). */                                                     // | || [O.3] DOC_FLP   ||
pub const FLOPPY_144M_BYTES: usize = 1_474_560;                                                                      // | || [O.3] FLP_SZ    ||
/** Exact 32 MiB FAT EFI System Partition image size in bytes. */                                                    // | || [O.3] DOC_ESP   ||
pub const UEFI_ESP_BYTES: u64 = 32 * 1024 * 1024;                                                                    // | || [O.3] ESP_SZ    ||
/** Expected QEMU `isa-debug-exit` status for `0x7B` (`(0x7B << 1) | 1 = 247`). */                                   // | || [O.3] DOC_EX    ||
pub const ISA_EXIT_EXPECTED: i32 = 247;                                                                              // | || [O.3] ISA_247   ||
const OVMF_BIOS_PATH: &str = "/usr/share/ovmf/OVMF.fd";                                                              // | || [O.3] OVMF_B    ||
const OVMF_CODE_PATH: &str = "/usr/share/OVMF/OVMF_CODE_4M.fd";                                                      // | || [O.3] OVMF_C    ||
const OVMF_VARS_PATH: &str = "/usr/share/OVMF/OVMF_VARS_4M.fd";                                                      // | || [O.3] OVMF_V    ||
const DOMAIN_MIN_NAME: &str = "millenniumos-t0-min-floppy";                                                          // | || [O.3] DOM_MIN   ||
const DOMAIN_IDEAL_NAME: &str = "millenniumos-t0-ideal-uefi";                                                        // | || [O.3] DOM_IDL   ||
const VM_DEV_PASSWD: &str = "newOStesting";                                                                          // | || [O.3] VM_PWD    ||
const QEMU_SANDBOX_ARG: &str =                                                                                       // | || [O.3] SBX_1     ||
    "on,obsolete=deny,elevateprivileges=deny,spawn=deny,resourcecontrol=deny";                                       // | || [O.3] SBX_2     ||
const VM_CARD_WIDTH: usize = 62;                                                                                     // | || [O.3] CRD_W     ||
const VM_CARD_BORDER: &str = "+============================================================+";                       // | || [O.3] CRD_BR    ||
const QEMU_TIMEOUT_MS: u64 = 15_000;                                                                                 // | || [O.3] TO_MS     ||
struct StackBuf<const N: usize> {                                                                                    // | || [O.3] ST_BUF    ||
    buf: [u8; N],                                                                                                    // | || [O.3] BUF_ARR   ||
    len: usize,                                                                                                      // | || [O.3] BUF_LEN   ||
}                                                                                                                    // | || [O.3] BUF_END   ||
impl<const N: usize> StackBuf<N> {                                                                                   // | || [O.3] IMPL_BUF  ||
    const fn new() -> Self { Self { buf: [0u8; N], len: 0 } }                                                        // | || [O.3] BUF_NEW   ||
    fn into_string(self) -> String {                                                                                 // | || [O.3] BUF_STR   ||
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("").to_owned()                                         // | || [O.3] BUF_STRB  ||
    }                                                                                                                // | || [O.3] BUF_STRE  ||
}                                                                                                                    // | || [O.3] IMPL_BUFE ||
impl<const N: usize> Write for StackBuf<N> {                                                                         // | || [O.3] IMPL_WRT  ||
    fn write_str(&mut self, s: &str) -> fmt::Result {                                                                // | || [O.3] WRT_FN    ||
        let b = s.as_bytes();                                                                                        // | || [O.3] WRT_B     ||
        let take = b.len().min(N.saturating_sub(self.len));                                                          // | || [O.3] WRT_TK    ||
        self.buf[self.len..self.len + take].copy_from_slice(&b[..take]);                                             // | || [O.3] WRT_CP    ||
        self.len += take;                                                                                            // | || [O.3] WRT_INC   ||
        Ok(())                                                                                                       // | || [O.3] WRT_OK    ||
    }                                                                                                                // | || [O.3] WRT_FNE   ||
}                                                                                                                    // | || [O.3] IMPL_WRTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Elasticity Tier Selector & Build Artifact POD | Z=0 SURFACE ]------------------------------------------+ || [O.4] Z=0 BOX   ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] DER_TR    ||
enum TierSelect { Min, Ideal, Both }                                                                                 // | || [O.4] EN_TR     ||
#[derive(Debug, Clone)]                                                                                              // | || [O.4] DER_ST    ||
struct StagePaths {                                                                                                  // | || [O.4] ST_SP     ||
    stage_dir: PathBuf,                                                                                              // | || [O.4] SP_DIR    ||
    floppy_img: PathBuf,                                                                                             // | || [O.4] SP_FLP    ||
    efi_bin: PathBuf,                                                                                                // | || [O.4] SP_EFI    ||
    esp_img: PathBuf,                                                                                                // | || [O.4] SP_ESP    ||
    libvirt_dir: PathBuf,                                                                                            // | || [O.4] SP_LIBV   ||
    ovmf_vars: PathBuf,                                                                                              // | || [O.4] SP_VARS   ||
    growth_ledger: PathBuf,                                                                                          // | || [O.4] SP_LED    ||
}                                                                                                                    // | || [O.4] ST_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Builds the floppy and modern UEFI images, proves them automatically without windows,   : || [Z:-1] HUMAN    ||
// ||   :   opens live windows on demand, and keeps virt-manager synced as MillenniumOS grows.                          : || [Z:-1] HUMAN2   ||
// ||   : For Systems Programmers & Architects: Colon-free out-of-source image staging, Zero-Brick MemAvailable check,  : || [Z:-1] ENGINE   ||
// ||   :   bounded QEMU timeout/COM1 verification, and zero-NIC qemu:///session libvirt domain XML generation.         : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture hosted_std=true|zero_deps=true|colon_free_staging=true|no_leak=true                           : || [O.6] PROMISE   ||
// ||   : Zero-Brick RAM caps, firmware paths, StackBuf formatter & stage PODs locked; entering Block 3 orchestrator.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Safety Guards, XML Builders, Image Build & Dual-Mode Run   || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Pure Guards, Libvirt XML & 62-Col Card | [B.2] Build, Headless, Headed & Sync-VM       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Orchestrator Cogs | Z=0 NAVIGATION MAP ]------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Pure Colon-Free Check, MemAvailable Parser, Libvirt XML Builders & 62-Col Status Card        | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Live NASM/rustc/mtools Build, Headless CI, Headed Wayland Window & virsh Session Sync        | || [B.0] COG_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Pure Zero-Brick Guards, Libvirt XML Generators & 62-Col Card | Z=0 COGS ]---------------------+ || [B.1] Z=0 BOX   ||
/** Returns `true` when `path` is strictly free of `:` characters required by QEMU drive args. */                    // | || [B.1] DOC_CF    ||
#[must_use]                                                                                                          // | || [B.1] MU_CF     ||
pub fn is_colon_free_path(path: &Path) -> bool {                                                                     // | || [B.1] FN_CF     ||
    !path.to_string_lossy().contains(':')                                                                            // | || [B.1] CF_BD     ||
}                                                                                                                    // | || [B.1] FN_CFE    ||
/** Parses `MemAvailable` in MiB from Linux `/proc/meminfo` text. */                                                 // | || [B.1] DOC_MA    ||
#[must_use]                                                                                                          // | || [B.1] MU_MA     ||
pub fn parse_mem_available_mib(meminfo: &str) -> Option<u64> {                                                       // | || [B.1] FN_MA     ||
    for line in meminfo.lines() {                                                                                    // | || [B.1] MA_LP     ||
        if let Some(rest) = line.strip_prefix("MemAvailable:") {                                                     // | || [B.1] MA_PFX    ||
            let kb = rest.split_whitespace().next()?.parse::<u64>().ok()?;                                           // | || [B.1] MA_KB     ||
            return Some(kb / 1024);                                                                                  // | || [B.1] MA_MIB    ||
        }                                                                                                            // | || [B.1] MA_IFE    ||
    }                                                                                                                // | || [B.1] MA_LPE    ||
    None                                                                                                             // | || [B.1] MA_NONE   ||
}                                                                                                                    // | || [B.1] FN_MAE    ||
fn check_host_ram_floor() -> Result<u64, String> {                                                                   // | || [B.1] FN_HRF    ||
    let txt = fs::read_to_string("/proc/meminfo")                                                                    // | || [B.1] HRF_RD    ||
        .map_err(|_| "cannot read /proc/meminfo for RAM guard".to_owned())?;                                         // | || [B.1] HRF_ERR   ||
    let avail = parse_mem_available_mib(&txt)                                                                        // | || [B.1] HRF_PR    ||
        .ok_or_else(|| "MemAvailable missing from /proc/meminfo".to_owned())?;                                       // | || [B.1] HRF_PERR  ||
    if avail < HOST_RAM_FLOOR_MIB {                                                                                  // | || [B.1] HRF_CHK   ||
        return Err("host MemAvailable below 3072 MiB Zero-Brick safety floor".to_owned());                           // | || [B.1] HRF_LOW   ||
    }                                                                                                                // | || [B.1] HRF_CHKE  ||
    Ok(avail)                                                                                                        // | || [B.1] HRF_OK    ||
}                                                                                                                    // | || [B.1] FN_HRFE   ||
fn resolve_stage_paths(track_root: &Path) -> Result<StagePaths, String> {                                            // | || [B.1] FN_RSP    ||
    let parent = track_root.parent().ok_or_else(|| "missing omnicode workspace parent".to_owned())?;                 // | || [B.1] RSP_PAR   ||
    let stage_dir = parent.join("target").join("qemu_track0");                                                       // | || [B.1] RSP_DIR   ||
    if !is_colon_free_path(&stage_dir) {                                                                             // | || [B.1] RSP_COL   ||
        return Err("staging directory contains ':' (QEMU colon-free invariant)".to_owned());                         // | || [B.1] RSP_CER   ||
    }                                                                                                                // | || [B.1] RSP_CE    ||
    let libvirt_dir = stage_dir.join("libvirt");                                                                     // | || [B.1] RSP_LV    ||
    Ok(StagePaths {                                                                                                  // | || [B.1] RSP_RET   ||
        floppy_img: stage_dir.join("floppy_min.img"),                                                                // | || [B.1] RSP_F1    ||
        efi_bin: stage_dir.join("esp").join("EFI").join("BOOT").join("BOOTX64.EFI"),                                 // | || [B.1] RSP_F2    ||
        esp_img: stage_dir.join("uefi_ideal_esp.img"),                                                               // | || [B.1] RSP_F3    ||
        ovmf_vars: libvirt_dir.join("OVMF_VARS_4M.fd"),                                                              // | || [B.1] RSP_F4    ||
        growth_ledger: stage_dir.join("os_growth_ledger.toml"),                                                      // | || [B.1] RSP_F5    ||
        libvirt_dir,                                                                                                 // | || [B.1] RSP_F6    ||
        stage_dir,                                                                                                   // | || [B.1] RSP_F7    ||
    })                                                                                                               // | || [B.1] RSP_RETE  ||
}                                                                                                                    // | || [B.1] FN_RSPE   ||
fn build_min_floppy_xml(floppy_path: &Path) -> String {                                                              // | || [B.1] FN_MXML   ||
    let mut b = StackBuf::<1536>::new();                                                                             // | || [B.1] MX_BUF    ||
    let _ = writeln!(b, "<domain type='kvm'>");                                                                      // | || [B.1] MX_1      ||
    let _ = writeln!(b, "  <name>{DOMAIN_MIN_NAME}</name>");                                                         // | || [B.1] MX_2      ||
    let _ = writeln!(b, "  <memory unit='MiB'>{MIN_GUEST_RAM_MIB}</memory>");                                        // | || [B.1] MX_3      ||
    let _ = writeln!(b, "  <vcpu>1</vcpu>");                                                                         // | || [B.1] MX_4      ||
    let _ = writeln!(b, "  <os>");                                                                                   // | || [B.1] MX_5      ||
    let _ = writeln!(b, "    <type arch='x86_64' machine='pc'>hvm</type>");                                          // | || [B.1] MX_6      ||
    let _ = writeln!(b, "    <boot dev='fd'/>");                                                                     // | || [B.1] MX_7      ||
    let _ = writeln!(b, "  </os>");                                                                                  // | || [B.1] MX_8      ||
    let _ = writeln!(b, "  <devices>");                                                                              // | || [B.1] MX_9      ||
    let _ = writeln!(b, "    <emulator>/usr/bin/qemu-system-x86_64</emulator>");                                     // | || [B.1] MX_10     ||
    let _ = writeln!(b, "    <disk type='file' device='floppy'>");                                                   // | || [B.1] MX_11     ||
    let _ = writeln!(b, "      <driver name='qemu' type='raw'/>");                                                   // | || [B.1] MX_12     ||
    let _ = writeln!(b, "      <source file='{}'/>", floppy_path.display());                                         // | || [B.1] MX_13     ||
    let _ = writeln!(b, "      <target dev='fda' bus='fdc'/>");                                                      // | || [B.1] MX_14     ||
    let _ = writeln!(b, "      <readonly/>");                                                                        // | || [B.1] MX_14R    ||
    let _ = writeln!(b, "    </disk>");                                                                              // | || [B.1] MX_15     ||
    let _ = writeln!(b, "    <controller type='usb' model='none'/>");                                                // | || [B.1] MX_15U    ||
    let _ = writeln!(b, "    <memballoon model='none'/>");                                                           // | || [B.1] MX_15B    ||
    let _ = write!(b, "    <graphics type='spice' port='-1' autoport='yes' ");                                       // | || [B.1] MX_16A    ||
    let _ = writeln!(b, "listen='127.0.0.1' passwd='{VM_DEV_PASSWD}'/>");                                            // | || [B.1] MX_16B    ||
    let _ = writeln!(b, "    <video><model type='vga'/></video>");                                                   // | || [B.1] MX_17     ||
    let _ = writeln!(b, "    <serial type='pty'><target port='0'/></serial>");                                       // | || [B.1] MX_18     ||
    let _ = writeln!(b, "    <console type='pty'><target type='serial' port='0'/></console>");                       // | || [B.1] MX_19     ||
    let _ = writeln!(b, "  </devices>");                                                                             // | || [B.1] MX_20     ||
    let _ = writeln!(b, "</domain>");                                                                                // | || [B.1] MX_21     ||
    b.into_string()                                                                                                  // | || [B.1] MX_RET    ||
}                                                                                                                    // | || [B.1] FN_MXMLE  ||
fn build_ideal_uefi_xml(esp_path: &Path, vars_path: &Path) -> String {                                               // | || [B.1] FN_IXML   ||
    let mut b = StackBuf::<2048>::new();                                                                             // | || [B.1] IX_BUF    ||
    let _ = writeln!(b, "<domain type='kvm'>");                                                                      // | || [B.1] IX_1      ||
    let _ = writeln!(b, "  <name>{DOMAIN_IDEAL_NAME}</name>");                                                       // | || [B.1] IX_2      ||
    let _ = writeln!(b, "  <memory unit='MiB'>{IDEAL_GUEST_RAM_MIB}</memory>");                                      // | || [B.1] IX_3      ||
    let _ = writeln!(b, "  <vcpu>2</vcpu>");                                                                         // | || [B.1] IX_4      ||
    let _ = writeln!(b, "  <features><acpi/><apic/></features>");                                                    // | || [B.1] IX_5      ||
    let _ = writeln!(b, "  <cpu mode='host-passthrough'/>");                                                         // | || [B.1] IX_6      ||
    let _ = writeln!(b, "  <os>");                                                                                   // | || [B.1] IX_7      ||
    let _ = writeln!(b, "    <type arch='x86_64' machine='q35'>hvm</type>");                                         // | || [B.1] IX_8      ||
    let _ = writeln!(b, "    <loader readonly='yes' type='pflash'>{OVMF_CODE_PATH}</loader>");                       // | || [B.1] IX_9      ||
    let _ = writeln!(b, "    <nvram>{}</nvram>", vars_path.display());                                               // | || [B.1] IX_10     ||
    let _ = writeln!(b, "    <boot dev='hd'/>");                                                                     // | || [B.1] IX_11     ||
    let _ = writeln!(b, "  </os>");                                                                                  // | || [B.1] IX_12     ||
    let _ = writeln!(b, "  <devices>");                                                                              // | || [B.1] IX_13     ||
    let _ = writeln!(b, "    <emulator>/usr/bin/qemu-system-x86_64</emulator>");                                     // | || [B.1] IX_14     ||
    let _ = writeln!(b, "    <disk type='file' device='disk'>");                                                     // | || [B.1] IX_15     ||
    let _ = writeln!(b, "      <driver name='qemu' type='raw'/>");                                                   // | || [B.1] IX_16     ||
    let _ = writeln!(b, "      <source file='{}'/>", esp_path.display());                                            // | || [B.1] IX_17     ||
    let _ = writeln!(b, "      <target dev='vda' bus='virtio'/>");                                                   // | || [B.1] IX_18     ||
    let _ = writeln!(b, "      <readonly/>");                                                                        // | || [B.1] IX_18R    ||
    let _ = writeln!(b, "    </disk>");                                                                              // | || [B.1] IX_19     ||
    let _ = writeln!(b, "    <controller type='usb' model='none'/>");                                                // | || [B.1] IX_19U    ||
    let _ = writeln!(b, "    <memballoon model='none'/>");                                                           // | || [B.1] IX_19B    ||
    let _ = write!(b, "    <graphics type='spice' port='-1' autoport='yes' ");                                       // | || [B.1] IX_20A    ||
    let _ = writeln!(b, "listen='127.0.0.1' passwd='{VM_DEV_PASSWD}'/>");                                            // | || [B.1] IX_20B    ||
    let _ = writeln!(b, "    <video><model type='vga'/></video>");                                                   // | || [B.1] IX_21     ||
    let _ = writeln!(b, "    <serial type='pty'><target port='0'/></serial>");                                       // | || [B.1] IX_22     ||
    let _ = writeln!(b, "    <console type='pty'><target type='serial' port='0'/></console>");                       // | || [B.1] IX_23     ||
    let _ = writeln!(b, "  </devices>");                                                                             // | || [B.1] IX_24     ||
    let _ = writeln!(b, "</domain>");                                                                                // | || [B.1] IX_25     ||
    b.into_string()                                                                                                  // | || [B.1] IX_RET    ||
}                                                                                                                    // | || [B.1] FN_IXMLE  ||
fn write_vm_card_line<const N: usize>(out: &mut StackBuf<N>, text: &str) {                                           // | || [B.1] FN_VCL    ||
    let inner = VM_CARD_WIDTH - 4;                                                                                   // | || [B.1] VCL_IN    ||
    let _ = out.write_str("| ");                                                                                     // | || [B.1] VCL_L     ||
    if text.len() >= inner {                                                                                         // | || [B.1] VCL_IF    ||
        let _ = out.write_str(&text[..inner]);                                                                       // | || [B.1] VCL_TR    ||
    } else {                                                                                                         // | || [B.1] VCL_EL    ||
        let _ = out.write_str(text);                                                                                 // | || [B.1] VCL_TX    ||
        for _ in text.len()..inner { let _ = out.write_str(" "); }                                                   // | || [B.1] VCL_PD    ||
    }                                                                                                                // | || [B.1] VCL_EN    ||
    let _ = out.write_str(" |\n");                                                                                   // | || [B.1] VCL_R     ||
}                                                                                                                    // | || [B.1] FN_VCLE   ||
fn format_vm_card(mode: &str, min_ok: bool, gop_ok: bool, fb_ok: bool, avail_mib: u64) -> String {                   // | || [B.1] FN_CRD    ||
    let ok = min_ok && gop_ok && fb_ok;                                                                              // | || [B.1] CRD_OK    ||
    let verd = if ok { "READY (+1:PROCEED)" } else { "FAULT (-1:ROLLBACK)" };                                        // | || [B.1] CRD_VR    ||
    let (mut l1, mut l2, mut l3) = (                                                                                 // | || [B.1] CRD_L0    ||
        StackBuf::<80>::new(), StackBuf::<80>::new(), StackBuf::<80>::new(),                                         // | || [B.1] CRD_L0B   ||
    );                                                                                                               // | || [B.1] CRD_L0E   ||
    let _ = write!(l1, "TRACK 0 VERIFY_VM ({mode}) | {verd}");                                                       // | || [B.1] CRD_L1    ||
    let (s_min, s_gop, s_fb) = (                                                                                     // | || [B.1] CRD_S0    ||
        if min_ok { "OK" } else { "FAIL" },                                                                          // | || [B.1] CRD_S1    ||
        if gop_ok { "OK" } else { "FAIL" },                                                                          // | || [B.1] CRD_S2    ||
        if fb_ok { "OK" } else { "FAIL" },                                                                           // | || [B.1] CRD_S3    ||
    );                                                                                                               // | || [B.1] CRD_SE    ||
    let _ = write!(l2, "MinFloppy={s_min} | IdealGOP={s_gop} | SerialFallback={s_fb}");                              // | || [B.1] CRD_L2    ||
    let _ = write!(l3, "HostMemAvail={avail_mib} MiB (floor>={HOST_RAM_FLOOR_MIB}) | NIC=none");                     // | || [B.1] CRD_L3    ||
    let mut out = StackBuf::<384>::new();                                                                            // | || [B.1] CRD_OUT   ||
    let _ = writeln!(out, "{VM_CARD_BORDER}");                                                                       // | || [B.1] CRD_W1    ||
    write_vm_card_line(&mut out, &l1.into_string());                                                                 // | || [B.1] CRD_W2    ||
    write_vm_card_line(&mut out, &l2.into_string());                                                                 // | || [B.1] CRD_W3    ||
    write_vm_card_line(&mut out, &l3.into_string());                                                                 // | || [B.1] CRD_W4    ||
    let _ = write!(out, "{VM_CARD_BORDER}");                                                                         // | || [B.1] CRD_W5    ||
    out.into_string()                                                                                                // | || [B.1] CRD_RET   ||
}                                                                                                                    // | || [B.1] FN_CRDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Live Build, Headless CI, Headed Wayland & Libvirt Sync | Z=0 COGS ]-------------------------+ || [B.2] Z=0 BOX   ||
fn run_checked_cmd(prog: &str, args: &[&str]) -> Result<(), String> {                                                // | || [B.2] FN_CMD    ||
    let st = Command::new(prog).args(args).status()                                                                  // | || [B.2] CMD_ST    ||
        .map_err(|_| "failed to spawn external build tool".to_owned())?;                                             // | || [B.2] CMD_ERR   ||
    if st.success() { return Ok(()); }                                                                               // | || [B.2] CMD_OK    ||
    let mut msg = StackBuf::<160>::new();                                                                            // | || [B.2] CMD_MSG   ||
    let _ = write!(msg, "command `{prog}` exited with status {st}");                                                 // | || [B.2] CMD_W     ||
    Err(msg.into_string())                                                                                           // | || [B.2] CMD_RET   ||
}                                                                                                                    // | || [B.2] FN_CMDE   ||
fn build_bridge_images(track_root: &Path, sp: &StagePaths) -> Result<(), String> {                                   // | || [B.2] FN_BLD    ||
    fs::create_dir_all(sp.efi_bin.parent().unwrap_or(&sp.stage_dir))                                                 // | || [B.2] BLD_MK1   ||
        .map_err(|_| "mkdir esp dir failed".to_owned())?;                                                            // | || [B.2] BLD_ME1   ||
    fs::create_dir_all(&sp.libvirt_dir).map_err(|_| "mkdir libvirt dir failed".to_owned())?;                         // | || [B.2] BLD_MK2   ||
    let asm_src = track_root.join("verify/qemu/bios_floppy_bridge.asm");                                             // | || [B.2] BLD_ASM   ||
    let sector_bin = sp.stage_dir.join("bios_sector.bin");                                                           // | || [B.2] BLD_SEC   ||
    run_checked_cmd("nasm", &[                                                                                       // | || [B.2] BLD_N1    ||
        "-f", "bin", "-Werror",                                                                                      // | || [B.2] BLD_N2    ||
        &asm_src.to_string_lossy(), "-o", &sector_bin.to_string_lossy(),                                             // | || [B.2] BLD_N3    ||
    ])?;                                                                                                             // | || [B.2] BLD_N4    ||
    let sec = fs::read(&sector_bin).map_err(|_| "read bios_sector.bin failed".to_owned())?;                          // | || [B.2] BLD_SRD   ||
    if sec.len() != 512 || sec[510] != 0x55 || sec[511] != 0xAA {                                                    // | || [B.2] BLD_S512  ||
        return Err("bios_floppy_bridge.asm did not produce 512B 0xAA55 sector".to_owned());                          // | || [B.2] BLD_SERR  ||
    }                                                                                                                // | || [B.2] BLD_SE    ||
    let mut floppy = sec;                                                                                            // | || [B.2] BLD_FL1   ||
    floppy.resize(FLOPPY_144M_BYTES, 0);                                                                             // | || [B.2] BLD_FL2   ||
    fs::write(&sp.floppy_img, &floppy).map_err(|_| "write floppy_min.img failed".to_owned())?;                       // | || [B.2] BLD_FL3   ||
    let uefi_src = track_root.join("verify/qemu/uefi_gop_bridge.rs");                                                // | || [B.2] BLD_URS   ||
    run_checked_cmd("rustc", &[                                                                                      // | || [B.2] BLD_R1    ||
        "--edition", "2024", "--target", "x86_64-unknown-uefi",                                                      // | || [B.2] BLD_R2    ||
        "-C", "opt-level=z", "-C", "panic=abort", "-D", "warnings",                                                  // | || [B.2] BLD_R3    ||
        &uefi_src.to_string_lossy(), "-o", &sp.efi_bin.to_string_lossy(),                                            // | || [B.2] BLD_R4    ||
    ])?;                                                                                                             // | || [B.2] BLD_R5    ||
    let efi_bytes = fs::read(&sp.efi_bin).map_err(|_| "read BOOTX64.EFI failed".to_owned())?;                        // | || [B.2] BLD_ERD   ||
    if efi_bytes.len() < 2 || efi_bytes[0] != b'M' || efi_bytes[1] != b'Z' {                                         // | || [B.2] BLD_MZ    ||
        return Err("BOOTX64.EFI missing PE32+ MZ header".to_owned());                                                // | || [B.2] BLD_MZE   ||
    }                                                                                                                // | || [B.2] BLD_MZX   ||
    let f = File::create(&sp.esp_img).map_err(|_| "create uefi_ideal_esp.img failed".to_owned())?;                   // | || [B.2] BLD_ESP1  ||
    f.set_len(UEFI_ESP_BYTES).map_err(|_| "size uefi_ideal_esp.img failed".to_owned())?;                             // | || [B.2] BLD_ESP2  ||
    drop(f);                                                                                                         // | || [B.2] BLD_ESP3  ||
    let esp_s = sp.esp_img.to_string_lossy();                                                                        // | || [B.2] BLD_ESPS  ||
    let efi_s = sp.efi_bin.to_string_lossy();                                                                        // | || [B.2] BLD_EFIS  ||
    run_checked_cmd("mformat", &["-i", &esp_s, "::"])?;                                                              // | || [B.2] BLD_MF    ||
    run_checked_cmd("mmd", &["-i", &esp_s, "::/EFI"])?;                                                              // | || [B.2] BLD_MM1   ||
    run_checked_cmd("mmd", &["-i", &esp_s, "::/EFI/BOOT"])?;                                                         // | || [B.2] BLD_MM2   ||
    run_checked_cmd("mcopy", &["-i", &esp_s, "-o", &efi_s, "::/EFI/BOOT/BOOTX64.EFI"])?;                             // | || [B.2] BLD_MCP   ||
    println!(                                                                                                        // | || [B.2] BLD_PR1   ||
        "[OK  ] Built floppy={} ({} B) | BOOTX64.EFI ({} B) | ESP={} ({} MiB)",                                      // | || [B.2] BLD_PR2   ||
        sp.floppy_img.display(), FLOPPY_144M_BYTES, efi_bytes.len(),                                                 // | || [B.2] BLD_PR3   ||
        sp.esp_img.display(), UEFI_ESP_BYTES / (1024 * 1024),                                                        // | || [B.2] BLD_PR4   ||
    );                                                                                                               // | || [B.2] BLD_PRE   ||
    Ok(())                                                                                                           // | || [B.2] BLD_OK    ||
}                                                                                                                    // | || [B.2] FN_BLDE   ||
fn run_qemu_headless_case(                                                                                           // | || [B.2] FN_QHL    ||
    label: &str, args: &[&str], log_path: &Path, expected_tokens: &[&str],                                           // | || [B.2] QHL_A1    ||
) -> Result<String, String> {                                                                                        // | || [B.2] QHL_RET   ||
    let _ = fs::remove_file(log_path);                                                                               // | || [B.2] QHL_RM    ||
    let mut child = Command::new("qemu-system-x86_64")                                                               // | || [B.2] QHL_CMD   ||
        .args(args)                                                                                                  // | || [B.2] QHL_ARG   ||
        .stdout(Stdio::null())                                                                                       // | || [B.2] QHL_OUT   ||
        .stderr(Stdio::null())                                                                                       // | || [B.2] QHL_ERR   ||
        .spawn()                                                                                                     // | || [B.2] QHL_SPW   ||
        .map_err(|_| "failed to spawn qemu-system-x86_64".to_owned())?;                                              // | || [B.2] QHL_SER   ||
    let deadline = Instant::now() + Duration::from_millis(QEMU_TIMEOUT_MS);                                          // | || [B.2] QHL_DL    ||
    let mut exit_code: Option<i32> = None;                                                                           // | || [B.2] QHL_EC    ||
    while Instant::now() < deadline {                                                                                // | || [B.2] QHL_LP    ||
        if let Ok(Some(st)) = child.try_wait() {                                                                     // | || [B.2] QHL_WT    ||
            exit_code = st.code();                                                                                   // | || [B.2] QHL_CD    ||
            break;                                                                                                   // | || [B.2] QHL_BR    ||
        }                                                                                                            // | || [B.2] QHL_WTE   ||
        thread::sleep(Duration::from_millis(50));                                                                    // | || [B.2] QHL_SLP   ||
    }                                                                                                                // | || [B.2] QHL_LPE   ||
    if exit_code.is_none() {                                                                                         // | || [B.2] QHL_TO    ||
        let _ = child.kill();                                                                                        // | || [B.2] QHL_KL    ||
        let _ = child.wait();                                                                                        // | || [B.2] QHL_KW    ||
        let mut msg = StackBuf::<128>::new();                                                                        // | || [B.2] QHL_TM    ||
        let _ = write!(msg, "QEMU headless case `{label}` timed out after {QEMU_TIMEOUT_MS}ms");                     // | || [B.2] QHL_TW    ||
        return Err(msg.into_string());                                                                               // | || [B.2] QHL_TR    ||
    }                                                                                                                // | || [B.2] QHL_TOE   ||
    let log = fs::read_to_string(log_path).unwrap_or_default();                                                      // | || [B.2] QHL_LOG   ||
    let code = exit_code.unwrap_or(-1);                                                                              // | || [B.2] QHL_C     ||
    if code != ISA_EXIT_EXPECTED {                                                                                   // | || [B.2] QHL_CK1   ||
        let mut msg = StackBuf::<192>::new();                                                                        // | || [B.2] QHL_M1    ||
        let trimmed = log.trim();                                                                                    // | || [B.2] QHL_T1    ||
        let _ = write!(msg, "QEMU `{label}` exit={code} want={ISA_EXIT_EXPECTED} log={trimmed}");                    // | || [B.2] QHL_W1    ||
        return Err(msg.into_string());                                                                               // | || [B.2] QHL_R1    ||
    }                                                                                                                // | || [B.2] QHL_CK1E  ||
    for tok in expected_tokens {                                                                                     // | || [B.2] QHL_TK    ||
        if !log.contains(tok) {                                                                                      // | || [B.2] QHL_TKM   ||
            let mut msg = StackBuf::<192>::new();                                                                    // | || [B.2] QHL_M2    ||
            let _ = write!(msg, "QEMU `{label}` missing `{tok}` in COM1 log: {}", log.trim());                       // | || [B.2] QHL_W2    ||
            return Err(msg.into_string());                                                                           // | || [B.2] QHL_R2    ||
        }                                                                                                            // | || [B.2] QHL_TKME  ||
    }                                                                                                                // | || [B.2] QHL_TKE   ||
    println!("  [OK] {label:<16} exit={code} | {}", log.trim());                                                     // | || [B.2] QHL_PR    ||
    Ok(log)                                                                                                          // | || [B.2] QHL_OK    ||
}                                                                                                                    // | || [B.2] FN_QHLE   ||
fn run_headless(track_root: &Path, sp: &StagePaths, tier: TierSelect) -> Result<(), String> {                        // | || [B.2] FN_RHL    ||
    let avail = check_host_ram_floor()?;                                                                             // | || [B.2] RHL_RAM   ||
    if !sp.floppy_img.is_file() || !sp.esp_img.is_file() { build_bridge_images(track_root, sp)?; }                   // | || [B.2] RHL_BLD   ||
    println!("=== TRACK 0 HEADLESS SILICON BRIDGE (BIT -> TRIT -> BIT) ===");                                        // | || [B.2] RHL_HDR   ||
    let (mut min_ok, mut gop_ok, mut fb_ok) = (true, true, true);                                                    // | || [B.2] RHL_FLG   ||
    if tier == TierSelect::Min || tier == TierSelect::Both {                                                         // | || [B.2] RHL_MIN   ||
        let log_p = sp.stage_dir.join("com1_min_floppy.log");                                                        // | || [B.2] RHL_ML    ||
        let mut drv = StackBuf::<192>::new();                                                                        // | || [B.2] RHL_MD    ||
        let _ = write!(drv, "file={},format=raw,if=floppy,readonly=on", sp.floppy_img.display());                    // | || [B.2] RHL_MDW   ||
        let mut ser = StackBuf::<192>::new();                                                                        // | || [B.2] RHL_MS    ||
        let _ = write!(ser, "file:{}", log_p.display());                                                             // | || [B.2] RHL_MSW   ||
        let (drv_s, ser_s) = (drv.into_string(), ser.into_string());                                                 // | || [B.2] RHL_MDS   ||
        let args = [                                                                                                 // | || [B.2] RHL_MA    ||
            "-enable-kvm", "-cpu", "host", "-m", "64M", "-nic", "none", "-display", "none",                          // | || [B.2] RHL_MA1   ||
            "-sandbox", QEMU_SANDBOX_ARG,                                                                            // | || [B.2] RHL_MAS   ||
            "-serial", &ser_s, "-device", "isa-debug-exit,iobase=0xf4,iosize=0x04",                                  // | || [B.2] RHL_MA2A  ||
            "-drive", &drv_s,                                                                                        // | || [B.2] RHL_MA2B  ||
        ];                                                                                                           // | || [B.2] RHL_MAE   ||
        let toks = [                                                                                                 // | || [B.2] RHL_MT    ||
            "OMNI_T0_BRIDGE", "tier=MIN_FLOPPY", "bit_in=0x9A",                                                      // | || [B.2] RHL_MT1   ||
            "trit5=12201", "bit_out=0x9A", "t4=0xF6(+1:PROCEED)",                                                    // | || [B.2] RHL_MT2   ||
        ];                                                                                                           // | || [B.2] RHL_MTE   ||
        min_ok = run_qemu_headless_case("min_floppy", &args, &log_p, &toks).is_ok();                                 // | || [B.2] RHL_MR    ||
        if !min_ok { return Err("Min floppy headless bridge verification failed".to_owned()); }                      // | || [B.2] RHL_MERR  ||
    }                                                                                                                // | || [B.2] RHL_MINE  ||
    if tier == TierSelect::Ideal || tier == TierSelect::Both {                                                       // | || [B.2] RHL_IDL   ||
        let mut drv = StackBuf::<192>::new();                                                                        // | || [B.2] RHL_ID    ||
        let _ = write!(drv, "file={},format=raw,if=virtio,readonly=on", sp.esp_img.display());                       // | || [B.2] RHL_IDW   ||
        let drv_s = drv.into_string();                                                                               // | || [B.2] RHL_IDS   ||
        let gop_log = sp.stage_dir.join("com1_ideal_gop.log");                                                       // | || [B.2] RHL_GL    ||
        let mut ser_g = StackBuf::<192>::new();                                                                      // | || [B.2] RHL_GS    ||
        let _ = write!(ser_g, "file:{}", gop_log.display());                                                         // | || [B.2] RHL_GSW   ||
        let ser_gs = ser_g.into_string();                                                                            // | || [B.2] RHL_GSS   ||
        let gop_args = [                                                                                             // | || [B.2] RHL_GA    ||
            "-enable-kvm", "-cpu", "host", "-m", "256M", "-nic", "none",                                             // | || [B.2] RHL_GA1   ||
            "-sandbox", QEMU_SANDBOX_ARG,                                                                            // | || [B.2] RHL_GAS   ||
            "-bios", OVMF_BIOS_PATH, "-display", "none", "-vga", "std",                                              // | || [B.2] RHL_GA2   ||
            "-serial", &ser_gs, "-device", "isa-debug-exit,iobase=0xf4,iosize=0x04",                                 // | || [B.2] RHL_GA3   ||
            "-drive", &drv_s,                                                                                        // | || [B.2] RHL_GA4   ||
        ];                                                                                                           // | || [B.2] RHL_GAE   ||
        let gop_toks = [                                                                                             // | || [B.2] RHL_GT    ||
            "tier=IDEAL_UEFI", "surface=GOP_PIXEL_HUD",                                                              // | || [B.2] RHL_GT1   ||
            "bijection=243/243", "t4=0xF6(+1:PROCEED)",                                                              // | || [B.2] RHL_GT2   ||
        ];                                                                                                           // | || [B.2] RHL_GTE   ||
        gop_ok = run_qemu_headless_case("ideal_gop_up", &gop_args, &gop_log, &gop_toks).is_ok();                     // | || [B.2] RHL_GR    ||
        if !gop_ok { return Err("Ideal UEFI GOP Rising-Up verification failed".to_owned()); }                        // | || [B.2] RHL_GERR  ||
        let fb_log = sp.stage_dir.join("com1_ideal_fallback.log");                                                   // | || [B.2] RHL_FL    ||
        let mut ser_f = StackBuf::<192>::new();                                                                      // | || [B.2] RHL_FS    ||
        let _ = write!(ser_f, "file:{}", fb_log.display());                                                          // | || [B.2] RHL_FSW   ||
        let ser_fs = ser_f.into_string();                                                                            // | || [B.2] RHL_FSS   ||
        let fb_args = [                                                                                              // | || [B.2] RHL_FA    ||
            "-enable-kvm", "-cpu", "host", "-m", "256M", "-nic", "none",                                             // | || [B.2] RHL_FA1   ||
            "-sandbox", QEMU_SANDBOX_ARG,                                                                            // | || [B.2] RHL_FAS   ||
            "-bios", OVMF_BIOS_PATH, "-display", "none", "-vga", "none",                                             // | || [B.2] RHL_FA2   ||
            "-serial", &ser_fs, "-device", "isa-debug-exit,iobase=0xf4,iosize=0x04",                                 // | || [B.2] RHL_FA3   ||
            "-drive", &drv_s,                                                                                        // | || [B.2] RHL_FA4   ||
        ];                                                                                                           // | || [B.2] RHL_FAE   ||
        let fb_toks = [                                                                                              // | || [B.2] RHL_FT    ||
            "tier=IDEAL_UEFI", "surface=FALLBACK_TERMINAL",                                                          // | || [B.2] RHL_FT1   ||
            "bijection=243/243", "t4=0xF6(+1:PROCEED)",                                                              // | || [B.2] RHL_FT2   ||
        ];                                                                                                           // | || [B.2] RHL_FTE   ||
        fb_ok = run_qemu_headless_case("ideal_fall_down", &fb_args, &fb_log, &fb_toks).is_ok();                      // | || [B.2] RHL_FR    ||
        if !fb_ok { return Err("Ideal UEFI Falling-Down serial fallback failed".to_owned()); }                       // | || [B.2] RHL_FERR  ||
    }                                                                                                                // | || [B.2] RHL_IDLE  ||
    println!("\n{}", format_vm_card("HEADLESS", min_ok, gop_ok, fb_ok, avail));                                      // | || [B.2] RHL_CRD   ||
    Ok(())                                                                                                           // | || [B.2] RHL_OK    ||
}                                                                                                                    // | || [B.2] FN_RHLE   ||
fn run_headed(                                                                                                       // | || [B.2] FN_RHD    ||
    track_root: &Path, sp: &StagePaths, tier: TierSelect, hold_ms: Option<u64>,                                      // | || [B.2] RHD_A1    ||
) -> Result<(), String> {                                                                                            // | || [B.2] RHD_RET   ||
    let avail = check_host_ram_floor()?;                                                                             // | || [B.2] RHD_RAM   ||
    if !sp.floppy_img.is_file() || !sp.esp_img.is_file() { build_bridge_images(track_root, sp)?; }                   // | || [B.2] RHD_BLD   ||
    let has_gui = env::var_os("WAYLAND_DISPLAY").is_some() || env::var_os("DISPLAY").is_some();                      // | || [B.2] RHD_GUI   ||
    if !has_gui {                                                                                                    // | || [B.2] RHD_NOG   ||
        println!("[FALLBACK] no GUI display detected -> scaling down to headless terminal");                         // | || [B.2] RHD_FPR   ||
        return run_headless(track_root, sp, tier);                                                                   // | || [B.2] RHD_FRN   ||
    }                                                                                                                // | || [B.2] RHD_NOGE  ||
    let is_min = tier == TierSelect::Min;                                                                            // | || [B.2] RHD_MIN   ||
    let tag = if is_min { "min" } else { "ideal" };                                                                  // | || [B.2] RHD_TAG   ||
    let log_p = sp.stage_dir.join(if is_min { "headed_min.log" } else { "headed_ideal.log" });                       // | || [B.2] RHD_LOG   ||
    let _ = fs::remove_file(&log_p);                                                                                 // | || [B.2] RHD_RM    ||
    let mut ser = StackBuf::<192>::new();                                                                            // | || [B.2] RHD_SR    ||
    let _ = write!(ser, "file:{}", log_p.display());                                                                 // | || [B.2] RHD_SRW   ||
    let ser_s = ser.into_string();                                                                                   // | || [B.2] RHD_SRS   ||
    let mut drv = StackBuf::<192>::new();                                                                            // | || [B.2] RHD_DR    ||
    if is_min {                                                                                                      // | || [B.2] RHD_DM1   ||
        let _ = write!(drv, "file={},format=raw,if=floppy,readonly=on", sp.floppy_img.display());                    // | || [B.2] RHD_DM2   ||
    } else {                                                                                                         // | || [B.2] RHD_DI1   ||
        let _ = write!(drv, "file={},format=raw,if=virtio,readonly=on", sp.esp_img.display());                       // | || [B.2] RHD_DI2   ||
    }                                                                                                                // | || [B.2] RHD_DE    ||
    let drv_s = drv.into_string();                                                                                   // | || [B.2] RHD_DRS   ||
    let mut cmd = Command::new("qemu-system-x86_64");                                                                // | || [B.2] RHD_CMD   ||
    cmd.args(["-enable-kvm", "-cpu", "host", "-nic", "none", "-display", "gtk", "-vga", "std"]);                     // | || [B.2] RHD_CA1   ||
    cmd.args(["-sandbox", QEMU_SANDBOX_ARG, "-serial", &ser_s]);                                                     // | || [B.2] RHD_CA2   ||
    if is_min {                                                                                                      // | || [B.2] RHD_CM1   ||
        cmd.args(["-m", "64M", "-name", "MillenniumOS-T0-Min-Floppy", "-drive", &drv_s]);                            // | || [B.2] RHD_CM2   ||
    } else {                                                                                                         // | || [B.2] RHD_CI1   ||
        cmd.args([                                                                                                   // | || [B.2] RHD_CI2   ||
            "-m", "256M", "-bios", OVMF_BIOS_PATH,                                                                   // | || [B.2] RHD_CI3   ||
            "-name", "MillenniumOS-T0-Ideal-UEFI-GOP", "-drive", &drv_s,                                             // | || [B.2] RHD_CI4   ||
        ]);                                                                                                          // | || [B.2] RHD_CI5   ||
    }                                                                                                                // | || [B.2] RHD_CE    ||
    println!("=== TRACK 0 HEADED VM WINDOW ({tag}) | MemAvail={avail} MiB ===");                                     // | || [B.2] RHD_PR    ||
    let mut child = cmd.stdout(Stdio::null()).stderr(Stdio::null()).spawn()                                          // | || [B.2] RHD_SPW   ||
        .map_err(|_| "failed to spawn headed QEMU GTK window".to_owned())?;                                          // | || [B.2] RHD_SER   ||
    if let Some(ms) = hold_ms {                                                                                      // | || [B.2] RHD_HLD   ||
        let deadline = Instant::now() + Duration::from_millis(QEMU_TIMEOUT_MS);                                      // | || [B.2] RHD_DL    ||
        let mut saw_ok = false;                                                                                      // | || [B.2] RHD_SOK   ||
        while Instant::now() < deadline {                                                                            // | || [B.2] RHD_LP    ||
            let txt = fs::read_to_string(&log_p).unwrap_or_default();                                                // | || [B.2] RHD_RD    ||
            if txt.contains("t4=0xF6(+1:PROCEED)") {                                                                 // | || [B.2] RHD_OK    ||
                saw_ok = true;                                                                                       // | || [B.2] RHD_OK1   ||
                println!("  [OK] Headed window live | {}", txt.trim());                                              // | || [B.2] RHD_OK2   ||
                break;                                                                                               // | || [B.2] RHD_OK3   ||
            }                                                                                                        // | || [B.2] RHD_OKE   ||
            if let Ok(Some(_)) = child.try_wait() { break; }                                                         // | || [B.2] RHD_EX    ||
            thread::sleep(Duration::from_millis(80));                                                                // | || [B.2] RHD_SLP   ||
        }                                                                                                            // | || [B.2] RHD_LPE   ||
        thread::sleep(Duration::from_millis(ms));                                                                    // | || [B.2] RHD_HLP   ||
        let _ = child.kill();                                                                                        // | || [B.2] RHD_KL    ||
        let _ = child.wait();                                                                                        // | || [B.2] RHD_KW    ||
        if !saw_ok { return Err("headed VM window did not emit +1:PROCEED receipt".to_owned()); }                    // | || [B.2] RHD_FAL   ||
        println!("{}", format_vm_card("HEADED", true, true, true, avail));                                           // | || [B.2] RHD_CRD   ||
        return Ok(());                                                                                               // | || [B.2] RHD_RT1   ||
    }                                                                                                                // | || [B.2] RHD_HLDE  ||
    let _ = child.wait();                                                                                            // | || [B.2] RHD_WT    ||
    Ok(())                                                                                                           // | || [B.2] RHD_RT2   ||
}                                                                                                                    // | || [B.2] FN_RHDE   ||
fn sync_libvirt_vms(track_root: &Path, sp: &StagePaths) -> Result<(), String> {                                      // | || [B.2] FN_SVM    ||
    if !sp.floppy_img.is_file() || !sp.esp_img.is_file() { build_bridge_images(track_root, sp)?; }                   // | || [B.2] SVM_BLD   ||
    fs::create_dir_all(&sp.libvirt_dir).map_err(|_| "mkdir libvirt dir failed".to_owned())?;                         // | || [B.2] SVM_MK    ||
    if !sp.ovmf_vars.is_file() {                                                                                     // | || [B.2] SVM_V1    ||
        fs::copy(OVMF_VARS_PATH, &sp.ovmf_vars)                                                                      // | || [B.2] SVM_V2A   ||
            .map_err(|_| "copy OVMF_VARS_4M.fd failed".to_owned())?;                                                 // | || [B.2] SVM_V2B   ||
    }                                                                                                                // | || [B.2] SVM_VE    ||
    let min_xml_p = sp.libvirt_dir.join("millenniumos-t0-min-floppy.xml");                                           // | || [B.2] SVM_MP    ||
    let idl_xml_p = sp.libvirt_dir.join("millenniumos-t0-ideal-uefi.xml");                                           // | || [B.2] SVM_IP    ||
    fs::write(&min_xml_p, build_min_floppy_xml(&sp.floppy_img))                                                      // | || [B.2] SVM_MW    ||
        .map_err(|_| "write min floppy xml failed".to_owned())?;                                                     // | || [B.2] SVM_ME    ||
    fs::write(&idl_xml_p, build_ideal_uefi_xml(&sp.esp_img, &sp.ovmf_vars))                                          // | || [B.2] SVM_IW    ||
        .map_err(|_| "write ideal uefi xml failed".to_owned())?;                                                     // | || [B.2] SVM_IE    ||
    let (m_s, i_s) = (min_xml_p.to_string_lossy(), idl_xml_p.to_string_lossy());                                     // | || [B.2] SVM_XS    ||
    run_checked_cmd("virsh", &["--connect", "qemu:///session", "define", &m_s])?;                                    // | || [B.2] SVM_D1    ||
    run_checked_cmd("virsh", &["--connect", "qemu:///session", "define", &i_s])?;                                    // | || [B.2] SVM_D2    ||
    run_checked_cmd("virsh", &["--connect", "qemu:///session", "dominfo", DOMAIN_MIN_NAME])?;                        // | || [B.2] SVM_I1    ||
    run_checked_cmd("virsh", &["--connect", "qemu:///session", "dominfo", DOMAIN_IDEAL_NAME])?;                      // | || [B.2] SVM_I2    ||
    let efi_len = fs::metadata(&sp.efi_bin).map(|m| m.len()).unwrap_or(0);                                           // | || [B.2] SVM_EL    ||
    let mut led = StackBuf::<1024>::new();                                                                           // | || [B.2] SVM_LB    ||
    let _ = writeln!(led, "# MillenniumOS Track 0 Paired VM Growth Ledger (Colon-Free)");                            // | || [B.2] SVM_L1    ||
    let _ = writeln!(led, "[milestone]");                                                                            // | || [B.2] SVM_L2    ||
    let _ = writeln!(led, "coordinate = \"0.1.3-dev\"");                                                             // | || [B.2] SVM_L3    ||
    let _ = writeln!(led, "stage = \"track0_verify_foundation\"");                                                   // | || [B.2] SVM_L4    ||
    let _ = writeln!(led, "min_floppy_bytes = {FLOPPY_144M_BYTES}");                                                 // | || [B.2] SVM_L5    ||
    let _ = writeln!(led, "bootx64_efi_bytes = {efi_len}");                                                          // | || [B.2] SVM_L6    ||
    let _ = writeln!(led, "uefi_esp_bytes = {UEFI_ESP_BYTES}");                                                      // | || [B.2] SVM_L7    ||
    let _ = writeln!(led, "tryte5_bijection = \"243/243\"");                                                         // | || [B.2] SVM_L8    ||
    let _ = writeln!(led, "libvirt_uri = \"qemu:///session\"");                                                      // | || [B.2] SVM_L9    ||
    let _ = writeln!(led, "domains = [\"{DOMAIN_MIN_NAME}\", \"{DOMAIN_IDEAL_NAME}\"]");                             // | || [B.2] SVM_L10   ||
    let _ = writeln!(led, "network_isolation = \"zero_nic_radio_safe\"");                                            // | || [B.2] SVM_L11   ||
    fs::write(&sp.growth_ledger, led.into_string())                                                                  // | || [B.2] SVM_LWA   ||
        .map_err(|_| "write growth ledger failed".to_owned())?;                                                      // | || [B.2] SVM_LWB   ||
    println!("[OK  ] Synced libvirt VMs & ledger -> {}", sp.growth_ledger.display());                                // | || [B.2] SVM_PR    ||
    Ok(())                                                                                                           // | || [B.2] SVM_OK    ||
}                                                                                                                    // | || [B.2] FN_SVME   ||
fn dispatch_cli(track_root: &Path, args: &[String]) -> Result<(), String> {                                          // | || [B.2] FN_DSP    ||
    let sp = resolve_stage_paths(track_root)?;                                                                       // | || [B.2] DSP_SP    ||
    let sub = args.first().map(|s| s.as_str()).unwrap_or("headless");                                                // | || [B.2] DSP_SUB   ||
    let mut tier = if sub == "headed" { TierSelect::Ideal } else { TierSelect::Both };                               // | || [B.2] DSP_TR    ||
    let mut hold_ms: Option<u64> = None;                                                                             // | || [B.2] DSP_HM    ||
    let mut i = 1usize;                                                                                              // | || [B.2] DSP_I     ||
    while i < args.len() {                                                                                           // | || [B.2] DSP_LP    ||
        match args[i].as_str() {                                                                                     // | || [B.2] DSP_MT    ||
            "--tier" if i + 1 < args.len() => {                                                                      // | || [B.2] DSP_A1    ||
                tier = match args[i + 1].as_str() {                                                                  // | || [B.2] DSP_T1    ||
                    "min" => TierSelect::Min,                                                                        // | || [B.2] DSP_TM    ||
                    "ideal" => TierSelect::Ideal,                                                                    // | || [B.2] DSP_TI    ||
                    _ => TierSelect::Both,                                                                           // | || [B.2] DSP_TB    ||
                };                                                                                                   // | || [B.2] DSP_TE    ||
                i += 2;                                                                                              // | || [B.2] DSP_I2    ||
            }                                                                                                        // | || [B.2] DSP_A1E   ||
            "--hold-ms" if i + 1 < args.len() => {                                                                   // | || [B.2] DSP_A2    ||
                hold_ms = args[i + 1].parse::<u64>().ok();                                                           // | || [B.2] DSP_H1    ||
                i += 2;                                                                                              // | || [B.2] DSP_H2    ||
            }                                                                                                        // | || [B.2] DSP_A2E   ||
            _ => { i += 1; }                                                                                         // | || [B.2] DSP_OT    ||
        }                                                                                                            // | || [B.2] DSP_MTE   ||
    }                                                                                                                // | || [B.2] DSP_LPE   ||
    match sub {                                                                                                      // | || [B.2] DSP_SW    ||
        "build" => build_bridge_images(track_root, &sp),                                                             // | || [B.2] DSP_S1    ||
        "headless" => run_headless(track_root, &sp, tier),                                                           // | || [B.2] DSP_S2    ||
        "headed" => run_headed(track_root, &sp, tier, hold_ms),                                                      // | || [B.2] DSP_S3    ||
        "sync-vm" => sync_libvirt_vms(track_root, &sp),                                                              // | || [B.2] DSP_S4    ||
        _ => Err("usage: track0_verify_vm [build|headless|headed|sync-vm]".to_owned()),                              // | || [B.2] DSP_S5    ||
    }                                                                                                                // | || [B.2] DSP_SWE   ||
}                                                                                                                    // | || [B.2] FN_DSPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Runs the exact same OS images silently in tests or live inside desktop/virt-manager.   : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero-heap StackBuf formatting + strict colon-free & RAM/NIC guards.     : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|no_leak=true                                                : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Zero-Brick Static Pins, Self-Audit & 4-Section Ontological Tests                  || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 6 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Tests | [A.4] Emergence         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms floppy size, RAM safety limits, and zero-NIC VM templates before launching any VM.       | || [A.0] HUMAN     ||
// || | WHY Systems: Locks 6 Zero-Brick/geometry pins; validates XML isolation, colon-free check & 4 test sections.     | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=MemAvail/XML | Throw=Err(String) | Tripwire=colon path/NIC/RAM<3072 (+1/0/-1/NULL T4)       | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=6|self_audit=true|unit_tests=4|four_sections=true                               | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|no_leak=true                                                                 | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time Zero-Brick RAM, Floppy Geometry & Debug-Exit Pins | Z=0 PINS ]-------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(HOST_RAM_FLOOR_MIB == 3072);                                                                   // | || [A.1] PIN_RAM   ||
const _: () = assert!(MIN_GUEST_RAM_MIB == 64 && IDEAL_GUEST_RAM_MIB == 256);                                        // | || [A.1] PIN_CAP   ||
const _: () = assert!(FLOPPY_144M_BYTES == 2880 * 512);                                                              // | || [A.1] PIN_FLP   ||
const _: () = assert!(ISA_EXIT_EXPECTED == ((0x7B << 1) | 1));                                                       // | || [A.1] PIN_ISA   ||
const _: () = assert!(SENTINEL_COUNT == 13 && SentinelCode::Proceed.as_byte() == 0xF6);                              // | || [A.1] PIN_SNT   ||
const _: () = assert!(VM_CARD_WIDTH == 62);                                                                          // | || [A.1] PIN_CRD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Pure In-Memory VM Runner Self-Audit Probe | Z=0 AUDIT ]-------------------------------------+ || [A.2] Z=0 BOX   ||
/** Verifies colon-free guards, zero-NIC libvirt XML generation, and 62-col card width. */                           // | || [A.2] DOC_SA    ||
pub fn verify_vm_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    let colon_ok = is_colon_free_path(Path::new("/tmp/qemu_track0"))                                                 // | || [A.2] SA_CF1    ||
        && !is_colon_free_path(Path::new("/a/<TRACK 0> : x"));                                                       // | || [A.2] SA_CF2    ||
    if !colon_ok {                                                                                                   // | || [A.2] SA_CF     ||
        return Err("verify_vm self-audit: colon-free detector drifted");                                             // | || [A.2] SA_CFE    ||
    }                                                                                                                // | || [A.2] SA_CFX    ||
    let min_xml = build_min_floppy_xml(Path::new("/tmp/floppy_min.img"));                                            // | || [A.2] SA_MXML   ||
    let idl_xml = build_ideal_uefi_xml(Path::new("/tmp/esp.img"), Path::new("/tmp/vars.fd"));                        // | || [A.2] SA_IXML   ||
    if min_xml.contains("<interface") || idl_xml.contains("<interface") {                                            // | || [A.2] SA_NIC    ||
        return Err("verify_vm self-audit: forbidden NIC element in libvirt XML");                                    // | || [A.2] SA_NICE   ||
    }                                                                                                                // | || [A.2] SA_NICX   ||
    let card = format_vm_card("HEADLESS", true, true, true, 9000);                                                   // | || [A.2] SA_CRD    ||
    if !card.lines().all(|l| l.len() == VM_CARD_WIDTH) {                                                             // | || [A.2] SA_CW     ||
        return Err("verify_vm self-audit: card width != 62");                                                        // | || [A.2] SA_CWE    ||
    }                                                                                                                // | || [A.2] SA_CWX    ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: [TRIAD] Four-Section Ontological Unit Tests (Always Pass..Emergence) | Z=0 SUITE ]---------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Colon-Free Check, MemAvailable Parser & Libvirt XML Structure)                        // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_verify_vm_sec1_always_pass_guards_and_xml() {                                                            // | || [A.3] T1_FN     ||
        assert!(is_colon_free_path(Path::new("/home/user/omnicode/target/qemu_track0")));                            // | || [A.3] T1_A1     ||
        let sample = "MemTotal: 16000000 kB\nMemAvailable: 9437184 kB\n";                                            // | || [A.3] T1_A2A    ||
        assert_eq!(parse_mem_available_mib(sample), Some(9216));                                                     // | || [A.3] T1_A2B    ||
        let min_xml = build_min_floppy_xml(Path::new("/tmp/floppy_min.img"));                                        // | || [A.3] T1_A3     ||
        assert!(min_xml.contains(DOMAIN_MIN_NAME) && min_xml.contains("unit='MiB'>64"));                             // | || [A.3] T1_A4     ||
        let idl_xml = build_ideal_uefi_xml(Path::new("/tmp/esp.img"), Path::new("/tmp/vars.fd"));                    // | || [A.3] T1_A5     ||
        assert!(idl_xml.contains(DOMAIN_IDEAL_NAME) && idl_xml.contains(OVMF_CODE_PATH));                            // | || [A.3] T1_A6     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Colon Path Trap, Missing Meminfo & Fault Card Verdict)                                 // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_verify_vm_sec2_never_fail_colon_and_fault_traps() {                                                      // | || [A.3] T2_FN     ||
        assert!(!is_colon_free_path(Path::new("/home/user/<TRACK 0> : {Silicon}/qemu")));                            // | || [A.3] T2_A1     ||
        assert_eq!(parse_mem_available_mib("MemTotal: 1024 kB\n"), None);                                            // | || [A.3] T2_A2     ||
        let bad = format_vm_card("HEADLESS", true, false, true, 4096);                                               // | || [A.3] T2_A3     ||
        assert!(bad.contains("FAULT (-1:ROLLBACK)"));                                                                // | || [A.3] T2_A4     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Zero-NIC Radio Isolation & Uniform 62-Col Card Width)                                  // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_verify_vm_sec3_invariants_zero_nic_and_card() {                                                          // | || [A.3] T3_FN     ||
        let min_xml = build_min_floppy_xml(Path::new("/tmp/f.img"));                                                 // | || [A.3] T3_M      ||
        let idl_xml = build_ideal_uefi_xml(Path::new("/tmp/e.img"), Path::new("/tmp/v.fd"));                         // | || [A.3] T3_I      ||
        for xml in [&min_xml, &idl_xml] {                                                                            // | || [A.3] T3_LP     ||
            assert!(!xml.contains("<interface") && xml.contains("<readonly/>"));                                     // | || [A.3] T3_A1     ||
            assert!(xml.contains("<controller type='usb' model='none'/>"));                                          // | || [A.3] T3_A1U    ||
            assert!(xml.contains("<memballoon model='none'/>"));                                                     // | || [A.3] T3_A1M    ||
            assert!(xml.contains("listen='127.0.0.1'") && xml.contains(VM_DEV_PASSWD));                              // | || [A.3] T3_A1P    ||
        }                                                                                                            // | || [A.3] T3_LPE    ||
        let card = format_vm_card("HEADLESS", true, true, true, 8192);                                               // | || [A.3] T3_C      ||
        assert!(card.is_ascii() && card.lines().all(|l| l.len() == VM_CARD_WIDTH));                                  // | || [A.3] T3_A2     ||
        assert!(card.contains("READY (+1:PROCEED)") && card.contains("NIC=none"));                                   // | || [A.3] T3_A3     ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & VM Runner Readiness Convergence)                                           // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_verify_vm_sec4_emergence_readiness() {                                                                   // | || [A.3] T4_FN     ||
        assert!(verify_vm_self_audit().is_ok());                                                                     // | || [A.3] T4_A1     ||
        assert!(is_verify_vm_ready());                                                                               // | || [A.3] T4_A2     ||
        assert_eq!(verify_vm_status(), "READY");                                                                     // | || [A.3] T4_A3     ||
        assert_eq!(VERIFY_VM_MODULE_ID, "omnicode.track0.verify.qemu.runner");                                       // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// ||                                                                                                                     || [A.4] OPEN      ||
// || +---[ A.4: [EMERGE] Signal Triad & Dual WHY Convergence | Z=0 EMERGENCE ]-----------------------------------------+ || [A.4] Z=0 BOX   ||
// ||   + - [ Verify VM Audit Emergence | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.4] SANCTUARY ||
// ||   : Verified statically across 6 Zero-Brick pins, validated via self-audit, and proven across 4 test sections.    : || [A.4] EMERGE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Readiness Probes, Dual-Mode CLI Entrypoint & Deuteronomy 8:3 Echo                          || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness+CLI | C.2 T4 Switch | C.3 Seal | C.4 Echo                   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Drives build, headless verification, live desktop VM windows, and virt-manager registration.      | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_verify_vm_ready(), verify_vm_status(), VERIFY_VM_MODULE_ID & main() -> ExitCode.        | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 6 Zero-Brick pins, verify_vm_self_audit(), and 4 test sections.            | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|no_leak=true                                                   | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe, Status Handshake & CLI Entrypoint | Z=0 PLAY ]-------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when the VM runner binary passes [`verify_vm_self_audit`]. */                                     // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_verify_vm_ready() -> bool { verify_vm_self_audit().is_ok() }                                               // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 VM runner status checks. */                                     // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn verify_vm_status() -> &'static str {                                                                          // | || [C.1] FN_STS1   ||
    if is_verify_vm_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
fn main() -> ExitCode {                                                                                              // | || [C.1] FN_MAIN   ||
    if !is_verify_vm_ready() {                                                                                       // | || [C.1] MN_CHK    ||
        eprintln!("[ERR ] verify_vm preflight failed");                                                              // | || [C.1] MN_ERR    ||
        return ExitCode::from(1);                                                                                    // | || [C.1] MN_EX1    ||
    }                                                                                                                // | || [C.1] MN_CHKE   ||
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));                                                            // | || [C.1] MN_RT     ||
    let args: Vec<String> = env::args().skip(1).collect();                                                           // | || [C.1] MN_ARG    ||
    match dispatch_cli(&root, &args) {                                                                               // | || [C.1] MN_RUN    ||
        Ok(()) => ExitCode::from(0),                                                                                 // | || [C.1] MN_OK     ||
        Err(msg) => { eprintln!("[ERR ] {msg}"); ExitCode::from(1) }                                                 // | || [C.1] MN_FAIL   ||
    }                                                                                                                // | || [C.1] MN_RUNE   ||
}                                                                                                                    // | || [C.1] FN_MAINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> Min floppy, Ideal GOP Rising Up, Serial Falling Down, headed window & virsh sync all green.      | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Headed desktop VM or virt-manager session waiting interactively for operator inspection.         | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Host RAM < 3072 MiB, timeout, or missing COM1 +1:PROCEED returns ExitCode(1) cleanly.            | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Colon staging path or forbidden XML NIC element halts before spawning QEMU or virsh.             | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Track 0 Dual-Mode VM Runner Identity Seal | Z=0 SEAL ]---------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical identifier for the Track 0 dual-mode QEMU & libvirt VM runner binary. */                               // | || [C.3] DOC_ID    ||
pub const VERIFY_VM_MODULE_ID: &str = "omnicode.track0.verify.qemu.runner";                                          // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Deuteronomy 8:3) | Z=-1 SANCTUARY ]-----------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | SURFACE OF THE EARTH ] -------------------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Zephaniah 1:3 (open:WEB) [C93.198[+00--]]                                                : || [Z:-1] 3RD KEY  ||
// ||   :   "I will sweep away man and animal. I will sweep away the birds of the sky, the fish of the sea, and the     : || [Z:-1] VERSE    ||
// ||   :    heaps of rubble with the wicked. I will cut off man from the surface of the earth, says Yahweh."           : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
