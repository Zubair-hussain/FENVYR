// Lets the model on the Try page use several processor cores. Browsers allow that only
// for pages sent with these two headers, and GitHub Pages cannot send them.
// It touches the Try page and its runner, nothing else.
self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (e) => e.waitUntil(self.clients.claim()));
self.addEventListener("fetch", (e) => {
  const u = new URL(e.request.url); if (u.origin !== location.origin || !/\/try\.html$|\/run\//.test(u.pathname)) return;
  e.respondWith((async () => {
    const r = await fetch(e.request); if (!r.ok || r.type === "opaqueredirect") return r;
    const h = new Headers(r.headers); h.set("Cross-Origin-Opener-Policy", "same-origin"); h.set("Cross-Origin-Embedder-Policy", "require-corp"); h.set("Cross-Origin-Resource-Policy", "same-origin");
    return new Response(r.body, { status: r.status, statusText: r.statusText, headers: h });
  })());
});
