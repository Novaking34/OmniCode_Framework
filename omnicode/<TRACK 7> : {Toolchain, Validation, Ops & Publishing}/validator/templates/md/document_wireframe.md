<!-- ===[ BLOCK 1: METADATA ]=========================================== tag::block-1-metadata[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 1 - METADATA):
  WHAT : Invisible 5-Block header ledger (@doc-* metadata keys, M.0..M.9, optional YAML note).
  HOW  : Wrap lines <= 100 ASCII cols; zero side walls; pair 100-col tag::[] / end::[] seams.
  WHEN : Required at top of every canonical .md document (right below YAML frontmatter if
         runtime discovery like SKILL.md requires line-1 YAML).
  WHERE: Above `# Title` and Block 2 (Axioms); renders invisibly on GitHub, IDE & Pandoc HTML.
  WHY  : Preserves exact 1:1 Block 1 accountability in Markdown without leaking header clutter
         into the human storefront (unlike raw Markdown files with drifting prose dates).
-->
<!-- ---[ M.0: METADATA INDEX ]----------------------------------------------- tag::meta-index[] -->
<!--
Maps M.1..M.9 header keys inside Block 1 HTML comments:
  M.1..M.3 Identity, Who & Lifecycle | M.4..M.6 Placement, Audience, Seams & Invariants
  M.7 Scripture Grounding & Seal | M.8 Dual-Audience Purpose | M.9 Markdown Contract & Bridge
-->
<!-- ------------------------------------------------------------------------- end::meta-index[] -->
<!-- ---[ M.1..M.3: IDENTITY, WHO & LIFECYCLE ]---------------------------- tag::meta-identity[] -->
<!--
@doc-project:       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@doc-track:         <TRACK 7> : {Toolchain, Validation, Ops & Publishing}
@doc-file:          validator/templates/md/document_wireframe.md
@doc-id:            omnicode.track7.validator.templates.md.wireframe
@doc-group:         track7.validator.templates
@doc-layer:         Track 7 Documentation Governance - Markdown Wireframe
@doc-archetype:     wireframe | documentation-template | markdown-sibling
@doc-version:       0.1.3-dev
@doc-coordinate:    16% of Cycle 0 toward 1.0.0
@doc-interface-rev: Rev 5
@doc-status:        active-framing
@doc-created:       2026-11-29
@doc-updated:       2026-11-30
@doc-repository:    https://github.com/Novaking34/OmniCode_Framework
-->
<!-- ---------------------------------------------------------------------- end::meta-identity[] -->
<!-- ---[ M.4..M.6: PLACEMENT, AUDIENCE & INVARIANTS ]-------------------- tag::meta-placement[] -->
<!--
@doc-book:       track-7-publishing-and-validation
@doc-chapter:    validator/templates/md
@doc-role:       Full-Markdown 5-Block Wireframe + Live .adoc -> .md Bridge Reference
@doc-audience:   Everyday Builders (clear web/IDE view) + Systems Engineers & CPI-SI (rigor)
@doc-maturity:   Framing Active (100-Col Tagged Open HTML Borders; Full-Document Wireframe)
@doc-seams:      in: validator/templates/adoc/document_wireframe.adoc | out: README.md + .agents/
@doc-invariants: <=100 cols (<=80 BIOS compat); zero side walls; 1:1 5-Block; 7-bit ASCII; LF
-->
<!-- --------------------------------------------------------------------- end::meta-placement[] -->
<!-- ---[ M.7: SCRIPTURE GROUNDING & SEAL ]------------------------------- tag::meta-grounding[] -->
<!--
@scripture-kjv:       Proverbs 25:11
@scripture-kjv-text:  "A word fitly spoken is like apples of gold in pictures of silver."
@scripture-web:       Habakkuk 2:2
@scripture-web-text:  "Write the vision, and make it plain on tablets,
                       that he may run who reads it."
@scripture-principle: Open-sided tagged framing keeps .md clean on web, IDE & BIOS substrates.
@scripture-seal:      PENDING_OMNICHECK_SEAL_MINT (Track 7 md_policy ledger row staged at 0:AWAIT)
-->
<!-- --------------------------------------------------------------------- end::meta-grounding[] -->
<!-- ---[ M.8: DUAL-AUDIENCE PURPOSE ]-------------------------------------- tag::meta-purpose[] -->
<!--
@purpose-layman: Shows every native Markdown tool cleanly and when to promote work into AsciiDoc.
@purpose-expert: Pins 100-col tagged HTML borders, Pandoc GFM parity, and .adoc conversion seams.
-->
<!-- ----------------------------------------------------------------------- end::meta-purpose[] -->
<!-- ---[ M.9: MARKDOWN DIALECT, BRIDGE & CONTRACT ]----------------------- tag::meta-markdown[] -->
<!--
@md-dialect:     CommonMark 0.31 + GFM (alerts, tables, tasks) + Mermaid + KaTeX + Safe HTML5
@md-bridge:      asciidoctor -b docbook5 -> pandoc -f docbook -t gfm --wrap=none
@adoc-source:    validator/templates/adoc/document_wireframe.adoc
@meta-contract:  archetype=md_metadata|ceiling_cols=100|open_sides=true|tagged=true|no_leak=true
-->
<!-- ---------------------------------------------------------------------- end::meta-markdown[] -->
<!-- =================================================================== end::block-1-metadata[] -->

<!-- ===[ BLOCK 2: OPENING - PREAMBLE & AXIOMS ]========================== tag::block-2-axioms[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 2 - PREAMBLE + AXIOMS):
  WHAT : Opens the rendered page with H1 title, epigraph (O.1), executive lead + reading
         palette + compact anchor TOC (O.2), format scope boundary (O.3), GFM alert ladder
         (O.4), shared terms (O.5), bounds checklist (O.6), and dual-reader sidebar (O.7).
  HOW  : Place O.1..O.3 before the first `##` section heading; wrap <= 100 cols; 7-bit ASCII.
  WHEN : Required in every formal Markdown guide, repo README storefront, and .agents/ doc.
  WHERE: Directly below Block 1 Metadata; above Block 3 Theorem.
  WHY  : Welcomes web and IDE readers in 5 seconds while setting exact bounds before claims.
-->
<!-- ---[ O.0: AXIOMS INDEX ]----------------------------------------------- tag::axioms-index[] -->
<!--
O.1 Title & Epigraph | O.2 Lead, Scan Card, Reading Palette, Footnote & Manual Anchor TOC
O.3 Format Role Boundary (.md vs. .adoc) | O.4 Scope & 5 GFM Alerts | O.5 Vocabulary
O.6 Bounds Checklists | O.7 Teacher/Architect Callout & :intake-posture:
-->
<!-- ----------------------------------------------------------------------- end::axioms-index[] -->
<!-- ---[ O.1: TITLE & EPIGRAPH ]-------------------------------------- tag::preamble-epigraph[] -->

# OmniCode Markdown Documentation Wireframe: Living 5-Block Reference

> "A word fitly spoken is like apples of gold in pictures of silver." -- Proverbs 25:11 (KJV)
> "Write the vision, and make it plain on tablets, that he may run who reads it." -- Habakkuk 2:2
> (WEB)

<!-- ------------------------------------------------------------------ end::preamble-epigraph[] -->
<!-- ---[ O.2: LEAD, SCAN CARD, PALETTE & TOC ]------------------- tag::preamble-lead-abstract[] -->

Every document in this library has to compile in a human mind before anything else. Even compact
web pages and `.agents/` files put plain English first while keeping exact 5-Block bounds intact.

* **Purpose (`0.1.3-dev`, `active-framing`):** Shows every native Markdown construct, where it
  belongs, and where Markdown hands off to `.adoc`.
* **Systems Contract:** Pins `100`-col tagged HTML comment Ceilings/Floors, `80`-col BIOS
  compatibility, and the live `docbook5 -> gfm` bridge[^1].
* **Reading Palette:** **bold** carries anchor terms, *emphasis* marks spoken cadence,
  `` `monospace` `` pins syntax, ~~strikethrough~~ marks retired paths, and states scale as
  2<sup>4</sup> * 3<sup>2</sup> (`T<sub>4</sub>` grounds every gate).

<details>
<summary>Document Map (Manual Anchor TOC -- Markdown Has No Native toc::[] Macro)</summary>

1. [1. Ground Rules, Scope, and GFM Alert Signals][s1]
   * [1.1 Shared Vocabulary for Layman and Expert][s11]
   * [1.2 Fixed Format Bounds and Native Markdown Toolchain][s12]
2. [2. Building the Theorem: Full Native Markdown Craft][s2]
   * [2.1 Heading Hierarchy, Auto-Anchors, Reference Links, and YAML Frontmatter][s21]
   * [2.2 Structured Lists, Indented Continuations, and Collapsible Q&A][s22]
   * [2.3 Aligned GFM Tables and the Dual-Format Rosetta Matrix][s23]
   * [2.4 Fenced Code Blocks, Nested Fences, Schematics, and Safe HTML5][s24]
   * [2.5 Formal Mathematics and Operator Keyboard Controls][s25]
   * [2.6 Native Mermaid Diagrams][s26]
   * [2.7 The Live AsciiDoc-to-Markdown Conversion Bridge][s27]
3. [3. Proving the Bridge: From Ideas to Reality][s3]
   * [3.1 Structural Validity, Semantic Soundness, and Worked Counterexample][s31]
   * [3.2 Failure Traps and Source-of-Truth Safety: WARNING and CAUTION][s32]
   * [3.3 Reproducible Three-Lens Markdown Verification Bench][s33]
   * [3.4 Falsification Criteria and Dual-Audience Accessibility][s34]
   * [3.5 Quad-State T4 Proof Signals (CLEAR vs. PROCEED)][s35]
4. [4. Closing Statement: What Stands on the Premise][s4]
   * [4.1 Downstream Consumers and Active T4 Closing Switch][s41]
5. [References and Footnotes][s5]

</details>
<!-- ------------------------------------------------------------- end::preamble-lead-abstract[] -->
<!-- ---[ O.3: FORMAT ROLE BOUNDARY (.MD VS. .ADOC) ]----------- tag::preamble-format-boundary[] -->

---

*Format Role Note:* Markdown (`.md`) owns public web storefronts (`omnicode/README.md`), zero-plugin
IDE/agent Cognitive BIOS sheets (`.agents/`), and quick repository notes. Canonical Manuals, Guides,
Books, Unix `man` pages, and Chapter 0 textbook PDFs belong strictly to AsciiDoc
(`validator/templates/adoc/document_wireframe.adoc`).
<!-- ----------------------------------------------------------- end::preamble-format-boundary[] -->
<!-- ---[ O.4: SCOPE & ALL FIVE GFM ALERTS ]-------------------- tag::axioms-scope-admonitions[] -->

## 1. Ground Rules, Scope, and GFM Alert Signals

Before making any claims about tooling or syntax, every clean document lays down its rules in plain
sight. Just like its AsciiDoc twin, this Markdown page hides mechanical block tags inside HTML
comments so readers walk straight into natural prose headings.

> [!NOTE]
> **Scope Boundary:** This wireframe showcases all native CommonMark/GFM capabilities (what, how,
> when, where, and why) inside one complete reference. Smaller operational `.md` notes activate
> only the subset matched to *who* that document is.

> [!IMPORTANT]
> **1:1 Five-Block Discipline Without Visual Noise:** Both `.adoc` and `.md` manuals share the exact
> same five deductive stages (**Metadata -> Axioms -> Theorem -> Proofs -> Statement**) inside
> invisible tagged boundaries so human prose stays open and readable.

| Alert | What It Signals | Placement | Alignment & Weight |
| :--- | :--- | :---: | :--- |
| `[!NOTE]` | Background or scope line | Axioms & Body | Context without breaking flow |
| `[!TIP]` | Shortcut or craft habit | Body & Close | Earned ergonomics (`+1`) |
| `[!IMPORTANT]` | Core invariant or rule | Axioms & Body | Load-bearing structure |
| `[!WARNING]` | Silent parser/link trap | Audit & Close | Stops subtle drift early |
| `[!CAUTION]` | Source-of-truth risk | Audit Safety | Strict boundary guard |
<!-- ----------------------------------------------------------- end::axioms-scope-admonitions[] -->
<!-- ---[ O.5: SHARED VOCABULARY ]------------------------------------- tag::axioms-vocabulary[] -->

### 1.1 Shared Vocabulary for Layman and Expert

Because CommonMark has no native `[horizontal]` description list or built-in `[index]` generator,
shared definitions use crisp bold-term bullets directly inside Axioms:

* **Markdown Wireframe:** A living 5-Block `.md` reference that obeys every width/comment rule
  while demonstrating every supported Markdown construct.
* **Rosetta Sibling Pair:** Keeping `document_wireframe.adoc` (book/PDF/man backend) and
  `document_wireframe.md` (web/IDE/BIOS native twin) on the exact same 5-Block spine.
* **Floor and Ceiling (HTML):** Framing blocks and sub-rooms with exact `100`-col `tag::[]` and
  `end::[]` HTML comments while keeping side margins completely open.
* **One-Way Projection Rule:** When a `.md` digest mirrors a canonical `.adoc` manual, `.adoc`
  stays the single source of truth; derived `.md` pages never fork independently.
* **BIOS Legacy Compatibility:** Retaining support for existing `.agents/` `<= 80`-col HTML
  comment banners alongside `100`-col tagged manuals under Track 7 `[md_policy]`.
<!-- ------------------------------------------------------------------ end::axioms-vocabulary[] -->
<!-- ---[ O.6: FIXED BOUNDS & CHECKLISTS ]----------------------- tag::axioms-bounds-checklist[] -->

### 1.2 Fixed Format Bounds and Native Markdown Toolchain

- [x] Hard line ceiling locked at `100` ASCII columns (`80`-col BIOS comment headers compatible).
- [x] Zero `||` side walls; pure 7-bit printable ASCII and Unix LF (`0x0A`) everywhere.
- [x] Every `tag::[]` Ceiling and `end::[]` Floor sits at exact column `100` in `1:1` pairs.
- [x] Offline `.adoc -> .md` bridge tested via `asciidoctor 2.0.26 -b docbook5` + `pandoc 3.7.0.2`.
- [x] Track 7 `[md_policy]` rule twins and `auditors/md.rs` (`omnicheck md -v`) enforce this spec.
- [ ] `OMNI-SEAL-V2` cipher minting for `.md` files remains at `0:AWAIT` until its dedicated pass.
<!-- ------------------------------------------------------------ end::axioms-bounds-checklist[] -->
<!-- ---[ O.7: TEACHER/ARCHITECT & POSTURE ]------------------------- tag::axioms-mental-model[] -->

> **Two Readers on One Page:** If you are reading on GitHub or an IDE preview pane, follow the main
> trail down -- quote, summary bullets, alert table, diagram, and closing switch. If you are wiring
> Track 7 or parsing `.agents/` memory files, look behind the canvas: each `100`-col HTML comment
> seam indexes `block-1-metadata` through `block-5-statement` without touching rendered text.

<!-- :intake-posture: archetype=md_axioms|ceiling_cols=100|open_sides=true|no_leak=true -->
<!-- ---------------------------------------------------------------- end::axioms-mental-model[] -->
<!-- ===================================================================== end::block-2-axioms[] -->

<!-- ===[ BLOCK 3: BODY - THEOREM ]====================================== tag::block-3-theorem[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 3 - BODY: THEOREM):
  WHAT : Native Markdown craft -- headings & YAML frontmatter (T.1), lists & <details> Q&A
         (T.2), aligned tables & .adoc-vs-.md role matrix (T.3), code fences & safe HTML5
         (T.4), KaTeX math & <kbd> controls (T.5), native Mermaid diagram (T.6), and the live
         offline AsciiDoc -> DocBook5 -> Pandoc GFM conversion bridge (T.7).
  HOW  : Keep headings natural (`##`, `###`). Wrap <= 100 ASCII cols; zero `||` walls; pair
         outer and inner backtick fences in matching counts.
  WHEN : Use full feature spread on core guides/templates; trim optional parts on brief notes.
  WHERE: Immediately below Block 2 (Axioms); directly above Block 4 (Audit: Proofs).
  WHY  : Teaches both maximum native Markdown fidelity and exact handoff lines into AsciiDoc.
-->
<!-- ---[ T.0: THEOREM INDEX ]--------------------------------------------- tag::theorem-index[] -->
<!--
Maps T.1..T.8 inside Block 3 (Body - Theorem):
  T.1 Headings, Reference Links & YAML | T.2 Ordered Continuations & <details> Q&A
  T.3 Aligned Tables & Rosetta Selector | T.4 Fences, Nested Code & Safe HTML5
  T.5 KaTeX Math & <kbd> UI | T.6 Mermaid Diagram | T.7 Live DocBook5->GFM Bridge | T.8 Seal
-->
<!-- ---------------------------------------------------------------------- end::theorem-index[] -->
<!-- ---[ T.1: HEADINGS, LINKS & YAML ]----------------------- tag::theorem-hierarchy-and-refs[] -->

## 2. Building the Theorem: Full Native Markdown Craft

In Markdown, simplicity is both your speed advantage and your discipline test: because the syntax
stays minimal, clear document hierarchy (`##` -> `###` -> `####` without skipping levels) and
explicit section links do the structural heavy lifting.

### 2.1 Heading Hierarchy, Auto-Anchors, Reference Links, and YAML Frontmatter

Notice two native Markdown link patterns across [1.2 Fixed Format Bounds][s12] and external spec
citations: **reference-style links** (`[label][id]`) keep prose lines under `100` columns without
long inline URLs, while **line-1 YAML frontmatter** stays reserved strictly for runtime systems
(like `.agents/skills/*/SKILL.md` or static-site engines) that parse YAML ahead of Block 1:

```yaml
---
name: example-runtime-skill
description: "YAML sits at line 1 ONLY for tool discovery; Block 1 HTML ledger follows below."
---
```
<!-- --------------------------------------------------------- end::theorem-hierarchy-and-refs[] -->
<!-- ---[ T.2: LISTS, CONTINUATIONS & Q&A ]---------------------- tag::theorem-lists-and-qanda[] -->

### 2.2 Structured Lists, Indented Continuations, and Collapsible Q&A

Numbered steps stay cohesive in Markdown when you indent continuations by `3` spaces under
single-digit items -- keeping notes glued to the exact step they explain:

1. Check Block 1 HTML metadata comments to verify *who* the Markdown file is (`storefront`,
   `bios_report`, or `wireframe`).
2. Confirm Block 2 bounds and `100`-col (or `80`-col BIOS) line limits before adding code or tables.
   > [!TIP]
   > Indent blockquotes or alerts by `3` spaces under an ordered list item so CommonMark attaches
   > the tip directly inside item `2` instead of breaking numbering!
3. Review Block 3 (`T.1..T.7`) to pick native Markdown constructs rather than embedding noisy raw
   HTML layout hacks.

<details>
<summary>Q&amp;A: Why write a dedicated .md wireframe if Pandoc can convert .adoc to GFM?</summary>

Machine conversion flattens `:attr:` variables, strips `tag::[]`/`end::[]` framing seams, and leaks
raw HTML tags (`&lt;span class="indexterm"&gt;`, `&lt;div class="sidebar"&gt;`). A dedicated native
`.md` wireframe teaches authors and agents how to write idiomatic Markdown natively -- and pairs
with `.adoc` reliably whenever running automated DocBook5-to-GFM conversions.

</details>
<!-- ------------------------------------------------------------ end::theorem-lists-and-qanda[] -->
<!-- ---[ T.3: ALIGNED TABLES & ROSETTA MATRIX ]------------- tag::theorem-tables-and-matrices[] -->

### 2.3 Aligned GFM Tables and the Dual-Format Rosetta Matrix

GFM pipe tables support explicit left (`:---`), center (`:---:`), and right (`---:`) alignment,
while deliberately avoiding multi-line rich cells or column spans:

*Table 1. Framing Geometry Matrix Across Code, AsciiDoc, and Markdown*

| Surface Category | Border Geometry | Envelope | Primary Validator & Role |
| :--- | :--- | :---: | :--- |
| Code (`C` / `Rust`) | Closed Option A walls | `143` cols | `omnicheck` (`c_src` / `rust_src`) |
| Canonical `.adoc` | Open `// ===` tagged beams | `100` cols | `adocweave` + `omnicheck doc` |
| Track 7 `.md` | Open HTML tagged beams | `100` cols | `omnicheck md` (Wireframes/Web) |
| `.agents/` `.md` | `80`-col HTML Block banners | `80` cols | `cpi-si audit` + `omnicheck md` |

Choosing between `.md` and `.adoc` stays simple when grounded in *Who* the document is:

*Table 2. Format Selection Rules by Document Identity (`Who`)*

| Document Identity (`Who`) | Canonical | Why That Format Wins |
| :--- | :---: | :--- |
| GitHub Repo Lobby (`README.md`) | `.md` | Auto-rendered on GitHub with zero plugins |
| Portable Agent BIOS (`.agents/`) | `.md` | Zero-dep readability across LLM substrates |
| Technical Guide / Track Spec | `.adoc` | Cross-file `xref:`, callouts, CSV, SVG, PDF |
| CLI `man` Page / Book Volume | `.adoc` | Native `-b manpage`, `book`, `include`, BibTeX |
<!-- -------------------------------------------------------- end::theorem-tables-and-matrices[] -->
<!-- ---[ T.4: CODE FENCES, NESTING & HTML5 ]---------------- tag::theorem-source-and-verbatim[] -->

### 2.4 Fenced Code Blocks, Nested Fences, Schematics, and Safe HTML5

Standard ` ```lang ` fences highlight code across terminals, GitHub, and VS Code without extra
plugins (unlike `.adoc`, Markdown lacks inline `<1>` callouts and line highlighting):

```rust
pub fn within_md_ceiling(line: &str, max_cols: usize) -> bool {
    let cols = line.chars().count(); // Measure scalar columns against 100-col cap
    cols <= max_cols && !line.contains('\r') // Enforce strict Unix LF line endings
}
```

When showing Markdown fences *inside* a Markdown snippet, wrap the outer fence in **four** backticks
so inner triple-backtick fences never close early:

````markdown
```bash
pandoc -f gfm -t html5 --standalone -o /tmp/out.html doc.md
```
````

Plain ASCII schematics keep zero-dependency clarity on every terminal and reader:

```text
  <!-- ===[ BLOCK N: HEADER ]========================== tag::block-n[] -->
  <!--   @key: value metadata or WHAT/HOW/WHEN/WHERE/WHY guidance.      -->

  Prose flows between Ceiling and Floor with zero '||' side walls,
  staying <= 100 cols across GitHub, editors, terminals, and Pandoc.

  <!-- ================================================== end::block-n[] -->
```

*Safe HTML5 Boundary:* Restrict raw HTML inside `.md` strictly to portable structural tags
(`<details>`, `<summary>`, `<kbd>`, `<sup>`, `<sub>`). Never drop custom `<div>` wrappers or
inline CSS stylesheets inside portable OmniCode Markdown.
<!-- -------------------------------------------------------- end::theorem-source-and-verbatim[] -->
<!-- ---[ T.5: KATEX MATH & KBD UI ]--------------------------------- tag::theorem-math-and-ui[] -->

### 2.5 Formal Mathematics and Operator Keyboard Controls

GitHub Flavored Markdown and modern previewers support inline `$...$` and display `$$...$$`
LaTeX expressions natively -- our Option A byte rhythm `$2^4 \times 3^2 = 144$` inline or in block
deductive form:

$$
B_1\;(\text{Metadata}) \rightarrow B_2\;(\text{Axioms}) \rightarrow
B_3\;(\text{Theorem}) \rightarrow B_4\;(\text{Proofs}) \rightarrow B_5\;(\text{Statement})
$$

For operator manuals and IDE documentation, inline `<kbd>` HTML elements mark exact key chords:
open side-by-side Markdown preview with <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>V</kbd> or verify
layout rules directly in <kbd>Terminal</kbd>.
<!-- ---------------------------------------------------------------- end::theorem-math-and-ui[] -->
<!-- ---[ T.6: NATIVE MERMAID DIAGRAMS ]---------------------- tag::theorem-diagrams-and-media[] -->

### 2.6 Native Mermaid Diagrams

Where `.adoc` compiles Graphviz/PlantUML text into offline vector SVGs via `asciidoctor-diagram`,
Markdown embeds **Mermaid** natively inside fenced code blocks rendered client-side by GitHub and
IDE previews (keep node labels strictly 7-bit clean and quote labels holding punctuation):

```mermaid
flowchart LR
    B1["1. Metadata (HTML @keys)"] --> B2["2. Axioms (Scope & Alerts)"]
    B2 --> B3["3. Theorem (.md Craft & Bridge)"]
    B3 --> B4["4. Proofs (Checks & T4 Matrix)"]
    B4 --> B5["5. Statement (Consumers & Seal)"]
```
<!-- --------------------------------------------------------- end::theorem-diagrams-and-media[] -->
<!-- ---[ T.7: LIVE DOCBOOK5 -> GFM BRIDGE ]--------------- tag::theorem-composition-citations[] -->

### 2.7 The Live AsciiDoc-to-Markdown Conversion Bridge

Because OmniCode maintains AsciiDoc as its canonical book/manual backend while needing clean GFM
storefronts on GitHub and inside `.agents/`, our offline workstation proves a two-stage pipe via
`asciidoctor 2.0.26` (`-b docbook5`) and `pandoc 3.7.0.2` (`-f docbook -t gfm`):

```bash
TMPD="$(mktemp -d)"
asciidoctor -b docbook5 -o "$TMPD/wireframe.xml" "$ADOC_SRC"
pandoc -f docbook -t gfm --wrap=none -o "$TMPD/wireframe.md" "$TMPD/wireframe.xml"
```

Running that pipe against `validator/templates/adoc/document_wireframe.adoc` (`1033` lines)
emitted `50,386` B of DocBook5 XML and `536` lines (`30,871` B) of clean GFM across three tiers:

| Tier | Result Under `docbook5 -> gfm` | Required Authoring Action |
| :--- | :--- | :--- |
| **1:1 Auto** | `>`, GFM alerts, tables, tasks, `[^n]`, `sup`/`sub` | Keep `.adoc` clean for GFM |
| **Cleanup** | Drops `:attr:`, `tag::[]`; emits `<span>`/icons | Wrap HTML; strip XML spans |
| **`.adoc`** | `book`, `include`, `-b manpage`, `16p` PDF | Keep in `.adoc`; link outward |
<!-- ------------------------------------------------------ end::theorem-composition-citations[] -->
<!-- ---[ T.8: THEOREM HANDOFF & CONTRACT ]----------------------------- tag::theorem-contract[] -->

With native Markdown tools and the offline `docbook5 -> gfm` bridge clear in plain prose for every
builder, systems architects verify `T.1..T.7` structural invariants inside Block 4 (`Proofs`).

<!-- :body-contract: archetype=documentation.theorem|rooms=8|ceiling_cols=100|no_leak=true -->
<!-- ------------------------------------------------------------------- end::theorem-contract[] -->
<!-- ==================================================================== end::block-3-theorem[] -->

<!-- ===[ BLOCK 4: AUDIT - PROOFS ]======================================= tag::block-4-proofs[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 4 - AUDIT: PROOFS):
  WHAT : Validity vs. Soundness + Worked Counterexample (P.1), [WARNING]/[CAUTION] traps (P.2),
         reproducible Markdown + bridge verification bench (P.3), falsification checklist (P.4),
         Quad-State T4 matrix CLEAR vs. PROCEED (P.5), and Proofs Handoff Contract (P.6).
  HOW  : Wrap <= 100 ASCII cols; zero || side walls; fuse 100-col tagged HTML borders.
  WHEN : Required in every formal .md guide, wireframe, or specification.
  WHERE: Below Block 3 (Theorem); directly above Block 5 (Closing: Statement).
  WHY  : Visual GitHub green checks hide broken links and structural leaks unless audited live.
-->
<!-- ---[ P.0: PROOFS INDEX ]----------------------------------------------- tag::proofs-index[] -->
<!--
Maps P.1..P.6 inside Block 4 (Audit - Proofs):
  P.1 Bridge & Worked Counterexample | P.2 Hazards (WARNING & CAUTION) | P.3 Verification Bench
  P.4 Falsification & Accessibility | P.5 T4 Proof Matrix | P.6 Proofs Handoff & Contract
-->
<!-- ----------------------------------------------------------------------- end::proofs-index[] -->
<!-- ---[ P.1: BRIDGE & COUNTEREXAMPLE ]---------------- tag::proofs-bridge-validity-soundness[] -->

## 3. Proving the Bridge: From Ideas to Reality

Markdown previewers are famously forgiving: forget to close a code fence or write an unclosed HTML
comment inside a prose example, and most web viewers still render *something* plausible while
silently swallowing half your document or confusing substrate scanners.

### 3.1 Structural Validity, Semantic Soundness, and Worked Counterexample

Before trusting any Markdown specification or README storefront, verify both halves:

* **Structural Validity (Syntax & Delimiters):** `0` lines `> 100` cols (or `<= 80` for BIOS comment
  blocks), pure 7-bit ASCII and Unix LF, balanced code fences (` ``` ` / ```` ```` ````), balanced
  HTML comments (`1:1`), and exact `tag::[]`/`end::[]` open borders.
* **Semantic Soundness (Anchors, Links & Rendering):** Internal heading slug jumps (`#slug` refs)
  resolve to real headings, local relative file paths exist on disk, Mermaid nodes render clean
  7-bit graphs, and Pandoc GFM-to-HTML5 exits `0`.

*Worked Counterexample (Real Substrate Catch):* During `.agents/` plan authoring on `2026-11-29`,
inline backtick snippets showing unclosed HTML comment tokens and placeholder Markdown links passed
casual visual reading -- yet tripped the compiled `cpi-si audit` delimiter and link scanners with
`20` structural failures! Checking the live audit binary caught the leak immediately: keep every
comment delimiter paired and never place unverified fake paths inside live link tokens.
<!-- --------------------------------------------------- end::proofs-bridge-validity-soundness[] -->
<!-- ---[ P.2: HAZARDS - WARNING & CAUTION ]------------ tag::proofs-hazards-warnings-cautions[] -->

### 3.2 Failure Traps and Source-of-Truth Safety: WARNING and CAUTION

> [!WARNING]
> **Four Silent Markdown Traps Caught by Tooling:**
> 1. **Unclosed Nested Code Fences:** Putting triple backticks inside triple backticks ends the
>    outer block prematurely; always step outer wrapper fences up to four backticks.
> 2. **Fake Link Examples & Dead Slug Anchors:** Any placeholder path in link syntax or mangled
>    heading slug (`#q&a` vs. `#qa`) breaks automated link checkers.
> 3. **Unpaired Comment Tokens & Line Ceilings:** An unpaired open HTML comment token (`&lt;!--`)
>    pulls trailing paragraphs or tables into the comment scanner across width gates.
> 4. **Vendor Flavor Drift:** Obsidian callouts, Hugo shortcodes, and arbitrary CSS divs fail on
>    GitHub and offline Pandoc; stick strictly to CommonMark + GFM + safe semantic HTML5 tags.

> [!CAUTION]
> **One-Way Source-of-Truth Firewall:** Never hand-edit prose claims inside a derived `.md` lobby
> independently of its canonical `.adoc` source manual. Edit `.adoc` first, re-run the
> `docbook5 -> gfm` bridge or targeted `.md` sync, and keep Track 7 rule twins fail-closed.
<!-- --------------------------------------------------- end::proofs-hazards-warnings-cautions[] -->
<!-- ---[ P.3: REPRODUCIBLE BENCH ]---------------------------- tag::proofs-reproducible-bench[] -->

### 3.3 Reproducible Three-Lens Markdown Verification Bench

Three concrete lenses verify every OmniCode `.md` guide and wireframe:

```bash
MD_DOC="validator/templates/md/document_wireframe.md"
TMPD="$(mktemp -d)" && trap 'rm -rf "$TMPD"' EXIT
pandoc -f gfm -t html5 --standalone -o "$TMPD/md.html" "$MD_DOC"    # Lens 1: GFM -> HTML5
# Lens 2: Structural width (<=100), pure 7-bit ASCII/LF, balanced borders/fences & live anchors
# Lens 3 (Track 7 Validator): omnicheck md -v "$MD_DOC"
```

```text
Expected Passing Witness Output:
  ASCII / LF / <=100 cols : 0 CR, 0 non-ASCII, 0 lines > 100
  Borders & tag pairs     : 100% exact 100-col borders balanced 1:1 (tag::[] <-> end::[])
  Fences, comments & links: 0 unclosed fences/comments; 0 missing #slug links; Pandoc HTML5 exit 0
  omnicheck md -v         : checked=1 errors=0 VERDICT: +1:PROCEED
```
<!-- ---------------------------------------------------------- end::proofs-reproducible-bench[] -->
<!-- ---[ P.4: FALSIFICATION & ACCESSIBILITY ]-------- tag::proofs-falsification-accessibility[] -->

### 3.4 Falsification Criteria and Dual-Audience Accessibility

- [x] **5-Second Scan Test:** Does Block 2 (`# Title`, epigraph, scan card, compact TOC drawer) tell
  a busy engineer *who* this document serves without scrolling blindly?
- [x] **Accessibility & Plain Rendering:** Do GFM tables align columns cleanly, Mermaid labels use
  plain readable 7-bit text, and `<kbd>`/`<details>` stay semantic?
- [x] **Geometry & Delimiter Parity:** Are `0` lines `> 100` ASCII cols, all `tag::[]`/`end::[]`
  HTML borders exact `100` cols wide, and side gutters completely open (`0` vertical `||` walls)?
- [ ] **Falsification Rule (Active Watch):** Any CR byte, non-ASCII glyph, `> 100`-col line, dead
  anchor slug, unbalanced fence/comment, or forked divergence from `.adoc` falsifies `+1:CLEAR` at
  once into `0:AWAIT` or `-1:ROLLBACK`.
<!-- ------------------------------------------------- end::proofs-falsification-accessibility[] -->
<!-- ---[ P.5: T4 PROOF SIGNALS MATRIX ]------------------------ tag::proofs-t4-verdict-matrix[] -->

### 3.5 Quad-State T4 Proof Signals (CLEAR vs. PROCEED)

Just as in `.adoc`, **`+1:CLEAR`** certifies that verified evidence holds across every check on this
surface inside Block 4, whereas **`+1:PROCEED`** inside Block 5 authorizes advancing to downstream
consumers and Track 7 verification waves.

*Table 3. Quad-State T4 Markdown Documentation Proof Matrix*

| Signal | Closing | Observable Markdown State | Required Action |
| :--- | :---: | :--- | :--- |
| Clear (`+1`) | `+1:PROCEED` | `<=100` borders pass, Pandoc `0` | `[md_policy]` live (`+1`) |
| Catch (`0`) | `0:AWAIT` | Structure green; V2 seal staged | Hold `OMNI-SEAL-V2` at `0:AWAIT` |
| Throw (`-1`) | `-1:ROLLBACK` | Bad fence/link, `\|\|`, `> 100` cols | Fix defect; re-run bench |
| Tripwire | `NULL:HALT` | Non-ASCII/CR, `.adoc` fork, fake log | Lock out; restore source |
<!-- ----------------------------------------------------------- end::proofs-t4-verdict-matrix[] -->
<!-- ---[ P.6: PROOFS HANDOFF & CONTRACT ]------------------------------- tag::proofs-contract[] -->

Every Markdown pattern across `P.1..P.5` has passed delimiter, Pandoc GFM, anchor-slug, and
safety-trap checks -- settling the proof ground for Block 5 (`Closing: Statement`).

<!-- :audit-contract: archetype=md_proofs|lenses=3|t4=4|ceiling_cols=100|open_sides=true -->
<!-- -------------------------------------------------------------------- end::proofs-contract[] -->
<!-- ===================================================================== end::block-4-proofs[] -->

<!-- ===[ BLOCK 5: CLOSING - STATEMENT ]=============================== tag::block-5-statement[] -->
<!--
WIREFRAME WHAT/HOW/WHEN/WHERE/WHY (BLOCK 5 - CLOSING: STATEMENT):
  WHAT : Four Premise Statements answering Block 2 from Block 4 (C.1), downstream consumers &
         active T4 Closing Switch (C.2), real footnotes & reference links (C.3), and hidden
         :closing-contract: + pending ledger seal pin (C.4).
  HOW  : Keep <= 100 ASCII cols, zero side walls, exact 100-col tagged HTML borders.
  WHEN : Required at close of every canonical .md document and .agents/ durable record.
  WHERE: Final block directly below Block 4 (Audit: Proofs).
  WHY  : Closes Premise -> Axioms -> Theorem -> Proofs and hands exact next steps on.
-->
<!-- ---[ C.0: STATEMENT INDEX ]----------------------------------------- tag::statement-index[] -->
<!--
Maps C.1..C.4 inside Block 5 (Closing - Statement):
  C.1 Four Premise Verdict Statements | C.2 Downstream Consumers & Active T4 Closing Switch
  C.3 References & Live Footnotes | C.4 Closing Contract & Pending Seal Pin
-->
<!-- -------------------------------------------------------------------- end::statement-index[] -->
<!-- ---[ C.1: PREMISE VERDICT STATEMENTS ]-------------------- tag::statement-premise-verdict[] -->

## 4. Closing Statement: What Stands on the Premise

Block 2 wagered that lightweight Markdown can retain full 5-Block structural discipline, zero-churn
`100`-col tagged boundaries, and plain-English clarity without impersonating AsciiDoc's print-book
machinery. Passing Blocks `1..4` proves four concrete conclusions:

1. **Unboxed Markdown Rigor (`100`-Col & `80`-Col Safe):** HTML-comment `tag::[]`/`end::[]` Ceilings
   and Floors enforce 1:1 Block addressing invisibly while leaving GitHub and IDE reading open.
2. **Honest Rosetta Division (`.md` vs. `.adoc`):** `.md` owns web storefronts and `.agents/`
   portability; `.adoc` owns Books, Manuals, Unix `man` pages, and Chapter 0 PDFs.
3. **Verified Offline `docbook5 -> gfm` Bridge:** `asciidoctor -b docbook5` piped to `pandoc`
   translates structural prose reproducibly while exposing exact spots needing native `.md` work.
4. **Earned `+1:PROCEED` Through Structural Honesty:** Pandoc compilation, fence/comment balance,
   live anchor checks, and one-way `.adoc` fidelity prevent silent drift in production docs.
<!-- ---------------------------------------------------------- end::statement-premise-verdict[] -->
<!-- ---[ C.2: CONSUMERS & T4 CLOSING SWITCH ]---------------- tag::statement-switch-consumers[] -->

### 4.1 Downstream Consumers and Active T4 Closing Switch

* **Repository Web Lobby (`omnicode/README.md`):** Aligns public GitHub storefront layout with the
  same 5-Block spine as canonical `omnicode/README.adoc`.
* **Portable Agent Cognitive BIOS (`.agents/`):** Shares the universal 5-Block skeleton while
  retaining compact `<= 80`-col HTML block banners under `md_allow_80_col_legacy = true`.
* **Track 7 Validator (`omnicheck md`):** Enforced live through `[md_policy]` in
  `language_policies.toml`, `language_policies.tablet`, `rules.rs`, `core.rs`, and `auditors/md.rs`.

*Active Quad-State `T4` Closing Switch:*

* **`+1:PROCEED`:** `<= 100`-col ASCII, tagged borders, fences, Pandoc, anchors, and
  `omnicheck md -v` all clear (`errors=0`), making this wireframe live for `.md` specs.
* **`0:AWAIT` (Active Checkpoint):** Only `OMNI-SEAL-V2` ledger cipher minting for `.md` documents
  stays held at `0:AWAIT` until its dedicated signing pass runs.
* **`-1:ROLLBACK`:** Any line `> 100` cols, unclosed fence/comment, broken link, or independent
  fork contradicting `.adoc` returns the file directly to Block 4 repair.
* **`NULL:HALT`:** Any non-ASCII/CR corruption or fabricated seal hash locks publication at once.
<!-- --------------------------------------------------------- end::statement-switch-consumers[] -->
<!-- ---[ C.3: REFERENCES & FOOTNOTES ]---------------------------- tag::statement-back-matter[] -->

## References and Footnotes

1. John MacFarlane, *CommonMark Specification (`v0.31.2`)* & *Pandoc Manual (`v3.7`)*
   ([CommonMark][commonmark], [Pandoc][pandoc]).
2. GitHub Inc., *GitHub Flavored Markdown (GFM) Specification* ([GFM Spec][gfm]).
3. OmniCode Twin: `validator/templates/adoc/document_wireframe.adoc` and Chapter 0 PDF
   `omnicode/docs/document_wireframe.pdf`.

[s1]: #1-ground-rules-scope-and-gfm-alert-signals
[s11]: #11-shared-vocabulary-for-layman-and-expert
[s12]: #12-fixed-format-bounds-and-native-markdown-toolchain
[s2]: #2-building-the-theorem-full-native-markdown-craft
[s21]: #21-heading-hierarchy-auto-anchors-reference-links-and-yaml-frontmatter
[s22]: #22-structured-lists-indented-continuations-and-collapsible-qa
[s23]: #23-aligned-gfm-tables-and-the-dual-format-rosetta-matrix
[s24]: #24-fenced-code-blocks-nested-fences-schematics-and-safe-html5
[s25]: #25-formal-mathematics-and-operator-keyboard-controls
[s26]: #26-native-mermaid-diagrams
[s27]: #27-the-live-asciidoc-to-markdown-conversion-bridge
[s3]: #3-proving-the-bridge-from-ideas-to-reality
[s31]: #31-structural-validity-semantic-soundness-and-worked-counterexample
[s32]: #32-failure-traps-and-source-of-truth-safety-warning-and-caution
[s33]: #33-reproducible-three-lens-markdown-verification-bench
[s34]: #34-falsification-criteria-and-dual-audience-accessibility
[s35]: #35-quad-state-t4-proof-signals-clear-vs-proceed
[s4]: #4-closing-statement-what-stands-on-the-premise
[s41]: #41-downstream-consumers-and-active-t4-closing-switch
[s5]: #references-and-footnotes
[commonmark]: https://spec.commonmark.org/
[gfm]: https://github.github.com/gfm/
[pandoc]: https://pandoc.org/MANUAL.html

[^1]: Verified offline conversion uses `asciidoctor -b docbook5` piped to `pandoc -f docbook -t gfm
    --wrap=none` (`exit 0`, `50,386` B XML -> `536` lines / `30,871` B GFM prior to Stride 1).
<!-- -------------------------------------------------------------- end::statement-back-matter[] -->
<!-- ---[ C.4: RECONCILIATION & PENDING SEAL ]------------------ tag::statement-seal-third-key[] -->
<!--
Reconciles Block 5 directly with Block 1 (`Proverbs 25:11`, `Habakkuk 2:2`) in plain prose for
everyday builders while giving systems architects a reproducible closing seal pending Stride 5.
-->
<!-- :closing-contract: archetype=md_statement|t4=4|third_key=pending|ceiling_cols=100 -->
<!-- ----------------------------------------------------------- end::statement-seal-third-key[] -->
<!-- ================================================================== end::block-5-statement[] -->
