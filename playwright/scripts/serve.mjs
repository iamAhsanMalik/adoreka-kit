import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, "..", "..");
const port = Number.parseInt(process.env.PLAYWRIGHT_PORT || "4173", 10);

const MIME_TYPES = {
  ".css": "text/css; charset=utf-8",
  ".html": "text/html; charset=utf-8",
  ".ico": "image/x-icon",
  ".js": "application/javascript; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".mjs": "application/javascript; charset=utf-8",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".txt": "text/plain; charset=utf-8",
  ".wasm": "application/wasm",
  ".woff2": "font/woff2",
};

function findIndexHtml(dir) {
  if (!fs.existsSync(dir)) return null;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      const nested = findIndexHtml(full);
      if (nested) return nested;
    } else if (
      entry.name === "index.html" &&
      full.includes(`${path.sep}web${path.sep}public${path.sep}`)
    ) {
      return path.dirname(full);
    }
  }
  return null;
}

const publicDir =
  process.env.PREVIEW_PUBLIC_DIR ||
  findIndexHtml(path.join(repoRoot, "target", "dx", "preview", "release")) ||
  findIndexHtml(path.join(repoRoot, "target", "dx")) ||
  findIndexHtml(path.join(repoRoot, "preview", "target", "dx"));

if (!publicDir) {
  console.error("Could not locate built preview web/public directory. Run `dx bundle --web` first.");
  process.exit(1);
}

const resolvedRoot = path.resolve(publicDir);

const server = http.createServer((req, res) => {
  const reqUrl = new URL(req.url || "/", `http://127.0.0.1:${port}`);
  const decoded = decodeURIComponent(reqUrl.pathname);
  const relative = decoded === "/" ? "index.html" : decoded.replace(/^\/+/, "");
  const candidate = path.resolve(resolvedRoot, relative);

  if (candidate !== resolvedRoot && !candidate.startsWith(resolvedRoot + path.sep)) {
    res.writeHead(403, { "Content-Type": "text/plain; charset=utf-8" });
    res.end("Forbidden");
    return;
  }

  let filePath = candidate;
  if (!fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
    filePath = path.join(resolvedRoot, "index.html");
  }

  const ext = path.extname(filePath).toLowerCase();
  const contentType = MIME_TYPES[ext] || "application/octet-stream";

  res.writeHead(200, { "Content-Type": contentType });
  fs.createReadStream(filePath).pipe(res);
});

server.listen(port, "127.0.0.1", () => {
  console.log(`Serving ${resolvedRoot} at http://127.0.0.1:${port}`);
});
