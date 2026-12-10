'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const core = require('../extension-core');

function parseToml(text) {
  const result = {};
  for (const rawLine of text.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line || line.startsWith('#') || line.startsWith('[')) continue;
    const index = line.indexOf('=');
    if (index === -1) continue;
    const key = line.slice(0, index).trim();
    let value = line.slice(index + 1).trim();
    if (value.startsWith('"') && value.endsWith('"')) value = value.slice(1, -1).replace(/\\"/g, '"');
    result[key] = value;
  }
  return result;
}

function repoRoot() {
  return path.resolve(__dirname, '..', '..', '..');
}

test('syntax-data covers every unique syntax branch and canonical keyword/builtin', () => {
  const root = repoRoot();
  const tomlFiles = [];
  const walk = (directory) => {
    for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
      const target = path.join(directory, entry.name);
      if (entry.isDirectory()) walk(target);
      else if (entry.name.endsWith('.toml')) tomlFiles.push(target);
    }
  };
  walk(path.join(root, 'sintaks'));

  const branches = tomlFiles.map((file) => ({
    file,
    data: parseToml(fs.readFileSync(file, 'utf8')),
  }));
  const names = branches.map((branch) => branch.data.nama).filter(Boolean);
  assert.equal(new Set(names).size, names.length, 'nama syntax dobel');
  assert.equal(core.SYNTAX_ENTRIES.length, names.length);

  const actualNames = new Set(core.SYNTAX_ENTRIES.map((entry) => entry.nama));
  for (const name of names) assert(actualNames.has(name), `missing ${name}`);

  for (const { file, data } of branches) {
    const entry = core.SYNTAX_ENTRIES.find((candidate) => candidate.nama === data.nama);
    assert(entry, `missing ${data.nama}`);
    for (const field of ['kategori', 'jenis', 'status', 'fungsi', 'conto']) {
      assert.equal(entry[field], data[field] || '', `${data.nama}.${field}`);
    }
    assert.equal(entry.kanonik, data.kanonik || null, `${data.nama}.kanonik`);
    const relative = path.relative(path.join(root, 'sintaks'), file).replace(/\\/g, '/');
    assert.equal(entry.path, `sintaks/${relative}`, `${data.nama}.path`);
  }

  // Sumber `lang.rs`, sama seperti test repo.
  const lang = fs.readFileSync(path.join(root, 'src/lang.rs'), 'utf8');
  const section = (start, end) => lang.slice(lang.indexOf(start), lang.indexOf(end, lang.indexOf(start)));
  const quoted = (text) => [...text.matchAll(/"([^"]+)"/g)].map((match) => match[1]);
  const keywords = quoted(section('pub fn is_keyword', 'pub fn is_builtin_function'));
  const builtins = quoted(section('pub fn is_builtin_function', 'pub fn is_builtin_type_name'));
  for (const name of keywords) assert(core.KEYWORDS.has(name), `keyword ${name}`);
  for (const name of builtins) assert(core.BUILTIN_FUNCTIONS.has(name), `builtin ${name}`);
  for (const name of core.BUILTIN_TYPES) assert(lang.includes(`"${name}"`), `type ${name}`);
});

test('smart base completions include snippets, keyword, builtins, types and local symbols', () => {
  const source = `
    golongan Kewan {
      umum muwani jeneng: teks = "";
      umum gawe suara(): teks { balek iki.jeneng; }
    }
    muwani k = anyar Kewan();
    gawe kerja() { }
  `;
  const items = core.provideSuggestions('', '', source, '');
  const labels = new Set(items.map((item) => item.label));
  assert(labels.has('muwani'));
  assert(labels.has('golongan'));
  assert(labels.has('nek — if'));
  assert(labels.has('omong'));
  assert(labels.has('trim'));
  assert(labels.has('angka'));
  assert(labels.has('kerja'));
  assert(labels.has('Kewan'));
  assert(labels.has('k'));
  const snippet = items.find((item) => item.label === 'nek — if');
  assert(snippet.isSnippet);
  assert(snippet.insertText.includes('${1:kondisi}'));
});

test('proposed, rejected and duplicate syntax are not suggested as keyword', () => {
  const items = core.provideSuggestions('', '', '', '');
  for (const name of ['mleyot', 'ndableg', 'kicep', 'kontol', 'memek', 'mblegedes']) {
    const entry = core.SYNTAX_ENTRIES.find((candidate) => candidate.nama === name);
    assert(entry, name);
    assert.notEqual(entry.status, 'implemented');
    assert(!items.some((item) => item.label === name || item.insertText === name), name);
  }
});

test('dot completion returns document fields/methods/modules but not random keyword noise', () => {
  const source = `
    gawe "std/json.amb" minangka json;
    golongan K { umum muwani jeneng; umum gawe suara() { } }
    muwani k = anyar K();
    k.
  `;
  const items = core.provideSuggestions('k.', 'k.', source, source);
  const labels = new Set(items.map((item) => item.label));
  assert(labels.has('jeneng'));
  assert(labels.has('suara'));
  assert(labels.has('json'));
  assert(labels.has('iki'));
  assert(!labels.has('muwani'), 'base keyword muncul ing member mode');
  assert(!labels.has('nek — if'));
});

test('comments and strings suppress suggestions', () => {
  assert.deepEqual(core.provideSuggestions('', '', '', '// muwani'), []);
  assert.deepEqual(core.provideSuggestions('', '', '', '/* muwani'), []);
  assert.deepEqual(core.provideSuggestions('', '', '', '"muwani'), []);
});

test('diagnostic parser maps locations, Windows drive letters, rendered output and temp paths', () => {
  const output = [
    'error: C:\\tmp\\a.amb:3:4: kedalaman sintaks',
    ' 3 | muwani',
    '   | ^',
    '',
  ].join('\n');
  const parsed = core.parseDiagnostics(output, 'C:\\tmp\\a.amb', 'C:\\tmp\\temp.amb');
  assert.equal(parsed.length, 1);
  assert.deepEqual(
    { file: parsed[0].file, line: parsed[0].line, column: parsed[0].column, message: parsed[0].message },
    { file: 'C:\\tmp\\a.amb', line: 3, column: 4, message: 'kedalaman sintaks' },
  );

  const temp = core.parseDiagnostics('error: /tmp/.tmp.amb:1:2: bad', '/tmp/a.amb', '/tmp/.tmp.amb');
  assert.equal(temp[0].file, '/tmp/a.amb');
  const pathOnly = core.parseDiagnostics('error: /tmp/a.amb: rusak', '/tmp/a.amb');
  assert.equal(pathOnly[0].message, 'rusak');
});

test('findSyntax + hover metadata expose function, kanonik, example and status', () => {
  const entry = core.findSyntax('kontol') || core.findSyntax('coli');
  assert(entry);
  const doc = core.syntaxDoc(entry);
  assert(doc.includes(entry.fungsi));
  assert(doc.includes('Conto'));
  assert(doc.includes('Kategori'));
});

test('snippets are valid for implemented syntax and explain themselves accurately', () => {
  assert(!core.SNIPPETS.some((snippet) => snippet.insertText.includes('nalika kondisi {')));
  const nalika = core.SNIPPETS.find((snippet) => snippet.filterText === 'nalika' || snippet.insertText.startsWith('nalika'));
  assert(nalika, 'nalika match-case snippet');
  assert(!nalika.label.includes('loop'));

  const ifSnippet = core.provideSuggestions('', '', '', '').find((item) => item.label === 'nek — if');
  assert(ifSnippet);
  assert.equal(ifSnippet.documentation, ifSnippet.detail);
  assert.notEqual(ifSnippet.documentation, ifSnippet.insertText);
});

test('document symbols ignore comments and strings', () => {
  const source = `
    muwani nyata = 1;
    muwani s = "gawe palsu() {} muwani string_palsu = 1;";
    muwani t = 'gawe "x.amb" minangka string_modul;';
    // muwani komentar_palsu = 1; gawe "x.amb" minangka komentar_modul;
    /* gawe fungsi_palsu() { } muwani blok_palsu = 1; gawe "x.amb" minangka blok_modul; */
    # muwani hash_palsu = 1;
  `;
  const items = core.provideSuggestions('', '', source, source);
  const labels = new Set(items.map((item) => item.label));
  assert(labels.has('nyata'));
  assert(labels.has('s'));
  assert(labels.has('t'));
  assert(!labels.has('palsu'));
  assert(!labels.has('string_palsu'));
  assert(!labels.has('fungsi_palsu'));
  assert(!labels.has('blok_palsu'));
  assert(!labels.has('komentar_palsu'));
  assert(!labels.has('hash_palsu'));
  assert(!labels.has('string_modul'));
  assert(!labels.has('komentar_modul'));
  assert(!labels.has('blok_modul'));
});

test('completion works inside string interpolation but not inside string literals', () => {
  const plain = 'omong("Halo ${na';
  const source = 'muwani nama = "x";\nmuwani nomor = 1;\n' + plain;
  const items = core.provideSuggestions(plain, plain, source, source);
  const labels = new Set(items.map((item) => item.label));
  assert(labels.has('nama'));
  assert(labels.has('nomor'));
  assert(labels.has('trim'));

  const literal = 'omong("Halo na';
  assert.deepEqual(core.provideSuggestions(literal, literal, source, literal), []);
});

test('member completion follows the receiver class and inheritance', () => {
  const source = `
    golongan Induk { umum gawe info() { } }
    golongan A warisan Induk { umum muwani jeneng; umum gawe suara() { } }
    golongan B { umum muwani warna; umum gawe swara() { } }
    muwani a = anyar A();
    a.
  `;
  const linePrefix = 'a.';
  const labels = new Set(
    core.provideSuggestions(linePrefix, linePrefix, source, source).map((item) => item.label),
  );
  assert(labels.has('jeneng'));
  assert(labels.has('suara'));
  assert(labels.has('info'));
  assert(!labels.has('warna'));
  assert(!labels.has('swara'));
});

test('member completion resolves iki and turunan inside class bodies', () => {
  const source = [
    'golongan Induk { umum gawe info() { } }',
    'golongan Anak warisan Induk {',
    '  umum muwani warna;',
    '  umum gawe uji() {',
    '    iki.',
  ].join('\n');
  const linePrefix = 'iki.';
  const labels = new Set(
    core.provideSuggestions(linePrefix, linePrefix, source, source).map((item) => item.label),
  );
  assert(labels.has('warna'));
  assert(labels.has('uji'));
  assert(labels.has('info'));

  const parentPrefix = 'turunan.';
  const parentLabels = new Set(
    core.provideSuggestions(parentPrefix, parentPrefix, source, source).map((item) => item.label),
  );
  assert(parentLabels.has('info'));
  assert(!parentLabels.has('warna'));
});

test('decimal literals do not trigger member completion', () => {
  const linePrefix = 'muwani x = 1.';
  const items = core.provideSuggestions(linePrefix, linePrefix, linePrefix, linePrefix);
  assert(items.some((item) => item.label === 'nek — if'), 'base completions stay active');
});

test('member completion works inside string interpolation', () => {
  const source = [
    'golongan K { umum muwani jeneng; umum gawe suara() { } }',
    'muwani k = anyar K();',
    'omong("${k.',
  ].join('\n');
  const linePrefix = source.split('\n').pop();
  const items = core.provideSuggestions(linePrefix, linePrefix, source, source);
  const labels = new Set(items.map((item) => item.label));
  assert(labels.has('jeneng'));
  assert(labels.has('suara'));
});

test('call context tracks nested calls, collections, strings and comments', () => {
  const outer = 'tambah(1, [2, 3], ';
  const outerCtx = core.callContextAt(outer, outer.length);
  assert.equal(outerCtx.name, 'tambah');
  assert.equal(outerCtx.activeParameter, 2);

  const nested = 'luar(ing(1, 2), ';
  const nestedCtx = core.callContextAt(nested, nested.length);
  assert.equal(nestedCtx.name, 'luar');
  assert.equal(nestedCtx.activeParameter, 1);

  const stringArg = 'foo("a,b", ';
  assert.equal(core.callContextAt(stringArg, stringArg.length).activeParameter, 1);

  const commentArg = 'foo(1 /* , */, ';
  assert.equal(core.callContextAt(commentArg, commentArg.length).activeParameter, 1);

  assert.equal(core.callContextAt('foo(1)', 6), null);
});

test('signature help exposes document function parameters and clamps variadics', () => {
  const source = [
    'gawe tambah(a: angka, b: angka = 2, ...liyane: teks): angka {',
    '  balek a + b;',
    '}',
    'muwani x = tambah(1, ',
  ].join('\n');
  const help = core.provideSignatureHelp(source, source.length);
  assert(help);
  assert.equal(
    help.signatures[0].label,
    'tambah(a: angka, b: angka = 2, ...liyane: teks): angka',
  );
  assert.equal(help.signatures[0].parameters.length, 3);
  assert.equal(help.activeParameter, 1);

  const variadic = source + '2, 3, 4, ';
  const variadicHelp = core.provideSignatureHelp(variadic, variadic.length);
  assert.equal(variadicHelp.activeParameter, 2);

  const unknown = 'ora_ana(1, ';
  assert.equal(core.provideSignatureHelp(unknown, unknown.length), null);
});

test('document symbols outline classes, members, functions and top-level variables', () => {
  const source = [
    '// golongan Palsu { }',
    'golongan K {',
    '  umum muwani jeneng: teks;',
    '  umum gawe suara(): teks {',
    '    muwani lokal = 1;',
    '    balek iki.jeneng;',
    '  }',
    '}',
    'gawe kerja() {',
    '  muwani liyane = 2;',
    '}',
    'muwani ndhuwur = 1;',
  ].join('\n');
  const symbols = core.documentSymbols(source);
  const byName = new Map(symbols.map((symbol) => [symbol.name, symbol]));
  assert.equal(byName.get('K').kind, 'class');
  assert.equal(byName.get('jeneng').kind, 'field');
  assert.equal(byName.get('suara').kind, 'method');
  assert.equal(byName.get('kerja').kind, 'function');
  assert.equal(byName.get('ndhuwur').kind, 'variable');
  assert(!byName.has('Palsu'));
  assert(!byName.has('lokal'));
  assert(!byName.has('liyane'));
});

test('folding ranges cover brace blocks, block comments and line comment runs', () => {
  const text = [
    'golongan K {',
    '  gawe f() {',
    '    omong("x");',
    '  }',
    '}',
    '/* a',
    ' b',
    ' c */',
    '// siji',
    '// loro',
    '',
  ].join('\n');
  const ranges = core.foldingRanges(text);
  const has = (startLine, endLine) =>
    ranges.some((range) => range.startLine === startLine && range.endLine === endLine);
  assert(has(0, 3), 'class block');
  assert(has(1, 2), 'method block');
  assert(has(5, 7), 'block comment');
  assert(has(8, 9), 'line comment run');
});

test('quick fixes suggest similar symbols and rename duplicates', () => {
  const unknown = 'muwani total = 1;\nomong(totl);\n';
  const unknownFixes = core.quickFixes(unknown, {
    line: 2,
    column: 6,
    message: "variabel 'totl' ora ditemokake",
  });
  const rename = unknownFixes.find((fix) => fix.title.includes("dadi 'total'"));
  assert(rename);
  assert.deepEqual(rename.edits, [{ start: 24, end: 28, newText: 'total' }]);

  const duplicate = 'muwani x = 1;\nmuwani x = 2;\n';
  const duplicateFixes = core.quickFixes(duplicate, {
    line: 2,
    column: 8,
    message: "variabel 'x' dobel ing scope iki",
  });
  const renamed = duplicateFixes.find((fix) => fix.title.includes("dadi 'x2'"));
  assert(renamed);
  assert.equal(renamed.edits[0].newText, 'x2');

  const typed = 'golongan Kewan { }\nmuwani k: Kewam = anyar Kewan();\n';
  const typeFixes = core.quickFixes(typed, {
    line: 2,
    column: 11,
    message: "tipe 'Kewam' ora dingerteni",
  });
  assert(typeFixes.some((fix) => fix.title.includes("dadi 'Kewan'")));
});

test('quick fixes repair unclosed blocks and comments, and stay quiet otherwise', () => {
  const block = 'nek iyo {\n    omong(1);\n';
  const blockFixes = core.quickFixes(block, {
    line: 3,
    column: 1,
    message: 'blok ora ditutup',
  });
  assert(blockFixes.some((fix) => fix.edits[0].newText.includes('}')));

  const comment = 'omong(1);\n/* durung';
  const commentFixes = core.quickFixes(comment, {
    line: 2,
    column: 1,
    message: 'komentar blok ora ditutup',
  });
  assert(commentFixes.some((fix) => fix.edits[0].newText === '*/'));

  assert.deepEqual(
    core.quickFixes('omong(1);\n', { line: 1, column: 1, message: 'ekspresi ora valid' }),
    [],
  );
});

test('definitions and highlights resolve document symbols and skip strings/comments', () => {
  const source = [
    'gawe tambah(a: angka): angka {',
    '  balek a + 1;',
    '}',
    'muwani hasil = tambah(2);',
    '// tambah(99)',
    'omong("tambah");',
  ].join('\n');
  const call = source.indexOf('tambah', source.indexOf('= tambah') + 2);
  const definitions = core.findDefinition(source, call);
  assert.equal(definitions.length, 1);
  assert.equal(definitions[0].name, 'tambah');
  assert.equal(definitions[0].start, source.indexOf('tambah'));
  const highlights = core.documentHighlights(source, call);
  assert.equal(highlights.length, 2);
  assert.deepEqual(
    highlights.map((item) => source.slice(item.start, item.end)),
    ['tambah', 'tambah'],
  );
});

test('import specs expose quoted module paths with exact offsets', () => {
  const source = [
    'impor "lib/kotak.amb" minangka kotak;',
    '// impor "palsu.amb"',
    'gawe "std/json.amb" minangka json;',
  ].join('\n');
  const specs = core.importSpecs(source);
  assert.deepEqual(
    specs.map((item) => item.path),
    ['lib/kotak.amb', 'std/json.amb'],
  );
  assert.equal(source.slice(specs[0].start, specs[0].end), 'lib/kotak.amb');
  assert.equal(source.slice(specs[1].start, specs[1].end), 'std/json.amb');
});

test('rename is conservative and refuses unsafe occurrences', () => {
  const source = 'muwani total = 1;\nomong(total);\n';
  const offset = source.indexOf('total');
  const result = core.renameAt(source, offset, 'jumlah');
  assert(!result.error, result.error);
  assert.equal(result.placeholder, 'total');
  assert.equal(result.edits.length, 2);
  assert(result.edits.every((edit) => edit.newText === 'jumlah'));

  assert(core.renameAt(source, offset, 'nek').error);

  const objectKey = 'muwani x = 1;\nmuwani o = {x: 2};\nomong(x);\n';
  assert(core.renameAt(objectKey, objectKey.indexOf('x'), 'y').error.includes('kunci'));

  const member = 'muwani x = 1;\nmuwani o = {};\no.x = 2;\nomong(x);\n';
  assert(core.renameAt(member, member.indexOf('x'), 'y').error.includes('anggota'));

  const shadowed = 'muwani x = 1;\n{\n  muwani x = 2;\n  omong(x);\n}\n';
  assert(core.renameAt(shadowed, shadowed.indexOf('x'), 'y').error.includes('scope'));
});

test('diagnostic ranges prefer the quoted offending token and stay inside the line', () => {
  const diag = { line: 2, column: 5, message: "variabel 'jeneng' ora ditemokake" };
  const lineText = '  muwani jeneng = 1;';
  assert.deepEqual(core.diagnosticRange(diag, lineText, 1), {
    start: { line: 1, character: 9 },
    end: { line: 1, character: 15 },
  });

  const fallback = core.diagnosticRange(
    { line: 1, column: 12, message: 'ekspresi ora valid' },
    'muwani x = ;',
    0,
  );
  assert.deepEqual(fallback, {
    start: { line: 0, character: 11 },
    end: { line: 0, character: 12 },
  });

  const clamped = core.diagnosticRange({ line: 9, column: 99, message: 'rusak' }, 'omong()', 3);
  assert.deepEqual(clamped, {
    start: { line: 3, character: 7 },
    end: { line: 3, character: 7 },
  });
});

test('diagnostic parser recognizes Windows path-only errors', () => {
  const parsed = core.parseDiagnostics(String.raw`error: C:\tmp\a.amb: rusak`, String.raw`C:\tmp\a.amb`);
  assert.equal(parsed.length, 1);
  assert.equal(parsed[0].file, String.raw`C:\tmp\a.amb`);
  assert.equal(parsed[0].message, 'rusak');
  assert.equal(parsed[0].line, 1);
  assert.equal(parsed[0].column, 1);
});

test('TextMate grammar exposes complete Ambalang token groups and ellipsis', () => {
  const root = repoRoot();
  const grammar = JSON.parse(fs.readFileSync(path.join(root, 'grammars/ambalang/syntaxes/ambalang.tmLanguage.json'), 'utf8'));
  const source = JSON.stringify(grammar);
  for (const name of core.KEYWORDS) assert(source.includes(name), `keyword ${name}`);
  for (const name of core.BUILTIN_FUNCTIONS) assert(source.includes(name), `builtin ${name}`);
  for (const name of core.BUILTIN_TYPES) assert(source.includes(name), `type ${name}`);
  const operatorSource = grammar.repository.operators.patterns.map((pattern) => pattern.match).join('\n');
  assert(operatorSource.includes('\\.\\.\\.'), 'ellipsis operator');
  assert(source.includes('keyword.operator.ambalang'));
});
