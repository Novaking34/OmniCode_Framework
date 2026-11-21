# OmniCode VS Code & IDE Extension

> **Official Language Support Package for Visual Studio Code, Cursor, and Google Antigravity IDE (`v0.3.0`, Rev 5).**

Provides 5-Block structural syntax highlighting, morphological boundary colorization, 3D coordinate operators, balanced ternary / T4 literals, and full support for **100-column geometric `.tablet` passive data vaults** backed live by Track 7 `omnicheck`.

---

## 1. Extension Topology & Installation

### File Topology

```text
apps/editors/vscode/
├── package.json                          # Manifest (v0.3.0; .omni, .scroll, .tape, .tablet)
├── extension.js                          # 5-Block extension host, hovers, outline, omnicheck bridge
├── language-configuration.json           # OmniCode bracket/aside pairs & line comment (#)
├── tablet-language-configuration.json    # Geometric .tablet safe pairs (preserves col-100 grid)
├── snippets/
│   ├── omnicode.json                     # 4-Block & Rev 5 5-Block templates (.omni/.scroll)
│   └── omnicode-tablet.json              # 100-col geometric vault, room & row templates
└── syntaxes/
    ├── omnicode.tmLanguage.json          # Grammar scopes for .omni, .scroll, .tape
    └── omnicode-tablet.tmLanguage.json   # Grammar scopes for 100-col vaults, pillar X=77 & gutters
```

### Packaging & Sync

```bash
# Validate JSON and JS syntax cleanly
jq empty package.json tablet-language-configuration.json syntaxes/*.json snippets/*.json
node --check extension.js

# Optional VSIX package build
npx -y @vscode/vsce package --allow-missing-repository
```

---

## 2. Core Capabilities & Grammar

### Geometric `.tablet` Passive Vault Support (`omnicode-tablet`)

* **100-Column Sovereign Vault Highlighting:** Distinguishes outer vault walls (`+===...===+`), solid central pillar at column `77`, Inner Court (`cols 2..76`), and Outer Court Gutter (`cols 78..99`).
* **Architectural & Control Tokens:** Highlights `BLOCK 1`..`BLOCK 5`, `ROOM X.Y`, `[STANDARD OS BEDROCK]`, `[OMNICODE ENHANCEMENT]`, T4 verdicts (`+1:PROCEED`, `0:AWAIT`, `-1:ROLLBACK`, `NULL:HALT`), signed tribble values, hex literals, `@[-8]` register addressing, `wx_safe`/`pure_data`, and `(asides)`.
* **2-Level Outline Tree:** Groups `BLOCK 1..5` headers with nested `ROOM X.Y` chambers in the IDE Outline view.
* **Built-In Hover Cards & Live `omnicheck tablet` Diagnostics:** Auto-resolves workspace `omnicode/target/{release,debug}/omnicheck` (or `omnicode.omnicheckPath`) to surface line-accurate `[ERR ]` / `[WARN]` diagnostics on open and save.

### OmniCode Language Grammar (`omnicode`: `.omni`, `.scroll`, `.tape`)

* **Morphological Boundaries:** `[ ... ]` (Denotation), `< ... >` (Invariant), `{ ... }` (Connotation), `{ ... ]` (Top-Down), `[ ... }` (Bottom-Up), and `( ... )` (Aside).
* **3D Operators & T4 Literals:** `-->`, `<--`, `^--`, `v--`, `=`, `!=`, `~=`, `+1`/`PROCEED`, `0`/`AWAIT`, `-1`/`ROLLBACK`, `NULL`/`HALT`.
* **Rev 5 5-Block Snippets:** `omni-5block`, `block-4-audit`, `block-5` alongside legacy `omni-file`, `omni-scroll`, `block-1..4`, plus `tablet-vault`, `tablet-room`, `tablet-row`.

---

## 3. Verified Extension State & Invariants

* **Version:** `0.3.0` (Rev 5)
* **Language IDs & Associations:**
  * `omnicode`: `*.omni`, `*.scroll`, `*.tape`
  * `omnicode-tablet`: `*.tablet`
* **Editor Integration:** Tested on Antigravity IDE / VS Code `^1.75.0`.
