// node --test cloud/gate.test.mjs            the code alone
// GATE_URL=http://127.0.0.1:8787 node --test cloud/gate.test.mjs    a running Worker with the secret below
import test from "node:test";
import assert from "node:assert/strict";
import gate, { sign } from "./gate.mjs";
const SECRET = "only-for-tests", base = process.env.GATE_URL ?? "https://gate.test";
const send = (path, init = {}, env = { GATE_SECRET: SECRET }) => process.env.GATE_URL ? fetch(base + path, init) : gate.fetch(new Request(base + path, init), env);
const now = () => Math.floor(Date.now() / 1000);
const refused = async (r) => { assert.equal(r.status, 404); assert.equal(await r.text(), "Not found\n"); };

test("the right hash gets in", async () => {
  const r = await send("/status", { headers: await sign(SECRET, "GET", "/status") });
  assert.equal(r.status, 200); assert.equal((await r.json()).message, "got it");
});
test("a body that was signed gets in", async () => {
  const r = await send("/status", { method: "POST", body: "hello", headers: await sign(SECRET, "POST", "/status", "hello") });
  assert.equal(r.status, 200);
});
test("no hash", async () => refused(await send("/status")));
test("another secret", async () => refused(await send("/status", { headers: await sign("guess", "GET", "/status") })));
test("the secret itself instead of a hash", async () => refused(await send("/status", { headers: { "x-fenvyr-time": String(now()), "x-fenvyr-hash": SECRET } })));
test("an old hash", async () => refused(await send("/status", { headers: await sign(SECRET, "GET", "/status", "", now() - 400) })));
test("a hash from the future", async () => refused(await send("/status", { headers: await sign(SECRET, "GET", "/status", "", now() + 400) })));
test("a new time on an old hash", async () => refused(await send("/status", { headers: { ...(await sign(SECRET, "GET", "/status", "", now() - 400)), "x-fenvyr-time": String(now()) } })));
test("a hash for another page", async () => refused(await send("/status?a=1", { headers: await sign(SECRET, "GET", "/status") })));
test("a hash for another method", async () => refused(await send("/status", { method: "POST", headers: await sign(SECRET, "GET", "/status") })));
test("a changed body", async () => refused(await send("/status", { method: "POST", body: "changed", headers: await sign(SECRET, "POST", "/status", "hello") })));
test("a page that does not exist looks the same", async () => refused(await send("/nope", { headers: await sign(SECRET, "GET", "/nope") })));
test("without a secret in Cloudflare nobody gets in", { skip: !!process.env.GATE_URL }, async () => refused(await send("/status", { headers: await sign(SECRET, "GET", "/status") }, {})));
