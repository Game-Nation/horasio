#!/usr/bin/env node
/**
 * horasio-mcp — a Model Context Protocol server for this repository.
 *
 * WHY IT EXISTS
 * -------------
 * Answering "did clippy run" cost three `gh api` calls, a YAML read and a peek at
 * the annotations endpoint, because job logs live on blob.core.windows.net and are
 * unreachable from where the agent runs. `ci_status` makes that one call.
 *
 * THE THREE THINGS THAT WILL NOT HAPPEN HERE
 * ------------------------------------------
 *  1. No dependency. JSON-RPC over stdio is a few hundred lines; a package tree is
 *     a supply chain and an audit. There are zero `require`s outside Node core.
 *  2. No write. Every tool below reads. A server that can `git push` from a tool
 *     call is a server that can push while nobody is watching.
 *  3. No inventing a number. If `gh` is missing, a file is absent or a command
 *     fails, the tool returns `{ok:false, reason:"..."}`. A tool that answers on
 *     failure is how "215 tests passed" gets quoted about a run that never
 *     compiled.
 *
 * RUN
 * ---
 *   node tools/mcp/horasio-mcp.mjs           # speaks MCP on stdin/stdout
 *   node tools/mcp/horasio-mcp.test.mjs      # self-check, no framework
 *
 * WIRE IT INTO A CLIENT
 * ---------------------
 *   { "mcpServers": { "horasio": {
 *       "command": "node",
 *       "args": ["/home/user/horasio/tools/mcp/horasio-mcp.mjs"] } } }
 */

import { readFile, readdir, stat } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { execFile } from 'node:child_process';
import { join, dirname, resolve, basename } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createInterface } from 'node:readline';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '../..');

/* ------------------------------------------------------------------ utils */

/** Run a command, never throw. Returns {ok, out, code}. */
function run(cmd, args, { timeout = 60_000, cwd = ROOT } = {}) {
  return new Promise((done) => {
    execFile(cmd, args, { cwd, timeout, maxBuffer: 8 * 1024 * 1024 }, (err, stdout, stderr) => {
      if (err) {
        const code = typeof err.code === 'number' ? err.code : -1;
        done({ ok: false, out: (stdout || stderr || String(err.message)).trim(), code, err: err.code === 'ENOENT' ? `${cmd} not installed` : undefined });
      } else {
        done({ ok: true, out: (stdout || '').trim(), code: 0 });
      }
    });
  });
}

async function readText(file, limit = 200) {
  const abs = join(ROOT, file);
  if (!existsSync(abs)) return { ok: false, reason: `missing: ${file}` };
  const txt = await readFile(abs, 'utf8');
  const lines = txt.split('\n');
  return { ok: true, file, lines: lines.length, text: lines.slice(-limit).join('\n') };
}

/** The kernels are the Cargo workspace members; the filesystem is the list. */
async function kernels() {
  const dir = join(ROOT, 'native/kernels');
  if (!existsSync(dir)) return [];
  const ents = await readdir(dir, { withFileTypes: true });
  return ents.filter((e) => e.isDirectory()).map((e) => e.name).sort();
}

function annotationsOf(parsed) {
  // The endpoint returns a BARE ARRAY. This code first read `.annotations`, found
  // undefined and reported "no annotations" -- which is indistinguishable from
  // "clean". That is the same failure the clippy counter was added to prevent, so
  // the shape is accepted both ways and an unparseable body is an error, not zero.
  if (Array.isArray(parsed)) return parsed;
  if (parsed && Array.isArray(parsed.annotations)) return parsed.annotations;
  return null;
}

function text(s) { return [{ type: 'text', text: s }]; }
function fail(what) { return { content: text(JSON.stringify({ ok: false, reason: what }, null, 2)), isError: true }; }

/* ------------------------------------------------------------------ tools */

const TOOLS = {
  server_status: {
    description: 'Repository identity and what this server can see: root, branch, head commit, kernel count, whether gh/node/cargo are present. Start here when a claim and a file disagree.',
    inputSchema: { type: 'object', properties: {}, additionalProperties: false },
    async handler() {
      const [head, branch, gh, node, cargo] = await Promise.all([
        run('git', ['rev-parse', 'HEAD']),
        run('git', ['rev-parse', '--abbrev-ref', 'HEAD']),
        run('gh', ['--version']),
        run('node', ['--version']),
        run('cargo', ['--version']),
      ]);
      const k = await kernels();
      return {
        root: ROOT,
        branch: branch.ok ? branch.out : `unknown (${branch.err || branch.out})`,
        head: head.ok ? head.out.slice(0, 12) : 'unknown',
        kernels: k,
        kernel_count: k.length,
        have: { gh: gh.ok, node: node.ok, cargo: cargo.ok },
        note: cargo.ok ? 'cargo present' : 'no rust toolchain here: validate via Python simulation + CI, do not retry rustup (exec format error)',
      };
    },
  },

  ci_status: {
    description: 'Latest workflow runs for this repo, with the annotation that proves a step ran. Reproduces the three gh api calls normally needed. Optionally fetch annotations for one run id.',
    inputSchema: {
      type: 'object',
      properties: {
        limit: { type: 'integer', minimum: 1, maximum: 30, description: 'how many runs (default 8)' },
        run_id: { type: 'integer', description: 'if set, return annotations for this run instead of the list' },
      },
      additionalProperties: false,
    },
    async handler({ limit = 8, run_id } = {}) {
      const REPO = 'iZentric/horasio';
      if (run_id) {
        // NO --jq INTERPOLATION, ANYWHERE. `--jq '"\(.id)"'` was mangled in transit
        // once already, and a mangled jq does not fail: it returns strings that look
        // like expressions, which then read as "no annotations". Parse JSON in Node.
        const jobs = await run('gh', ['api', `repos/${REPO}/actions/runs/${run_id}/jobs`]);
        if (!jobs.ok) return fail(`gh api jobs failed: ${jobs.out}`);
        let parsed;
        try { parsed = JSON.parse(jobs.out); } catch (e) { return fail(`jobs was not JSON: ${e.message}`); }
        const out = [];
        for (const j of parsed.jobs || []) {
          const a = await run('gh', ['api', `repos/${REPO}/check-runs/${j.id}/annotations`]);
          let notes = [];
          if (a.ok) {
            try {
              const raw = annotationsOf(JSON.parse(a.out));
              notes = raw === null ? [{ level: 'error', title: 'bad shape', message: 'annotations body was neither an array nor {annotations:[]}' }]
                : raw.map((n) => ({ level: n.annotation_level, title: n.title, message: n.message }));
            } catch { notes = [{ level: 'error', title: 'unparseable', message: a.out.slice(0, 200) }]; }
          }
          out.push({ job_id: j.id, job: j.name, status: j.status, conclusion: j.conclusion || null, annotations: notes });
        }
        return { run_id, jobs: out, hint: 'annotations are the only readable log channel: job logs live on blob.core.windows.net and are unreachable' };
      }
      const r = await run('gh', ['run', 'list', '--limit', String(limit), '--json', 'databaseId,name,status,conclusion,headSha,createdAt']);
      if (!r.ok) return fail(`gh run list failed: ${r.out}`);
      let data;
      try { data = JSON.parse(r.out); } catch (e) { return fail(`run list was not JSON: ${e.message}`); }
      const runs = data.map((x) => ({ id: x.databaseId, name: x.name, status: x.status, conclusion: x.conclusion || null, sha: (x.headSha || '').slice(0, 8), at: x.createdAt }));
      return { runs, note: 'a green run with no annotations may mean the step never ran -- look for an explicit counter' };
    },
  },

  kernel_list: {
    description: 'The Rust kernels in native/kernels, with the crate name from each Cargo.toml and its test count if the source says so. This is the ground truth for "how many kernels".',
    inputSchema: { type: 'object', properties: {}, additionalProperties: false },
    async handler() {
      const out = [];
      for (const k of await kernels()) {
        const p = join(ROOT, 'native/kernels', k, 'Cargo.toml');
        let name = k;
        if (existsSync(p)) {
          const t = await readFile(p, 'utf8');
          const m = t.match(/^\s*name\s*=\s*"([^"]+)"/m);
          if (m) name = m[1];
        }
        out.push({ dir: k, crate: name });
      }
      return { count: out.length, kernels: out };
    },
  },

  rust_tests: {
    description: 'Run `cargo test` for one kernel (or all). Refuses instead of guessing when there is no toolchain in this environment.',
    inputSchema: {
      type: 'object',
      properties: {
        kernel: { type: 'string', description: 'kernel directory name; omit for the whole workspace' },
        release: { type: 'boolean', description: 'use --release (what CI uses), default true' },
        timeout_s: { type: 'integer', minimum: 10, maximum: 900 },
      },
      additionalProperties: false,
    },
    async handler({ kernel, release = true, timeout_s = 600 } = {}) {
      const has = await run('cargo', ['--version']);
      if (!has.ok) return fail('no cargo in this environment; use the kernel tests workflow');
      const args = ['test'];
      if (kernel) {
        const ks = await kernels();
        if (!ks.includes(kernel)) return fail(`unknown kernel "${kernel}"; known: ${ks.join(', ')}`);
        args.push('-p', kernel);
      } else {
        args.push('--all-targets');
      }
      if (release) args.push('--release');
      const r = await run('cargo', args, { cwd: join(ROOT, 'native'), timeout: timeout_s * 1000 });
      const passed = [...r.out.matchAll(/test result: ok\. (\d+) passed/g)].reduce((a, m) => a + Number(m[1]), 0);
      const failed = [...r.out.matchAll(/(\d+) failed/g)].reduce((a, m) => a + Number(m[1]), 0);
      return { ok: r.ok, kernel: kernel || 'workspace', passed, failed, tail: r.out.split('\n').slice(-25).join('\n') };
    },
  },

  bench_latest: {
    description: 'The most recent hold receipt or kernel benchmark in the repo, as text, with its path and age. The number and the file that backs it, never the number alone.',
    inputSchema: {
      type: 'object',
      properties: {
        kind: { type: 'string', enum: ['hold', 'kernel', 'any'], description: 'which family (default any)' },
        lines: { type: 'integer', minimum: 20, maximum: 2000 },
      },
      additionalProperties: false,
    },
    async handler({ kind = 'any', lines = 120 } = {}) {
      const dirs = kind === 'hold' ? ['bench/hold'] : kind === 'kernel' ? ['bench/results', 'bench'] : ['bench/hold', 'bench/results', 'bench'];
      const found = [];
      for (const d of dirs) {
        const abs = join(ROOT, d);
        if (!existsSync(abs)) continue;
        for (const f of await readdir(abs)) {
          const p = join(abs, f);
          try {
            const s = await stat(p);
            if (s.isFile()) found.push({ path: `${d}/${f}`, mtime: s.mtimeMs, size: s.size });
          } catch { /* raced with a writer */ }
        }
      }
      if (!found.length) return fail(`no receipts under ${dirs.join(', ')}`);
      found.sort((a, b) => b.mtime - a.mtime);
      const top = found[0];
      const r = await readText(top.path, lines);
      return { path: top.path, age_hours: Math.round(((Date.now() - top.mtime) / 36e5) * 10) / 10, bytes: top.size, text: r.ok ? r.text : r.reason, siblings: found.slice(0, 5).map((x) => x.path) };
    },
  },

  read_log: {
    description: 'Tail a log or receipt in the repo with an optional substring filter. Paths are relative to the repo root and cannot escape it.',
    inputSchema: {
      type: 'object',
      properties: {
        path: { type: 'string', description: 'e.g. .live/hold-diag.txt or bench/hold/<file>' },
        lines: { type: 'integer', minimum: 1, maximum: 2000 },
        filter: { type: 'string', description: 'case-insensitive substring' },
      },
      required: ['path'],
      additionalProperties: false,
    },
    async handler({ path, lines = 200, filter } = {}) {
      const abs = resolve(ROOT, path);
      if (!abs.startsWith(ROOT + '/')) return fail(`path escapes the repo: ${path}`);
      if (!existsSync(abs)) return fail(`missing: ${path}`);
      const txt = await readFile(abs, 'utf8');
      let ls = txt.split('\n');
      if (filter) ls = ls.filter((l) => l.toLowerCase().includes(filter.toLowerCase()));
      return { path, matched: ls.length, text: ls.slice(-lines).join('\n') };
    },
  },

  clippy_last: {
    description: 'The last clippy verdict from CI annotations: whether it ran, how many warnings and errors. Distinguishes "clean" from "did not run" -- the exact confusion that cost four runs.',
    inputSchema: { type: 'object', properties: {}, additionalProperties: false },
    async handler() {
      const REPO = 'iZentric/horasio';
      const list = await run('gh', ['run', 'list', '--limit', '20', '--json', 'databaseId,name,conclusion']);
      if (!list.ok) return fail(`gh run list failed: ${list.out}`);
      let runs;
      try { runs = JSON.parse(list.out); } catch (e) { return fail(`run list was not JSON: ${e.message}`); }
      const kernelRuns = runs.filter((r) => /kernel/i.test(r.name) && r.conclusion === 'success');
      if (!kernelRuns.length) return fail('no successful kernel run in the last 20 runs');
      for (const r of kernelRuns) {
        const jobs = await run('gh', ['api', `repos/${REPO}/actions/runs/${r.databaseId}/jobs`]);
        if (!jobs.ok) continue;
        let jd;
        try { jd = JSON.parse(jobs.out); } catch { continue; }
        const job = (jd.jobs || [])[0];
        if (!job) continue;
        const a = await run('gh', ['api', `repos/${REPO}/check-runs/${job.id}/annotations`]);
        if (!a.ok) continue;
        let notes;
        try { notes = annotationsOf(JSON.parse(a.out)); } catch { continue; }
        if (!notes) continue;
        const clippy = notes.find((n) => n.title === 'clippy result');
        if (clippy) {
          return {
            run_id: r.databaseId,
            job_id: job.id,
            verdict: clippy.message.trim(),
            meaning: clippy.message.includes('ran=yes')
              ? 'clippy executed; the counts are real'
              : 'clippy did NOT execute; zero warnings would be meaningless',
            other_annotations: notes.filter((n) => n.title !== 'clippy result').map((n) => n.title || n.message.slice(0, 80)),
          };
        }
      }
      return fail('no "clippy result" annotation in the last 20 successful kernel runs -- either the step did not run or these runs predate the counter');
    },
  },

  find_in_mods: {
    description: 'Search the Java sources for a pattern and report the count per file, with a hard warning when the count is zero: a proposed optimisation with no call site is not an optimisation. Use this before any "make it faster" claim.',
    inputSchema: {
      type: 'object',
      properties: {
        pattern: { type: 'string', description: 'grep -E pattern, e.g. "\\.remove\\(" or containsKey' },
        path: { type: 'string', description: 'subtree, default mods' },
      },
      required: ['pattern'],
      additionalProperties: false,
    },
    async handler({ pattern, path = 'mods' } = {}) {
      const dir = join(ROOT, path);
      if (!existsSync(dir)) return fail(`missing directory: ${path}`);
      const files = (await run('find', [path, '-name', '*.java'])).out.split('\n').filter(Boolean);
      if (!files.length) return fail(`no .java under ${path}`);
      const hits = [];
      let total = 0;
      for (const f of files) {
        const g = await run('grep', ['-cE', pattern, join(ROOT, f)]);
        const n = g.ok ? Number(g.out) || 0 : 0;
        if (n) { hits.push({ file: f, count: n }); total += n; }
      }
      hits.sort((a, b) => b.count - a.count);
      return {
        pattern, files_scanned: files.length, total_matches: total,
        hits: hits.slice(0, 20),
        verdict: total === 0
          ? 'ZERO MATCHES: this optimisation has no call site in the code. Do not propose it as an action. (This is how entry() and swap_remove both turned out.)'
          : `${total} matches in ${hits.length} files`,
      };
    },
  },

  list_workflows: {
    description: 'Every workflow in .github/workflows with its name, triggers and concurrency group. Answers "is anything already covering this" before a new file is added.',
    inputSchema: { type: 'object', properties: {}, additionalProperties: false },
    async handler() {
      const dir = join(ROOT, '.github/workflows');
      if (!existsSync(dir)) return fail('no .github/workflows');
      const out = [];
      for (const f of (await readdir(dir)).filter((x) => /\.ya?ml$/.test(x)).sort()) {
        const t = await readFile(join(dir, f), 'utf8');
        const name = (t.match(/^name:\s*"?(.+?)"?\s*$/m) || [, f])[1];
        const on = /^\s{2}(push|pull_request|workflow_dispatch|schedule|workflow_run):/gm;
        const triggers = [...t.matchAll(on)].map((m) => m[1]);
        const conc = /concurrency:/.test(t);
        const timeout = (t.match(/timeout-minutes:\s*(\d+)/) || [, ''])[1];
        out.push({ file: f, name, triggers: [...new Set(triggers)], concurrency: conc, timeout_minutes: timeout ? Number(timeout) : null });
      }
      return { count: out.length, no_concurrency: out.filter((w) => !w.concurrency).map((w) => w.file), workflows: out };
    },
  },
};

/* -------------------------------------------------------------- resources */

const RESOURCES = {
  'horasio://docs/state': {
    description: 'Current state: what is open, what is measured, what is blocked.',
    async load() {
      const p = 'docs/EXPLICATIE-TOT-CORPUSUL.md';
      if (!existsSync(join(ROOT, p))) return '# missing\n';
      const t = await readFile(join(ROOT, p), 'utf8');
      const i = t.indexOf('# PARTEA 8');
      return i >= 0 ? t.slice(i) : t.slice(-8000);
    },
  },
  'horasio://skill/kernels': {
    description: 'The rules for touching native/ — the same text an agent loads as a skill.',
    async load() { return (await readText('.github/skills/horasio-kernels/SKILL.md', 400)).text ?? ''; },
  },
  'horasio://bench/latest': {
    description: 'The newest hold receipt, verbatim.',
    async load() {
      const r = await TOOLS.bench_latest.handler({ kind: 'hold', lines: 400 });
      return JSON.stringify(r, null, 2);
    },
  },
};

/* ------------------------------------------------------------- JSON-RPC */

const SERVER_INFO = { name: 'horasio-mcp', version: '1.0.0' };
const PROTOCOLS = ['2025-06-18', '2025-03-26', '2024-11-05'];

async function handle(msg) {
  const { id, method, params } = msg;
  const reply = (result) => ({ jsonrpc: '2.0', id, result });
  const error = (code, message) => ({ jsonrpc: '2.0', id, error: { code, message } });

  switch (method) {
    case 'initialize': {
      const want = params?.protocolVersion;
      return reply({
        protocolVersion: PROTOCOLS.includes(want) ? want : PROTOCOLS[0],
        capabilities: { tools: { listChanged: false }, resources: { listChanged: false, subscribe: false } },
        serverInfo: SERVER_INFO,
        instructions: 'Read-only. Every number carries the file or run it came from. A tool that cannot answer says so instead of guessing.',
      });
    }
    case 'notifications/initialized':
    case 'initialized':
      return null; // notification: no reply, ever

    case 'ping':
      return reply({});

    case 'tools/list':
      return reply({
        tools: Object.entries(TOOLS).map(([name, t]) => ({ name, description: t.description, inputSchema: t.inputSchema })),
      });

    case 'tools/call': {
      const name = params?.name;
      const t = TOOLS[name];
      if (!t) return error(-32602, `unknown tool: ${name}`);
      try {
        const result = await t.handler(params?.arguments || {});
        if (result && result.content) return reply(result);
        return reply({ content: text(JSON.stringify(result, null, 2)) });
      } catch (e) {
        return reply({ content: text(`tool threw: ${e.message}`), isError: true });
      }
    }

    case 'resources/list':
      return reply({
        resources: Object.entries(RESOURCES).map(([uri, r]) => ({ uri, name: basename(uri), description: r.description, mimeType: 'text/markdown' })),
      });

    case 'resources/read': {
      const uri = params?.uri;
      const r = RESOURCES[uri];
      if (!r) return error(-32602, `unknown resource: ${uri}`);
      const body = await r.load();
      return reply({ contents: [{ uri, mimeType: 'text/markdown', text: body }] });
    }

    case 'prompts/list':
      return reply({ prompts: [] });

    default:
      if (id === undefined) return null; // unknown notification: ignore per spec
      return error(-32601, `method not found: ${method}`);
  }
}

function main() {
  const rl = createInterface({ input: process.stdin, terminal: false });
  // IN-FLIGHT WORK MUST FINISH BEFORE THE PROCESS EXITS.
  // ------------------------------------------------
  // This used to be `rl.on('close', () => process.exit(0))`, and it dropped
  // replies: a client that writes two frames and closes stdin (a pipe, a test,
  // any batch invocation) got the first answer and silence for the second --
  // because `process.exit` does not wait for a handler that is still awaiting
  // `gh`. Measured, in this repo, on `clippy_last`. Closing stdin now means
  // "no more requests", not "abandon the ones you have".
  let pending = 0;
  let closed = false;
  const maybeExit = () => { if (closed && pending === 0) process.exit(0); };

  // stdout carries protocol frames only. Anything diagnostic goes to stderr, or it
  // corrupts the stream -- the single most common way an MCP server "does not work".
  rl.on('line', async (line) => {
    const s = line.trim();
    if (!s) return;
    let msg;
    try { msg = JSON.parse(s); } catch { process.stderr.write(`horasio-mcp: not JSON: ${s.slice(0, 120)}\n`); return; }
    pending++;
    try {
      const res = await handle(msg);
      if (res) process.stdout.write(JSON.stringify(res) + '\n');
    } catch (e) {
      // A handler that throws must still produce a frame: a client waiting on an
      // id that never answers hangs until its own timeout, with no clue why.
      if (msg.id !== undefined) {
        process.stdout.write(JSON.stringify({ jsonrpc: '2.0', id: msg.id, error: { code: -32603, message: `internal: ${e.message}` } }) + '\n');
      }
    } finally {
      pending--;
      maybeExit();
    }
  });
  rl.on('close', () => { closed = true; maybeExit(); });
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();

export { TOOLS, RESOURCES, handle, SERVER_INFO, annotationsOf };
