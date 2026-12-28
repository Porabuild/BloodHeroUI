// Serve an unpacked web bundle, plus any extra pages, on a free local port.
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, resolve } from "node:path";

const TYPES = {
  ".html": "text/html", ".css": "text/css", ".wasm": "application/wasm",
  ".js": "text/javascript", ".wgsl": "text/plain", ".woff2": "font/woff2",
};

export async function serve(dir, pages = {}) {
  const root = resolve(dir);
  const server = createServer(async (request, response) => {
    const name = new URL(request.url, "http://127.0.0.1").pathname.slice(1);
    const type = TYPES[extname(name)];
    const data = pages[name] ?? (type && /^[a-zA-Z0-9-]+[.][a-z0-9]+$/.test(name) &&
      await readFile(join(root, name)).catch(() => null));
    if (data) response.writeHead(200, { "Content-Type": type, "Cache-Control": "no-store" }).end(data);
    else response.writeHead(404).end();
  });
  await new Promise(done => server.listen(0, "127.0.0.1", done));
  return {
    base: `http://127.0.0.1:${server.address().port}`,
    close() { server.closeAllConnections(); server.close(); },
  };
}
