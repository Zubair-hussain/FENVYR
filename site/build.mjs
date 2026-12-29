// Writes site/data.js and checks that every rule also works in the page: node site/build.mjs
import { readFileSync, writeFileSync } from "node:fs";
const at = (p) => new URL(p, import.meta.url), rules = JSON.parse(readFileSync(at("../plugins/sightaud/rules.json"), "utf8"));
globalThis.window = globalThis; new Function(readFileSync(at("audit.js"), "utf8"))();
// Rust can ignore upper and lower case from the middle of a pattern on; browsers cannot, so letters are spelled out.
const spell = (p) => {
  let out = "", on = false, set = false; const outer = [];
  for (let i = 0; i < p.length; i++) {
    const ch = p[i];
    if (ch === "\\") { out += ch + p[++i]; continue; }
    if (!set && p.startsWith("(?i)", i)) { on = true; i += 3; continue; }
    if (!set && p.startsWith("(?i:", i)) { outer.push(on); on = true; out += "(?:"; i += 3; continue; }
    if (!set && ch === "(") outer.push(on);
    if (!set && ch === ")") on = outer.pop() ?? on;
    if (ch === "[" && !set) { set = true; out += ch; continue; }
    if (ch === "]") set = false;
    if (on && /[a-z]/i.test(ch) && !(p[i - 1] === "?" && p[i - 2] === "(")) {
      if (set && p[i + 1] === "-") { const z = p[i + 2]; out += `${ch.toLowerCase()}-${z.toLowerCase()}${ch.toUpperCase()}-${z.toUpperCase()}`; i += 2; } else out += set ? ch.toLowerCase() + ch.toUpperCase() : `[${ch.toLowerCase()}${ch.toUpperCase()}]`;
    } else out += ch;
  }
  return out;
};
// The rule file breaks up its fake secrets with a bar, so that scanners leave them alone.
for (const r of rules) for (const k of ["bad", "good"]) r[k] = (r[k] || "").replaceAll("\u00a6", "");
for (const r of rules) { r.pattern = spell(r.pattern); if (r.unless) r.unless = spell(r.unless); }
let wrong = 0;
for (const r of rules) for (const l of r.languages) {
  const hit = (s) => window.sightaud(s, l, [r]).length > 0;
  if (!hit(r.bad) || (r.good && hit(r.good))) { wrong++; console.log("WRONG", r.id, l, hit(r.bad) ? "catches the good example" : "misses the bad example"); }
}
writeFileSync(at("data.js"), "// Made by site/build.mjs from plugins/sightaud/rules.json\nwindow.RULES = " + JSON.stringify(rules.map(({ bad, good, ...r }) => r)) + ";\n");
console.log(`${rules.length} rules, ${wrong} wrong`); process.exit(wrong ? 1 : 0);
