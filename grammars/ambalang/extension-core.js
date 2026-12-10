'use strict';

const SYNTAX_DATA = require('./syntax-data.json');

const KEYWORDS = new Set(SYNTAX_DATA.keywords);
const BUILTIN_FUNCTIONS = new Set(SYNTAX_DATA.builtins);
const BUILTIN_TYPES = new Set(SYNTAX_DATA.types);
const SYNTAX_ENTRIES = SYNTAX_DATA.syntax;

const SNIPPETS = [
  {
    label: 'muwani — variable mutable',
    insertText: 'muwani ${1:nama} = ${2:nilai};',
    detail: 'Deklarasi variabel mutable',
  },
  {
    label: 'saklek — variable immutable',
    insertText: 'saklek ${1:nama} = ${2:nilai};',
    detail: 'Deklarasi variabel immutable',
  },
  {
    label: 'deklarasi singkat',
    insertText: '${1:nama} := ${2:nilai};',
    detail: 'Deklarasi variabel mutable singkat',
  },
  {
    label: 'gawe fungsi',
    insertText:
      'gawe ${1:nama}(${2:param}: ${3:angka}): ${4:angka} {\n\t${0}\n}',
    detail: 'Fungsi kanthi parameter lan jeneng balik',
  },
  {
    label: 'gawe fungsi sederhana',
    insertText: 'gawe ${1:nama}() {\n\t${0}\n}',
    detail: 'Fungsi tanpa parameter',
  },
  {
    label: 'lambda',
    insertText: 'gawe (${1:x}) {\n\tbalek ${1:x};\n}',
    detail: 'Fungsi anonim',
  },
  {
    label: 'barengan gawe',
    insertText: 'barengan gawe ${1:nama}() {\n\t${0}\n}',
    detail: 'Fungsi async',
  },
  {
    label: 'enteni',
    insertText: 'enteni ${1:promise}',
    detail: 'Tunggu janji/promise',
  },
  {
    label: 'golongan',
    insertText:
      'golongan ${1:NamaKelas} {\n\tumum muwani ${2:jeneng}: teks = ${3:""};\n\n\tumum gawe anyar() {\n\t\t${0}\n\t}\n}',
    detail: 'Kelas',
  },
  {
    label: 'kelas warisan',
    insertText:
      'golongan ${1:Anak} warisan ${2:Induk} {\n\tumum gawe anyar() {\n\t\tturunan();\n\t\t${0}\n\t}\n}',
    detail: 'Kelas kanthi warisan',
  },
  {
    label: 'pilihan enum',
    insertText: 'pilihan ${1:Nama} {\n\t${2:Varian},\n\t${3:Varian2}\n}',
    detail: 'Enum pilihan',
  },
  {
    label: 'tipe alias',
    insertText: 'tipe ${1:Nama} = ${2:angka};',
    detail: 'Alias tipe',
  },
  {
    label: 'nek — if',
    insertText: 'nek ${1:kondisi} {\n\t${0}\n}',
    detail: 'Percabangan',
  },
  {
    label: 'nek / nekora',
    insertText: 'nek ${1:kondisi} {\n\t${2}\n} nekora {\n\t${0}\n}',
    detail: 'If / else',
  },
  {
    label: 'nek / lekora / nekora',
    insertText:
      'nek ${1:kondisi1} {\n\t${2}\n} lekora ${3:kondisi2} {\n\t${4}\n} nekora {\n\t${0}\n}',
    detail: 'If / else-if / else',
  },
  {
    label: 'muter — while',
    insertText: 'muter ${1:kondisi} {\n\t${0}\n}',
    detail: 'Loop while',
  },
  {
    label: 'nalika — match case',
    insertText: 'nalika ${1:pola} {\n\t${0}\n}',
    detail: 'Kasus match ing cocok',
  },
  {
    label: 'nganti — do until',
    insertText: 'nganti ${1:kondisi} {\n\t${0}\n}',
    detail: 'Loop nganti',
  },
  {
    label: 'coli — foreach',
    insertText: 'coli ${1:item} ing ${2:koleksi} {\n\t${0}\n}',
    detail: 'Iterasi koleksi',
  },
  {
    label: 'coli range',
    insertText: 'coli ${1:i} ing ${2:0}..${3:10} {\n\t${0}\n}',
    detail: 'Iterasi range',
  },
  {
    label: 'coli key value',
    insertText: 'coli ${1:kunci}, ${2:nilai} ing ${3:objek} {\n\t${0}\n}',
    detail: 'Iterasi key/value',
  },
  {
    label: 'mandek + skip',
    insertText: 'nek ${1:kondisi} {\n\tmandek\n} nekora {\n\tskip\n}',
    detail: 'Contoh break + continue (perbaiki konteks loop sendiri)',
  },
  {
    label: 'cocok',
    insertText:
      'cocok ${1:nilai} {\n\tnalika ${2:pola} {\n\t\t${3}\n\t}\n\tnekora {\n\t\t${0}\n\t}\n}',
    detail: 'Pattern matching',
  },
  {
    label: 'coba tangkep akhir',
    insertText:
      'coba {\n\t${1}\n} tangkep ${2:error} {\n\t${3}\n} akhir {\n\t${0}\n}',
    detail: 'Try / catch / finally',
  },
  {
    label: 'ambyar error',
    insertText: 'ambyar(${1:"error"});',
    detail: 'Lempar error',
  },
  {
    label: 'mumet fatal',
    insertText: 'mumet(${1:"fatal"});',
    detail: 'Fatal panic',
  },
  {
    label: 'gas — immediate',
    insertText: 'gas ${1:fungsi}(${2:argumen});',
    detail: 'Eksekusi fire-and-forget',
  },
  {
    label: 'nganggo — scope guard',
    insertText: 'nganggo ${1:resource} = ${2:buka}() {\n\t${0}\n}',
    detail: 'With / scope guard',
  },
  {
    label: 'janji',
    insertText: 'janji(${1:nilai})',
    detail: 'Promise',
  },
  {
    label: 'impor',
    insertText: 'impor ${1:"std/json.amb"} minangka ${2:json};',
    detail: 'Impor modul',
  },
  {
    label: 'gawe impor',
    insertText: 'gawe ${1:"std/json.amb"} minangka ${2:json};',
    detail: 'Alias impor modul',
  },
  {
    label: 'rodok Python',
    insertText: 'rodok ${1:os} minangka ${2:os};',
    detail: 'Jembatan modul Python',
  },
  {
    label: 'ekspor',
    insertText: 'ekspor gawe ${1:nama}() {\n\t${0}\n}',
    detail: 'Ekspor fungsi modul',
  },
  {
    label: 'paket',
    insertText: 'paket ${1:nama};',
    detail: 'Deklarasi paket',
  },
  {
    label: 'baku',
    insertText: 'baku {\n\t${0}\n}',
    detail: 'Blok memori mentah',
  },
  {
    label: 'pinjam',
    insertText: 'pinjam ${1:x}',
    detail: 'Pinjaman biasa',
  },
  {
    label: 'pinjam muwani',
    insertText: 'pinjam muwani ${1:x}',
    detail: 'Pinjaman mutable',
  },
  {
    label: 'komentar blok',
    insertText: '/* ${1} */',
    detail: 'Komentar blok',
  },
];

function matchAll(scanText, regex, visit) {
  let match;
  while ((match = regex.exec(scanText)) !== null) {
    visit(match);
    if (match[0] === '') {
      regex.lastIndex += 1;
    }
  }
}

function collectDocumentSymbols(text) {
  const scanText = maskCommentsAndStrings(text);
  const symbols = {
    variables: new Set(),
    functions: new Set(),
    classes: new Set(),
    fields: new Set(),
    methods: new Set(),
    modules: new Set(),
    members: new Set(),
  };

  matchAll(
    scanText,
    /(?:ekspor\s+)?(?:barengan\s+)?gawe\s+(?!anyar\b)([A-Za-z_][A-Za-z0-9_]*)/g,
    (m) => symbols.functions.add(m[1]),
  );
  matchAll(
    scanText,
    /(?:ekspor\s+)?(?:umum|pribadi|terlindungi)?\s*gawe\s+(?!anyar\b)([A-Za-z_][A-Za-z0-9_]*)/g,
    (m) => symbols.methods.add(m[1]),
  );
  matchAll(scanText, /\b(?:muwani|saklek)\s+([A-Za-z_][A-Za-z0-9_]*)/g, (m) =>
    symbols.variables.add(m[1]),
  );
  matchAll(scanText, /\b([A-Za-z_][A-Za-z0-9_]*)\s*:=/g, (m) =>
    symbols.variables.add(m[1]),
  );
  matchAll(
    scanText,
    /\b(?:umum|pribadi|terlindungi)?\s*(?:muwani|saklek)\s+([A-Za-z_][A-Za-z0-9_]*)/g,
    (m) => symbols.fields.add(m[1]),
  );
  matchAll(scanText, /\bgolongan\s+([A-Za-z_][A-Za-z0-9_]*)/g, (m) =>
    symbols.classes.add(m[1]),
  );
  matchAll(scanText, /\bpilihan\s+([A-Za-z_][A-Za-z0-9_]*)/g, (m) =>
    symbols.classes.add(m[1]),
  );
  matchAll(scanText, /\btipe\s+([A-Za-z_][A-Za-z0-9_]*)/g, (m) =>
    symbols.classes.add(m[1]),
  );
  matchAll(
    text,
    /\b(?:impor|gawe)\s+"[^"]+"\s+minangka\s+([A-Za-z_][A-Za-z0-9_]*)/g,
    (m) => {
      if (syntaxContextAt(text.slice(0, m.index)) === 'code') symbols.modules.add(m[1]);
    },
  );

  for (const set of Object.values(symbols)) {
    for (const value of set) {
      symbols.members.add(value);
    }
  }
  return symbols;
}

function syntaxContextAt(text) {
  const source = String(text || '');
  const stack = [{ type: 'code' }];
  let lineComment = false;
  let blockComment = false;
  let escaped = false;

  for (let i = 0; i < source.length; i += 1) {
    const c = source[i];
    const next = source[i + 1];

    if (lineComment) {
      if (c === '\n' || c === '\r') lineComment = false;
      continue;
    }
    if (blockComment) {
      if (c === '*' && next === '/') {
        blockComment = false;
        i += 1;
      }
      continue;
    }

    const top = stack[stack.length - 1];
    if (top.type === 'string') {
      if (escaped) {
        escaped = false;
      } else if (c === '\\') {
        escaped = true;
      } else if (c === top.quote) {
        stack.pop();
        escaped = false;
      } else if (c === '$' && next === '{' && !escaped) {
        i += 1;
        stack.push({ type: 'interpolation', braceDepth: 1 });
        escaped = false;
      }
      continue;
    }

    if (c === '/' && next === '/') {
      lineComment = true;
      i += 1;
    } else if (c === '/' && next === '*') {
      blockComment = true;
      i += 1;
    } else if (c === '#') {
      lineComment = true;
    } else if (c === '"' || c === "'") {
      stack.push({ type: 'string', quote: c });
      escaped = false;
    } else if (top.type === 'interpolation') {
      if (c === '{') {
        top.braceDepth += 1;
      } else if (c === '}') {
        top.braceDepth -= 1;
        if (top.braceDepth === 0) stack.pop();
      }
    }
  }

  if (lineComment) return 'line-comment';
  if (blockComment) return 'block-comment';
  const top = stack[stack.length - 1];
  if (top.type === 'string') return 'string';
  if (top.type === 'interpolation') return 'interpolation';
  if (stack.some((frame) => frame.type === 'interpolation')) return 'interpolation';
  return 'code';
}

function insideStringOrComment(text) {
  const context = syntaxContextAt(text);
  return context !== 'code' && context !== 'interpolation';
}

function maskCommentsAndStrings(text) {
  const source = String(text || '');
  const output = source.split('');
  const blank = (index) => {
    if (output[index] !== '\n' && output[index] !== '\r') output[index] = ' ';
  };

  let mode = 'code';
  let quote = '';
  let escaped = false;

  for (let i = 0; i < source.length; i += 1) {
    const c = source[i];
    const next = source[i + 1];

    if (mode === 'line-comment') {
      if (c === '\n' || c === '\r') mode = 'code';
      else blank(i);
      continue;
    }
    if (mode === 'block-comment') {
      blank(i);
      if (c === '*' && next === '/') {
        blank(i + 1);
        i += 1;
        mode = 'code';
      }
      continue;
    }
    if (mode === 'string') {
      blank(i);
      if (escaped) {
        escaped = false;
      } else if (c === '\\') {
        escaped = true;
      } else if (c === quote) {
        mode = 'code';
      }
      continue;
    }

    if (c === '/' && next === '/') {
      blank(i);
      blank(i + 1);
      i += 1;
      mode = 'line-comment';
    } else if (c === '/' && next === '*') {
      blank(i);
      blank(i + 1);
      i += 1;
      mode = 'block-comment';
    } else if (c === '#') {
      blank(i);
      mode = 'line-comment';
    } else if (c === '"' || c === "'") {
      blank(i);
      quote = c;
      escaped = false;
      mode = 'string';
    }
  }

  return output.join('');
}

function completion(label, kind, detail, documentation, insertText, extra = {}) {
  return {
    label,
    kind,
    detail,
    documentation,
    insertText: insertText === undefined ? label : insertText,
    sortText: extra.sortText,
    filterText: extra.filterText,
    command: extra.command,
    isSnippet: Boolean(extra.isSnippet),
  };
}

function matchingDelimiter(text, openIndex, open, close) {
  let depth = 0;
  for (let i = openIndex; i < text.length; i += 1) {
    if (text[i] === open) depth += 1;
    else if (text[i] === close) {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  return -1;
}

function matchingBrace(text, openIndex) {
  return matchingDelimiter(text, openIndex, '{', '}');
}

function stripNestedBraces(text) {
  let depth = 0;
  const out = [];
  for (const c of text) {
    if (c === '{') {
      depth += 1;
      out.push(' ');
    } else if (c === '}') {
      depth = Math.max(0, depth - 1);
      out.push(' ');
    } else {
      out.push(depth === 0 ? c : ' ');
    }
  }
  return out.join('');
}

function collectClasses(text) {
  const masked = maskCommentsAndStrings(text);
  const classes = new Map();
  const regex = /\bgolongan\s+([A-Za-z_][A-Za-z0-9_]*)(?:\s+warisan\s+([A-Za-z_][A-Za-z0-9_.]*))?\s*\{/g;
  let match;
  while ((match = regex.exec(masked)) !== null) {
    const open = match.index + match[0].length - 1;
    const matchedClose = matchingBrace(masked, open);
    const close = matchedClose === -1 ? masked.length : matchedClose;
    const body = stripNestedBraces(masked.slice(open + 1, close));
    const fields = new Set(
      [...body.matchAll(/\b(?:muwani|saklek)\s+([A-Za-z_][A-Za-z0-9_]*)/g)].map((item) => item[1]),
    );
    const methods = new Set(
      [...body.matchAll(/\bgawe\s+(?!anyar\b)([A-Za-z_][A-Za-z0-9_]*)/g)].map((item) => item[1]),
    );
    classes.set(match[1], {
      name: match[1],
      parent: match[2] ? match[2].split('.').pop() : null,
      fields,
      methods,
      start: open,
      end: close,
    });
    regex.lastIndex = close + 1;
  }
  return classes;
}

function enclosingClass(classes, offset) {
  let found = null;
  for (const info of classes.values()) {
    if (info.start < offset && offset <= info.end && (!found || info.start > found.start)) found = info;
  }
  return found;
}

function classForName(classes, name) {
  if (!name) return null;
  return classes.get(name) || classes.get(String(name).split('.').pop()) || null;
}

function inferReceiverClass(classes, receiver, source, offsetText) {
  const scope = maskCommentsAndStrings(offsetText || source);
  const here = enclosingClass(classes, scope.length);
  if (receiver === 'iki') return here;
  if (receiver === 'turunan') return here ? classForName(classes, here.parent) : null;
  if (!receiver) return null;

  const name = receiver.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const candidates = [
    new RegExp(`\\b(?:muwani|saklek)\\s+${name}\\s*:\\s*([A-Za-z_][A-Za-z0-9_.]*)`),
    new RegExp(`\\b(?:muwani|saklek)\\s+${name}\\s*=\\s*anyar\\s+([A-Za-z_][A-Za-z0-9_.]*)`),
    new RegExp(`\\b${name}\\s*:=\\s*anyar\\s+([A-Za-z_][A-Za-z0-9_.]*)`),
    new RegExp(`\\b${name}\\s*:\\s*([A-Za-z_][A-Za-z0-9_.]*)`),
  ];
  for (const pattern of candidates) {
    const match = scope.match(pattern);
    if (match) {
      const found = classForName(classes, match[1]);
      if (found) return found;
    }
  }
  return null;
}

function classMemberCompletions(classes, start) {
  const out = [];
  const seenClasses = new Set();
  const seenMembers = new Set();
  let current = start;
  while (current && !seenClasses.has(current.name)) {
    seenClasses.add(current.name);
    for (const name of current.fields) {
      const key = `field:${name}`;
      if (seenMembers.has(key)) continue;
      seenMembers.add(key);
      out.push(completion(name, 'field', `field ${current.name}`, `Field saka golongan \`${current.name}\`.`, name));
    }
    for (const name of current.methods) {
      const key = `method:${name}`;
      if (seenMembers.has(key)) continue;
      seenMembers.add(key);
      out.push(completion(name, 'method', `metode ${current.name}`, `Metode saka golongan \`${current.name}\`.`, name));
    }
    current = classForName(classes, current.parent);
  }
  return out;
}

function memberCompletions(source, linePrefix = '', offsetText = source) {
  const symbols = collectDocumentSymbols(source);
  const classes = collectClasses(source);
  const receiver = (linePrefix.match(/([A-Za-z_][A-Za-z0-9_]*)\s*\.\s*[A-Za-z0-9_]*$/) || [])[1];
  const receiverClass = inferReceiverClass(classes, receiver, source, offsetText);
  const out = receiverClass ? classMemberCompletions(classes, receiverClass) : [];
  const seen = new Set(out.map((item) => `${item.kind}:${item.label}`));

  const add = (name, kind, detail) => {
    if (!name || seen.has(`${kind}:${name}`)) return;
    seen.add(`${kind}:${name}`);
    out.push(completion(name, kind, detail, `Anggota sing ditemokake ing dokumen.`, name));
  };

  if (!receiverClass) {
    for (const name of symbols.fields) add(name, 'field', 'field kelas sing ditemokake ing dokumen');
    for (const name of symbols.methods) add(name, 'method', 'metode kelas sing ditemokake ing dokumen');
    for (const name of symbols.functions) add(name, 'method', 'fungsi sing ditemokake ing dokumen');
    for (const name of symbols.variables) add(name, 'property', 'simbol sing ditemokake ing dokumen');
  }
  for (const name of symbols.modules) add(name, 'module', 'alias modul sing ditemokake ing dokumen');
  for (const name of ['iki', 'turunan']) add(name, 'keyword', name);
  return out;
}

function baseCompletions(source) {
  const symbols = collectDocumentSymbols(source);
  const out = [];
  const seen = new Set();

  const add = (name, kind, detail, documentation, insertText, snippet = false, sort = '') => {
    if (!name || seen.has(name)) return;
    seen.add(name);
    out.push(
      completion(name, kind, detail, documentation, insertText, {
        isSnippet: snippet,
        sortText: sort,
        command: kind === 'function' || kind === 'method' || kind === 'builtin'
          ? 'editor.action.triggerParameterHints'
          : undefined,
      }),
    );
  };

  for (const snippet of SNIPPETS) {
    out.push(
        completion(snippet.label, 'snippet', snippet.detail, snippet.detail, snippet.insertText, {
        isSnippet: true,
        sortText: `0-${snippet.label}`,
        filterText: snippet.insertText.match(/^[A-Za-z_][A-Za-z0-9_]*/)?.[0] || snippet.label,
      }),
    );
  }

  for (const keyword of KEYWORDS) {
    add(keyword, 'keyword', 'Ambalang keyword', keywordDoc(keyword), keyword, false, `1-${keyword}`);
  }
  for (const type of BUILTIN_TYPES) {
    add(type, 'type', 'Ambalang type', `Tipe bawaan \`${type}\`.`, type, false, `1-${type}`);
  }
  for (const name of BUILTIN_FUNCTIONS) {
    add(
      name,
      'builtin',
      'Ambalang built-in function',
      `Fungsi bawaan \`${name}\`.`,
      `${name}($0)`,
      true,
      `2-${name}`,
    );
  }
  for (const name of symbols.functions) add(name, 'function', 'function in document', name, `${name}($0)`, true, `3-${name}`);
  for (const name of symbols.classes) add(name, 'class', 'class in document', name, name, false, `3-${name}`);
  for (const name of symbols.variables) add(name, 'variable', 'variable in document', name, name, false, `3-${name}`);
  for (const name of symbols.modules) add(name, 'module', 'module alias in document', name, name, false, `3-${name}`);

  // Catalog implemented + canonical aliases sing ora perlu keyword extra.
  for (const entry of SYNTAX_ENTRIES) {
    const name = entry.nama;
    if (!name || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) continue;
    const already = seen.has(name);
    if (already) continue;
    if (entry.status !== 'implemented') continue;
    if (!KEYWORDS.has(name) && !BUILTIN_FUNCTIONS.has(name) && !BUILTIN_TYPES.has(name)) {
      add(
        name,
        'keyword',
        `${entry.fungsi || 'Ambalang syntax'} · ${entry.kategori || ''}`,
        syntaxDoc(entry),
        name,
        false,
        `4-${name}`,
      );
    }
  }
  return out;
}

function syntaxDoc(entry) {
  const lines = [];
  if (entry.fungsi) lines.push(entry.fungsi);
  if (entry.status) lines.push(`Status: ${entry.status}`);
  if (entry.kanonik) lines.push(`Kanonik: ${entry.kanonik}`);
  if (entry.conto) lines.push(`Conto:\n\`\`\`ambalang\n${entry.conto}\n\`\`\``);
  if (entry.kategori) lines.push(`Kategori: ${entry.kategori}`);
  return lines.join('\n\n');
}

function keywordDoc(word) {
  const entry = SYNTAX_ENTRIES.find((item) => item.nama === word);
  if (entry) return syntaxDoc(entry);
  return `Ambalang keyword \`${word}\`.`;
}

function findSyntax(name) {
  const lowered = name.toLowerCase();
  return SYNTAX_ENTRIES.find(
    (entry) => entry.nama === name || entry.nama.toLowerCase() === lowered,
  );
}

function provideSuggestions(source, linePrefix, fullSource, offsetText) {
  const context = syntaxContextAt(offsetText === undefined ? fullSource || source : offsetText);
  if (context !== 'code' && context !== 'interpolation') return [];

  const member = /(?:[A-Za-z_][A-Za-z0-9_]*|\)|\]|\})\s*\.\s*[A-Za-z0-9_]*$/.test(linePrefix);
  if (member) {
    return memberCompletions(
      fullSource || source,
      linePrefix,
      offsetText === undefined ? fullSource || source : offsetText,
    );
  }
  return baseCompletions(fullSource || source);
}

function splitTopLevel(text, separator) {
  const masked = maskCommentsAndStrings(text);
  const parts = [];
  let start = 0;
  let depth = 0;
  for (let i = 0; i < masked.length; i += 1) {
    const c = masked[i];
    if (c === '(' || c === '[' || c === '{') depth += 1;
    else if (c === ')' || c === ']' || c === '}') depth = Math.max(0, depth - 1);
    else if (c === separator && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts;
}

function parameterInfo(text) {
  const raw = String(text || '').trim();
  if (!raw) return null;
  const masked = maskCommentsAndStrings(raw);
  let equals = -1;
  let depth = 0;
  for (let i = 0; i < masked.length; i += 1) {
    const c = masked[i];
    if (c === '(' || c === '[' || c === '{') depth += 1;
    else if (c === ')' || c === ']' || c === '}') depth = Math.max(0, depth - 1);
    else if (c === '=' && depth === 0) {
      equals = i;
      break;
    }
  }
  const head = (equals === -1 ? raw : raw.slice(0, equals)).trim();
  const variadic = head.startsWith('...');
  const ident = head
    .replace(/^\.\.\./, '')
    .trim()
    .match(/^([A-Za-z_][A-Za-z0-9_]*)\s*(?::\s*([A-Za-z_][A-Za-z0-9_.]*))?$/);
  if (!ident) return { label: raw, name: '', type: '', variadic, default: null };
  return {
    label: raw,
    name: ident[1],
    type: ident[2] || '',
    variadic,
    default: equals === -1 ? null : raw.slice(equals + 1).trim(),
  };
}

function functionSignatures(source, name) {
  const masked = maskCommentsAndStrings(source);
  const signatures = [];
  const seen = new Set();
  const head = /(?:barengan\s+)?gawe\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(/g;
  let match;
  while ((match = head.exec(masked)) !== null) {
    if (match[1] !== name) continue;
    const open = match.index + match[0].length - 1;
    const close = matchingDelimiter(masked, open, '(', ')');
    if (close === -1) continue;
    const params = splitTopLevel(source.slice(open + 1, close), ',')
      .map(parameterInfo)
      .filter(Boolean);
    const after = masked.slice(close + 1).match(/^\s*:\s*([A-Za-z_][A-Za-z0-9_.]*)/);
    const returnType = after ? after[1] : '';
    const label = `${name}(${params.map((param) => param.label).join(', ')})${returnType ? `: ${returnType}` : ''}`;
    if (seen.has(label)) continue;
    seen.add(label);
    signatures.push({
      label,
      returnType,
      parameters: params.map((param) => ({
        label: param.label,
        documentation: param.type ? `Tipe: \`${param.type}\`` : undefined,
        name: param.name,
        type: param.type,
        variadic: param.variadic,
      })),
    });
  }
  return signatures;
}

function callContextAt(text, offset) {
  const prefix = String(text || '').slice(0, Math.max(0, offset));
  const masked = maskCommentsAndStrings(prefix);
  const stack = [];

  for (let i = 0; i < masked.length; i += 1) {
    const c = masked[i];
    if (c === '(') {
      const before = masked.slice(0, i);
      const callee = before.match(
        /([A-Za-z_][A-Za-z0-9_]*(?:\s*\.\s*[A-Za-z_][A-Za-z0-9_]*)*)\s*$/,
      );
      const name = callee ? callee[1].replace(/\s+/g, '') : '';
      stack.push({
        callee: name,
        name: name ? name.split('.').pop() : '',
        activeParameter: 0,
        nested: 0,
      });
    } else if (c === ')') {
      stack.pop();
    } else if (stack.length > 0) {
      const top = stack[stack.length - 1];
      if (c === '[' || c === '{') top.nested += 1;
      else if (c === ']' || c === '}') top.nested = Math.max(0, top.nested - 1);
      else if (c === ',' && top.nested === 0) top.activeParameter += 1;
    }
  }

  if (stack.length === 0) return null;
  const top = stack[stack.length - 1];
  return { callee: top.callee, name: top.name, activeParameter: top.activeParameter };
}

function provideSignatureHelp(text, offset) {
  const context = callContextAt(text, offset);
  if (!context || !context.name) return null;
  const signatures = functionSignatures(text, context.name);
  if (signatures.length === 0) return null;

  let activeParameter = context.activeParameter;
  const parameters = signatures[0].parameters;
  if (parameters.length === 0) {
    activeParameter = 0;
  } else {
    const variadicIndex = parameters.findIndex((param) => param.variadic);
    if (variadicIndex !== -1 && activeParameter >= variadicIndex) activeParameter = variadicIndex;
    else activeParameter = Math.min(activeParameter, parameters.length - 1);
  }
  return { signatures, activeSignature: 0, activeParameter };
}

function lineAt(text, index) {
  let line = 0;
  for (let i = 0; i < index && i < text.length; i += 1) {
    if (text[i] === '\n') line += 1;
  }
  return line;
}

function foldingRanges(text) {
  const source = String(text || '');
  const masked = maskCommentsAndStrings(source);
  const ranges = [];
  const stack = [];
  let line = 0;

  for (let i = 0; i < masked.length; i += 1) {
    const c = masked[i];
    if (c === '\n') {
      line += 1;
    } else if (c === '{') {
      stack.push(line);
    } else if (c === '}') {
      const start = stack.pop();
      if (start !== undefined && line > start) {
        ranges.push({ startLine: start, endLine: line - 1, kind: 'region' });
      }
    }
  }

  const blockComment = /\/\*[\s\S]*?\*\//g;
  let comment;
  while ((comment = blockComment.exec(source)) !== null) {
    const startLine = lineAt(source, comment.index);
    const endLine = lineAt(source, comment.index + comment[0].length - 1);
    if (endLine > startLine) ranges.push({ startLine, endLine, kind: 'comment' });
  }

  const lines = source.split('\n');
  let runStart = -1;
  for (let i = 0; i < lines.length; i += 1) {
    const isLineComment = /^\s*(?:\/\/|#)/.test(lines[i]);
    if (isLineComment) {
      if (runStart === -1) runStart = i;
    } else {
      if (runStart !== -1 && i - 1 > runStart) {
        ranges.push({ startLine: runStart, endLine: i - 1, kind: 'comment' });
      }
      runStart = -1;
    }
  }
  if (runStart !== -1 && lines.length - 1 > runStart) {
    ranges.push({ startLine: runStart, endLine: lines.length - 1, kind: 'comment' });
  }

  ranges.sort((a, b) => a.startLine - b.startLine || b.endLine - a.endLine);
  return ranges;
}

function documentSymbols(text) {
  const source = String(text || '');
  const lines = maskCommentsAndStrings(source).split('\n');
  const rawLines = source.split('\n');
  const symbols = [];
  let depth = 0;

  for (let line = 0; line < lines.length; line += 1) {
    const textLine = lines[line];
    const startDepth = depth;
    const push = (name, kind) => {
      const character = Math.max(0, rawLines[line].indexOf(name));
      symbols.push({
        name,
        kind,
        depth: startDepth,
        line,
        character,
        endLine: line,
        endCharacter: character + name.length,
      });
    };

    let match;
    if ((match = textLine.match(/^\s*(?:ekspor\s+)?golongan\s+([A-Za-z_][A-Za-z0-9_]*)/))) {
      push(match[1], 'class');
    } else if ((match = textLine.match(/^\s*(?:ekspor\s+)?pilihan\s+([A-Za-z_][A-Za-z0-9_]*)/))) {
      push(match[1], 'enum');
    } else if ((match = textLine.match(/^\s*(?:ekspor\s+)?tipe\s+([A-Za-z_][A-Za-z0-9_]*)/))) {
      push(match[1], 'type');
    } else if (
      (match = textLine.match(
        /^\s*(?:(?:umum|pribadi|terlindungi)\s+)?(?:(?:ekspor|barengan)\s+)*gawe\s+(?!anyar\b)([A-Za-z_][A-Za-z0-9_]*)/,
      ))
    ) {
      const hasAccess = /^\s*(?:umum|pribadi|terlindungi)\s+/.test(textLine);
      push(match[1], hasAccess || startDepth > 0 ? 'method' : 'function');
    } else if (
      (match = textLine.match(
        /^\s*(?:(?:umum|pribadi|terlindungi)\s+)?(?:muwani|saklek)\s+([A-Za-z_][A-Za-z0-9_]*)/,
      ))
    ) {
      const hasAccess = /^\s*(?:umum|pribadi|terlindungi)\s+/.test(textLine);
      if (startDepth === 0) push(match[1], 'variable');
      else if (hasAccess) push(match[1], 'field');
    }

    for (const c of textLine) {
      if (c === '{') depth += 1;
      else if (c === '}') depth = Math.max(0, depth - 1);
    }
  }

  return symbols;
}

function levenshtein(a, b) {
  const left = String(a);
  const right = String(b);
  if (left === right) return 0;
  if (left.length === 0) return right.length;
  if (right.length === 0) return left.length;
  let previous = Array.from({ length: right.length + 1 }, (_, i) => i);
  for (let i = 1; i <= left.length; i += 1) {
    const current = [i];
    for (let j = 1; j <= right.length; j += 1) {
      const cost = left[i - 1] === right[j - 1] ? 0 : 1;
      current[j] = Math.min(current[j - 1] + 1, previous[j] + 1, previous[j - 1] + cost);
    }
    previous = current;
  }
  return previous[right.length];
}

function offsetAtLineColumn(text, line, column) {
  const lines = String(text).split('\n');
  const lineIndex = Math.min(Math.max(0, (line || 1) - 1), Math.max(0, lines.length - 1));
  let offset = 0;
  for (let i = 0; i < lineIndex; i += 1) offset += lines[i].length + 1;
  return offset + Math.min(Math.max(0, (column || 1) - 1), lines[lineIndex].length);
}

function nearestWordRange(text, name, offset) {
  const isWord = (c) => Boolean(c) && /[A-Za-z0-9_]/.test(c);
  let index = text.indexOf(name);
  let best = -1;
  let bestDistance = Infinity;
  while (index !== -1) {
    const before = index > 0 ? text[index - 1] : '';
    const after = text[index + name.length] || '';
    const boundary =
      (!isWord(before) || !isWord(name[0])) &&
      (!isWord(after) || !isWord(name[name.length - 1]));
    if (boundary) {
      const distance = Math.abs(index - offset);
      if (distance < bestDistance) {
        best = index;
        bestDistance = distance;
      }
    }
    index = text.indexOf(name, index + 1);
  }
  return best === -1 ? null : { start: best, end: best + name.length };
}

function quickFixCandidates(source, kind) {
  const symbols = collectDocumentSymbols(source);
  const out = new Set();
  const add = (values) => {
    for (const value of values) out.add(value);
  };

  if (kind === 'type') {
    add(symbols.classes);
    add(BUILTIN_TYPES);
  } else if (kind === 'function') {
    add(symbols.functions);
    add(symbols.methods);
    add(BUILTIN_FUNCTIONS);
  } else if (kind === 'variable') {
    add(symbols.variables);
    add(symbols.fields);
    add(['iyo', 'ora', 'kosong']);
  } else if (kind === 'class') {
    add(symbols.classes);
  } else {
    add(symbols.members);
    add(BUILTIN_FUNCTIONS);
    add(BUILTIN_TYPES);
  }
  return [...out];
}

function closestMatches(name, candidates) {
  const limit = Math.max(1, Math.min(3, Math.floor(name.length / 3) + 1));
  return candidates
    .filter((candidate) => candidate && candidate !== name)
    .map((candidate) => ({ candidate, distance: levenshtein(name, candidate) }))
    .filter((item) => item.distance <= limit)
    .sort((a, b) => a.distance - b.distance || a.candidate.localeCompare(b.candidate))
    .slice(0, 3)
    .map((item) => item.candidate);
}

function quickFixes(source, diagnostic) {
  const text = String(source || '');
  const message = String((diagnostic && diagnostic.message) || '');
  const offset = offsetAtLineColumn(text, diagnostic && diagnostic.line, diagnostic && diagnostic.column);
  const fixes = [];
  const push = (title, edits) => {
    if (!edits || edits.length === 0) return;
    if (fixes.some((fix) => fix.title === title)) return;
    fixes.push({ title, kind: 'quickfix', edits });
  };

  const masked = maskCommentsAndStrings(text);
  let balance = 0;
  for (const c of masked) {
    if (c === '{') balance += 1;
    else if (c === '}') balance -= 1;
  }
  if (balance > 0 && /ditutup|ora rampung|kurang/i.test(message)) {
    let addition = text.endsWith('\n') ? '' : '\n';
    for (let level = balance - 1; level >= 0; level -= 1) {
      addition += `${'    '.repeat(level)}}\n`;
    }
    push(`Tambah ${balance} '}' sing ilang`, [
      { start: text.length, end: text.length, newText: addition },
    ]);
  }

  if (/komentar blok ora ditutup/i.test(message) && !text.trimEnd().endsWith('*/')) {
    push('Tutup komentar blok', [
      { start: text.length, end: text.length, newText: '*/' },
    ]);
  }

  const duplicate = message.match(
    /^(?:variabel|parameter|metode|varian|field|label puteran|ikatan pola)\s+'([^']+)'\s+dobel/,
  );
  if (duplicate) {
    const name = duplicate[1];
    const range = nearestWordRange(text, name, offset);
    if (range) {
      const base = name.replace(/\d+$/, '') || name;
      let suffix = 2;
      while (text.includes(`${base}${suffix}`)) suffix += 1;
      const renamed = `${base}${suffix}`;
      push(`Ganti jeneng '${name}' dadi '${renamed}'`, [
        { ...range, newText: renamed },
      ]);
    }
  }

  const unknown = message.match(/^(variabel|fungsi|tipe|field|metode|golongan|kelas)\s+'([^']+)'/);
  if (!duplicate && unknown) {
    const kindOfName = {
      variabel: 'variable',
      field: 'variable',
      fungsi: 'function',
      metode: 'function',
      tipe: 'type',
      golongan: 'class',
      kelas: 'class',
    }[unknown[1]];
    const name = unknown[2];
    const range = nearestWordRange(text, name, offset);
    if (range) {
      for (const candidate of closestMatches(name, quickFixCandidates(text, kindOfName))) {
        push(`Ganti '${name}' dadi '${candidate}'`, [{ ...range, newText: candidate }]);
      }
    }
  }

  return fixes;
}

function wordAtOffset(text, offset) {
  const source = String(text || '');
  const position = Math.min(Math.max(0, offset), source.length);
  const left = (source.slice(0, position).match(/[A-Za-z0-9_]*$/) || [''])[0];
  const right = (source.slice(position).match(/^[A-Za-z0-9_]*/) || [''])[0];
  const word = left + right;
  if (!word || !/^[A-Za-z_]/.test(word)) return null;
  return { word, start: position - left.length, end: position + right.length };
}

function symbolDefinitions(text) {
  return documentSymbols(text).map((symbol) => ({
    name: symbol.name,
    kind: symbol.kind,
    start: offsetAtLineColumn(text, symbol.line + 1, symbol.character + 1),
    end: offsetAtLineColumn(text, symbol.endLine + 1, symbol.endCharacter + 1),
  }));
}

function findDefinition(text, offset) {
  const target = wordAtOffset(text, offset);
  if (!target) return [];
  const definitions = symbolDefinitions(text).filter((item) => item.name === target.word);
  if (definitions.length === 0) return [];
  const before = definitions.filter((item) => item.start <= offset);
  if (before.length > 0) {
    return [before.reduce((a, b) => (a.start > b.start ? a : b))];
  }
  return [definitions[0]];
}

function codeOccurrences(text, word) {
  if (!word) return [];
  const masked = maskCommentsAndStrings(text);
  const out = [];
  const isWord = (c) => Boolean(c) && /[A-Za-z0-9_]/.test(c);
  let index = masked.indexOf(word);
  while (index !== -1) {
    const before = index > 0 ? masked[index - 1] : '';
    const after = masked[index + word.length] || '';
    if (!isWord(before) && !isWord(after)) {
      out.push({ start: index, end: index + word.length });
    }
    index = masked.indexOf(word, index + 1);
  }
  return out;
}

function documentHighlights(text, offset) {
  const target = wordAtOffset(text, offset);
  if (!target) return [];
  return codeOccurrences(text, target.word);
}

function renameAt(text, offset, newName) {
  const source = String(text || '');
  const target = wordAtOffset(source, offset);
  if (!target) return { error: 'ora ana simbol ing posisi iki' };
  if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(newName)) {
    return { error: `jeneng '${newName}' ora valid` };
  }
  if (KEYWORDS.has(newName)) {
    return { error: `jeneng '${newName}' iku keyword` };
  }

  const definitions = symbolDefinitions(source).filter((item) => item.name === target.word);
  if (definitions.length === 0) {
    return { error: `simbol '${target.word}' ora ditemokake ing dokumen` };
  }
  if (definitions.length > 1) {
    return {
      error: `jeneng '${target.word}' duwe luwih saka siji deklarasi; rename ora aman`,
    };
  }
  if (newName !== target.word && codeOccurrences(source, newName).length > 0) {
    return { error: `jeneng '${newName}' wis dipakai ing dokumen` };
  }

  const escaped = target.word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const rawDeclarations = (
    maskCommentsAndStrings(source).match(
      new RegExp(`\\b(?:muwani|saklek|gawe|golongan|pilihan|tipe)\\s+${escaped}\\b`, 'g'),
    ) || []
  ).length;
  if (rawDeclarations > 1) {
    return { error: `jeneng '${target.word}' dideklarasikake ing luwih saka siji scope` };
  }

  const occurrences = codeOccurrences(source, target.word);
  const definitionStart = definitions[0].start;
  for (const occurrence of occurrences) {
    if (occurrence.start === definitionStart) continue;
    const before = source.slice(0, occurrence.start).trimEnd().slice(-1);
    const after = source.slice(occurrence.end).trimStart()[0] || '';
    if (before === '.') {
      return { error: `rename ora aman: '${target.word}' dipakai minangka anggota` };
    }
    if (after === ':' && ['{', ',', '('].includes(before)) {
      return { error: `rename ora aman: '${target.word}' dipakai minangka kunci utawa label argumen` };
    }
  }

  return {
    placeholder: target.word,
    edits: occurrences.map((occurrence) => ({
      start: occurrence.start,
      end: occurrence.end,
      newText: newName,
    })),
  };
}

function importSpecs(text) {
  const source = String(text || '');
  const out = [];
  const regex = /\b(?:impor|gawe)\s+("([^"]*)"|'([^']*)')/g;
  let match;
  while ((match = regex.exec(source)) !== null) {
    if (syntaxContextAt(source.slice(0, match.index)) !== 'code') continue;
    const modulePath = match[2] !== undefined ? match[2] : match[3];
    const quoteIndex = match[0].search(/["']/);
    const start = match.index + quoteIndex + 1;
    out.push({ path: modulePath, start, end: start + modulePath.length });
  }
  return out;
}

function stripAnsi(text) {
  return text.replace(/\u001b\[[0-9;]*m/g, '').replace(/\r/g, '');
}

function parseDiagnostics(stderr, originalFile, tempFile) {
  const diagnostics = [];
  const lines = stripAnsi(String(stderr || '')).split('\n');

  for (const rawLine of lines) {
    const trimmed = rawLine.trimStart();
    if (!trimmed.startsWith('error:')) continue;
    const payload = trimmed.slice('error:'.length).trimStart();
    if (!payload) continue;

    let file = originalFile;
    let line = 1;
    let column = 1;
    let message = payload;
    let hasLocation = false;

    const located = payload.match(/^(.+?):(\d+):(\d+):\s*(.*)$/);
    if (located) {
      file = located[1];
      line = Number(located[2]) || 1;
      column = Number(located[3]) || 1;
      message = located[4] || 'syntax/type error';
      hasLocation = true;
    } else {
      const pathOnly =
        payload.match(/^(.+?\.(?:amb|sirah)):\s*(.*)$/) ||
        payload.match(/^(.+?):\s+(.*)$/);
      // `mumet`, `kedalaman`, etc biasa `path: msg`; rendered snippets tidak
      // pernah diawali `error:`.
      if (pathOnly && (pathOnly[1].includes('/') || pathOnly[1].includes('\\') || pathOnly[1].endsWith('.amb') || pathOnly[1].endsWith('.sirah'))) {
        file = pathOnly[1];
        message = pathOnly[2] || 'Ambalang error';
        hasLocation = true;
      }
    }

    if (tempFile && file === tempFile) file = originalFile;
    if (tempFile && file && tempFile.replace(/\\/g, '/') === String(file).replace(/\\/g, '/')) {
      file = originalFile;
    }

    diagnostics.push({
      file: file || originalFile,
      line: Math.max(1, line),
      column: Math.max(1, column),
      message,
      hasLocation,
      originalFile,
    });
  }

  return diagnostics;
}

function diagnosticRange(diag, lineText = '', lineIndex = Math.max(0, (diag.line || 1) - 1)) {
  const text = String(lineText || '');
  const column = Math.min(Math.max(0, (diag.column || 1) - 1), text.length);
  const line = Math.max(0, lineIndex);

  let start = -1;
  let length = 1;
  const quoted = [...String(diag.message || '').matchAll(/'([^']+)'/g)]
    .map((match) => match[1])
    .filter(Boolean);
  for (const candidate of quoted) {
    let index = text.indexOf(candidate, column);
    if (index === -1) index = text.lastIndexOf(candidate, column);
    if (index === -1) continue;
    if (start === -1 || Math.abs(index - column) < Math.abs(start - column)) {
      start = index;
      length = candidate.length;
    }
  }

  if (start === -1) {
    const word = text.slice(column).match(/^[A-Za-z_][A-Za-z0-9_]*/);
    if (word) {
      start = column;
      length = word[0].length;
    } else {
      start = column;
    }
  }

  const end = Math.min(text.length, start + Math.max(1, length));
  return {
    start: { line, character: start },
    end: { line, character: end },
  };
}

module.exports = {
  SYNTAX_ENTRIES,
  KEYWORDS,
  BUILTIN_FUNCTIONS,
  BUILTIN_TYPES,
  SNIPPETS,
  collectDocumentSymbols,
  insideStringOrComment,
  syntaxContextAt,
  provideSuggestions,
  callContextAt,
  provideSignatureHelp,
  foldingRanges,
  documentSymbols,
  findDefinition,
  documentHighlights,
  renameAt,
  wordAtOffset,
  importSpecs,
  quickFixes,
  parseDiagnostics,
  diagnosticRange,
  findSyntax,
  syntaxDoc,
  keywordDoc,
};
