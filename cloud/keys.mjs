// Keys for the cloud models, for the owner. URL is https://fenvyr-gate.NAME.workers.dev
//   node cloud/keys.mjs URL                    every key and what it has used this month
//   node cloud/keys.mjs URL new "Name" [DAYS]  a new key, for 30 days unless you say more
//   node cloud/keys.mjs URL renew ID [DAYS]
//   node cloud/keys.mjs URL off ID             also: on ID
// The secret comes from GATE_SECRET, or is typed in when that is not set.
import { createInterface } from "node:readline/promises";
import { sign } from "./gate.mjs";
const [address, what = "list", which, days] = process.argv.slice(2);
const ask = { list: ["GET", "/keys"], new: ["POST", "/keys", { name: which, days: Number(days) || 30 }], renew: ["POST", "/keys/change", { id: which, days: Number(days) || 30 }], off: ["POST", "/keys/change", { id: which, off: true }], on: ["POST", "/keys/change", { id: which, off: false }] }[what];
if (!address || !ask || (what !== "list" && !which)) { console.error("use: node cloud/keys.mjs URL [new NAME [DAYS] | renew ID [DAYS] | off ID | on ID]"); process.exit(2); }
let secret = process.env.GATE_SECRET;
if (!secret) { const r = createInterface({ input: process.stdin, output: process.stdout }); secret = (await r.question("Secret: ")).trim(); r.close(); }
const [method, path, send] = ask, body = send ? JSON.stringify(send) : "", base = new URL(address).origin;
const r = await fetch(base + path, { method, body: body || undefined, headers: await sign(secret, method, path, body) });
if (!r.ok) { console.error(`Refused (${r.status}). Is the secret right, and the clock of this computer?`); process.exit(1); }
const v = await r.json(), row = (k) => `${k.id}  ${k.off ? "off     " : "until " + k.until}  $${k.spent.toFixed(2)} of $${k.most.toFixed(2)}  ${k.name}`;
if (v.no) { console.error("There is no key with this ID."); process.exit(1); }
if (v.keys) { console.log(v.keys.map(row).join("\n") || "No keys yet."); console.log(`\n${v.month}: $${v.spent.toFixed(2)} of $${v.most.toFixed(2)} for everyone`); }
else { console.log(row(v)); if (v.key) console.log(`\nSend these two to the customer. The key is not shown again.\n  Address: ${base}\n  Key:     ${v.key}`); }
