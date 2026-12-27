#!/usr/bin/env node
/**
 * Self-check for horasio-mcp. No test framework, because a test framework for a
 * 400-line file is another dependency to audit.
 *
 * What it proves:
 *   - the JSON-RPC handshake answers, and answers with the client's version when
 *     it is one we speak;
 *   - a notification gets NO reply (a reply to a notification breaks real clients);
 *   - tools/list and resources/list are non-empty and self-describing;
 *   - every tool declares an object schema, because a client validates against it;
 *   - find_in_mods reports zero honestly, which is the behaviour the whole
 *     "measure before you optimise" rule depends on;
 *   - an unknown method errors, an unknown tool errors, and neither throws.
 */
import { handle, TOOLS, RESOURCES } from './horasio-mcp.mjs';

let pass = 0, fail = 0;
const ok = (name, cond, extra = '') => {
  if (cond) { pass++; console.log(`  ok   ${name}`); }
  else { fail++; console.log(`  FAIL ${name}${extra ? ` :: ${extra}` : ''}`); }
};

console.log('horasio-mcp self-check\n');

/* 1. handshake */
{
  const r = await handle({ jsonrpc: '2.0', id: 1, method: 'initialize', params: { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'test', version: '0' } } });
  ok('initialize replies', !!r?.result, JSON.stringify(r));
  ok('protocol echoed when spoken', r?.result?.protocolVersion === '2025-06-18', r?.result?.protocolVersion);
  ok('tools capability declared', r?.result?.capabilities?.tools !== undefined);
  ok('server name', r?.result?.serverInfo?.name === 'horasio-mcp');
}

/* 2. unknown protocol version falls back instead of failing */
{
  const r = await handle({ jsonrpc: '2.0', id: 2, method: 'initialize', params: { protocolVersion: '1999-01-01' } });
  ok('unknown protocol falls back', typeof r?.result?.protocolVersion === 'string' && r.result.protocolVersion !== '1999-01-01');
}

/* 3. notifications must be silent */
{
  ok('initialized notification is silent', (await handle({ jsonrpc: '2.0', method: 'notifications/initialized' })) === null);
  ok('unknown notification is silent', (await handle({ jsonrpc: '2.0', method: 'notifications/whatever' })) === null);
}

/* 4. ping */
ok('ping replies', !!(await handle({ jsonrpc: '2.0', id: 3, method: 'ping' }))?.result);

/* 5. tools/list */
{
  const r = await handle({ jsonrpc: '2.0', id: 4, method: 'tools/list' });
  const tools = r.result.tools;
  ok('tools listed', tools.length >= 8, String(tools.length));
  ok('every tool has a description', tools.every((t) => t.description && t.description.length > 20));
  ok('every schema is an object', tools.every((t) => t.inputSchema?.type === 'object'));
  ok('names match the registry', JSON.stringify(tools.map((t) => t.name).sort()) === JSON.stringify(Object.keys(TOOLS).sort()));
}

/* 6. resources/list + read */
{
  const l = await handle({ jsonrpc: '2.0', id: 5, method: 'resources/list' });
  ok('resources listed', l.result.resources.length >= 2, String(l.result.resources.length));
  const r = await handle({ jsonrpc: '2.0', id: 6, method: 'resources/read', params: { uri: 'horasio://skill/kernels' } });
  ok('skill resource reads', typeof r.result?.contents?.[0]?.text === 'string' && r.result.contents[0].text.includes('Reguli care nu se încalcă'));
}

/* 7. errors, not throws */
{
  ok('unknown method errors', (await handle({ jsonrpc: '2.0', id: 7, method: 'nope' }))?.error?.code === -32601);
  ok('unknown tool errors', (await handle({ jsonrpc: '2.0', id: 8, method: 'tools/call', params: { name: 'nope' } }))?.error?.code === -32602);
  ok('unknown resource errors', (await handle({ jsonrpc: '2.0', id: 9, method: 'resources/read', params: { uri: 'horasio://nope' } }))?.error?.code === -32602);
}

/* 8. the honest-zero behaviour */
{
  const r = await handle({ jsonrpc: '2.0', id: 10, method: 'tools/call', params: { name: 'find_in_mods', arguments: { pattern: 'thisPatternCannotExistAnywhere12345' } } });
  const body = JSON.parse(r.result.content[0].text);
  ok('find_in_mods scans real files', body.files_scanned > 0, String(body.files_scanned));
  ok('find_in_mods reports zero as zero', body.total_matches === 0);
  ok('find_in_mods refuses to call zero an action', /ZERO MATCHES/.test(body.verdict));
}

/* 9. path escape is refused */
{
  const r = await handle({ jsonrpc: '2.0', id: 11, method: 'tools/call', params: { name: 'read_log', arguments: { path: '../../etc/passwd' } } });
  const body = JSON.parse(r.result.content[0].text);
  ok('read_log refuses to escape the repo', body.ok === false && /escapes/.test(body.reason));
}

/* 9b. the annotations shape, which broke this file twice */
{
  // The endpoint returns a BARE ARRAY. Reading `.annotations` off it gave
  // undefined, and undefined was reported as "no annotations" -- the same shape as
  // "clean". Then reading it as an object threw, and a throw was swallowed by a
  // `catch { continue }`, so the loop walked all twenty runs and answered nothing.
  // The parser is now exported behaviour: both shapes, or null. Never [].
  const { annotationsOf } = await import('./horasio-mcp.mjs');
  ok('bare array accepted', annotationsOf([{ title: 'x' }]).length === 1);
  ok('wrapped object accepted', annotationsOf({ annotations: [{ title: 'y' }] }).length === 1);
  ok('empty array is empty, not null', Array.isArray(annotationsOf([])) && annotationsOf([]).length === 0);
  ok('unknown shape is null, not []', annotationsOf({ nope: 1 }) === null);
  ok('null input is null', annotationsOf(null) === null);
}

/* 10. every tool returns a JSON body, not a bare value, on this machine */
{
  for (const name of ['server_status', 'kernel_list', 'list_workflows']) {
    const r = await handle({ jsonrpc: '2.0', id: 100, method: 'tools/call', params: { name, arguments: {} } });
    ok(`${name} answers`, !r.result?.isError, r.result?.content?.[0]?.text?.slice(0, 120));
  }
}

console.log(`\n${pass} passed, ${fail} failed`);
process.exit(fail ? 1 : 0);
