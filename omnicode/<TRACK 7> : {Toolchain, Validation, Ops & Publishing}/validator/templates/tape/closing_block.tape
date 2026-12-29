# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE    || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | [C.1] PLAY (REEL) | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS         || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=tape_closing.ribbon | AUDIT --> CLOSING) | Z=0 T4 OUTPUT PORT ]--------------------+ || [MIN/REQ] C.0   ||
# || | - [class]   tape_closing.<ribbon|scene_reel|manifest> : Stage-5 `REEL` closing port (`PLAY..WITNESS`).           | || [C.0] CLASS     ||
# || | - [C.1]     [MIN/REQ] [PLAY]    : Active `REEL [ <CLOSING_RIBBON> ] { ... }` chaining `PLAY -> ... -> WITNESS`.  | || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT] : Safe-stop 4 exit positions & Double-Rail (`Audit --> Closing` / reverse walk). | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]  : Proof Card binding Block 4 A.5, `coordinate`, `t4_state` & `baton_consumers`.  | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]  : Commit Law gate (`pass_on` | `rest` only) & verified `@closing_contract`.      | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS] : Tri-Audience `WHY`, 4 witness statements & `@scripture_third_key`.             | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] Stage-5 Active REEL Spine & Execution Handoff | Z=0 PLAY ]-----------------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Opens the mandatory Stage-5 `REEL [ <CLOSING_RIBBON> ]` completing the 5-stage `.tape` ribbon spine. | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Guarantees `omni_tape` spine verification (`METADATA..REEL`) closes cleanly on verified output.      | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Active `REEL` section framed inside `# | ||` right walls (`<= 100` active cols, 7-bit ASCII).        | || [C.1] DOC_HOW   ||
# || | ---[ C.1.1: Stage-5 REEL Envelope & Ordered Relay ]------------------------------------------------------------- | || [C.1.1] REEL_SP ||
# || | - - [ Group C.1.1.a: Active REEL Spine & PLAY..WITNESS Sequence ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
REEL [ <CLOSING_RIBBON> ] {                                                                                           # | || [C.1.1] SP_REEL ||
  [ PLAY ] --> [ PROJECT ] --> [ RECORD ] --> [ COMMIT ] --> [ WITNESS ]                                              # | || [C.1.1] RELAY   ||
  [ HANDOFF ] := { [ mode : pass_on ] & [ wx_safe : true ] & [ status : READY ] }                                     # | || [C.1.1] PORT    ||
}                                                                                                                     # | || [C.1.1] SP_END  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# || +---[ C.2: [STD] [PROJECT] Safe-Stop 4 Exits & Double-Rail Recovery Walk | Z=0 PROJECT ]---------------------------+ || [STD] C.2 PROJ  ||
# || | DOC: WHAT - Projects Stage-4 `AUDIT` proof onto 4 safe-stop exit states and Double-Rail top-down/bottom-up walks.| || [C.2] DOC_WHAT  ||
# || | DOC: WHY  - Safe stopping prevents cascading errors; Single HALT yields `0:AWAIT`, Double HALT locks cleanly.    | || [C.2] DOC_WHY   ||
# || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit` up to Block 2/1 ruler before locking.        | || [C.2] DOC_HOW   ||
# || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions ]------------------------------------------------------------------ | || [C.2.1] POS_HDR ||
# || | - - [ Group C.2.1.a: Quad-State Safe-Stop Exit Ribbons ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
# DOC: Safe-stop T4 ribbon exit cells bound to Block 4 DAR codes ([E-OMNI-0201..0204] / [0301]).                      # | || [C.2.1] DOC_EX1 ||
[ EXIT : +1:PROCEED ]   := { [ spine_5_verified ] & [ proof_sound ] --> [ release_baton ] }                           # | || [C.2.1] POS_1   ||
[ EXIT : 0:AWAIT ]      := { [ healthy_standby ] --> [ hold_calm_for_next_wave ] }                                    # | || [C.2.1] POS_2   ||
[ EXIT : -1:ROLLBACK ]  := { [ Closing <-- Audit ] --> [ localize_via_dar_target ] }                                  # | || [C.2.1] POS_3   ||
[ EXIT : NULL:HALT ]    := { [ single_halt -> 0:AWAIT ] | [ double_halt -> operator_lock ] }                          # | || [C.2.1] POS_4   ||
# || | ---[ C.2.2: Top-Down / Bottom-Up Double-Rail Diagnostics ]------------------------------------------------------ | || [C.2.2] RAIL_HD ||
# || | - - [ Group C.2.2.a: Double-Rail Intent & Reverse-Walk Bounds ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.2.a   ||
[ RAIL : double_rail ]  := { [ forward : Audit --> Closing ] <=> [ reverse : Closing <-- Audit ] }                    # | || [C.2.2] R_PAIR  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
# || +---[ C.3: [MIN/REQ] [RECORD] Proof Card & Authoritative Ribbon Seal | Z=0 RECORD ]--------------------------------+ || [MIN/REQ] C.3   ||
# || | DOC: WHAT - Binds Stage-3 `BODY` + Stage-4 `AUDIT` A.5 Proof Sheet into one Closing Proof Card with consumers.   | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Single `t4_state` refuses split status and blocks promotion over any non-`+1:PROCEED` Proof Sheet.   | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Anchors `proof_sheet_ref`, `coordinate`, `t4_state`, `baton_consumers` & 5-Stage reconciliation.     | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Closing Proof Card & Downstream Batons ]------------------------------------------------------------ | || [C.3.1] CARD_HD ||
# || | - - [ Group C.3.1.a: Proof Binding, Coordinate & Consumer Relay ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
[ RECORD : proof_card ] := { [ proof_sheet_ref := "Block 4 A.5" ] & [ coordinate := "v0.2.0-dev" ] }                  # | || [C.3.1] PROOF   ||
[ RECORD : t4_seal ]    := { [ t4_state := "+1:PROCEED" ] & [ status := "TEMPLATE_TAPE_SEALED" ] }                    # | || [C.3.1] SEAL_RW ||
[ RECORD : consumers ]  := { [ baton_consumers => [ "track_1", "track_2", "track_7" ] ] }                             # | || [C.3.1] BATONS  ||
[ RECORD : reconcile ]  := { METADATA <-> HEAD <-> BODY <-> AUDIT <-> REEL }                                          # | || [C.3.1] RECON   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# ||   + - [ C.4: [MIN/REQ] [COMMIT] Final Commit Check & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [MIN/REQ] C.4   ||
# ||   : Commit Law: Commits ONLY when pass_on (+1:PROCEED) or settled at rest (0:AWAIT); refuses -1/NULL back to B1.   : || [C.4] CMT_LAW   ||
# ||   : @closing_contract class=tape_closing.ribbon | archetype=tape_ribbon_closing | baton_consumers=3                : || [C.4] CONTRACT  ||
# ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | proof_bound=true                  : || [C.4] CONTRACT+ ||
# ||   : @closing_contract+ commit_mode=pass_on | witness_states=4 | third_key=true | no_leak=true                      : || [C.4] CONTRACT++||
# ||   : @closing_contract+ audience=tri | schema_tier=template_schema | subsections=4 | groups=4                       : || [C.4] CONTR_3   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.4] FLOOR     ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Closes the `.tape` cartridge with its final `REEL` stage, four clear safety stops,      : || [C.5] HUMAN     ||
# ||   :   who receives the ribbon next, and a Scripture witness sealing the reel shut cleanly.                         : || [C.5] HUMAN+    ||
# ||   : For Intermediate Developers: Completes `METADATA -> HEAD -> BODY -> AUDIT -> REEL` monotonicity, binds Block 4 : || [C.5] INTERMED  ||
# ||   :   A.5 (`proof_bound=true`), and enforces bounded Double-Rail `Closing <-- Audit` recovery walks.               : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Exports 3 downstream batons (`track_1`, `track_2`, `track_7`) under      : || [C.5] ENGINE    ||
# ||   :   `tape_closing.ribbon`, `t4_state=+1:PROCEED`, and ALGO-02 V2 triadic witness sealing.                        : || [C.5] ENGINE+   ||
# ||   : - witness_proceed  (+1:PROCEED)  : Proof Card verified Sound; committing `.tape` reel forward cleanly.         : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Ribbon rests calmly at equilibrium until next compiler/scene wave opens.    : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes spine order or pairing drift.    : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Broken ALGO-02 seal, `#!` injection, or Double HALT locks promotion closed. : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                               : || [C.5] 3RD_KEY   ||
# ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                 : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
