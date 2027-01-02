// node --test cloud/models.test.mjs        nothing here contacts Cloudflare
import test from "node:test";
import assert from "node:assert/strict";
import gate, { sign } from "./gate.mjs";
import { Meter } from "./meter.mjs";
import { MODELS, cost } from "./models.mjs";
const SECRET = "only-for-tests", bytes = new TextEncoder();
const sse = (...v) => v.map((x) => `data: ${typeof x === "string" ? x : JSON.stringify(x)}\n\n`).join("");
const word = (content) => ({ choices: [{ delta: { content } }] });

/** The service with a made-up model. `answer` is what the model streams, in pieces. */
export function service({ answer = [sse(word("Hel"), word("lo")), sse({ choices: [], usage: { prompt_tokens: 100, completion_tokens: 50 } }, "[DONE]")], vars = {}, fail, endless } = {}) {
  const data = new Map(), asked = [], later = [];
  const storage = { get: async (k) => structuredClone(data.get(k)), put: async (k, v) => void data.set(k, structuredClone(v)), list: async ({ prefix }) => new Map([...data].filter(([k]) => k.startsWith(prefix))) };
  const env = { GATE_SECRET: SECRET, DOLLARS_A_MONTH_EACH: "10", DOLLARS_A_MONTH_ALL: "20", ...vars };
  const meter = new Meter({ storage }, env);
  env.METER = { idFromName: (n) => n, get: () => ({ fetch: (u, i) => meter.fetch(new Request(u, i)) }) };
  env.AI = { run: async (id, input) => { asked.push({ id, input }); if (fail) throw Error("secret question"); const p = [...answer]; return new ReadableStream({ pull(c) { p.length ? c.enqueue(bytes.encode(p.shift())) : endless ? new Promise(() => {}) : c.close(); } }); } };
  const ctx = { waitUntil: (p) => later.push(p) };
  const send = (path, init) => gate.fetch(new Request("https://gate.test" + path, init), env, ctx);
  const owner = async (method, path, v) => { const body = v ? JSON.stringify(v) : ""; return (await send(path, { method, body: body || undefined, headers: await sign(SECRET, method, path, body) })).json(); };
  const ask = (key, v = {}) => send("/v1/chat/completions", { method: "POST", headers: { authorization: "Bearer " + key }, body: JSON.stringify({ model: "cloud/strong", messages: [{ role: "user", content: "hi" }], max_tokens: 100, ...v }) });
  return { data, asked, meter, env, send, owner, ask, settled: () => Promise.all(later) };
}
const gone = async (r) => { assert.equal(r.status, 404); assert.equal(await r.text(), "Not found\n"); };

test("a key gets an answer, and its price is counted", async () => {
  const s = service(), { key, id } = await s.owner("POST", "/keys", { name: "Ada" });
  assert.match(key, /^fv_[\w-]{43}$/);
  const r = await s.ask(key), t = await r.text(); await s.settled();
  assert.equal(r.status, 200);
  assert.equal([...t.matchAll(/"content":"(.*?)"/g)].map((m) => m[1]).join(""), "Hello");
  assert.ok(t.endsWith("data: [DONE]\n\n"));
  assert.equal(s.asked[0].id, MODELS["cloud/strong"].id);
  const l = await s.owner("GET", "/keys");
  assert.equal(l.keys[0].id, id); assert.equal(l.keys[0].spent, cost(MODELS["cloud/strong"], 100, 50) / 1e6); assert.equal(l.spent, l.keys[0].spent);
  assert.deepEqual(s.data.get("all").holds, {});
});
test("neither the key nor the question is stored", async () => {
  const s = service(), { key } = await s.owner("POST", "/keys", { name: "Ada" });
  await (await s.ask(key, { messages: [{ role: "user", content: "my private question" }] })).text(); await s.settled();
  const all = JSON.stringify([...s.data]); assert.ok(!all.includes(key) && !all.includes("private"));
});
test("without a valid key it looks as if nothing is there", async () => {
  const s = service(), { key, id } = await s.owner("POST", "/keys", { name: "Ada" });
  await gone(await s.send("/v1/account")); await gone(await s.ask("fv_" + "a".repeat(43))); await gone(await s.ask("x"));
  await gone(await s.send("/v1/nope", { headers: { authorization: "Bearer " + key } }));
  await s.owner("POST", "/keys/change", { id, off: true }); await gone(await s.ask(key));
  assert.equal(s.asked.length, 0);
});
test("a customer's key does not open the owner's part", async () => {
  const s = service(), { key } = await s.owner("POST", "/keys", { name: "Ada" });
  await gone(await s.send("/keys", { headers: { authorization: "Bearer " + key } })); await gone(await s.send("/keys", { method: "POST", body: "{}" }));
});
test("a key ends, and can be renewed", async () => {
  const s = service(), { key, id } = await s.owner("POST", "/keys", { name: "Ada", days: 30 }), now = Date.now();
  s.meter.now = () => now + 31 * 86_400_000; assert.equal((await s.ask(key)).status, 402);
  await s.owner("POST", "/keys/change", { id, days: 30 }); assert.equal((await s.ask(key)).status, 200);
});
test("the share of a key is never passed, even with many questions at once", async () => {
  const most = 0.06, s = service({ answer: [sse(word("x"), { usage: { prompt_tokens: 51, completion_tokens: 6100 } })] }), { key } = await s.owner("POST", "/keys", { name: "Ada", most });
  const codes = [];
  for (let i = 0; i < 4; i++) { const rs = await Promise.all([1, 2, 3].map(() => s.ask(key))); for (const r of rs) { codes.push(r.status); await r.text(); } await s.settled(); }
  assert.ok(codes.includes(200) && codes.at(-1) === 402, codes.join());
  assert.ok((await s.owner("GET", "/keys")).keys[0].spent <= most);
});
test("the limit for everyone stops every key, and ends with the month", async () => {
  const s = service({ vars: { DOLLARS_A_MONTH_ALL: "0.01" } }), { key } = await s.owner("POST", "/keys", { name: "Ada", days: 90 });
  assert.equal((await s.ask(key)).status, 503); assert.equal(s.asked.length, 0);
  s.data.set("all", { month: "2020-01", spent: 9e9, holds: {} }); assert.equal((await s.ask(key, { model: "cloud/fast" })).status, 200);
});
test("only two at once, and 30 a minute", async () => {
  const s = service({ answer: [sse(word("x"))], endless: true }), { key } = await s.owner("POST", "/keys", { name: "Ada" });
  assert.deepEqual([(await s.ask(key)).status, (await s.ask(key)).status, (await s.ask(key)).status], [200, 200, 429]);
  const u = service(), b = await u.owner("POST", "/keys", { name: "B" }); u.meter.now = () => 1.8e12; let n = 0;
  await u.owner("POST", "/keys/change", { id: b.id, days: 999 });
  for (; n < 40; n++) { const r = await u.ask(b.key); await r.text(); await u.settled(); if (r.status === 429) break; }
  assert.equal(n, 30);
});
test("Stop is charged for what was written, not for everything", async () => {
  const s = service({ answer: [sse(word("x".repeat(300)))], endless: true }), { key } = await s.owner("POST", "/keys", { name: "Ada" });
  const r = (await s.ask(key)).body.getReader(); await r.read(); await r.cancel(); await s.settled();
  const { spent } = (await s.owner("GET", "/keys")).keys[0]; assert.ok(spent > 0 && spent < 0.001, String(spent));
  assert.deepEqual(s.data.get("all").holds, {});
});
test("an answer that never reports back is counted in full", async () => {
  const s = service({ answer: [sse(word("x"))], endless: true }), { key } = await s.owner("POST", "/keys", { name: "Ada" }), now = Date.now();
  await s.ask(key); s.meter.now = () => now + 16 * 60_000; assert.ok((await s.owner("GET", "/keys")).keys[0].spent >= 0.026);
});
test("a model that fails costs nothing and says nothing private", async () => {
  const s = service({ fail: true }), { key } = await s.owner("POST", "/keys", { name: "Ada" }), log = console.log, said = []; console.log = (...a) => said.push(a.join(" "));
  const r = await s.ask(key); console.log = log; await s.settled();
  assert.equal(r.status, 503); assert.ok(!said.join().includes("secret question")); assert.equal((await s.owner("GET", "/keys")).spent, 0);
});
test("thinking is not shown, and text cut between two pieces stays whole", async () => {
  const all = bytes.encode(sse({ choices: [{ delta: { reasoning_content: "hmm" } }] }, word("größer"))), cut = all.length - 12;
  const s = service(); s.env.AI.run = async () => new ReadableStream({ start(c) { c.enqueue(all.slice(0, cut)); c.enqueue(all.slice(cut)); c.close(); } });
  const { key } = await s.owner("POST", "/keys", { name: "Ada" }), t = await (await s.ask(key)).text();
  assert.ok(t.includes(": thinking") && !t.includes("hmm") && t.includes("größer"));
});
test("requests that are wrong never reach a model", async () => {
  const s = service(), { key } = await s.owner("POST", "/keys", { name: "Ada" });
  for (const v of [{ model: "@cf/x" }, { model: "constructor" }, { messages: [] }, { messages: [{ role: "tool", content: "x" }] }, { messages: [{ role: "user", content: [{}] }] }]) assert.equal((await s.ask(key, v)).status, 400);
  assert.equal((await s.ask(key, { messages: [{ role: "user", content: "x".repeat(300_000) }] })).status, 413);
  await (await s.ask(key, { max_tokens: 1e9, tools: [1] })).text();
  assert.equal(s.asked.length, 1); assert.equal(s.asked[0].input.max_completion_tokens, 10_000); assert.ok(!("tools" in s.asked[0].input));
});
