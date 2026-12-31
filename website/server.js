import http from 'node:http';
import { readFile, stat } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.dirname(fileURLToPath(import.meta.url));
const dist = path.join(root, 'dist');
const guidesDir = path.join(root, 'src', 'content', 'docs', 'guides');
const port = Number(process.env.PORT || 3000);
const host = process.env.HOST || '0.0.0.0';
const mime = {
  '.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8', '.mjs': 'text/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8', '.xml': 'application/xml; charset=utf-8',
  '.txt': 'text/plain; charset=utf-8', '.svg': 'image/svg+xml',
  '.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg',
  '.webp': 'image/webp', '.ico': 'image/x-icon', '.woff2': 'font/woff2',
};
const baseUrl = 'https://tuned-lavender-manatee-69.hostingersite.com';
const linkHeader = '</llms.txt>; rel="describedby"; type="text/plain", </markdown/home.md>; rel="alternate"; type="text/markdown"';
const pageTitles = {
  about: 'À propos de Lumina OS', contact: 'Contact',
  vision: 'Vision du projet', architecture: 'Architecture',
  security: 'Sécurité', roadmap: 'Feuille de route',
  'feature-status': 'État des fonctionnalités',
  'getting-started': 'Bien démarrer', 'legal-status': 'Informations légales',
};

async function htmlForPage(pathname) {
  let html = await readFile(path.join(dist, 'index.html'), 'utf8');
  const canonical = baseUrl + pathname;
  let title = 'Lumina OS — Repenser les fondations';
  let description = 'Lumina OS : un système d’exploitation indépendant, modulaire et ouvert, construit publiquement.';
  const guideMatch = pathname.match(/^\/guides\/([a-z0-9-]+)\/?$/);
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
  return html;
}

const send = (res, status, body, type, extra = {}) => {
  res.writeHead(status, { 'Content-Type': type, 'X-Content-Type-Options': 'nosniff', ...extra });
  res.end(body);
};

async function handle(req, res) {
  if (req.method !== 'GET' && req.method !== 'HEAD') {
    return send(res, 405, 'Method Not Allowed', 'text/plain; charset=utf-8', { Allow: 'GET, HEAD' });
  }
  let pathname;
  try {
    pathname = decodeURIComponent(new URL(req.url, 'http://localhost').pathname);
  } catch {
    return send(res, 400, 'Bad Request', 'text/plain; charset=utf-8');
  }

  if (pathname === '/' || pathname === '/index.html' || pathname === '/account' || pathname === '/account/') {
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
