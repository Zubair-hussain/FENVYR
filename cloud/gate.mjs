// The gate in front of everything Fenvyr has on Cloudflare.
// A request without the right hash gets the same 404 as a page that does not exist.
//
//   x-fenvyr-time: seconds since 1970
//   x-fenvyr-hash: HMAC-SHA256(secret, "METHOD\n/path?query\nTIME\nSHA256(body)") in hex
//
// The secret itself is never sent. It lives only in Cloudflare, as GATE_SECRET.
// People who pay have a key of their own, which opens /v1/ and nothing else: see models.mjs.
import { customer, hash, meter } from "./models.mjs";
export { Meter } from "./meter.mjs";

const MINUTES = 5, LARGEST = 1_000_000;
const text = new TextEncoder();
const hex = (b) => [...new Uint8Array(b)].map((x) => x.toString(16).padStart(2, "0")).join("");
const key = (secret, use) => crypto.subtle.importKey("raw", text.encode(secret), { name: "HMAC", hash: "SHA-256" }, false, [use]);
const message = async (method, path, time, body) => text.encode(`${method}\n${path}\n${time}\n${hex(await crypto.subtle.digest("SHA-256", body))}`);
const nothing = () => new Response("Not found\n", { status: 404, headers: { "cache-control": "no-store" } });

/** The two headers that open the gate. For the program that sends the request. */
export async function sign(secret, method, path, body = "", time = Math.floor(Date.now() / 1000)) {
  const bytes = typeof body === "string" ? text.encode(body) : body;
  const hash = await crypto.subtle.sign("HMAC", await key(secret, "sign"), await message(method, path, time, bytes));
  return { "x-fenvyr-time": String(time), "x-fenvyr-hash": hex(hash) };
}

async function allowed(request, url, secret) {
  const time = request.headers.get("x-fenvyr-time") ?? "", hash = request.headers.get("x-fenvyr-hash") ?? "";
  if (!secret || !/^\d{10}$/.test(time) || !/^[0-9a-f]{64}$/.test(hash)) return false;
  if (Math.abs(Date.now() / 1000 - Number(time)) > MINUTES * 60) return false;
  if (Number(request.headers.get("content-length") ?? 0) > LARGEST) return false;
  const body = await request.clone().arrayBuffer();
  if (body.byteLength > LARGEST) return false;
  const given = Uint8Array.from(hash.match(/../g), (h) => parseInt(h, 16));
  // verify() takes the same time for every wrong hash, so it cannot be guessed bit by bit.
  return crypto.subtle.verify("HMAC", await key(secret, "verify"), given, await message(request.method, url.pathname + url.search, time, body));
}

export default {
  async fetch(request, env, ctx) {
    const url = new URL(request.url);
    if (url.pathname.startsWith("/v1/")) return (await customer(request, url, env, ctx)) ?? nothing();
    if (!(await allowed(request, url, env.GATE_SECRET))) return nothing();
    // Everything below is only reached with the right hash. New services go here.
    if (url.pathname === "/status") return Response.json({ ok: true, message: "got it" }, { headers: { "cache-control": "no-store" } });
    if (url.pathname.startsWith("/keys") && env.METER) return keys(request, url, env);
    return nothing();
  },
};

/** The owner's keys: GET /keys, POST /keys to make one, POST /keys/change to end or renew one. */
async function keys(request, url, env) {
  const answer = (v) => Response.json(v, { headers: { "cache-control": "no-store" } });
  if (request.method === "GET" && url.pathname === "/keys") return answer(await meter(env, { do: "list" }));
  let q; try { q = await request.json(); } catch { return nothing(); }
  if (request.method === "POST" && url.pathname === "/keys") {
    const key = "fv_" + btoa(String.fromCharCode(...crypto.getRandomValues(new Uint8Array(32)))).replace(/\+/g, "-").replace(/\//g, "_").replace(/=/g, "");
    // Shown this once. Only its hash is kept.
    return answer({ key, ...(await meter(env, { do: "make", hash: await hash(key), name: q.name, days: q.days, most: q.most })) });
  }
  if (request.method === "POST" && url.pathname === "/keys/change") return answer(await meter(env, { do: "change", id: q.id, off: q.off, days: q.days }));
  return nothing();
}
