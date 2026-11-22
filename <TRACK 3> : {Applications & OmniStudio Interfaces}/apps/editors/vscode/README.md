# OmniCode VS Code & IDE Extension

> **Official Language Support Package for Visual Studio Code, Cursor, and Google Antigravity IDE (`v0.4.0`, Rev 5).**

Provides 5-Block structural syntax highlighting, morphological boundary colorization, 3D coordinate operators, balanced ternary / T4 literals, and full IDE support for **100-column geometric `.tablet` vaults**, **80-column architectural `.frame` envelopes**, and **working `.slate` build/config rosters** backed live by Track 7 `omnicheck`.

---

## 1. Extension Topology & Installation

### File Topology

```text
apps/editors/vscode/
├── package.json                           # Manifest (v0.4.0; .omni/.scroll/.tape/.tablet/.frame/.slate)
├── extension.js                           # 5-Block host: hovers, outline trees & omnicheck bridge
├── language-configuration.json            # OmniCode bracket/aside pairs & line comment (#)
├── tablet-language-configuration.json     # Geometric .tablet safe pairs (preserves col-100 grid)
├── frame-language-configuration.json      # Architectural .frame safe pairs (preserves 80-col beams)
├── slate-language-configuration.json      # Working .slate bracket pairs & line comment (#)
├── snippets/
│   ├── omnicode.json                      # 4-Block & Rev 5 5-Block templates (.omni/.scroll)
│   ├── omnicode-tablet.json               # 100-col geometric vault, room & row templates
│   ├── omnicode-frame.json                # 80-col track.frame envelope & section beam templates
│   └── omnicode-slate.json                # 5-Block zero-dep cargo.slate & target row templates
└── syntaxes/
    ├── omnicode.tmLanguage.json           # Grammar scopes for .omni, .scroll, .tape
    ├── omnicode-tablet.tmLanguage.json    # Grammar scopes for 100-col vaults, pillar X=77 & gutters
    ├── omnicode-frame.tmLanguage.json     # Grammar scopes for 80-col +==+ beams, :=/=>, DAG rows
    └── omnicode-slate.tmLanguage.json     # Grammar scopes for [ [table] ], [ [[array]] ], . target =>
```

### Packaging & Sync

```bash
# Validate JS and all JSON manifests, grammars & snippets
node --check extension.js
for f in *.json syntaxes/*.json snippets/*.json; do node -e "JSON.parse(require('fs').readFileSync('$f','utf8'))"; done
```

---

## 2. Core Capabilities & Grammars

### Architectural `.frame` Envelopes (`omnicode-frame`)

* **80-Column Timber Beams & Section Headers:** Highlights outer `+===+` structural beams, interior `+==[ section ]===+` dividers, left `|` timber posts, `[rank] layer <-- [deps]` DAG rows, `:=` / `=>` config bindings, and `< INVARIANT: ... >` callouts.
* **2-Level Outline & Live `omnicheck frame`:** Groups `BLOCK 1..5` zones with `+==[ section ]==+` children and surfaces live Track 7 beam, W^X, and `track.toml` parity diagnostics on open/save.

### Working `.slate` Build & Config Rosters (`omnicode-slate`)

* **Double-Bracket Sections & Bulleted Targets:** Highlights `# ====` trim dividers (`<= 80` cols), `# BLOCK 1..5`, `[ [table] ]` / `[ [[array]] ]` double-bracket headers, `. target => "path"` roster bullets, and zero-dep metadata seals.
* **Live `omnicheck slate`:** Flags dependency firewall violations (`[ [dependencies] ]`, `[ [dev-dependencies] ]`), missing `:=`/`=>` bindings, and sibling `Cargo.toml` / `config.toml` mismatches.

### Geometric `.tablet` Passive Vault Support (`omnicode-tablet`)

* **100-Column Sovereign Vault Highlighting:** Distinguishes outer vault walls (`+===...===+`), solid central pillar at column `77`, Inner Court (`cols 2..76`), and Outer Court Gutter (`cols 78..99`).
* **Architectural & Control Tokens:** Highlights `BLOCK 1`..`BLOCK 5`, `ROOM X.Y`, `[STANDARD OS BEDROCK]`, `[OMNICODE ENHANCEMENT]`, T4 verdicts (`+1:PROCEED`, `0:AWAIT`, `-1:ROLLBACK`, `NULL:HALT`), signed tribble values, hex literals, `@[-8]` register addressing, `wx_safe`/`pure_data`, and `(asides)`.
* **Built-In Hover Cards & Live `omnicheck tablet` Diagnostics:** Auto-resolves workspace `omnicode/target/{release,debug}/omnicheck` (or `omnicode.omnicheckPath`) to surface line-accurate `[ERR ]` / `[WARN]` diagnostics on open and save.

### OmniCode Language Grammar (`omnicode`: `.omni`, `.scroll`, `.tape`)

* **Morphological Boundaries:** `[ ... ]` (Denotation), `< ... >` (Invariant), `{ ... }` (Connotation), `{ ... ]` (Top-Down), `[ ... }` (Bottom-Up), and `( ... )` (Aside).
* **3D Operators & T4 Literals:** `-->`, `<--`, `^--`, `v--`, `=`, `!=`, `~=`, `+1`/`PROCEED`, `0`/`AWAIT`, `-1`/`ROLLBACK`, `NULL`/`HALT`.
* **Rev 5 Snippets:** `omni-5block`, `block-4-audit`, `block-5`, `tablet-vault`, `tablet-room`, `tablet-row`, `frame-track`, `frame-section`, `slate-cargo`, and `slate-target`.

---

## 3. Verified Extension State & Invariants

* **Version:** `0.4.0` (Rev 5)
* **Language IDs & Associations:**
  * `omnicode`: `*.omni`, `*.scroll`, `*.tape`
  * `omnicode-tablet`: `*.tablet`
  * `omnicode-frame`: `*.frame`
  * `omnicode-slate`: `*.slate`
* **Editor Integration:** Targets Antigravity IDE / VS Code `^1.75.0`.
