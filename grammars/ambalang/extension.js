'use strict';

const vscode = require('vscode');
const fs = require('node:fs');
const fsp = fs.promises;
const os = require('node:os');
const path = require('node:path');
const { spawn } = require('node:child_process');

const core = require('./extension-core');
const { AmbalangDebugSession } = require('./debug-adapter');

const LANGUAGE_ID = 'ambalang';
const CHECK_DEBOUNCE_MS = 300;
const MAX_STDERR_BYTES = 1024 * 1024;
let tempCounter = 0;

function documentKey(document) {
  return document.uri.toString();
}

function isAmbalangDocument(document) {
  return document.languageId === LANGUAGE_ID && document.uri.scheme === 'file';
}

function originalPath(document) {
  return document.uri.fsPath;
}

function configuration() {
  return vscode.workspace.getConfiguration('ambalang');
}

function compilerPath() {
  const configured = configuration().get('compilerPath', 'ambalang');
  return typeof configured === 'string' && configured.trim() ? configured.trim() : 'ambalang';
}

function diagnosticsEnabled() {
  return configuration().get('diagnostics.enabled', true);
}

function diagnosticsOnType() {
  return configuration().get('diagnostics.onType', true);
}

function stripAnsi(text) {
  return text.replace(/\u001b\[[0-9;]*m/g, '');
}

function runCompilerTracked(inputPath, cwd, state) {
  return new Promise((resolve, reject) => {
    let stderr = '';
    let child;
    try {
      child = spawn(compilerPath(), ['emit-ast', inputPath], {
        cwd,
        shell: false,
        windowsHide: true,
        env: { ...process.env, NO_COLOR: '1' },
        stdio: ['ignore', 'ignore', 'pipe'],
      });
    } catch (error) {
      reject(error);
      return;
    }

    state.child = child;
    let settled = false;
    const rejectOnce = (error) => {
      if (!settled) {
        settled = true;
        reject(error);
      }
    };
    const resolveOnce = (value) => {
      if (!settled) {
        settled = true;
        resolve(value);
      }
    };

    child.once('error', (error) => {
      if (state.child === child) state.child = null;
      rejectOnce(error);
    });
    child.stderr.setEncoding('utf8');
    child.stderr.on('data', (chunk) => {
      if (stderr.length < MAX_STDERR_BYTES) {
        stderr += String(chunk).slice(0, MAX_STDERR_BYTES - stderr.length);
      }
    });
    child.once('close', (code) => {
      if (state.child === child) state.child = null;
      resolveOnce({ code: code === null ? 1 : code, stderr });
    });
  });
}

function cancelChild(state) {
  if (state.child) {
    state.child.kill();
    state.child = null;
  }
}

function stateFor(documentState, key) {
  let state = documentState.get(key);
  if (!state) {
    state = { version: 0, timer: null, child: null, published: [], warned: false };
    documentState.set(key, state);
  }
  return state;
}

function kindOf(item) {
  const kinds = {
    keyword: vscode.CompletionItemKind.Keyword,
    snippet: vscode.CompletionItemKind.Snippet,
    builtin: vscode.CompletionItemKind.Function,
    function: vscode.CompletionItemKind.Function,
    method: vscode.CompletionItemKind.Method,
    class: vscode.CompletionItemKind.Class,
    type: vscode.CompletionItemKind.Class,
    variable: vscode.CompletionItemKind.Variable,
    field: vscode.CompletionItemKind.Field,
    property: vscode.CompletionItemKind.Property,
    module: vscode.CompletionItemKind.Module,
  };
  return kinds[item.kind] || vscode.CompletionItemKind.Text;
}

function markdown(value) {
  if (value === undefined || value === null || value === '') return undefined;
  const result = new vscode.MarkdownString(String(value));
  result.supportThemeIcons = false;
  return result;
}

function completionItem(item) {
  const result = new vscode.CompletionItem(item.label, kindOf(item));
  result.detail = item.detail;
  result.documentation = markdown(item.documentation);
  result.sortText = item.sortText;
  result.filterText = item.filterText;
  result.insertText = item.isSnippet
    ? new vscode.SnippetString(item.insertText || item.label)
    : item.insertText || item.label;
  if (item.command) result.command = { command: item.command, title: '' };
  return result;
}

function completionProvider() {
  return {
    provideCompletionItems(document, position) {
      if (!isAmbalangDocument(document)) return [];
      const fullSource = document.getText();
      const offset = document.offsetAt(position);
      const linePrefix = document.lineAt(position).text.slice(0, position.character);
      return core
        .provideSuggestions(linePrefix, linePrefix, fullSource, fullSource.slice(0, offset))
        .map(completionItem);
    },
  };
}

function hoverProvider() {
  return {
    provideHover(document, position) {
      if (!isAmbalangDocument(document)) return undefined;
      const offset = document.offsetAt(position);
      const context = core.syntaxContextAt(document.getText().slice(0, offset));
      if (context !== 'code' && context !== 'interpolation') return undefined;
      const range = document.getWordRangeAtPosition(position, /[A-Za-z_][A-Za-z0-9_]*/);
      if (!range) return undefined;
      const word = document.getText(range);
      const entry = core.findSyntax(word);
      if (entry) return new vscode.Hover(markdown(core.syntaxDoc(entry)), range);
      if (core.BUILTIN_FUNCTIONS.has(word)) return new vscode.Hover(markdown(`Fungsi bawaan \`${word}\`.`), range);
      if (core.BUILTIN_TYPES.has(word)) return new vscode.Hover(markdown(`Tipe bawaan \`${word}\`.`), range);
      if (core.KEYWORDS.has(word)) return new vscode.Hover(markdown(core.keywordDoc(word)), range);
      return undefined;
    },
  };
}

function signatureHelpProvider() {
  return {
    provideSignatureHelp(document, position) {
      if (!isAmbalangDocument(document)) return undefined;
      const info = core.provideSignatureHelp(document.getText(), document.offsetAt(position));
      if (!info) return undefined;
      const help = new vscode.SignatureHelp();
      help.activeSignature = info.activeSignature;
      help.activeParameter = info.activeParameter;
      help.signatures = info.signatures.map((signature) => {
        const item = new vscode.SignatureInformation(
          signature.label,
          markdown(signature.returnType ? `Baleni: \`${signature.returnType}\`` : undefined),
        );
        item.parameters = signature.parameters.map(
          (parameter) =>
            new vscode.ParameterInformation(parameter.label, markdown(parameter.documentation)),
        );
        return item;
      });
      return help;
    },
  };
}

function foldingProvider() {
  return {
    provideFoldingRanges(document) {
      if (!isAmbalangDocument(document)) return [];
      return core.foldingRanges(document.getText()).map(
        (range) =>
          new vscode.FoldingRange(
            range.startLine,
            range.endLine,
            range.kind === 'comment' ? vscode.FoldingRangeKind.Comment : vscode.FoldingRangeKind.Region,
          ),
      );
    },
  };
}

function codeActionProvider() {
  return {
    provideCodeActions(document, _range, context) {
      if (!isAmbalangDocument(document)) return [];
      const text = document.getText();
      const actions = [];
      for (const diagnostic of context.diagnostics || []) {
        const fixes = core.quickFixes(text, {
          line: diagnostic.range.start.line + 1,
          column: diagnostic.range.start.character + 1,
          message: diagnostic.message,
        });
        fixes.forEach((fix, index) => {
          const action = new vscode.CodeAction(fix.title, vscode.CodeActionKind.QuickFix);
          action.diagnostics = [diagnostic];
          action.isPreferred = index === 0;
          const edit = new vscode.WorkspaceEdit();
          for (const change of fix.edits) {
            edit.replace(
              document.uri,
              new vscode.Range(
                document.positionAt(change.start),
                document.positionAt(change.end),
              ),
              change.newText,
            );
          }
          action.edit = edit;
          actions.push(action);
        });
      }
      return actions;
    },
  };
}

function runFormatter(document) {
  return new Promise((resolve, reject) => {
    let child;
    try {
      child = spawn(compilerPath(), ['fmt', '-'], {
        cwd: directoryFor(document.uri.fsPath),
        shell: false,
        windowsHide: true,
        env: { ...process.env, NO_COLOR: '1' },
        stdio: ['pipe', 'pipe', 'pipe'],
      });
    } catch (error) {
      reject(error);
      return;
    }

    let stdout = '';
    let stderr = '';
    let settled = false;
    const resolveOnce = (value) => {
      if (!settled) {
        settled = true;
        resolve(value);
      }
    };
    const rejectOnce = (error) => {
      if (!settled) {
        settled = true;
        reject(error);
      }
    };

    child.once('error', rejectOnce);
    child.stdout.setEncoding('utf8');
    child.stderr.setEncoding('utf8');
    child.stdout.on('data', (chunk) => {
      stdout += chunk;
    });
    child.stderr.on('data', (chunk) => {
      if (stderr.length < MAX_STDERR_BYTES) {
        stderr += String(chunk).slice(0, MAX_STDERR_BYTES - stderr.length);
      }
    });
    child.once('close', (code) => {
      resolveOnce({ code: code === null ? 1 : code, stdout, stderr });
    });
    child.stdin.on('error', () => {});
    child.stdin.end(document.getText());
  });
}

async function formatDocumentEdits(document) {
  if (!isAmbalangDocument(document)) return [];
  try {
    const result = await runFormatter(document);
    if (result.code !== 0) {
      const message = result.stderr.trim() || 'formatter Ambalang gagal';
      void vscode.window.showErrorMessage(message);
      return [];
    }
    const source = document.getText();
    if (result.stdout === source) return [];
    return [
      vscode.TextEdit.replace(
        new vscode.Range(document.positionAt(0), document.positionAt(source.length)),
        result.stdout,
      ),
    ];
  } catch (error) {
    void vscode.window.showErrorMessage(
      `Formatter Ambalang gagal: ${error && error.message ? error.message : error}`,
    );
    return [];
  }
}

function formattingProvider() {
  return {
    provideDocumentFormattingEdits(document) {
      return formatDocumentEdits(document);
    },
  };
}

function symbolKindOf(kind) {
  const kinds = {
    class: vscode.SymbolKind.Class,
    enum: vscode.SymbolKind.Enum,
    type: vscode.SymbolKind.Interface,
    function: vscode.SymbolKind.Function,
    method: vscode.SymbolKind.Method,
    field: vscode.SymbolKind.Field,
    variable: vscode.SymbolKind.Variable,
  };
  return kinds[kind] || vscode.SymbolKind.Object;
}

function documentSymbolProvider() {
  return {
    provideDocumentSymbols(document) {
      if (!isAmbalangDocument(document)) return [];
      return core.documentSymbols(document.getText()).map((symbol) => {
        const line = document.lineAt(symbol.line);
        const range = new vscode.Range(symbol.line, 0, symbol.line, line.text.length);
        const selection = new vscode.Range(
          symbol.line,
          symbol.character,
          symbol.endLine,
          symbol.endCharacter,
        );
        return new vscode.DocumentSymbol(
          symbol.name,
          '',
          symbolKindOf(symbol.kind),
          range,
          selection,
        );
      });
    },
  };
}

function definitionProvider() {
  return {
    provideDefinition(document, position) {
      if (!isAmbalangDocument(document)) return undefined;
      const definitions = core.findDefinition(document.getText(), document.offsetAt(position));
      if (definitions.length === 0) return undefined;
      return definitions.map(
        (definition) =>
          new vscode.Location(
            document.uri,
            new vscode.Range(
              document.positionAt(definition.start),
              document.positionAt(definition.end),
            ),
          ),
      );
    },
  };
}

function highlightProvider() {
  return {
    provideDocumentHighlights(document, position) {
      if (!isAmbalangDocument(document)) return [];
      return core
        .documentHighlights(document.getText(), document.offsetAt(position))
        .map(
          (highlight) =>
            new vscode.DocumentHighlight(
              new vscode.Range(
                document.positionAt(highlight.start),
                document.positionAt(highlight.end),
              ),
              vscode.DocumentHighlightKind.Text,
            ),
        );
    },
  };
}

function documentLinkProvider() {
  return {
    provideDocumentLinks(document) {
      if (!isAmbalangDocument(document)) return [];
      const source = document.getText();
      const directory = path.dirname(document.uri.fsPath);
      const links = [];
      for (const spec of core.importSpecs(source)) {
        if (spec.path.startsWith('std/')) continue;
        let target = path.isAbsolute(spec.path) ? spec.path : path.resolve(directory, spec.path);
        if (!path.extname(target)) {
          target = fs.existsSync(`${target}.sirah`) ? `${target}.sirah` : `${target}.amb`;
        }
        if (!fs.existsSync(target)) continue;
        const link = new vscode.DocumentLink(
          new vscode.Range(document.positionAt(spec.start), document.positionAt(spec.end)),
          vscode.Uri.file(target),
        );
        link.tooltip = target;
        links.push(link);
      }
      return links;
    },
  };
}

function renameProvider() {
  return {
    prepareRename(document, position) {
      if (!isAmbalangDocument(document)) return undefined;
      const text = document.getText();
      const offset = document.offsetAt(position);
      const word = core.wordAtOffset(text, offset);
      if (!word) throw new Error('ora ana simbol ing posisi iki');
      const check = core.renameAt(text, offset, word.word);
      if (check.error) throw new Error(check.error);
      return {
        range: new vscode.Range(document.positionAt(word.start), document.positionAt(word.end)),
        placeholder: word.word,
      };
    },
    provideRenameEdits(document, position, newName) {
      if (!isAmbalangDocument(document)) return undefined;
      const result = core.renameAt(document.getText(), document.offsetAt(position), newName);
      if (result.error) throw new Error(result.error);
      const edit = new vscode.WorkspaceEdit();
      for (const change of result.edits) {
        edit.replace(
          document.uri,
          new vscode.Range(document.positionAt(change.start), document.positionAt(change.end)),
          change.newText,
        );
      }
      return edit;
    },
  };
}

function normalizeFile(value) {
  const resolved = path.resolve(String(value)).replace(/\\/g, '/');
  return process.platform === 'win32' ? resolved.toLowerCase() : resolved;
}

function remapPath(file, originalFile, tempFile) {
  if (!file) return originalFile;
  if (!tempFile) return file;
  try {
    if (normalizeFile(file) === normalizeFile(tempFile)) return originalFile;
  } catch {
    // Biarkan VS Code memeriksa output path compiler.
  }
  return file;
}

function directoryFor(fileName) {
  if (fileName && path.isAbsolute(fileName)) return path.dirname(fileName);
  const folder = vscode.workspace.workspaceFolders && vscode.workspace.workspaceFolders[0];
  return folder ? folder.uri.fsPath : process.cwd();
}

function targetUriFor(item, originalUri, originalFile) {
  const file = item.file || originalFile;
  if (!file) return originalUri;
  const raw = String(file);
  const resolved = path.isAbsolute(raw) ? raw : path.resolve(directoryFor(originalFile), raw);
  return vscode.Uri.file(resolved);
}

function originalDocumentRange(item, document) {
  const maxLine = Math.max(0, document.lineCount - 1);
  const lineIndex = Math.min(Math.max(0, item.line - 1), maxLine);
  const line = document.lineAt(lineIndex);
  const range = core.diagnosticRange(item, line.text, lineIndex);
  return new vscode.Range(
    range.start.line,
    range.start.character,
    range.end.line,
    range.end.character,
  );
}

function diagnosticFor(item, originalUri, targetUri, originalDocument) {
  let range;
  if (targetUri.toString() === originalUri.toString() && originalDocument) {
    range = originalDocumentRange(item, originalDocument);
  } else {
    const line = Math.max(0, item.line - 1);
    const character = Math.max(0, item.column - 1);
    range = new vscode.Range(line, character, line, character + 1);
  }
  const diagnostic = new vscode.Diagnostic(range, item.message || 'Ambalang error', vscode.DiagnosticSeverity.Error);
  diagnostic.source = 'ambalang';
  return diagnostic;
}

function clearDocumentDiagnostics(diagnosticCollection, state, originalUri) {
  for (const targetUri of state.published || []) diagnosticCollection.delete(targetUri);
  diagnosticCollection.delete(originalUri);
  state.published = [];
}

function publishDocumentDiagnostics(diagnosticCollection, state, originalUri, originalDocument, items) {
  for (const targetUri of state.published || []) diagnosticCollection.delete(targetUri);
  diagnosticCollection.delete(originalUri);

  const originalFile = originalUri.scheme === 'file' ? originalUri.fsPath : '';
  const originalKey = originalUri.toString();
  const outputs = new Map();

  for (const item of items) {
    const targetUri = targetUriFor(item, originalUri, originalFile);
    const diagnostic = diagnosticFor(item, originalUri, targetUri, originalDocument);
    const targetKey = targetUri.toString();
    if (!outputs.has(targetKey)) outputs.set(targetKey, { targetUri, diagnostics: [] });
    outputs.get(targetKey).diagnostics.push(diagnostic);
  }

  const originalOutput = outputs.get(originalKey);
  diagnosticCollection.set(originalUri, originalOutput ? originalOutput.diagnostics : []);
  for (const [targetKey, output] of outputs) {
    if (targetKey !== originalKey) diagnosticCollection.set(output.targetUri, output.diagnostics);
  }
  state.published = [...outputs.values()].map((output) => output.targetUri);
  if (!state.published.some((targetUri) => targetUri.toString() === originalKey)) state.published.push(originalUri);
}

function firstErrorMessage(stderr) {
  const lines = stderr.trim().split('\n');
  const errorLine = lines.find((line) => line.includes('error:')) || lines[0];
  if (!errorLine) return 'Ambalang checking failed';
  return errorLine.replace(/^.*?error:\s*/, '').trim() || 'Ambalang error';
}

async function checkDocument(document, diagnosticCollection, documentState) {
  if (!isAmbalangDocument(document)) return;
  const key = documentKey(document);
  const state = stateFor(documentState, key);

  if (!diagnosticsEnabled()) {
    clearDocumentDiagnostics(diagnosticCollection, state, document.uri);
    return;
  }
  if (state.timer) {
    clearTimeout(state.timer);
    state.timer = null;
  }

  state.version += 1;
  const runVersion = state.version;
  cancelChild(state);

  const originalFile = originalPath(document);
  let checkPath = originalFile;
  let tempFile = null;
  let temporaryDirectory = null;

  try {
    if (document.isDirty) {
      const directory = path.dirname(originalFile);
      const extension = path.extname(originalFile) === '.sirah' ? '.sirah' : '.amb';
      const stem = `.ambalang-vscode-${process.pid}-${Date.now()}-${tempCounter++}`;
      const source = document.getText();
      let created = false;

      if (directory) {
        const candidate = path.join(directory, `${stem}${extension}`);
        try {
          await fsp.writeFile(candidate, source, { encoding: 'utf8', flag: 'wx' });
          tempFile = candidate;
          checkPath = candidate;
          created = true;
        } catch {
          // Fall back to OS temp; relative imports may need attention.
        }
      }
      if (!created) {
        temporaryDirectory = await fsp.mkdtemp(path.join(os.tmpdir(), 'ambalang-vscode-'));
        tempFile = path.join(temporaryDirectory, `document${extension}`);
        checkPath = tempFile;
        await fsp.writeFile(tempFile, source, 'utf8');
      }
    }

    const result = await runCompilerTracked(checkPath, directoryFor(originalFile), state);
    if (state.version !== runVersion || document.isClosed) return;

    const stderr = stripAnsi(result.stderr || '');
    const parsed = core.parseDiagnostics(stderr, originalFile, tempFile || undefined);
    const diagnosticItems = parsed.length > 0
      ? parsed
      : result.code === 0
        ? []
        : [{ file: originalFile, line: 1, column: 1, message: firstErrorMessage(stderr) }];

    // `parseDiagnostics` memetakan temp→original; `remapPath` mbantu path
    // output relatif/canonical sing ditemokake dening renderer compiler.
    const items = diagnosticItems.map((item) => ({
      ...item,
      file: remapPath(item.file, originalFile, tempFile || undefined) || originalFile,
    }));
    publishDocumentDiagnostics(diagnosticCollection, state, document.uri, document, items);
    state.warned = false;
  } catch (error) {
    if (state.version !== runVersion || document.isClosed) return;
    clearDocumentDiagnostics(diagnosticCollection, state, document.uri);
    const message = error && error.code === 'ENOENT'
      ? `Ambalang compiler '${compilerPath()}' ora ditemokake. Setel ambalang.compilerPath.`
      : `Ambalang checking failed: ${error.message || error}`;
    if (!state.warned) {
      state.warned = true;
      void vscode.window.showWarningMessage(message);
    }
  } finally {
    if (tempFile) {
      try { await fsp.unlink(tempFile); } catch { /* sudah dihapus */ }
    }
    if (temporaryDirectory) {
      try { await fsp.rmdir(temporaryDirectory); } catch { /* sudah dihapus */ }
    }
  }
}

function scheduleCheck(document, diagnosticCollection, documentState, delayMs = CHECK_DEBOUNCE_MS) {
  if (!isAmbalangDocument(document)) return;
  const key = documentKey(document);
  const state = stateFor(documentState, key);

  if (!diagnosticsEnabled()) {
    clearDocumentDiagnostics(diagnosticCollection, state, document.uri);
    return;
  }
  if (state.timer) clearTimeout(state.timer);
  state.version += 1;
  cancelChild(state);
  state.timer = setTimeout(() => {
    state.timer = null;
    void checkDocument(document, diagnosticCollection, documentState);
  }, delayMs);
}

function closeDocument(document, diagnosticCollection, documentState) {
  if (!isAmbalangDocument(document)) return;
  const key = documentKey(document);
  const state = documentState.get(key);
  if (state) {
    state.version += 1;
    if (state.timer) clearTimeout(state.timer);
    cancelChild(state);
    clearDocumentDiagnostics(diagnosticCollection, state, document.uri);
    documentState.delete(key);
  } else {
    diagnosticCollection.delete(document.uri);
  }
}

function activate(context) {
  const diagnosticCollection = vscode.languages.createDiagnosticCollection(LANGUAGE_ID);
  const documentState = new Map();
  context.subscriptions.push(diagnosticCollection);

  context.subscriptions.push(
    vscode.languages.registerCompletionItemProvider(
      { language: LANGUAGE_ID, scheme: 'file' },
      completionProvider(),
      '.',
      '_',
      '{',
      'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm',
      'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z',
    ),
  );
  context.subscriptions.push(vscode.languages.registerHoverProvider({ language: LANGUAGE_ID }, hoverProvider()));
  context.subscriptions.push(
    vscode.languages.registerSignatureHelpProvider(
      { language: LANGUAGE_ID, scheme: 'file' },
      signatureHelpProvider(),
      '(',
      ',',
    ),
    vscode.languages.registerFoldingRangeProvider(
      { language: LANGUAGE_ID, scheme: 'file' },
      foldingProvider(),
    ),
    vscode.languages.registerDocumentSymbolProvider(
      { language: LANGUAGE_ID, scheme: 'file' },
      documentSymbolProvider(),
    ),
    vscode.languages.registerDefinitionProvider(
      { language: LANGUAGE_ID, scheme: 'file' },
      definitionProvider(),
    ),
    vscode.languages.registerDocumentHighlightProvider(
      { language: LANGUAGE_ID, scheme: 'file' },
      highlightProvider(),
    ),
    vscode.languages.registerDocumentLinkProvider(
      { language: LANGUAGE_ID, scheme: 'file' },
      documentLinkProvider(),
    ),
    vscode.languages.registerRenameProvider(
      { language: LANGUAGE_ID, scheme: 'file' },
      renameProvider(),
    ),
    vscode.languages.registerCodeActionsProvider(
      { language: LANGUAGE_ID, scheme: 'file' },
      codeActionProvider(),
      { providedCodeActionKinds: [vscode.CodeActionKind.QuickFix] },
    ),
    vscode.languages.registerDocumentFormattingEditProvider(
      { language: LANGUAGE_ID, scheme: 'file' },
      formattingProvider(),
    ),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('ambalang.checkDocument', () => {
      const document = vscode.window.activeTextEditor && vscode.window.activeTextEditor.document;
      if (document) void checkDocument(document, diagnosticCollection, documentState);
    }),
    vscode.commands.registerCommand('ambalang.clearDiagnostics', () => {
      diagnosticCollection.clear();
      for (const state of documentState.values()) state.published = [];
    }),
  );

  context.subscriptions.push(
    vscode.debug.registerDebugConfigurationProvider('ambalang', {
      resolveDebugConfiguration(_folder, config) {
        const resolved = config || {};
        if (!resolved.program) {
          const editor = vscode.window.activeTextEditor;
          if (editor) resolved.program = editor.document.uri.fsPath;
        }
        if (!resolved.program) {
          void vscode.window.showErrorMessage('Pilih berkas .amb sing arep di-debug.');
          return undefined;
        }
        return resolved;
      },
    }),
    vscode.debug.registerDebugAdapterDescriptorFactory('ambalang', {
      createDebugAdapterDescriptor() {
        return new vscode.DebugAdapterInlineImplementation(
          new AmbalangDebugSession({ compilerPath: compilerPath() }),
        );
      },
    }),
  );

  context.subscriptions.push(
    vscode.workspace.onDidOpenTextDocument((document) => scheduleCheck(document, diagnosticCollection, documentState, 0)),
    vscode.workspace.onDidChangeTextDocument((event) => {
      if (diagnosticsOnType()) scheduleCheck(event.document, diagnosticCollection, documentState);
    }),
    vscode.workspace.onDidSaveTextDocument((document) => scheduleCheck(document, diagnosticCollection, documentState, 0)),
    vscode.workspace.onWillSaveTextDocument((event) => {
      if (!isAmbalangDocument(event.document)) return;
      if (!configuration().get('format.onSave', false)) return;
      event.waitUntil(formatDocumentEdits(event.document));
    }),
    vscode.workspace.onDidCloseTextDocument((document) => closeDocument(document, diagnosticCollection, documentState)),
    vscode.workspace.onDidChangeConfiguration((event) => {
      if (!event.affectsConfiguration('ambalang')) return;
      if (!diagnosticsEnabled()) diagnosticCollection.clear();
      for (const state of documentState.values()) state.warned = false;
      for (const document of vscode.workspace.textDocuments) scheduleCheck(document, diagnosticCollection, documentState, 0);
    }),
  );

  for (const document of vscode.workspace.textDocuments) scheduleCheck(document, diagnosticCollection, documentState, 0);
}

function deactivate() {}

module.exports = { activate, deactivate };
module.exports._test = { kindOf, remapPath, runCompilerTracked };
