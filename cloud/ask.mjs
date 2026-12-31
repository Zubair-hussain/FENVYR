// Asks the gate with the right hash: node cloud/ask.mjs https://fenvyr-gate.NAME.workers.dev/status
// The secret comes from GATE_SECRET, or is typed in when that is not set.
import { createInterface } from "node:readline/promises";
import { sign } from "./gate.mjs";
const url = new URL(process.argv[2]);
let secret = process.env.GATE_SECRET;
if (!secret) { const r = createInterface({ input: process.stdin, output: process.stdout }); secret = (await r.question("Secret: ")).trim(); r.close(); }
const answer = await fetch(url, { headers: await sign(secret, "GET", url.pathname + url.search) });
console.log(answer.status, (await answer.text()).trim());
