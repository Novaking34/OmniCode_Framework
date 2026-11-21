// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( OmniCode VS Code Extension: Language Engine, Hover & .tablet Diagnostics )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          apps/editors/vscode/extension.js
// @id            omnicode.track3.apps.editors.vscode.extension
// @layer         Track 3: Applications & OmniStudio Interfaces
// @version       0.3.0
// @interface_rev Rev 5
//
// SCRIPTURAL WITNESS:
//   "Write the vision, and make it plain upon tables, that he may run that readeth it."
//   -- Habakkuk 2:2 (KJV)
//
// ARCHITECTURAL TOPOLOGY:
//   Connects VS Code / Antigravity editors to the OmniCode compiler, linter,
//   and Track 7 `omnicheck` geometric vault validator across 5-Block workspaces:
//     - 3-Tier Composite Hover Provider (.omni, .tape, .scroll) + .tablet Hovers.
//     - Cross-Scale Definition Provider (F12: .tape roll -> .omni contract).
//     - Document Symbol & Outline Providers (4/5-Blocks, Rooms, Modules, Rolls).
//     - Real-Time Structural Diagnostics Collection (omnicode lint + omnicheck).
//     - Multi-Tier Binary Locator (omnicode/target/, target/, ~/.cargo/bin, $PATH).
// =============================================================================

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Dependencies, Runtime Channels & .tablet Hover Glossary )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Modules, State Handles & Built-In .tablet Hover Cards
// -----------------------------------------------------------------------------

const vscode = require('vscode');
const { execFile } = require('child_process');
const http = require('http');
const path = require('path');
const fs = require('fs');

const EXTENSION_VERSION = '0.3.0';
const DIAGNOSTIC_WITH_LINE_RE = /^\[(ERR |WARN)\]\s+(.+?):(\d+):\s+(.*)$/;
const DIAGNOSTIC_NO_LINE_RE = /^\[(ERR |WARN)\]\s+(.*?\S):\s+(.*)$/;

const TABLET_HOVER_CARDS = {
    'BLOCK 1': '**BLOCK 1: METADATA** -- Vault schema identity, 1:1 TOML pair, `wx_safe` passivity, and geometric invariants.',
    'BLOCK 2': '**BLOCK 2: OPENING** -- Dual-audience orientation, physical bounds, polarity planes, and `@[-8]` `cap` latches.',
    'BLOCK 3': '**BLOCK 3: BODY** -- Sovereign 100-column verified tables, registers, tiers, or host silicon measurements.',
    'BLOCK 4': '**BLOCK 4: AUDIT PROCEDURES** -- Static machine-checked invariants proving geometry, symmetry, and zero-heap bounds.',
    'BLOCK 5': '**BLOCK 5: CLOSING** -- Lossless `.toml` interchange link, downstream Track/Vol seam handoff, and `+1:PROCEED` seal.',
    '+1:PROCEED': '**T4 Quad-State (`+1:PROCEED`)** -- Clean commit verdict (`exit 0`): all structural and safety gates passed.',
    '0:AWAIT': '**T4 Quad-State (`0:AWAIT`)** -- Deliberative hold / stasis checkpoint awaiting operator clearance.',
    '-1:ROLLBACK': '**T4 Quad-State (`-1:ROLLBACK`)** -- Validation or contract defect detected; revert and repair before commit.',
    'NULL:HALT': '**T4 Quad-State (`NULL:HALT`)** -- Hard boundary or safety breaker tripped; fail closed immediately.',
    'wx_safe': '**Passivity Contract (`wx_safe`)** -- Vault data is non-executable (`W^X` Write-XOR-Execute clean) passive truth.',
    'pure_data': '**Rank 0 Pure Data (`pure_data`)** -- Side-effect-free declarative specification with zero heap or runtime hooks.',
    'STANDARD OS BEDROCK': '**`[STANDARD OS BEDROCK]`** -- Industry-standard POSIX, CPU ISA, HAL, or firmware substrate anchored underneath.',
    'OMNICODE ENHANCEMENT': '**`[OMNICODE ENHANCEMENT]`** -- Deterministic OmniCode ternary, T4, zero-heap, or Sovereign Vellum extension.'
};

let outputChannel;
let diagnosticCollection;

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Multi-Tier Binary Resolvers (omnicode & omnicheck)
// -----------------------------------------------------------------------------

/**
 * Resolves the absolute path to the `omnicode` language CLI binary across
 * workspace targets, cargo bin directory, and system `$PATH`.
 */
function resolveOmnicodeBinary() {
    const config = vscode.workspace.getConfiguration('omnicode');
    const customPath = config.get('executablePath');
    if (customPath && fs.existsSync(customPath)) {
        return customPath;
    }

    const workspaceFolders = vscode.workspace.workspaceFolders;
    if (workspaceFolders && workspaceFolders.length > 0) {
        for (const folder of workspaceFolders) {
            const root = folder.uri.fsPath;
            const candidates = [
                path.join(root, 'target', 'debug', 'omnicode'),
                path.join(root, 'target', 'release', 'omnicode'),
                path.join(root, 'omnicode', 'target', 'debug', 'omnicode'),
                path.join(root, 'omnicode', 'target', 'release', 'omnicode'),
                path.join(root, '<TRACK 1> : {Host Engine & Virtual Machine}', 'target', 'debug', 'omnicode')
            ];
            for (const candidate of candidates) {
                if (fs.existsSync(candidate)) {
                    return candidate;
                }
            }
        }
    }

    const homeDir = process.env.HOME || process.env.USERPROFILE || '';
    if (homeDir) {
        const cargoBin = path.join(homeDir, '.cargo', 'bin', 'omnicode');
        if (fs.existsSync(cargoBin)) {
            return cargoBin;
        }
    }

    return 'omnicode';
}

/**
 * Resolves the absolute path to the Track 7 `omnicheck` validator binary across
 * configured override, workspace targets, cargo bin, and system `$PATH`.
 */
function resolveOmnicheckBinary() {
    const config = vscode.workspace.getConfiguration('omnicode');
    const customPath = config.get('omnicheckPath');
    if (customPath && fs.existsSync(customPath)) {
        return customPath;
    }

    const workspaceFolders = vscode.workspace.workspaceFolders;
    if (workspaceFolders && workspaceFolders.length > 0) {
        for (const folder of workspaceFolders) {
            const root = folder.uri.fsPath;
            const candidates = [
                path.join(root, 'omnicode', 'target', 'release', 'omnicheck'),
                path.join(root, 'omnicode', 'target', 'debug', 'omnicheck'),
                path.join(root, 'target', 'release', 'omnicheck'),
                path.join(root, 'target', 'debug', 'omnicheck')
            ];
            for (const candidate of candidates) {
                if (fs.existsSync(candidate)) {
                    return candidate;
                }
            }
        }
    }

    const homeDir = process.env.HOME || process.env.USERPROFILE || '';
    if (homeDir) {
        const cargoBin = path.join(homeDir, '.cargo', 'bin', 'omnicheck');
        if (fs.existsSync(cargoBin)) {
            return cargoBin;
        }
    }

    return 'omnicheck';
}

/**
 * Executes a CLI query against the OmniCode language engine.
 */
function queryOmnicodeCli(args, timeoutMs = 4000) {
    return new Promise((resolve, reject) => {
        const binary = resolveOmnicodeBinary();
        execFile(binary, args, { timeout: timeoutMs }, (err, stdout) => {
            if (err) {
                return reject(err);
            }
            resolve(stdout ? stdout.trim() : '');
        });
    });
}

/**
 * Fallback query to the running OmniCode Studio HTTP server.
 */
function queryHttpHover(filePath, line, col, serverUrl = 'http://127.0.0.1:8080') {
    return new Promise((resolve) => {
        const url = `${serverUrl}/api/hover?file=${encodeURIComponent(filePath)}&line=${line}&col=${col}`;
        const req = http.get(url, (res) => {
            let body = '';
            res.on('data', (chunk) => {
                body += chunk;
            });
            res.on('end', () => {
                try {
                    resolve(JSON.parse(body));
                } catch (_e) {
                    resolve(null);
                }
            });
        });
        req.on('error', () => resolve(null));
        req.setTimeout(1500, () => {
            req.destroy();
            resolve(null);
        });
    });
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Diagnostics, HoverCards, Outline Symbols & Workspace Listeners )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Omnicheck Diagnostic Parser & Unified Linter
// -----------------------------------------------------------------------------

/**
 * Parses Track 7 `omnicheck` stdout/stderr lines into VS Code Diagnostics.
 * Handles Windows/POSIX paths with spaces and `<TRACK N> : {...}` labels cleanly.
 */
function parseOmnicheckDiagnostics(output, document) {
    const diagnostics = [];
    const maxLine = document && document.lineCount > 0 ? document.lineCount - 1 : 0;
    const lines = String(output || '').split(/\r?\n/);

    for (const raw of lines) {
        let tag;
        let lineNum = 0;
        let msg;

        const withLine = raw.match(DIAGNOSTIC_WITH_LINE_RE);
        if (withLine) {
            tag = withLine[1];
            lineNum = Math.min(maxLine, Math.max(0, parseInt(withLine[3], 10) - 1));
            msg = withLine[4].trim();
        } else {
            const noLine = raw.match(DIAGNOSTIC_NO_LINE_RE);
            if (!noLine) {
                continue;
            }
            tag = noLine[1];
            msg = noLine[3].trim();
        }

        const lineLength = document && document.lineAt
            ? Math.max(1, document.lineAt(lineNum).text.length)
            : 100;
        const range = new vscode.Range(lineNum, 0, lineNum, lineLength);
        const severity = tag === 'ERR '
            ? vscode.DiagnosticSeverity.Error
            : vscode.DiagnosticSeverity.Warning;
        const diag = new vscode.Diagnostic(range, msg, severity);
        diag.source = 'omnicheck';
        diagnostics.push(diag);
    }

    return diagnostics;
}

/**
 * Runs the appropriate structural validator on `.omni`/`.tape`/`.scroll` or
 * `.tablet` documents and publishes diagnostics without throwing on missing CLI.
 */
async function runDocumentLinter(document) {
    if (!document || !['omnicode', 'omnicode-tablet'].includes(document.languageId)) {
        return;
    }

    const config = vscode.workspace.getConfiguration('omnicode');
    if (!config.get('enableLintOnSave', true)) {
        return;
    }

    const filePath = document.fileName;
    if (document.languageId === 'omnicode-tablet') {
        try {
            const binary = resolveOmnicheckBinary();
            execFile(binary, ['tablet', filePath], { timeout: 5000 }, (err, stdout, stderr) => {
                if (err && err.code === 'ENOENT') {
                    if (outputChannel) {
                        outputChannel.appendLine(`[Tablet Linter]: omnicheck binary not found (${binary}).`);
                    }
                    return;
                }
                const diagnostics = parseOmnicheckDiagnostics(`${stdout}\n${stderr}`, document);
                diagnosticCollection.set(document.uri, diagnostics);
            });
        } catch (e) {
            if (outputChannel) {
                outputChannel.appendLine(`[Tablet Linter Error]: ${e.message}`);
            }
        }
        return;
    }

    try {
        const binary = resolveOmnicodeBinary();
        execFile(binary, ['lint', filePath], { timeout: 5000 }, (err, stdout, stderr) => {
            if (err && err.code === 'ENOENT') {
                if (outputChannel) {
                    outputChannel.appendLine(`[OmniCode Linter]: omnicode binary not found (${binary}).`);
                }
                return;
            }
            diagnosticCollection.delete(document.uri);
            const diagnostics = [];
            const output = `${stdout}\n${stderr}`;
            const lines = output.split('\n');
            for (const line of lines) {
                const lineMatch = line.match(/(?:line\s+|:)(\d+)(?::\s*|\s*-\s*)(.*)/i);
                if (lineMatch) {
                    const lineNum = Math.max(0, parseInt(lineMatch[1], 10) - 1);
                    const msg = lineMatch[2] || line;
                    const range = new vscode.Range(lineNum, 0, lineNum, 100);
                    const severity = line.toLowerCase().includes('failpoint')
                        || line.toLowerCase().includes('error')
                        ? vscode.DiagnosticSeverity.Error
                        : vscode.DiagnosticSeverity.Warning;
                    diagnostics.push(new vscode.Diagnostic(range, msg, severity));
                }
            }
            diagnosticCollection.set(document.uri, diagnostics);
        });
    } catch (e) {
        if (outputChannel) {
            outputChannel.appendLine(`[Linter Error]: ${e.message}`);
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Language Hover & Geometric .tablet Hover Providers
// -----------------------------------------------------------------------------

function resolveTabletHoverMarkdown(token) {
    if (!token) {
        return null;
    }
    if (TABLET_HOVER_CARDS[token]) {
        return TABLET_HOVER_CARDS[token];
    }
    if (/^ROOM\s+\d+\.\d+$/.test(token)) {
        return `**Geometric Chamber (\`${token}\`)** -- Inner Court chamber framed at columns \`[3..75]\` with sovereign pillar at \`X=77\` and right Gutter semantics at \`[78..99]\`.`;
    }
    if (/^@\[?[+-]?\d+\]?$/.test(token)) {
        return `**Tribble Register Address (\`${token}\`)** -- Signed OmniCode register slot across planes \`[-13..-9]\` (ext), \`[-8..-1]\` (CSR), \`[0]\` (discard), and \`[+1..+13]\` (exec).`;
    }
    return null;
}

function registerHoverProviders() {
    const omniHover = vscode.languages.registerHoverProvider('omnicode', {
        async provideHover(document, position) {
            const config = vscode.workspace.getConfiguration('omnicode');
            if (!config.get('enableHover', true)) {
                return null;
            }

            const range = document.getWordRangeAtPosition(position);
            if (!range) {
                return null;
            }

            const line = position.line + 1;
            const col = position.character + 1;
            const filePath = document.fileName;

            try {
                const stdout = await queryOmnicodeCli(['hover', filePath, String(line), String(col), '--json']);
                if (stdout) {
                    const data = JSON.parse(stdout);
                    if (data && data.markdown) {
                        const md = new vscode.MarkdownString(data.markdown);
                        md.isTrusted = true;
                        md.supportHtml = true;
                        return new vscode.Hover(md, range);
                    }
                }
            } catch (err) {
                if (outputChannel) {
                    outputChannel.appendLine(`[Hover CLI Miss]: ${err.message || err}`);
                }
            }

            const serverUrl = config.get('serverUrl', 'http://127.0.0.1:8080');
            const httpData = await queryHttpHover(filePath, line, col, serverUrl);
            if (httpData && httpData.markdown) {
                const md = new vscode.MarkdownString(httpData.markdown);
                md.isTrusted = true;
                md.supportHtml = true;
                return new vscode.Hover(md, range);
            }

            return null;
        }
    });

    const tabletHover = vscode.languages.registerHoverProvider('omnicode-tablet', {
        provideHover(document, position) {
            const config = vscode.workspace.getConfiguration('omnicode');
            if (!config.get('enableHover', true)) {
                return null;
            }

            const tokenRegex = /(?:\+1:PROCEED|0:AWAIT|-1:ROLLBACK|NULL:HALT|@\[[+-]?\d+\]|@[+-]?\d+|BLOCK\s+[1-5]|ROOM\s+\d+\.\d+|STANDARD OS BEDROCK|OMNICODE ENHANCEMENT|[A-Za-z0-9_]+)/;
            const range = document.getWordRangeAtPosition(position, tokenRegex);
            if (!range) {
                return null;
            }

            const token = document.getText(range);
            const markdownText = resolveTabletHoverMarkdown(token);
            if (!markdownText) {
                return null;
            }
            return new vscode.Hover(new vscode.MarkdownString(markdownText), range);
        }
    });

    return [omniHover, tabletHover];
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Definition & Document Symbol Outline Providers
// -----------------------------------------------------------------------------

function registerNavigationProviders() {
    const definitionProvider = vscode.languages.registerDefinitionProvider('omnicode', {
        async provideDefinition(document, position) {
            const range = document.getWordRangeAtPosition(position);
            if (!range) {
                return null;
            }

            const line = position.line + 1;
            const col = position.character + 1;
            const filePath = document.fileName;

            try {
                const stdout = await queryOmnicodeCli(['hover', filePath, String(line), String(col), '--json']);
                if (stdout) {
                    const data = JSON.parse(stdout);
                    if (data && data.omni_definition) {
                        const def = data.omni_definition;
                        if (def.source_file && def.line) {
                            let targetPath = def.source_file;
                            if (!path.isAbsolute(targetPath)) {
                                const workspaceFolders = vscode.workspace.workspaceFolders;
                                if (workspaceFolders && workspaceFolders.length > 0) {
                                    targetPath = path.join(workspaceFolders[0].uri.fsPath, targetPath);
                                }
                            }
                            if (fs.existsSync(targetPath)) {
                                const targetUri = vscode.Uri.file(targetPath);
                                const targetPos = new vscode.Position(Math.max(0, def.line - 1), 0);
                                return new vscode.Location(targetUri, targetPos);
                            }
                        }
                    }
                }
            } catch (e) {
                if (outputChannel) {
                    outputChannel.appendLine(`[Definition Resolution Error]: ${e.message}`);
                }
            }

            return null;
        }
    });

    const omniSymbolProvider = vscode.languages.registerDocumentSymbolProvider('omnicode', {
        provideDocumentSymbols(document) {
            const symbols = [];
            const lines = document.getText().split('\n');

            for (let i = 0; i < lines.length; i++) {
                const rawLine = lines[i];
                const trimmed = rawLine.trim();

                const blockMatch = trimmed.match(/^#?\s*(BLOCK\s+[1-5]:\s+[A-Z\s]+)/i);
                if (blockMatch) {
                    const range = new vscode.Range(i, 0, i, rawLine.length);
                    symbols.push(new vscode.DocumentSymbol(
                        blockMatch[1].trim(),
                        '5-Block Canonical Architectural Zone',
                        vscode.SymbolKind.Namespace,
                        range,
                        range
                    ));
                    continue;
                }

                const rollMatch = trimmed.match(/^\[\s*ROLL\s+(\d+)\s*\](?:\s*:\s*\[\s*([^\]]+)\s*\])?/i);
                if (rollMatch) {
                    const range = new vscode.Range(i, 0, i, rawLine.length);
                    symbols.push(new vscode.DocumentSymbol(
                        `Roll ${rollMatch[1]}: ${rollMatch[2] || 'Execution Step'}`,
                        'Atomic Process Ribbon Step',
                        vscode.SymbolKind.Function,
                        range,
                        range
                    ));
                    continue;
                }

                const invMatch = trimmed.match(/^<([a-zA-Z_][a-zA-Z0-9_]*)>\s*=/);
                if (invMatch) {
                    const range = new vscode.Range(i, 0, i, rawLine.length);
                    symbols.push(new vscode.DocumentSymbol(
                        `< ${invMatch[1]} >`,
                        'Rank 1 Axiomatic Invariant Type',
                        vscode.SymbolKind.Class,
                        range,
                        range
                    ));
                    continue;
                }

                const modMatch = trimmed.match(/^=\s*\[(Module|Tape|Scroll)\]:\s*<([^>]+)>/i);
                if (modMatch) {
                    const range = new vscode.Range(i, 0, i, rawLine.length);
                    symbols.push(new vscode.DocumentSymbol(
                        `= [${modMatch[1]}]: < ${modMatch[2]} >`,
                        'Top-Level Reel Declaration',
                        vscode.SymbolKind.Module,
                        range,
                        range
                    ));
                }
            }

            return symbols;
        }
    });

    const tabletSymbolProvider = vscode.languages.registerDocumentSymbolProvider('omnicode-tablet', {
        provideDocumentSymbols(document) {
            const blocks = [];
            const lines = document.getText().split('\n');
            let currentBlock = null;
            let currentRoom = null;

            for (let i = 0; i < lines.length; i++) {
                const rawLine = lines[i];

                const blockMatch = rawLine.match(/^\|\s+(BLOCK\s+[1-5]:\s+[^|]+?)\s*\|/);
                if (blockMatch) {
                    const headerRange = new vscode.Range(i, 0, i, rawLine.length);
                    currentBlock = new vscode.DocumentSymbol(
                        blockMatch[1].trim(),
                        'Geometric Vault Block',
                        vscode.SymbolKind.Namespace,
                        headerRange,
                        headerRange
                    );
                    blocks.push(currentBlock);
                    currentRoom = null;
                    continue;
                }

                if (currentBlock) {
                    currentBlock.range = new vscode.Range(
                        currentBlock.selectionRange.start.line,
                        0,
                        i,
                        rawLine.length
                    );
                }

                const roomMatch = rawLine.match(/^\|\s+\|\s+(ROOM\s+\d+\.\d+:[^|]+?)\s*\|/);
                if (roomMatch) {
                    const headerRange = new vscode.Range(i, 0, i, rawLine.length);
                    currentRoom = new vscode.DocumentSymbol(
                        roomMatch[1].trim(),
                        'Inner Court Chamber',
                        vscode.SymbolKind.Struct,
                        headerRange,
                        headerRange
                    );
                    if (currentBlock) {
                        currentBlock.children.push(currentRoom);
                    } else {
                        blocks.push(currentRoom);
                    }
                    continue;
                }

                if (currentRoom) {
                    currentRoom.range = new vscode.Range(
                        currentRoom.selectionRange.start.line,
                        0,
                        i,
                        rawLine.length
                    );
                    if (/^\|\s+\+[-+]+\+\s+\|/.test(rawLine)) {
                        currentRoom = null;
                    }
                }
            }

            return blocks;
        }
    });

    return [definitionProvider, omniSymbolProvider, tabletSymbolProvider];
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.4: Activation, Commands & Workspace Hooks
// -----------------------------------------------------------------------------

function activate(context) {
    outputChannel = vscode.window.createOutputChannel('OmniCode Language Engine');
    diagnosticCollection = vscode.languages.createDiagnosticCollection('omnicode');
    context.subscriptions.push(outputChannel, diagnosticCollection);

    outputChannel.appendLine(`[OmniCode] Activating extension v${EXTENSION_VERSION}...`);
    outputChannel.appendLine(`[OmniCode] Engine Binary Resolved: ${resolveOmnicodeBinary()}`);
    outputChannel.appendLine(`[OmniCode] Validator Binary Resolved: ${resolveOmnicheckBinary()}`);

    const providers = [
        ...registerHoverProviders(),
        ...registerNavigationProviders()
    ];

    context.subscriptions.push(
        ...providers,
        vscode.commands.registerCommand('omnicode.hover', async () => {
            if (vscode.window.activeTextEditor) {
                await vscode.commands.executeCommand('editor.action.showHover');
            }
        }),
        vscode.commands.registerCommand('omnicode.lint', async () => {
            const editor = vscode.window.activeTextEditor;
            if (editor) {
                await runDocumentLinter(editor.document);
                vscode.window.showInformationMessage('OmniCode: 5-Block / Tablet verification complete.');
            }
        }),
        vscode.commands.registerCommand('omnicode.validateTablet', async () => {
            const editor = vscode.window.activeTextEditor;
            if (!editor || editor.document.languageId !== 'omnicode-tablet') {
                vscode.window.showWarningMessage('OmniCode: Active file is not a geometric .tablet vault.');
                return;
            }
            await runDocumentLinter(editor.document);
            vscode.window.showInformationMessage('OmniCode: Geometric .tablet validation complete.');
        }),
        vscode.commands.registerCommand('omnicode.assemble', async () => {
            const editor = vscode.window.activeTextEditor;
            if (!editor) return;
            const filePath = editor.document.fileName;
            if (!filePath.endsWith('.tape')) {
                vscode.window.showWarningMessage('OmniCode: Active file is not a process tape (.tape).');
                return;
            }
            try {
                const stdout = await queryOmnicodeCli(['assemble', filePath]);
                outputChannel.appendLine(`[Assemble Success]:\n${stdout}`);
                vscode.window.showInformationMessage('OmniCode: Process tape assembled into memory words.');
            } catch (err) {
                vscode.window.showErrorMessage(`OmniCode Assemble Failed: ${err.message}`);
            }
        }),
        vscode.commands.registerCommand('omnicode.studio', () => {
            const editor = vscode.window.activeTextEditor;
            if (!editor) return;
            const filePath = editor.document.fileName;
            const binary = resolveOmnicodeBinary();
            const terminal = vscode.window.createTerminal('OmniStudio Projector');
            terminal.show();
            terminal.sendText(`"${binary}" studio "${filePath}"`);
        }),
        vscode.workspace.onDidSaveTextDocument((doc) => {
            if (['omnicode', 'omnicode-tablet'].includes(doc.languageId)) {
                runDocumentLinter(doc);
            }
        }),
        vscode.workspace.onDidOpenTextDocument((doc) => {
            if (['omnicode', 'omnicode-tablet'].includes(doc.languageId)) {
                runDocumentLinter(doc);
            }
        })
    );

    const activeEditor = vscode.window.activeTextEditor;
    if (activeEditor && ['omnicode', 'omnicode-tablet'].includes(activeEditor.document.languageId)) {
        runDocumentLinter(activeEditor.document);
    }

    outputChannel.appendLine('[OmniCode] Language Support activated successfully.');
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( In-Memory Diagnostic Parser & Hover Registry Self-Audit Probe )
// =============================================================================

/**
 * Verifies internal extension invariants without spawning external processes.
 */
function selfAuditExtension() {
    if (!EXTENSION_VERSION || !TABLET_HOVER_CARDS['BLOCK 1'] || !TABLET_HOVER_CARDS['+1:PROCEED']) {
        throw new Error('Extension self-audit failed: missing version or hover glossaries');
    }
    const sample = '[ERR ] <TRACK 0> : {Silicon}/registers.tablet:12: Collider width 98\n[WARN] registers.toml: Advisory';
    const fakeDoc = {
        lineCount: 20,
        lineAt: () => ({ text: '+===+' })
    };
    const parsed = parseOmnicheckDiagnostics(sample, fakeDoc);
    if (parsed.length !== 2 || parsed[0].range.start.line !== 11 || parsed[1].range.start.line !== 0) {
        throw new Error('Extension self-audit failed: diagnostic parser mismatch');
    }
    return true;
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness, Lifecycle Teardown & CommonJS Exports )
// =============================================================================

function isExtensionReady() {
    try {
        return selfAuditExtension();
    } catch (_err) {
        return false;
    }
}

function deactivate() {
    if (diagnosticCollection) {
        diagnosticCollection.clear();
    }
}

module.exports = {
    activate,
    deactivate,
    parseOmnicheckDiagnostics,
    resolveOmnicheckBinary,
    selfAuditExtension,
    isExtensionReady
};
