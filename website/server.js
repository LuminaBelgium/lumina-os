import http from 'node:http';
import { readFile, stat, readdir } from 'node:fs/promises';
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
const linkHeader = '</llms.txt>; rel="describedby"; type="text/plain", </markdown/home.md>; rel="alternate"; type="text/markdown"';
const send = (res, status, body, type, extra = {}) => {
  res.writeHead(status, { 'Content-Type': type, 'X-Content-Type-Options': 'nosniff', ...extra });
  res.end(body);
};

async function handle(req, res) {
  if (req.method !== 'GET' && req.method !== 'HEAD') return send(res, 405, 'Method Not Allowed', 'text/plain; charset=utf-8', { Allow: 'GET, HEAD' });
  let pathname;
  try { pathname = decodeURIComponent(new URL(req.url, 'http://localhost').pathname); }
  catch { return send(res, 400, 'Bad Request', 'text/plain; charset=utf-8'); }

  if (pathname === '/' || pathname === '/index.html' || pathname === '/account' || pathname === '/account/') {
    if (req.headers.accept?.includes('text/markdown')) {
      const markdown = pathname === '/' || pathname === '/index.html'
        ? await readFile(path.join(root, 'public', 'markdown', 'home.md'), 'utf8')
        : '# Compte Lumina OS\n\nL’espace de compte est expérimental. La création de compte est facultative et les services cloud ne sont pas encore opérationnels.\n';
      return send(res, 200, req.method === 'HEAD' ? '' : markdown, 'text/markdown; charset=utf-8', { Link: linkHeader, 'Cache-Control': 'public, max-age=300' });
    }
    const html = await readFile(path.join(dist, 'index.html'));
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
      const html = await readFile(path.join(dist, 'index.html'));
      return send(res, 200, req.method === 'HEAD' ? '' : html, 'text/html; charset=utf-8', { Link: linkHeader });
    } catch { /* Unknown guide: return a genuine HTTP 404 below. */ }
  }

  const safePath = path.resolve(dist, '.' + pathname);
  if (safePath.startsWith(dist + path.sep)) {
    try {
      const info = await stat(safePath);
      if (info.isFile()) {
        const body = await readFile(safePath);
        return send(res, 200, req.method === 'HEAD' ? '' : body, mime[path.extname(safePath).toLowerCase()] || 'application/octet-stream');
      }
    } catch { /* Missing static file. */ }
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
server.listen(port, host, () => console.log(`Lumina website listening on ${host}:${port}`));
