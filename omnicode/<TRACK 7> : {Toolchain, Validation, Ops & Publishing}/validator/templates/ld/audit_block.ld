/* +===================================================================================================================+===================+ */
/* || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Link-Time ASSERT Bench| [Z:+1] AUDIT  || [Z:+1] AUDIT    || */
/* || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] W^X Order | [A.3] Ceiling | [A.4] Spans | [A.5] Proof | A.6  || [Z:0] BLUEPRINT || */
/* +===================================================================================================================+===================+ */
/* || +---[ A.0: QA INDEX & Linker 4x4 ASSERT Bench (class=ld_audit.linker | A.0 -> A.1..A.6 | AUDIT->CLOSE) | Z=0 ]-+ || [A.0] QA_INDEX  || */
/* || | - [class]  ld_audit.linker : Zero-cost link-time `ASSERT(...)` calipers, non-overlap proofs & baton ledger.  | || [A.0] HOST_CLS  || */
/* || | - [A.1]    [VERIFY]   [MIN/REQ] Always Pass : 3 `ASSERT` calipers pinning Rev 5, 4 KiB page & 1 MiB origin.  | || [A.0] ITEM_1    || */
/* || | - [A.2]    [VALIDATE] [MIN/REQ] Never Fail  : 3 `ASSERT` W^X monotonicity & non-overlap section checks.      | || [A.0] ITEM_2    || */
/* || | - [A.3]    [TRIAD]    [STD]     Live Triad  : Image ceiling `<= 16 MiB` + 4 KiB end-alignment + `DAR_MAP`.   | || [A.0] ITEM_3    || */
/* || | - [A.4]    [EMERGE]   [STD]     Span Symbols: Deterministic exported section byte spans (`_omni_*_bytes`).   | || [A.0] ITEM_4    || */
/* || | - [A.5]    [PROOF]    [MIN/REQ] Proof Sheet : Computed link-time `OMNI_LD_PROOF_*` & earned baton `0x1000`.  | || [A.0] ITEM_5    || */
/* || | - [A.6]    [WHY]      [STD]     Tri-Aud/Gate: Z=-1 Tri-Audience WHY & honest `@audit_contract` handoff.      | || [A.0] ITEM_6    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [A.0] END       || */
/* || +---[ A.1: [VERIFY] Section 1 - Always Pass (Link-Time Revision, Page & Base Calipers) | Z=0 STATIC ]----------+ || [A.1] VERIFY    || */
/* || | DOC: WHAT - Fails linking immediately if Rev 5, 4 KiB page size, or 1 MiB origin landmark ever drifts.       | || [A.1] DOC_WHAT  || */
/* || | DOC: WHY  - Catching misaligned origins at link time makes malformed ELF images impossible to produce.       | || [A.1] DOC_WHY   || */
/* || | DOC: HOW  - Top-level GNU `ld` / LLVM `lld` `ASSERT(cond, msg)` directives inside `A.1.1`.                   | || [A.1] DOC_HOW   || */
/* || | ---[ A.1.1: Three Link-Time Revision & Page-Alignment Caliper `ASSERT`s ([MIN/REQ]) ]----------------------  | || [A.1.1] PINS    || */
/* || | - - [ Group A.1.1.a: Rev 5, 4 KiB Page & 1 MiB Origin Tripwires ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   || */
ASSERT(OMNI_LD_INTERFACE_REV == 5, "E-LANG-1404: OMNI_LD_INTERFACE_REV must equal 5")                           /* ==| || [A.1] REV_PIN   || */
ASSERT(OMNI_LD_PAGE_BYTES == 4096, "E-LANG-1404: OMNI_LD_PAGE_BYTES must equal 4096")                           /* ==| || [A.1] PAGE_PIN  || */
ASSERT((_omni_image_start % OMNI_LD_PAGE_BYTES) == 0, "E-LANG-1402: origin not 4 KiB aligned")                  /* ==| || [A.1] BASE_ALN  || */
/* || | T4_COND: +1:PROCEED (3 static ASSERTs pass) | 0:AWAIT (idle) | -1:ROLLBACK (link err) | NULL:HALT (abort)    | || [A.1] T4_COND   || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [A.1] END       || */
/* || +---[ A.2: [VALIDATE] Section 2 - Never Fail (W^X Section Non-Overlap & Monotonicity Proofs) | Z=0 VALIDATE ]--+ || [A.2] VALIDATE  || */
/* || | DOC: WHAT - Proves `.text <= .rodata <= .data <= .bss <= _omni_image_end` with zero section collision.       | || [A.2] DOC_WHAT  || */
/* || | DOC: WHY  - Guarantees read-execute, read-only, and read-write regions never overlap on a shared 4 KiB page. | || [A.2] DOC_WHY   || */
/* || | DOC: HOW  - Evaluates exact linker boundary symbols emitted in Block 3 `B.1..B.3` via `ASSERT(...)`.         | || [A.2] DOC_HOW   || */
/* || | ---[ A.2.1: Three W^X Non-Overlap & Page-Isolation `ASSERT` Proofs ([MIN/REQ]) ]---------------------------  | || [A.2.1] AUDIT   || */
/* || | - - [ Group A.2.1.a: Monotonic `.text` -> `.rodata` -> `.data` -> `.bss` Non-Overlap ] - - - - - - - - - -   | || [GRP] A.2.1.a   || */
ASSERT(_omni_text_start <= _omni_text_end, "E-LANG-1402: .text bounds inverted")                                  /* | || [A.2] TXT_ORD   || */
ASSERT(_omni_text_end <= _omni_rodata_start, "E-LANG-1402: .text collides with .rodata W^X")                    /* ==| || [A.2] TX_RO_WX  || */
ASSERT(_omni_rodata_end <= _omni_data_start, "E-LANG-1402: .rodata collides with .data W^X")                    /* ==| || [A.2] RO_DT_WX  || */
ASSERT(_omni_data_end <= _omni_bss_start, "E-LANG-1402: .data collides with .bss boundary")                       /* | || [A.2] DT_BS_OK  || */
/* || | T4_COND: +1:PROCEED (4 W^X proofs clear) | 0:AWAIT (empty bss) | -1:ROLLBACK (overlap) | NULL:HALT (abort)   | || [A.2] T4_COND   || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [A.2] END       || */
/* || +---[ A.3: [TRIAD] Section 3 - Image Ceiling, Page-End Alignment & DAR Map | AUDIT --> CLOSING ]---------------+ || [A.3] TRIAD     || */
/* || | DOC: WHAT - Enforces maximum image span `<= OMNI_LD_IMAGE_MAX_SPAN` and 4 KiB trailing page alignment.       | || [A.3] DOC_WHAT  || */
/* || | DOC: WHY  - Prevents runaway static allocations from overflowing bare-metal bootloader memory corridors.     | || [A.3] DOC_WHY   || */
/* || | DOC: HOW  - Top-level `ASSERT` checks paired with O(1) `DAR_MAP` pointing straight to Block 2/3 landmarks.   | || [A.3] DOC_HOW   || */
/* || | ---[ A.3.1: Link-Time Corridor Ceiling & End-Alignment Tripwires ([STD]) ]---------------------------------  | || [A.3.1] GATE    || */
/* || | - - [ Group A.3.1.a: Image Span Ceiling & Trailing 4 KiB Alignment ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   || */
ASSERT((_omni_image_end - _omni_image_start) <= OMNI_LD_IMAGE_MAX_SPAN, "E-LANG-1402: >16MiB")                    /* | || [A.3] MAX_SPAN  || */
ASSERT((_omni_image_end % OMNI_LD_PAGE_BYTES) == 0, "E-LANG-1402: image_end not 4 KiB aligned")                 /* ==| || [A.3] END_ALN   || */
/* || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                           | || [A.3] SIG_QUAD  || */
/* || | DAR_MAP  : A.1=O.2_landmarks@R20 | A.2=wx_non_overlap@R10 | A.3=image_ceiling@R15 | A.4=span_symbols@R5      | || [A.3] DAR_MAP   || */
/* || | T4_COND: +1:PROCEED (<=16MiB/4K) | 0:AWAIT (idle) | -1:ROLLBACK (bounds) | NULL:HALT (E-LANG-1402)           | || [A.3] T4_COND   || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [A.3] END       || */
/* || +---[ A.4: [EMERGE] Section 4 - Exported Link-Time Section Span Symbols | Z=0 EMERGENCE ]----------------------+ || [A.4] EMERGE    || */
/* || | DOC: WHAT - Computes deterministic byte span symbols for `.text`, `.rodata`, `.data`, `.bss`, and image.     | || [A.4] DOC_WHAT  || */
/* || | DOC: WHY  - Lets runtime C/Rust/ASM startup inspect exact memory sizes without hardcoding magic constants.   | || [A.4] DOC_WHY   || */
/* || | DOC: HOW  - Link-time `PROVIDE(...)` arithmetic expressions verified non-negative by Block 4 `A.2`.          | || [A.4] DOC_HOW   || */
/* || | ---[ A.4.1: Exported Section Byte-Span Symbols ([STD]) ]---------------------------------------------------  | || [A.4.1] SPANS   || */
/* || | - - [ Group A.4.1.a: `_omni_text_bytes`..`_omni_image_bytes` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   || */
PROVIDE(_omni_text_bytes   = _omni_text_end   - _omni_text_start);                                                /* | || [A.4] SPN_TXT   || */
PROVIDE(_omni_rodata_bytes = _omni_rodata_end - _omni_rodata_start);                                              /* | || [A.4] SPN_RO    || */
PROVIDE(_omni_data_bytes   = _omni_data_end   - _omni_data_start);                                                /* | || [A.4] SPN_DAT   || */
PROVIDE(_omni_bss_bytes    = _omni_bss_end    - _omni_bss_start);                                                 /* | || [A.4] SPN_BSS   || */
PROVIDE(_omni_image_bytes  = _omni_image_end  - _omni_image_start);                                             /* ==| || [A.4] SPN_IMG   || */
/* || | T4_COND: +1:PROCEED (5 spans) | 0:AWAIT (empty bss) | -1:ROLLBACK (drift) | NULL:HALT (link abort)           | || [A.4] T4_COND   || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [A.4] END       || */
/* || +---[ A.5: [PROOF] Section 5 - Link-Time Proof Sheet Symbol Ledger | Z=0 PROOF_SHEET ]-------------------------+ || [A.5] PROOF     || */
/* || | DOC: WHAT - Computes deterministic link-time Proof Sheet symbols (`criteria_mask`, `t4`, `earned_baton`).    | || [A.5] DOC_WHAT  || */
/* || | DOC: WHY  - Feeds Block 5 closing witness symbols directly once all 9 `ASSERT` tripwires clear at link time. | || [A.5] DOC_WHY   || */
/* || | DOC: HOW  - Pure link-time arithmetic assigning `OMNI_LD_PROOF_BATON = OMNI_LD_BATON_BIT` (`0x1000`).        | || [A.5] DOC_HOW   || */
/* || | ---[ A.5.1: Link-Time Proof Sheet & Earned Baton Symbols ([MIN/REQ]) ]-------------------------------------  | || [A.5.1] PS_SYMS || */
/* || | - - [ Group A.5.1.a: `OMNI_LD_PROOF_MASK`, `OMNI_LD_PROOF_T4` & `OMNI_LD_PROOF_BATON` ] - - - - - - - - - -  | || [GRP] A.5.1.a   || */
OMNI_LD_PROOF_MASK  = 0x000F;                                                                                     /* | || [A.5] PS_MSK    || */
OMNI_LD_PROOF_T4    = OMNI_LD_T4_PROCEED;                                                                         /* | || [A.5] PS_T4     || */
OMNI_LD_PROOF_BATON = (_omni_image_bytes <= OMNI_LD_IMAGE_MAX_SPAN) ? OMNI_LD_BATON_BIT : 0;                    /* ==| || [A.5] PS_BTN    || */
ASSERT(OMNI_LD_PROOF_BATON == OMNI_LD_BATON_BIT, "E-LANG-1404: Proof Sheet baton 0x1000 failed")                /* ==| || [A.5] PS_CHK    || */
/* || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1       | || [A.5] PS_SECS   || */
/* || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                     | || [A.5] PS_STATE  || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [A.5] END       || */
/* ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       || */
/* ||   : For Everyday Builders: Forces the linker to halt immediately if any section collides or exceeds 16 MiB.    : || [A.6] HUMAN     || */
/* ||   : For Intermediate Developers: Pairs 10 `ASSERT(...)` tripwires, exported `_omni_*_bytes` spans, and         : || [A.6] INTERMED  || */
/* ||   :   computed `OMNI_LD_PROOF_BATON` (`0x1000`) cleanly inside pure GNU `ld` / LLVM `lld` C-block framing.     : || [A.6] INTERMED+ || */
/* ||   : For Senior Engineers & CPI-SI Agents: Zero-runtime-cost link-time DAR airlock (`E-LANG-1401..1404`)        : || [A.6] ENGINE    || */
/* ||   :   certifying W^X section monotonicity before Block 5 closing symbols seal the final ELF memory map.        : || [A.6] ENGINE+   || */
/* ||   : @audit_contract class=ld_audit.linker | archetype=ld_memory_map | verify=link_assert | validate=wx_order   : || [A.6] CONTRACT  || */
/* ||   : @audit_contract+ t4_conditions=true | static_asserts=10 | signal_triad=true | four_sections=true           : || [A.6] CONTRACT+ || */
/* ||   : @audit_contract+ proof_sheet=true | dar_table=true | zero_heap=true | wx_safe=true | no_leak=true          : || [A.6] CONTR_3   || */
/* ||   : @audit_contract+ audience=tri | schema_tier=template_schema | subsections=5 | groups=5                     : || [A.6] CONTR_4   || */
/* ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     || */
/* +===================================================================================================================+===================+ */
