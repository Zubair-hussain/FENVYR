// Tests of the Try page without a browser: node site/try-test.mjs [FOLDER WITH REAL PLUGINS ...]
import assert from "node:assert/strict";
import { readdirSync, readFileSync, existsSync } from "node:fs";
import { basename, join, relative } from "node:path";
import { buildPlugin, compose, fill, language, learn, parseFile, pick, repoOf } from "./try-core.js";

const f = parseFile("---\nname: my-skill\ndescription: >\n  Reviews code\n  for risk\nargument-hint: \"[file]\"\ntools:\n  - Read\n---\n# Do it\nNow"); assert.deepEqual([f.head.name, f.head.description, f.head["argument-hint"], f.body], ["my-skill", "Reviews code for risk", "[file]", "# Do it\nNow"]);
assert.equal(parseFile("no header").body, "no header"); assert.equal(parseFile("---\r\nname: a\r\n---\r\nx").head.name, "a");
assert.deepEqual(repoOf("https://github.com/a/b.git"), { owner: "a", repo: "b", ref: "HEAD", folder: "" }); assert.deepEqual(repoOf("https://github.com/a/b/tree/main/skills/x"), { owner: "a", repo: "b", ref: "main", folder: "skills/x" }); assert.equal(repoOf("a/b/skills/x").folder, "skills/x");
for (const bad of ["a", "", "a/../b", "a/b c", "javascript:alert(1)//x"]) assert.equal(repoOf(bad), null, bad);

const disk = { ".claude-plugin/plugin.json": '{"name":"kit","version":"1.0","description":"d"}', "skills/tables/SKILL.md": "---\nname: tables\ndescription: Draw database tables and schema diagrams\n---\nDraw.", "commands/commit.md": "---\ndescription: Commit\n---\nCommit $1 with: $ARGUMENTS", "agents/tester.md": "---\nname: tester\ndescription: Tests\n---\nTest.", "hooks/hooks.json": "{}", ".mcp.json": "{}", "run.py": "x" };
const kit = await buildPlugin(Object.keys(disk), async (p) => disk[p], "test", "kit"); assert.deepEqual(kit.parts.map((s) => [s.name, s.kind]).sort(), [["commit", "command"], ["tables", "skill"], ["tester", "agent"]]); assert.deepEqual(kit.not, ["hooks", "MCP servers", "scripts"]);
await assert.rejects(buildPlugin(["README.md"], async () => "", "t", "x"), /no skill/);
assert.equal(pick("/commit fix the cart", [kit]).skill.name, "commit"); assert.equal(pick("/kit:commit x", [kit]).text, "x"); assert.equal(pick("/nothing", [kit]).unknown, "nothing"); assert.equal(pick("draw a schema of my database tables", [kit]).skill.name, "tables"); assert.equal(pick("why does this loop never end", [kit]).skill, undefined); assert.equal(pick("/commit x", [{ ...kit, on: false }]).unknown, "commit");
assert.equal(fill(kit.parts.find((s) => s.name === "commit"), "cart $& now"), "Commit cart with: cart $& now");

const mem = (...t) => t.map((text, id) => ({ id, text }));
assert.deepEqual(learn("My name is Sam. I use Rust and Go. Why does this fail?", []).add, ["My name is Sam", "I use Rust and Go"]); assert.deepEqual(learn("remember that we deploy on Fridays.", []).add, ["We deploy on Fridays"]);
assert.deepEqual(learn("I use Rust 1.90. Why?", []).add, ["I use Rust 1.90"]);
assert.equal(learn("call me Kim", mem("My name is Sam")).drop.length, 1); assert.equal(learn("I use Rust and Go", mem("I use Rust and Go")).add.length, 0); assert.equal(learn("forget rust", mem("I use Rust", "I like tea")).drop.length, 1); assert.equal(learn("forget everything", mem("a1", "b2")).drop.length, 2);
assert.equal(learn("```\nI use this\n```", []).add.length, 0); for (const s of ["remember my password is hunter2", "remember sk-abcdefghijklmnop1234"]) { const r = learn(s, []); assert.ok(r.refused && !r.add.length, s); }

const big = compose({ history: [{ role: "user", content: "old ".repeat(5000) }, { role: "assistant", content: "ok" }], text: "hi", memory: mem("I use Go"), use: { name: "x", kind: "skill", body: "y".repeat(30000), text: "hi" }, room: 9000 }); assert.ok(big.messages.reduce((a, m) => a + m.content.length, 0) <= 9000); assert.deepEqual(big.cuts, ["plugin", "history"]); assert.match(big.messages[0].content, /I use Go/); assert.equal(big.messages.length, 2);
assert.deepEqual([language("a.rs", ""), language("", "def x():\n  pass"), language("", "fn main() {}")], ["rust", "python", "rust"]);

const walk = (d) => readdirSync(d, { withFileTypes: true }).flatMap((e) => e.name === ".git" || e.name === "node_modules" ? [] : e.isDirectory() ? walk(join(d, e.name)) : [join(d, e.name)]);
for (const d of process.argv.slice(2).filter(existsSync)) { const p = await buildPlugin(walk(d).map((x) => relative(d, x).replaceAll("\\", "/")), async (x) => readFileSync(join(d, x), "utf8"), d, basename(d)); assert.ok(p.parts.every((s) => s.name && s.about && s.body)); console.log(`${p.name} ${p.version}: ${p.parts.length} parts (${p.parts.slice(0, 5).map((s) => `/${s.name}`).join(", ")}), not run: ${p.not.join(", ") || "nothing"}, left out: ${p.left}`); }
console.log("try page: all good");
