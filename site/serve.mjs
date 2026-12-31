// Shows the website on this computer: node site/serve.mjs, then open http://localhost:4173
import { createReadStream, statSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, normalize, sep } from "node:path";
import { fileURLToPath } from "node:url";
const root = fileURLToPath(new URL("..", import.meta.url));
const types = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".mp4": "video/mp4", ".jpg": "image/jpeg", ".png": "image/png", ".webp": "image/webp", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".ico": "image/x-icon", ".xml": "application/xml", ".txt": "text/plain; charset=utf-8", ".webmanifest": "application/manifest+json" };
createServer((q, a) => {
  let path = decodeURIComponent(new URL(q.url, "http://localhost").pathname).replace(/^\/FENVYR\//, "/"); if (path.endsWith("/")) path += "index.html";
  const base = join(root, path.startsWith("/videos/") ? "videos" : "site"), file = normalize(join(base, path.replace(/^\/videos\//, "/")));
  let size; try { const s = statSync(file); if (!file.startsWith(base + sep) || !s.isFile()) throw 0; size = s.size; } catch { a.writeHead(404, { "Content-Type": types[".html"] }); return createReadStream(join(root, "site", "404.html")).pipe(a); }
  const head = { "Content-Type": types[extname(file)] || "application/octet-stream", "Accept-Ranges": "bytes", "Cache-Control": "no-cache" }, part = /^bytes=(\d*)-(\d*)$/.exec(q.headers.range || "");
  if (!part) { a.writeHead(200, { ...head, "Content-Length": size }); return q.method === "HEAD" ? a.end() : createReadStream(file).pipe(a); }
  const from = part[1] ? +part[1] : Math.max(0, size - +part[2]), to = part[1] && part[2] ? Math.min(+part[2], size - 1) : size - 1;
  if (from > to) { a.writeHead(416, { "Content-Range": `bytes */${size}` }); return a.end(); }
  a.writeHead(206, { ...head, "Content-Range": `bytes ${from}-${to}/${size}`, "Content-Length": to - from + 1 }); createReadStream(file, { start: from, end: to }).pipe(a);
}).listen(4173, "127.0.0.1", () => console.log("http://localhost:4173"));
