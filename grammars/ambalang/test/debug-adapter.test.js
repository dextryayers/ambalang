'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { EventEmitter } = require('node:events');

const {
  AmbalangDebugSession,
  breakpointEnvironment,
  normalizePath,
} = require('../debug-adapter');

class FakeStdin extends EventEmitter {
  constructor() {
    super();
    this.written = [];
  }

  write(text) {
    this.written.push(text);
    return true;
  }
}

class FakeChild extends EventEmitter {
  constructor() {
    super();
    this.pid = 1234;
    this.stdout = new EventEmitter();
    this.stderr = new EventEmitter();
    this.stdin = new FakeStdin();
    this.killed = false;
  }

  kill() {
    this.killed = true;
    this.emit('close', 0, null);
  }
}

function makeSession() {
  const child = new FakeChild();
  const spawnCalls = [];
  const messages = [];
  const session = new AmbalangDebugSession({
    compilerPath: 'ambalang',
    spawn: (command, args, options) => {
      spawnCalls.push({ command, args, options });
      return child;
    },
  });
  session.onDidSendMessage((message) => messages.push(message));
  return { session, child, spawnCalls, messages };
}

function request(session, seq, command, args) {
  session.handleMessage({ seq, type: 'request', command, arguments: args });
}

function response(messages, seq) {
  return messages.find((message) => message.type === 'response' && message.request_seq === seq);
}

function event(messages, name) {
  return messages.find((message) => message.type === 'event' && message.event === name);
}

test('debug adapter completes the launch, breakpoint, variables and continue flow', () => {
  const { session, child, spawnCalls, messages } = makeSession();
  const program = path.resolve(__dirname, '..', 'extension.js');

  request(session, 1, 'initialize', { adapterID: 'ambalang' });
  assert.equal(response(messages, 1).success, true);
  assert(event(messages, 'initialized'));

  request(session, 2, 'launch', { program, stopOnEntry: false });
  assert.equal(response(messages, 2).success, true);

  request(session, 3, 'setBreakpoints', {
    source: { path: program },
    breakpoints: [{ line: 5 }, { line: 3 }, { line: 3 }],
  });
  const breakpoints = response(messages, 3).body.breakpoints;
  assert.deepEqual(
    breakpoints.map((item) => item.line),
    [3, 5],
  );

  request(session, 4, 'configurationDone');
  assert.equal(spawnCalls.length, 1);
  assert.deepEqual(spawnCalls[0].args.slice(0, 3), ['run', '--debug', program]);
  assert.equal(
    spawnCalls[0].options.env.AMBALANG_DEBUG_BREAKPOINTS,
    `${normalizePath(program)}|3,${normalizePath(program)}|5`,
  );

  child.stderr.emit(
    'data',
    `@@AMBALANG_DEBUG@@ stopped|${program}|3|tambah|breakpoint\n`,
  );
  const stopped = event(messages, 'stopped');
  assert(stopped);
  assert.equal(stopped.body.reason, 'breakpoint');

  request(session, 5, 'stackTrace', { threadId: 1 });
  const frame = response(messages, 5).body.stackFrames[0];
  assert.equal(frame.name, 'tambah');
  assert.equal(frame.line, 3);
  assert.equal(frame.source.path, program);

  request(session, 6, 'scopes', { frameId: 1 });
  assert.equal(response(messages, 6).body.scopes[0].variablesReference, 1);

  request(session, 7, 'variables', { variablesReference: 1 });
  assert(child.stdin.written.includes('vars\n'));
  child.stderr.emit('data', '@@AMBALANG_DEBUG@@ var|a|angka|1\n');
  child.stderr.emit('data', '@@AMBALANG_DEBUG@@ var|b|?|2\n');
  child.stderr.emit('data', '@@AMBALANG_DEBUG@@ vars-end|\n');
  const variables = response(messages, 7).body.variables;
  assert.deepEqual(
    variables.map((item) => [item.name, item.value]),
    [
      ['a', '1'],
      ['b', '2'],
    ],
  );

  request(session, 8, 'evaluate', { expression: 'a', context: 'watch' });
  assert(child.stdin.written.includes('eval a\n'));
  child.stderr.emit('data', '@@AMBALANG_DEBUG@@ value|a|angka|1\n');
  assert.equal(response(messages, 8).body.result, '1');

  request(session, 9, 'continue', { threadId: 1 });
  assert(child.stdin.written.includes('continue\n'));
  assert(event(messages, 'continued'));

  child.emit('close', 0, null);
  assert(event(messages, 'exited'));
  assert(event(messages, 'terminated'));
  session.dispose();
});

test('debug adapter updates breakpoints while stopped and forwards program output', () => {
  const { session, child, messages } = makeSession();
  const program = path.resolve(__dirname, '..', 'extension.js');
  request(session, 1, 'initialize', {});
  request(session, 2, 'launch', { program, stopOnEntry: true });
  request(session, 3, 'configurationDone');
  child.stderr.emit('data', `@@AMBALANG_DEBUG@@ stopped|${program}|1|utama|step\n`);
  request(session, 4, 'setBreakpoints', {
    source: { path: program },
    breakpoints: [{ line: 9 }],
  });
  assert(child.stdin.written.some((line) => line.startsWith('breakpoints ')));
  child.stdout.emit('data', 'halo\n');
  const output = messages.filter((message) => message.type === 'event' && message.event === 'output');
  assert(output.some((message) => message.body.category === 'stdout' && message.body.output === 'halo\n'));
  session.dispose();
});

test('breakpoint environment is stable and empty when there are no breakpoints', () => {
  assert.equal(breakpointEnvironment(new Map()), '');
  assert.equal(
    breakpointEnvironment(
      new Map([
        ['/tmp/a.amb', [2, 4]],
        ['/tmp/b.amb', [7]],
      ]),
    ),
    '/tmp/a.amb|2,/tmp/a.amb|4,/tmp/b.amb|7',
  );
});
