import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { setTimeout as delay } from 'node:timers/promises';

const records = [];
let ssr = 'success';
const renderer = createServer(async (req, res) => {
  let body = '';
  for await (const chunk of req) body += chunk;
  res.setHeader('content-type', 'application/json');
  if (req.url === '/echo') return res.end(body);
  if (req.url === '/record') {
    records.push(JSON.parse(body));
    return res.end('{}');
  }
  if (ssr === 'failure') { res.statusCode = 503; return res.end('{}'); }
  if (ssr === 'invalid') return res.end('invalid JSON');
  const page = JSON.parse(body);
  res.end(JSON.stringify({ head: ['<title>Runtime SSR</title>', '<meta name="runtime-ssr" content="yes">'], body: `<div id="app"><p>SSR ${page.component}</p></div>` }));
});
renderer.listen(18783, '127.0.0.1');
await once(renderer, 'listening');

const children = [];
const outputs = [];
function launch(command, args, env = {}) {
  const child = spawn(command, args, { cwd: import.meta.dirname, stdio: ['ignore', 'pipe', 'pipe'], env: { ...process.env, ...env } });
  let output = '';
  outputs.push(() => output);
  child.stdout.on('data', data => { output += data; });
  child.stderr.on('data', data => { output += data; });
  children.push(child);
  child.on('error', error => { output += error.stack; });
  return () => output;
}

async function ready(url, output) {
  for (let attempt = 0; attempt < 1200; attempt++) {
    try { await fetch(url); return; } catch { await delay(100); }
  }
  throw new Error(`Server didn't start: ${url}\n${output()}`);
}

try {
  const nativeOutput = launch('cargo', ['run', '--offline', '--bin', 'runtime-app', '--', 'serve', '--host', '127.0.0.1', '--port', '18781'], {
    INERTIA_SSR: 'true', INERTIA_SSR_URL: 'http://127.0.0.1:18783', LOG_CHANNEL: 'stderr', APP_URL: 'http://127.0.0.1',
  });
  const workersOutput = launch('node', ['node_modules/wrangler/bin/wrangler.js', 'dev', '--local', '--ip', '127.0.0.1', '--port', '18782', '--no-live-reload'], {
    WRANGLER_SEND_METRICS: 'false',
    XDG_CONFIG_HOME: `${import.meta.dirname}/../../target/worker-config`,
    WRANGLER_LOG_PATH: `${import.meta.dirname}/../../target/worker-logs`,
  });
  await Promise.all([ready('http://127.0.0.1:18781/api/state', nativeOutput), ready('http://127.0.0.1:18782/api/state', workersOutput)]);
  for (const [runtime, port] of [['native', 18781], ['workers', 18782]]) {
    const origin = `http://127.0.0.1:${port}`;
    const json = { 'content-type': 'application/json', accept: 'application/json' };
    let response = await fetch(`${origin}/api/echo`, { method: 'POST', headers: json, body: JSON.stringify({ name: 'Ada' }) });
    assert.equal(response.status, 200, `${runtime}: ${await response.clone().text()}`);
    assert.equal(response.headers.get('x-runtime-middleware'), 'yes');
    assert.deepEqual(await response.json(), { greeting: 'hello', name: 'Ada' });
    response = await fetch(`${origin}/api/echo`, { method: 'POST', headers: json, body: JSON.stringify({ name: 'A' }) });
    assert.equal(response.status, 422);
    assert.equal((await fetch(`${origin}/api/error`, { headers: json })).status, 422);
    assert.deepEqual(await (await fetch(`${origin}/api/outgoing`)).json(), { sent: true });
    assert.match(await (await fetch(`${origin}/api/view`)).text(), /Embedded override/);
    const states = await Promise.all(Array.from({ length: 8 }, async () => (await fetch(`${origin}/api/state`)).json()));
    assert.ok(states.every(state => state.before === null && state.after === 'local'));
    const ids = Array.from({ length: 8 }, (_, index) => `${runtime}-${index}`);
    await Promise.all(ids.map(id => fetch(`${origin}/api/events`, { headers: { 'x-test-id': id } }).then(async response => {
      assert.equal(response.status, 200, await response.text());
      if (runtime === 'workers') assert.equal(response.headers.get('x-test-wait-until-count'), '1', `waitUntil for ${id}`);
    })));
    for (let attempt = 0; attempt < 100 && records.filter(record => ids.includes(record.event)).length < 16; attempt++) await delay(25);
    const dispatched = records.filter(record => ids.includes(record.event));
    assert.equal(dispatched.length, 16, JSON.stringify(dispatched));
    assert.ok(dispatched.every(record => record.event === record.context));
    for (const id of ids) assert.deepEqual(dispatched.filter(record => record.event === id).map(record => record.background).sort(), [false, true]);
    const page = await (await fetch(`${origin}/page`)).text();
    assert.match(page, /SSR Home/);
    assert.match(page, /<meta name="runtime-ssr" content="yes">/);
    assert.match(page, /app-test\.js/);
    response = await fetch(`${origin}/page`, { headers: { 'x-inertia': 'true', 'x-inertia-version': 'runtime-test' } });
    assert.equal((await response.json()).component, 'Home');
    for (const failure of ['failure', 'invalid']) {
      ssr = failure;
      response = await fetch(`${origin}/page`);
      assert.equal(response.status, 200);
      const fallback = await response.text();
      assert.doesNotMatch(fallback, /SSR Home/);
      assert.match(fallback, /data-page|data-inertia/);
    }
    ssr = 'success';
    console.log(`${runtime}: API, middleware, injection, validation, errors, HTTP, events, background context isolation, SSR and fallback passed`);
  }
} catch (error) {
  for (const output of outputs) console.error(output());
  throw error;
} finally {
  for (const child of children) child.kill('SIGTERM');
  renderer.close();
}
