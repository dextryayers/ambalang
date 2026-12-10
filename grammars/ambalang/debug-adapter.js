'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { spawn } = require('node:child_process');

const DEBUG_PREFIX = '@@AMBALANG_DEBUG@@ ';

class Emitter {
  constructor() {
    this.listeners = new Set();
    this.event = (listener) => {
      this.listeners.add(listener);
      return {
        dispose: () => this.listeners.delete(listener),
      };
    };
  }

  fire(value) {
    for (const listener of [...this.listeners]) listener(value);
  }

  dispose() {
    this.listeners.clear();
  }
}

function normalizePath(value) {
  const resolved = path.resolve(String(value));
  try {
    return fs.realpathSync.native
      ? fs.realpathSync.native(resolved)
      : fs.realpathSync(resolved);
  } catch {
    return resolved;
  }
}

function breakpointEnvironment(breakpoints) {
  const parts = [];
  for (const [file, lines] of breakpoints) {
    for (const line of lines) parts.push(`${file}|${line}`);
  }
  return parts.join(',');
}

class AmbalangDebugSession {
  constructor(options = {}) {
    this.compilerPath = options.compilerPath || 'ambalang';
    this.spawn = options.spawn || spawn;
    this.emitter = new Emitter();
    this.onDidSendMessage = this.emitter.event;
    this.seq = 1;
    this.breakpoints = new Map();
    this.launchConfig = null;
    this.child = null;
    this.stopped = null;
    this.stderrBuffer = '';
    this.currentVariables = [];
    this.variablesRequest = null;
    this.evaluateRequest = null;
    this.disposed = false;
  }

  handleMessage(message) {
    if (!message || message.type !== 'request') return;
    try {
      this.handleRequest(message);
    } catch (error) {
      this.error(message, error && error.message ? error.message : String(error));
    }
  }

  dispose() {
    if (this.disposed) return;
    this.disposed = true;
    this.stopChild();
    this.emitter.dispose();
  }

  send(message) {
    const payload = { seq: this.seq++, type: message.type, ...message };
    this.emitter.fire(payload);
  }

  respond(request, body) {
    this.send({
      type: 'response',
      request_seq: request.seq,
      command: request.command,
      success: true,
      body,
    });
  }

  error(request, message) {
    this.send({
      type: 'response',
      request_seq: request.seq,
      command: request.command,
      success: false,
      message: String(message),
    });
  }

  event(event, body) {
    this.send({ type: 'event', event, body });
  }

  handleRequest(request) {
    switch (request.command) {
      case 'initialize':
        this.respond(request, {
          supportsConfigurationDoneRequest: true,
          supportsEvaluateForHovers: true,
          supportsTerminateRequest: true,
          supportTerminateDebuggee: true,
          exceptionBreakpointFilters: [],
        });
        this.event('initialized');
        return;
      case 'launch':
        this.launchConfig = request.arguments || {};
        this.respond(request);
        return;
      case 'setBreakpoints':
        this.setBreakpoints(request);
        return;
      case 'setExceptionBreakpoints':
        this.respond(request, { breakpoints: [] });
        return;
      case 'configurationDone':
        this.respond(request);
        this.startProgram();
        return;
      case 'threads':
        this.respond(request, { threads: [{ id: 1, name: 'utama' }] });
        return;
      case 'stackTrace':
        this.respond(request, { stackFrames: this.stackFrames(), totalFrames: this.stopped ? 1 : 0 });
        return;
      case 'scopes':
        this.respond(request, {
          scopes: this.stopped
            ? [{ name: 'Lokal', variablesReference: 1, expensive: false }]
            : [],
        });
        return;
      case 'variables':
        this.variables(request);
        return;
      case 'evaluate':
        this.evaluate(request);
        return;
      case 'continue':
        this.resume(request, 'continue');
        return;
      case 'next':
      case 'stepIn':
        this.resume(request, 'step');
        return;
      case 'stepOut':
        this.error(request, 'stepOut durung didhukung dening debugger Ambalang');
        return;
      case 'pause':
        this.error(request, 'pause durung didhukung; program mung bisa mandheg ing breakpoint utawa step');
        return;
      case 'source':
        this.source(request);
        return;
      case 'disconnect':
      case 'terminate':
        this.respond(request);
        this.stopChild();
        return;
      default:
        this.error(request, `printah DAP '${request.command}' ora didhukung`);
    }
  }

  setBreakpoints(request) {
    const args = request.arguments || {};
    const source = args.source || {};
    const file = source.path || source.name;
    if (!file) {
      this.error(request, 'sumber breakpoint ora duwe path');
      return;
    }
    const normalized = normalizePath(file);
    const lines = [...new Set((args.breakpoints || []).map((item) => Number(item.line)).filter((line) => line > 0))].sort(
      (a, b) => a - b,
    );
    if (lines.length === 0) this.breakpoints.delete(normalized);
    else this.breakpoints.set(normalized, lines);

    const env = breakpointEnvironment(this.breakpoints);
    if (this.child && this.stopped) this.write(`breakpoints ${env}\n`);
    this.respond(request, {
      breakpoints: lines.map((line) => ({ verified: true, line })),
    });
  }

  stackFrames() {
    if (!this.stopped) return [];
    const file = this.stopped.file;
    return [
      {
        id: 1,
        name: this.stopped.function || '?',
        source: { name: path.basename(file), path: file },
        line: this.stopped.line,
        column: 1,
      },
    ];
  }

  variables(request) {
    if (!this.stopped || !this.child) {
      this.error(request, 'variabel mung kasedhiya nalika program mandheg');
      return;
    }
    if (request.arguments && request.arguments.variablesReference !== 1) {
      this.error(request, 'referensi variabel ora dingerteni');
      return;
    }
    if (this.variablesRequest) {
      this.error(request, 'panjaluk variabel sadurunge durung rampung');
      return;
    }
    this.variablesRequest = request;
    this.currentVariables = [];
    this.write('vars\n');
  }

  evaluate(request) {
    if (!this.stopped || !this.child) {
      this.error(request, 'evaluasi mung kasedhiya nalika program mandheg');
      return;
    }
    const expression = String((request.arguments && request.arguments.expression) || '').trim();
    if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(expression)) {
      this.error(request, 'mung jeneng variabel sing bisa dievaluasi');
      return;
    }
    if (this.evaluateRequest) {
      this.error(request, 'panjaluk evaluasi sadurunge durung rampung');
      return;
    }
    this.evaluateRequest = request;
    this.write(`eval ${expression}\n`);
  }

  resume(request, command) {
    if (!this.stopped || !this.child) {
      this.error(request, 'program ora mandheg');
      return;
    }
    this.respond(request, { allThreadsContinued: true });
    this.stopped = null;
    this.write(`${command}\n`);
    this.event('continued', { threadId: 1, allThreadsContinued: true });
  }

  source(request) {
    const source = (request.arguments && request.arguments.source) || {};
    const file = source.path;
    if (!file) {
      this.error(request, 'sumber ora duwe path');
      return;
    }
    try {
      this.respond(request, { content: fs.readFileSync(file, 'utf8') });
    } catch (error) {
      this.error(request, `ora bisa maca '${file}': ${error.message || error}`);
    }
  }

  startProgram() {
    if (this.child) return;
    const config = this.launchConfig || {};
    const program = config.program;
    if (!program) {
      this.event('output', { category: 'stderr', output: 'program kanggo debug ora disetel\n' });
      this.event('terminated');
      return;
    }
    const resolved = path.resolve(String(program));
    if (!fs.existsSync(resolved)) {
      this.event('output', { category: 'stderr', output: `berkas ora ditemokake: ${resolved}\n` });
      this.event('terminated');
      return;
    }

    const args = ['run', '--debug', resolved];
    if (Array.isArray(config.args) && config.args.length > 0) args.push('--', ...config.args.map(String));
    const env = {
      ...process.env,
      AMBALANG_DEBUG_BREAKPOINTS: breakpointEnvironment(this.breakpoints),
      AMBALANG_DEBUG_STOP_ON_ENTRY: config.stopOnEntry ? '1' : '0',
    };

    try {
      this.child = this.spawn(this.compilerPath, args, {
        cwd: path.dirname(resolved),
        env,
        stdio: ['pipe', 'pipe', 'pipe'],
        windowsHide: true,
        shell: false,
      });
    } catch (error) {
      this.event('output', {
        category: 'stderr',
        output: `ora bisa mbukak compiler '${this.compilerPath}': ${error.message || error}\n`,
      });
      this.event('terminated');
      return;
    }
    this.event('process', { name: 'ambalang', systemProcessId: this.child.pid });

    this.child.stdout.on('data', (chunk) => {
      this.event('output', { category: 'stdout', output: String(chunk) });
    });
    this.child.stderr.on('data', (chunk) => this.handleStderr(String(chunk)));
    this.child.on('error', (error) => {
      this.event('output', {
        category: 'stderr',
        output: `debugger gagal: ${error && error.message ? error.message : error}\n`,
      });
    });
    this.child.on('close', (code) => {
      this.child = null;
      this.stopped = null;
      this.event('exited', { exitCode: code === null ? 0 : code });
      this.event('terminated');
    });
    this.child.stdin.on('error', () => {});
  }

  handleStderr(chunk) {
    this.stderrBuffer += chunk;
    let index;
    while ((index = this.stderrBuffer.indexOf('\n')) !== -1) {
      const line = this.stderrBuffer.slice(0, index).replace(/\r$/, '');
      this.stderrBuffer = this.stderrBuffer.slice(index + 1);
      this.handleDebugLine(line);
    }
  }

  handleDebugLine(line) {
    if (!line.startsWith(DEBUG_PREFIX)) {
      if (line) this.event('output', { category: 'stderr', output: `${line}\n` });
      return;
    }
    const payload = line.slice(DEBUG_PREFIX.length);
    const parts = payload.split('|');
    const kind = parts.shift();
    if (kind === 'stopped') {
      const file = parts.shift() || '';
      const lineNumber = Number(parts.shift()) || 1;
      const func = parts.shift() || '?';
      const reason = parts.shift() || 'breakpoint';
      this.stopped = { file, line: lineNumber, function: func, reason };
      this.event('stopped', {
        reason,
        threadId: 1,
        allThreadsStopped: true,
        description: `${file}:${lineNumber} ing ${func}`,
      });
      return;
    }
    if (kind === 'var') {
      const name = parts.shift() || '';
      const type = parts.shift() || '';
      this.currentVariables.push({
        name,
        type,
        value: parts.join('|'),
        variablesReference: 0,
      });
      return;
    }
    if (kind === 'vars-end') {
      if (this.variablesRequest) {
        this.respond(this.variablesRequest, { variables: this.currentVariables });
        this.variablesRequest = null;
        this.currentVariables = [];
      }
      return;
    }
    if (kind === 'value') {
      const name = parts.shift() || '';
      const type = parts.shift() || '';
      const value = parts.join('|');
      if (this.evaluateRequest) {
        this.respond(this.evaluateRequest, {
          result: value,
          type,
          variablesReference: 0,
        });
        this.evaluateRequest = null;
      } else {
        this.event('output', { category: 'stderr', output: `${name} = ${value}\n` });
      }
      return;
    }
    if (kind === 'error') {
      const message = parts.join('|') || 'kesalahan debugger';
      if (this.evaluateRequest) {
        this.error(this.evaluateRequest, message);
        this.evaluateRequest = null;
      } else {
        this.event('output', { category: 'stderr', output: `${message}\n` });
      }
    }
  }

  write(text) {
    if (this.child && this.child.stdin) this.child.stdin.write(text);
  }

  stopChild() {
    if (this.child) {
      const child = this.child;
      this.child = null;
      this.stopped = null;
      try {
        child.kill();
      } catch {
        // proses wis mati
      }
    }
  }
}

module.exports = {
  AmbalangDebugSession,
  breakpointEnvironment,
  normalizePath,
};
