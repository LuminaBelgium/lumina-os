import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { readFile } from 'node:fs/promises';

const port = 41000 + Math.floor(Math.random() * 18000);
const origin = 'http://127.0.0.1:' + port;
const server = spawn(process.execPath, ['server.js'], {
  cwd: process.cwd(),
  env: { ...process.env, PORT: String(port), HOST: '127.0.0.1' },
  stdio: ['ignore', 'pipe', 'pipe'],
});
let logs = '';
server.stdout.on('data', (chunk) => { logs += chunk; });
server.stderr.on('data', (chunk) => { logs += chunk; });

async function request(path, options) {
  return fetch(origin + path, options);
}
async function waitForServer() {
  for (let attempt = 0; attempt < 50; attempt += 1) {
    if (server.exitCode !== null) throw new Error('Server exited early: ' + logs);
    if (logs.includes('Lumina website listening on ')) return;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error('Server did not start: ' + logs);
}
async function rpc(method, params = {}, id = 1) {
  const response = await request('/mcp', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', Accept: 'application/json, text/event-stream' },
    body: JSON.stringify({ jsonrpc: '2.0', id, method, params }),
  });
  assert.equal(response.status, 200, method + ' should return HTTP 200');
  return response.json();
}

try {
  await waitForServer();

  const home = await request('/');
  const homeHtml = await home.text();
  assert.equal(home.status, 200);
  assert.match(home.headers.get('content-type'), /text\/html/);
  assert.match(home.headers.get('link') || '', /llms\.txt/);
  assert.match(homeHtml, /<h1>Lumina OS/);
  assert.match(homeHtml, /rel="canonical"/);
  assert.match(homeHtml, /application\/ld\+json/);
  const jsonLdText = homeHtml.match(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/)?.[1];
  assert.ok(jsonLdText, 'Homepage must include JSON-LD');
  const jsonLd = JSON.parse(jsonLdText);
  assert.ok(jsonLd['@graph'].some((node) => node['@type'] === 'Organization'));
  assert.ok(jsonLd['@graph'].some((node) => node['@type'] === 'WebSite'));
  assert.ok(jsonLd['@graph'].some((node) => node['@type'] === 'WebPage'));
  assert.ok(jsonLd['@graph'].find((node) => node['@type'] === 'Organization').sameAs.length > 0);

  const markdown = await request('/', { headers: { Accept: 'text/markdown' } });
  assert.equal(markdown.status, 200);
  assert.match(markdown.headers.get('content-type'), /text\/markdown/);
  assert.match(await markdown.text(), /^# Lumina OS/m);

  const robots = await (await request('/robots.txt')).text();
  assert.match(robots, /Sitemap: https:\/\//);
  assert.match(robots, /Content-Signal: search=yes, ai-train=no/);

  const llms = await request('/llms.txt');
  const llmsText = await llms.text();
  assert.equal(llms.status, 200);
  assert.match(llms.headers.get('content-type'), /text\/plain/);
  assert.match(llmsText, /^# Lumina OS/m);
  assert.match(llmsText, /^> /m);
  assert.match(llmsText, /\[[^\]]+\]\(https:\/\//);

  const sitemap = await (await request('/sitemap.xml')).text();
  const sitemapPaths = [...sitemap.matchAll(/<loc>https:\/\/tuned-lavender-manatee-69\.hostingersite\.com([^<]*)<\/loc>/g)].map((match) => match[1]);
  assert.ok(sitemapPaths.length >= 30, 'Sitemap should list all published pages');
  for (const path of sitemapPaths) {
    const response = await request(path);
    assert.equal(response.status, 200, 'Sitemap URL should resolve: ' + path);
  }

  const notFound = await request('/this-page-does-not-exist/');
  assert.equal(notFound.status, 404);

  const legacyCard = await request('/.well-known/mcp/server-card.json');
  assert.equal(legacyCard.status, 200);
  assert.match(legacyCard.headers.get('content-type'), /application\/json/);
  const card = await legacyCard.json();
  assert.equal(card.name, 'be.lumina/website');
  assert.equal(card.remotes[0].url, 'https://tuned-lavender-manatee-69.hostingersite.com/mcp');

  const catalog = await request('/.well-known/ai-catalog.json');
  assert.equal(catalog.status, 200);
  assert.equal((await catalog.json()).entries[0].url, 'https://tuned-lavender-manatee-69.hostingersite.com/mcp/server-card');

  const init = await rpc('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'smoke-test', version: '1.0.0' } });
  assert.equal(init.result.serverInfo.name, 'be.lumina/website');
  const listed = await rpc('tools/list');
  assert.deepEqual(listed.result.tools.map((tool) => tool.name), ['get_lumina_project_overview', 'list_lumina_documentation']);
  const overview = await rpc('tools/call', { name: 'get_lumina_project_overview', arguments: {} });
  assert.equal(overview.result.structuredContent.status.bootableKernel, false);

  const webmcpSource = await readFile('src/agent-tools.js', 'utf8');
  assert.match(webmcpSource, /document\.modelContext/);
  assert.match(webmcpSource, /registerTool/);

  console.log('Agent-readiness smoke tests passed.');
} finally {
  server.kill('SIGTERM');
}
