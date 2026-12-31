import http from 'node:http';
import { readFile, stat } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.dirname(fileURLToPath(import.meta.url));
const dist = path.join(root, 'dist');
const guidesDir = path.join(root, 'src', 'content', 'docs', 'guides');
const port = Number(process.env.PORT || 3000);
const host = process.env.HOST || '0.0.0.0';
const baseUrl = 'https://tuned-lavender-manatee-69.hostingersite.com';
const protocolVersion = '2025-06-18';
const mime = {
  '.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8', '.mjs': 'text/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8', '.xml': 'application/xml; charset=utf-8',
  '.txt': 'text/plain; charset=utf-8', '.svg': 'image/svg+xml',
  '.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg',
  '.webp': 'image/webp', '.ico': 'image/x-icon', '.woff2': 'font/woff2',
};
const linkHeader = '</llms.txt>; rel="describedby"; type="text/plain", </markdown/home.md>; rel="alternate"; type="text/markdown"';
const pageTitles = {
  about: 'À propos de Lumina OS', contact: 'Contact', explorer: 'Explorer le portail Lumina', components: 'Bibliothèque de composants Lumina',
  vision: 'Vision du projet', architecture: 'Architecture',
  security: 'Sécurité', roadmap: 'Feuille de route Lumina OS',
  'feature-status': 'État des fonctionnalités',
  downloads: 'Téléchargements Lumina OS', docs: 'Documentation Lumina OS',
  lab: 'Laboratoire interactif Lumina', gallery: 'Galerie des interfaces Lumina',
  hardware: 'Compatibilité matérielle Lumina', developers: 'Portail développeur Lumina',
  community: 'Communauté Lumina OS', 'security-center': 'Centre de sécurité Lumina',
  cloud: 'Lumina Cloud', 'design-system': 'Design system Lumina OS',
  'getting-started': 'Bien démarrer', 'legal-status': 'Informations légales',
};
const documentation = [
  { title: 'À propos', url: '/guides/about/' },
  { title: 'Contact', url: '/guides/contact/' },
  { title: 'Vision', url: '/guides/vision/' },
  { title: 'Architecture', url: '/guides/architecture/' },
  { title: 'Sécurité', url: '/guides/security/' },
  { title: 'Feuille de route', url: '/guides/roadmap/' },
  { title: 'État des fonctionnalités', url: '/guides/feature-status/' },
  { title: 'Guide contributeur', url: '/guides/getting-started/' },
  { title: 'Informations légales', url: '/guides/legal-status/' },
];
const toolDefinitions = [
  {
    name: 'get_lumina_project_overview',
    description: 'Returns verified public information about the Lumina OS project and its current development status.',
    inputSchema: { type: 'object', properties: {}, additionalProperties: false },
    annotations: { readOnlyHint: true, destructiveHint: false },
  },
  {
    name: 'list_lumina_documentation',
    description: 'Lists public Lumina OS documentation pages and their canonical site paths.',
    inputSchema: { type: 'object', properties: {}, additionalProperties: false },
    annotations: { readOnlyHint: true, destructiveHint: false },
  },
];
const serverCard = {
  $schema: 'https://static.modelcontextprotocol.io/schemas/v1/server-card.schema.json',
  name: 'be.lumina/website',
  version: '0.1.0',
  title: 'Lumina OS Website Tools',
  description: 'Read-only project status and documentation discovery for Lumina OS.',
  websiteUrl: baseUrl,
  repository: { url: 'https://github.com/LuminaBelgium/lumina-os', source: 'github', subfolder: 'website' },
  icons: [{ src: baseUrl + '/assets/brand/lumina-symbol.svg', mimeType: 'image/svg+xml', sizes: ['any'], theme: 'dark' }],
  remotes: [{ type: 'streamable-http', url: baseUrl + '/mcp', supportedProtocolVersions: [protocolVersion] }],
};
const aiCatalog = {
  specVersion: '1.0',
  entries: [{
    identifier: 'urn:air:tuned-lavender-manatee-69.hostingersite.com:mcp:lumina-website',
    type: 'application/mcp-server-card+json',
    url: baseUrl + '/mcp/server-card',
  }],
};

async function htmlForPage(pathname) {
  let html = await readFile(path.join(dist, 'index.html'), 'utf8');
  const canonical = baseUrl + pathname;
  let title = 'Lumina OS — Repenser les fondations';
  let description = 'Lumina OS : un système d’exploitation indépendant, modulaire et ouvert, construit publiquement.';
  const guideMatch = pathname.match(/^\/guides\/([a-z0-9-]+)\/?$/);
  const portalDescriptions = { downloads: 'Téléchargements et publications officielles de Lumina OS. Aucune ISO publique n’est disponible.', docs: 'Documentation technique et guides du projet Lumina OS.', roadmap: 'Progression publique et jalons du développement Lumina OS.', lab: 'Démonstrations pédagogiques des concepts de Lumina OS.', gallery: 'Maquettes et concepts de l’interface Lumina OS.', hardware: 'Cibles architecturales et état de compatibilité matérielle de Lumina OS.', developers: 'Ressources pour contribuer au développement de Lumina OS.', community: 'Canaux publics et participation à la communauté Lumina OS.', 'security-center': 'Politique de sécurité et divulgation responsable pour Lumina OS.', cloud: 'Vision des services cloud facultatifs de Lumina OS, non encore opérationnels.', 'design-system': 'Bibliothèque de composants et interactions originales du site Lumina OS, inspirées des références UI.', explorer: 'Portail organisé de Lumina OS : vision, développement, expérience produit, communauté et sécurité.', components: 'Bibliothèque interactive de composants React Lumina : primitives, formulaires, navigation, feedback, visualisations, agent UI, motion et application UI.' };
  if (portalDescriptions[pathname.replaceAll('/', '')]) { description = portalDescriptions[pathname.replaceAll('/', '')]; title = pageTitles[pathname.replaceAll('/', '')] || title; }
  if (guideMatch) {
    const slug = guideMatch[1];
    const source = await readFile(path.join(guidesDir, slug + '.md'), 'utf8');
    const titleMatch = source.match(/^title:\s*["']?(.+?)["']?\s*$/m);
    const descriptionMatch = source.match(/^description:\s*["']?(.+?)["']?\s*$/m);
    title = titleMatch?.[1] || pageTitles[slug] || slug.replaceAll('-', ' ');
    description = descriptionMatch?.[1] || 'Documentation officielle de Lumina OS.';
  } else if (pathname.startsWith('/account')) {
    title = 'Compte Lumina OS';
    description = 'Espace de compte facultatif du projet Lumina OS.';
  }
  html = html.replace(/<title>[^<]*<\/title>/, '<title>' + title.replace(/[&<>]/g, '') + '</title>');
  html = html.replace(/(<meta name="description" content=")[^"]*(")/, '$1' + description.replace(/["&<>]/g, '') + '$2');
  html = html.replace(/(<meta property="og:title" content=")[^"]*(")/, '$1' + title.replace(/["&<>]/g, '') + '$2');
  html = html.replace(/(<meta property="og:description" content=")[^"]*(")/, '$1' + description.replace(/["&<>]/g, '') + '$2');
  html = html.replace(/(<link rel="canonical" href=")[^"]*(")/, '$1' + canonical + '$2');
  html = html.replace(/(<meta property="og:url" content=")[^"]*(")/, '$1' + canonical + '$2');
  if (pathname !== '/' && pathname !== '/index.html') {
    html = html.replace(/<script type="application\/ld\+json">[\s\S]*?<\/script>/, '');
  }
  const fallback = '<main class="seo-fallback"><h1>' + title.replace(/[&<>]/g, '') + '</h1><p>' + description.replace(/[&<>]/g, '') + '</p></main>';
  html = html.replace(/<div id="root">[\s\S]*?<\/div>/, '<div id="root">' + fallback + '</div>');
  return html;
}

const send = (res, status, body, type, extra = {}) => {
  res.writeHead(status, { 'Content-Type': type, 'X-Content-Type-Options': 'nosniff', ...extra });
  res.end(body);
};
const jsonResponse = (res, status, body, extra = {}) =>
  send(res, status, JSON.stringify(body), 'application/json; charset=utf-8', extra);

function projectOverview() {
  return {
    name: 'Lumina OS',
    description: 'Independent open-source operating system project.',
    repository: 'https://github.com/LuminaBelgium/lumina-os',
    architecture: 'Hybrid microkernel design target',
    firstTarget: 'x86_64 with UEFI',
    status: {
      documentation: 'available',
      rustKernelFoundation: 'prototype in development',
      uefiBoot: 'not implemented',
      bootableKernel: false,
      publicIso: false,
      cloudServices: 'not operational',
    },
    contact: 'https://github.com/LuminaBelgium/lumina-os/issues',
  };
}

async function readJsonBody(req) {
  let body = '';
  for await (const chunk of req) {
    body += chunk;
    if (body.length > 1024 * 1024) throw new Error('Request body too large');
  }
  return JSON.parse(body || '{}');
}

async function handleMcp(req, res) {
  if (req.method !== 'POST') {
    return send(res, 405, 'Method Not Allowed', 'text/plain; charset=utf-8', { Allow: 'POST, OPTIONS' });
  }
  let message;
  try { message = await readJsonBody(req); }
  catch { return jsonResponse(res, 400, { jsonrpc: '2.0', error: { code: -32700, message: 'Parse error' }, id: null }); }

  if (!message || message.jsonrpc !== '2.0' || typeof message.method !== 'string') {
    return jsonResponse(res, 400, { jsonrpc: '2.0', error: { code: -32600, message: 'Invalid Request' }, id: message?.id ?? null });
  }
  if (message.method === 'notifications/initialized' || message.method === 'notifications/cancelled') {
    res.writeHead(202, { 'Access-Control-Allow-Origin': '*', 'Cache-Control': 'no-store' });
    return res.end();
  }
  const id = message.id ?? null;
  let result;
  if (message.method === 'initialize') {
    result = {
      protocolVersion,
      capabilities: { tools: { listChanged: false } },
      serverInfo: { name: 'be.lumina/website', title: 'Lumina OS Website Tools', version: '0.1.0' },
      instructions: 'Read-only public information about the Lumina OS project. The project is in early development; its kernel is not bootable and no public ISO exists.',
    };
  } else if (message.method === 'ping') {
    result = {};
  } else if (message.method === 'tools/list') {
    result = { tools: toolDefinitions };
  } else if (message.method === 'tools/call') {
    const name = message.params?.name;
    if (name === 'get_lumina_project_overview') {
      const structuredContent = projectOverview();
      result = { content: [{ type: 'text', text: JSON.stringify(structuredContent) }], structuredContent, isError: false };
    } else if (name === 'list_lumina_documentation') {
      const structuredContent = { pages: documentation };
      result = { content: [{ type: 'text', text: JSON.stringify(structuredContent) }], structuredContent, isError: false };
    } else {
      result = { content: [{ type: 'text', text: 'Unknown tool: ' + String(name) }], isError: true };
    }
  } else {
    return jsonResponse(res, 200, { jsonrpc: '2.0', error: { code: -32601, message: 'Method not found' }, id });
  }
  if (id === null) {
    res.writeHead(202, { 'Access-Control-Allow-Origin': '*', 'Cache-Control': 'no-store' });
    return res.end();
  }
  return jsonResponse(res, 200, { jsonrpc: '2.0', result, id }, {
    'Access-Control-Allow-Origin': '*',
    'Cache-Control': 'no-store',
  });
}

async function handle(req, res) {
  let pathname;
  try { pathname = decodeURIComponent(new URL(req.url, 'http://localhost').pathname); }
  catch { return send(res, 400, 'Bad Request', 'text/plain; charset=utf-8'); }

  if (req.method === 'OPTIONS' && (pathname === '/mcp' || pathname.includes('server-card'))) {
    res.writeHead(204, {
      'Access-Control-Allow-Origin': '*',
      'Access-Control-Allow-Methods': 'GET, POST, OPTIONS',
      'Access-Control-Allow-Headers': 'Content-Type, Accept, MCP-Protocol-Version, If-None-Match',
      'Access-Control-Expose-Headers': 'ETag',
    });
    return res.end();
  }

  if (pathname === '/mcp') {
    return handleMcp(req, res);
  }

  if (pathname === '/mcp/server-card' || pathname === '/.well-known/mcp/server-card.json') {
    if (req.method !== 'GET' && req.method !== 'HEAD') {
      return send(res, 405, 'Method Not Allowed', 'text/plain; charset=utf-8', { Allow: 'GET, HEAD, OPTIONS' });
    }
    const etag = '"lumina-server-card-0.1.0"';
    if (req.headers['if-none-match'] === etag) {
      res.writeHead(304, { ETag: etag, 'Cache-Control': 'public, max-age=3600', 'Access-Control-Allow-Origin': '*' });
      return res.end();
    }
    const legacy = pathname.startsWith('/.well-known/');
    return jsonResponse(res, 200, serverCard, {
      'Content-Type': legacy ? 'application/json; charset=utf-8' : 'application/mcp-server-card+json; charset=utf-8',
      'Access-Control-Allow-Origin': '*',
      'Access-Control-Allow-Methods': 'GET',
      'Access-Control-Allow-Headers': 'Content-Type, If-None-Match',
      'Access-Control-Expose-Headers': 'ETag',
      'Cache-Control': 'public, max-age=3600',
      ETag: etag,
    });
  }

  if (pathname === '/.well-known/ai-catalog.json') {
    if (req.method !== 'GET' && req.method !== 'HEAD') {
      return send(res, 405, 'Method Not Allowed', 'text/plain; charset=utf-8', { Allow: 'GET, HEAD, OPTIONS' });
    }
    return jsonResponse(res, 200, aiCatalog, {
      'Access-Control-Allow-Origin': '*',
      'Cache-Control': 'public, max-age=3600',
    });
  }

  if (req.method !== 'GET' && req.method !== 'HEAD') {
    return send(res, 405, 'Method Not Allowed', 'text/plain; charset=utf-8', { Allow: 'GET, HEAD' });
  }

  if (pathname === '/' || pathname === '/index.html' || pathname === '/account' || pathname === '/account/' || ['/downloads/','/docs/','/roadmap/','/lab/','/gallery/','/hardware/','/developers/','/community/','/security-center/','/cloud/','/design-system/','/explorer/','/components/'].includes(pathname)) {
    if (req.headers.accept?.includes('text/markdown')) {
      const markdown = pathname === '/' || pathname === '/index.html'
        ? await readFile(path.join(root, 'public', 'markdown', 'home.md'), 'utf8')
        : '# Compte Lumina OS\n\nL’espace de compte est expérimental. La création de compte est facultative et les services cloud ne sont pas encore opérationnels.\n';
      return send(res, 200, req.method === 'HEAD' ? '' : markdown, 'text/markdown; charset=utf-8', {
        Link: linkHeader, 'Cache-Control': 'public, max-age=300',
      });
    }
    const html = await htmlForPage(pathname);
    return send(res, 200, req.method === 'HEAD' ? '' : html, 'text/html; charset=utf-8', { Link: linkHeader });
  }

  const guideMatch = pathname.match(/^\/guides\/([a-z0-9-]+)\/?$/);
  if (guideMatch) {
    const slug = guideMatch[1];
    try {
      await stat(path.join(guidesDir, slug + '.md'));
      if (req.headers.accept?.includes('text/markdown')) {
        const markdown = await readFile(path.join(guidesDir, slug + '.md'), 'utf8');
        return send(res, 200, req.method === 'HEAD' ? '' : markdown, 'text/markdown; charset=utf-8', { Link: linkHeader });
      }
      const html = await htmlForPage(pathname);
      return send(res, 200, req.method === 'HEAD' ? '' : html, 'text/html; charset=utf-8', { Link: linkHeader });
    } catch {
      // Unknown guide: return a genuine HTTP 404 below.
    }
  }

  const safePath = path.resolve(dist, '.' + pathname);
  if (safePath.startsWith(dist + path.sep)) {
    try {
      const info = await stat(safePath);
      if (info.isFile()) {
        const body = await readFile(safePath);
        return send(res, 200, req.method === 'HEAD' ? '' : body,
          mime[path.extname(safePath).toLowerCase()] || 'application/octet-stream');
      }
    } catch {
      // Missing static file.
    }
  }

  const notFound = await readFile(path.join(dist, '404.html')).catch(() => Buffer.from('404 Not Found'));
  return send(res, 404, req.method === 'HEAD' ? '' : notFound, 'text/html; charset=utf-8', { 'X-Robots-Tag': 'noindex' });
}

const server = http.createServer((req, res) => {
  handle(req, res).catch((error) => {
    console.error('Request failed:', error);
    send(res, 500, 'Internal Server Error', 'text/plain; charset=utf-8');
  });
});
server.listen(port, host, () => console.log('Lumina website listening on ' + host + ':' + port));
