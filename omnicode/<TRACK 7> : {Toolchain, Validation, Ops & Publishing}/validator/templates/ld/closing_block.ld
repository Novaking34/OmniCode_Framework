/* +===================================================================================================================+===================+ */
/* || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING      | [Z:+1] CLOSE   || [Z:+1] CLOSING  || */
/* || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS+3RD KEY    || [Z:0] BLUEPRINT || */
/* +===================================================================================================================+===================+ */
/* || +---[ C.0: CLOSING INDEX (class=ld_closing.linker | Exported Landmarks, Seal & Baton) | Z=0 LINKER PORT ]------+ || [C.0] INDEX     || */
/* || | - [class]  ld_closing.linker : Link-time Flight Card symbols, Tryte5 projection, seal pin & baton commit.    | || [C.0] CLASS     || */
/* || | - [C.1]    [PLAY]   [STD]     : Exported Flight Card symbols (`OMNI_LD_FC_REV`, `OMNI_LD_FC_BATON`).         | || [C.0] ITEM_1    || */
/* || | - [C.2]    [PROJECT][MIN/REQ] : Safe-Stop 4 T4 Exits & computed `OMNI_LD_PROJECT_TRYTE5` (`246`/`243`).      | || [C.0] ITEM_2    || */
/* || | - [C.3]    [RECORD] [MIN/REQ] : Linker seal witness (`OMNI_LD_SEALED = 1`) bound to Block 4 A.5 Proof Sheet. | || [C.0] ITEM_3    || */
/* || | - [C.4]    [COMMIT] [MIN/REQ] : Link-time `OMNI_LD_COMMIT_BATON` gate + `@closing_contract` lock.            | || [C.0] ITEM_4    || */
/* || | - [C.5]    [WITNESS][MIN/REQ] : Tri-Audience WHY, 4 state witness voices & `@scripture_third_key`.           | || [C.0] ITEM_5    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [C.0] END       || */
/* || +---[ C.1: [PLAY] Link-Time Flight Card Symbol Synthesis | Z=0 PLAY ]------------------------------------------+ || [C.1] PLAY      || */
/* || | DOC: WHAT - Synthesizes link-time Flight Card symbols (`REV`, `SPAN`, `BATON`, `ERR`) from Block 4 A.5.      | || [C.1] DOC_WHAT  || */
/* || | DOC: WHY  - Sandwich Effect binds exported link-time metadata strictly to verified Block 4 Proof Sheet pins. | || [C.1] DOC_WHY   || */
/* || | DOC: HOW  - `PROVIDE(...)` linker symbols inspectable by C/Rust/ASM startup or `nm` / `readelf -s`.          | || [C.1] DOC_HOW   || */
/* || | ---[ C.1.1: Link-Time Flight Card Witness Symbols ([STD]) ]------------------------------------------------  | || [C.1.1] EXEC    || */
/* || | - - [ Group C.1.1.a: `OMNI_LD_FC_REV`, `OMNI_LD_FC_SPAN`, `OMNI_LD_FC_BATON` & `OMNI_LD_FC_ERR` ] - - - - -  | || [GRP] C.1.1.a   || */
/**
 * @brief Link-time Flight Card witness symbols derived strictly from Block 4 `A.5` Proof Sheet.
 * @note Invariant: `OMNI_LD_FC_BATON` equals `0x1000` iff `OMNI_LD_PROOF_BATON == 0x1000`.
 * @note DAR: Drift trips `[E-LANG-1404 | Tryte5 243/0xF3 Halt]` at link time.
 */                                                                                                               /* | || [C.1] DOC_FC    || */
PROVIDE(OMNI_LD_FC_REV   = OMNI_LD_INTERFACE_REV);                                                                /* | || [C.1] FC_REV    || */
PROVIDE(OMNI_LD_FC_SPAN  = _omni_image_bytes);                                                                    /* | || [C.1] FC_SPAN   || */
PROVIDE(OMNI_LD_FC_BATON = OMNI_LD_PROOF_BATON);                                                                /* ==| || [C.1] FC_BTN    || */
PROVIDE(OMNI_LD_FC_ERR =                                                                                          /* | || [C.1] FC_ERR0   || */
    (OMNI_LD_PROOF_BATON == OMNI_LD_BATON_BIT) ? OMNI_LD_ERR_OK : OMNI_LD_ERR_SELF_AUDIT);                        /* | || [C.1] FC_ERR    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [C.1] END       || */
/* || +---[ C.2: [PROJECT] Safe-Stop 4 T4 Exits & Link-Time Tryte5 Projection | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   || */
/* || | DOC: WHAT - Projects link-time Flight Card baton onto Track 0 Tryte5 sentinel (`246` Proceed / `243` Halt).  | || [C.2] DOC_WHAT  || */
/* || | DOC: WHY  - Safe-stop link projection guarantees zero ambiguity between clean ELF output and aborted links.  | || [C.2] DOC_WHY   || */
/* || | DOC: HOW  - Evaluates ternary expression over `OMNI_LD_FC_BATON` exporting `OMNI_LD_PROJECT_TRYTE5`.         | || [C.2] DOC_HOW   || */
/* || | ---[ C.2.1: Quad-State Safe-Stop Switch & Tryte5 Projection ([MIN/REQ]) ]----------------------------------  | || [C.2.1] PROJ    || */
/* || | - - [ Group C.2.1.a: Safe-Stop T4 Switch & `OMNI_LD_PROJECT_TRYTE5` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   || */
/* || | - proceed_pos1  : +1:PROCEED   -> 246 (0xF6) all 10 ASSERTs pass; W^X PHDRS & 4 KiB landmarks verified.      | || [C.2] POS_1     || */
/* || | - await_0       : 0:AWAIT      -> 245 (0xF5) dry-run symbol check resting cleanly without emitting binary.   | || [C.2] POS_2     || */
/* || | - rollback_neg1 : -1:ROLLBACK  -> 244 (0xF4) syntax/ENTRY/SECTIONS fault (`E-LANG-1401`) halts build.        | || [C.2] POS_3     || */
/* || | - halt_null     : NULL:HALT    -> 243 (0xF3) RWE `FLAGS(7)` or section overlap (`E-LANG-1402`/`1404`).       | || [C.2] POS_4     || */
PROVIDE(OMNI_LD_PROJECT_TRYTE5 =                                                                                  /* | || [C.2] PT5_OPN   || */
    (OMNI_LD_FC_BATON == OMNI_LD_BATON_BIT) ? OMNI_LD_TRYTE5_PROCEED : OMNI_LD_TRYTE5_HALT);                    /* ==| || [C.2] PT5_VAL   || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [C.2] END       || */
/* || +---[ C.3: [RECORD] Immutable Linker Seal Constant (`OMNI_LD_SEALED = 1`) | Z=0 RECORD ]-----------------------+ || [C.3] RECORD    || */
/* || | DOC: WHAT - Publishes `OMNI_LD_SEALED = 1` proving Block 1..5 linker script topology converged cleanly.      | || [C.3] DOC_WHAT  || */
/* || | DOC: WHY  - Allows post-link ELF verification scripts (`nm`/`readelf`) to confirm OmniCode linker sealing.   | || [C.3] DOC_WHY   || */
/* || | DOC: HOW  - Unconditional top-level `OMNI_LD_SEALED = 1;` symbol verified by Block 5 `C.4` `ASSERT`.         | || [C.3] DOC_HOW   || */
/* || | ---[ C.3.1: Link-Time Seal Witness Constant ([MIN/REQ]) ]--------------------------------------------------  | || [C.3.1] REC_PIN || */
/* || | - - [ Group C.3.1.a: `OMNI_LD_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   || */
OMNI_LD_SEALED = 1;                                                                                             /* ==| || [C.3] SEALED=1  || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [C.3] END       || */
/* || +---[ C.4: [COMMIT] Link-Time Baton Commit Gate & Closing Contract | Z=0 COMMIT ]------------------------------+ || [C.4] COMMIT    || */
/* || | DOC: WHAT - Commits `OMNI_LD_COMMIT_BATON = 0x1000` iff sealed and `OMNI_LD_PROJECT_TRYTE5 == 246`.          | || [C.4] DOC_WHAT  || */
/* || | DOC: WHY  - Enforces Commit Law at link time so zero unverified ELF image can ever slip past the linker.     | || [C.4] DOC_WHY   || */
/* || | DOC: HOW  - Computes `OMNI_LD_COMMIT_BATON` and locks it with a final fail-closed `ASSERT(...)`.             | || [C.4] DOC_HOW   || */
/* || | ---[ C.4.1: Executable Link-Time Baton Commit Gate ([MIN/REQ]) ]-------------------------------------------  | || [C.4.1] CMT_GT  || */
/* || | - - [ Group C.4.1.a: `OMNI_LD_COMMIT_BATON` & Final Commit `ASSERT` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   || */
OMNI_LD_COMMIT_BATON =                                                                                            /* | || [C.4] CMT_OPN   || */
    ((OMNI_LD_SEALED == 1) && (OMNI_LD_PROJECT_TRYTE5 == OMNI_LD_TRYTE5_PROCEED))                                 /* | || [C.4] CMT_CND   || */
    ? OMNI_LD_BATON_BIT : 0;                                                                                    /* ==| || [C.4] CMT_VAL   || */
ASSERT(OMNI_LD_COMMIT_BATON == OMNI_LD_BATON_BIT, "E-LANG-1404: linker baton commit refused")                   /* ==| || [C.4] CMT_CHK   || */
/* || | Commit Law: Commits ELF output ONLY when all W^X PHDRS, 4 KiB alignments & 11 ASSERTs pass cleanly.          | || [C.4] CMT_LAW   || */
/* || | @closing_contract class=ld_closing.linker | archetype=ld_closing_port | role=linker_map | seal_const=true    | || [C.4] CONTRACT  || */
/* || | @closing_contract+ flight_card=true | t4_state=+1:PROCEED | t4_positions=4 | wx_phdrs=true | proof_bound=1   | || [C.4] CONTRACT+ || */
/* || | @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | no_leak=true | audience=tri          | || [C.4] CONTR_3   || */
/* || | @closing_contract+ schema_tier=template_schema | subsections=4 | groups=4                                    | || [C.4] CONTR_4   || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [C.4] END       || */
/* ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - + || [C.5] WITNESS   || */
/* ||   : For Everyday Builders: Signs off on the final memory map only after every boundary & safety check passes.  : || [C.5] HUMAN     || */
/* ||   : For Intermediate Developers: Exports `OMNI_LD_FC_*`, `OMNI_LD_PROJECT_TRYTE5`, `OMNI_LD_SEALED = 1`, and   : || [C.5] INTERMED  || */
/* ||   :   `OMNI_LD_COMMIT_BATON = 0x1000` locked by a final GNU `ld` / LLVM `lld` `ASSERT` with zero `//` clutter. : || [C.5] INTERMED+ || */
/* ||   : For Senior Engineers & CPI-SI Agents: Completes `ld_closing.linker` (`E-LANG-1401..1404`) with W^X PHDRS,  : || [C.5] ENGINE    || */
/* ||   :   11 link-time tripwires, zero RWE segments, and derived Block 5 ALGO-02 3rd-key witness slot.             : || [C.5] ENGINE+   || */
/* ||   : - witness_proceed  (+1:PROCEED)  : All 11 ASSERTs & W^X PHDRS clear; ELF commits at Tryte5 `246`.          : || [C.5] WIT_P1    || */
/* ||   : - witness_await    (0:AWAIT)     : Dry-run link verification rests calmly with zero unverified writes.     : || [C.5] WIT_0     || */
/* ||   : - witness_rollback (-1:ROLLBACK) : Missing ENTRY/SECTIONS or forbidden `//` halts cleanly (`E-LANG-1401`). : || [C.5] WIT_N1    || */
/* ||   : - witness_halt     (NULL:HALT)   : RWE `FLAGS(7)`, section overlap, or seal drift aborts link (`1402/04`). : || [C.5] WIT_NULL  || */
/* ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                           : || [C.5] 3RD_KEY   || */
/* ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                             : || [C.5] 3RD_TXT   || */
/* ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     || */
/* +===================================================================================================================+===================+ */
