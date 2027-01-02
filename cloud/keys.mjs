// Keys for the cloud models, for the owner. URL is https://fenvyr-gate.NAME.workers.dev
//   node cloud/keys.mjs URL                    every key and what it has used this month
//   node cloud/keys.mjs URL new "Name" [DAYS]  a new key, for 30 days unless you say more
//   node cloud/keys.mjs URL renew ID [DAYS]
//   node cloud/keys.mjs URL off ID             also: on ID
// The secret comes from GATE_SECRET, or is typed in when that is not set.
import { lookup } from "node:dns/promises";
import http from "node:http";
import https from "node:https";
import { createInterface } from "node:readline/promises";
import { sign } from "./gate.mjs";
const [address, what = "list", which, days] = process.argv.slice(2);
const ask = { list: ["GET", "/keys"], new: ["POST", "/keys", { name: which, days: Number(days) || 30 }], renew: ["POST", "/keys/change", { id: which, days: Number(days) || 30 }], off: ["POST", "/keys/change", { id: which, off: true }], on: ["POST", "/keys/change", { id: which, off: false }] }[what];
if (!address || !ask || (what !== "list" && !which)) { console.error("use: node cloud/keys.mjs URL [new NAME [DAYS] | renew ID [DAYS] | off ID | on ID]"); process.exit(2); }
let secret = process.env.GATE_SECRET;
if (!secret) { const r = createInterface({ input: process.stdin, output: process.stdout }); secret = (await r.question("Secret: ")).trim(); r.close(); }
const [method, path, send] = ask, body = send ? JSON.stringify(send) : "", base = new URL(address).origin;
const headers = { ...(await sign(secret, method, path, body)), ...(body && { "content-type": "application/json", "content-length": Buffer.byteLength(body) }) };

/** One request to one address of the service. `sent` tells whether the connection was ready. */
const to = (a) => new Promise((done, fail) => {
  let sent = false;
  const q = (base.startsWith("https:") ? https : http).request(base + path, { method, headers, timeout: 15000, autoSelectFamily: false, lookup: (_, o, back) => (o.all ? back(null, [a]) : back(null, a.address, a.family)) }, async (r) => {
    try { let t = ""; for await (const c of r.setEncoding("utf8")) t += c; done({ status: r.statusCode, text: t }); } catch (e) { fail(Object.assign(e, { sent })); }
  });
  q.on("socket", (s) => s.on(base.startsWith("https:") ? "secureConnect" : "connect", () => (sent = true)));
  q.on("timeout", () => q.destroy(new Error("no answer")));
  q.on("error", (e) => fail(Object.assign(e, { sent })));
  q.end(body);
});
// Some networks block one address of the service. Another one is tried only when nothing
// was sent, so a key is never made twice.
let r, why;
for (const a of await lookup(new URL(base).hostname, { all: true }).catch(() => [])) {
  try { r = await to(a); break; } catch (e) { why = e; if (e.sent) break; }
}
if (!r) { console.error(why?.sent ? `The connection was lost (${why.message}). List the keys before you try again.` : "The service could not be reached. Check the address and your internet connection."); process.exit(1); }
if (r.status !== 200) { console.error(`Refused (${r.status}). Is the secret right, and the clock of this computer?`); process.exit(1); }
const v = JSON.parse(r.text), row = (k) => `${k.id}  ${k.off ? "off     " : "until " + k.until}  $${k.spent.toFixed(2)} of $${k.most.toFixed(2)}  ${k.name}`;
if (v.no) { console.error("There is no key with this ID."); process.exit(1); }
if (v.keys) { console.log(v.keys.map(row).join("\n") || "No keys yet."); console.log(`\n${v.month}: $${v.spent.toFixed(2)} of $${v.most.toFixed(2)} for everyone`); }
else { console.log(row(v)); if (v.key) console.log(`\nSend these two to the customer. The key is not shown again.\n  Address: ${base}\n  Key:     ${v.key}`); }
