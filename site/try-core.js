// The parts of the Try page that need no browser: plugins, memory and the message for the model.
// Tested by site/try-test.mjs

// ---------- Plugins in the format of Claude Code and Codex ----------
/** Splits a Markdown file into its header fields and its text. Reads the simple YAML that skills use. */
export function parseFile(text) {
  text = text.replace(/^\uFEFF/, "").replace(/\r\n?/g, "\n");
  const m = /^---\n([\s\S]*?)\n---[ \t]*(?:\n|$)/.exec(text), head = {};
  if (!m) return { head, body: text.trim() };
  const lines = m[1].split("\n");
  for (let i = 0; i < lines.length; i++) {
    const f = /^([A-Za-z][\w-]*):[ \t]*(.*)$/.exec(lines[i]); if (!f) continue;
    let v = f[2].trim(); const more = [];
    while (i + 1 < lines.length && (/^\s+\S/.test(lines[i + 1]) || (/^[|>]/.test(v) && !lines[i + 1].trim()))) more.push(lines[++i].trim());
    if (/^[|>][+-]?$/.test(v)) v = more.join(v[0] === "|" ? "\n" : " "); else if (more.length && !more[0].startsWith("- ")) v = [v, ...more].join(" ");
    if (/^".*"$/s.test(v)) { try { v = JSON.parse(v); } catch { v = v.slice(1, -1); } } else if (/^'.*'$/s.test(v)) v = v.slice(1, -1).replace(/''/g, "'");
    head[f[1].toLowerCase()] = v.trim();
  }
  return { head, body: text.slice(m[0].length).trim() };
}

/** Reads "owner/repo", "owner/repo/folder" or a github.com address. */
export function repoOf(text) {
  const t = text.trim().replace(/^(https?:\/\/)?(www\.)?github\.com\//, "").replace(/[?#].*$/, "").replace(/\.git$/, "").replace(/\/+$/, "").split("/");
  if (t.length < 2 || t.some((p) => !/^[\w.-]+$/.test(p) || p === "..")) return null;
  const tree = t[2] === "tree" || t[2] === "blob";
  let folder = t.slice(tree ? 4 : 2).join("/"); if (/\.md$/i.test(folder)) folder = folder.split("/").slice(0, -1).join("/");
  return { owner: t[0], repo: t[1], ref: tree && t[3] ? t[3] : "HEAD", folder };
}

const slug = (s) => s.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 60);
const base = (p) => p.split("/").pop(), dirOf = (p) => p.split("/").slice(0, -1).join("/");
export const MOST = 40, LONGEST = 40000;

/** Builds a plugin from a list of paths. `read` gives the text of one path. */
export async function buildPlugin(paths, read, source, fallback) {
  const manifest = paths.filter((p) => /(^|\/)\.(claude|codex)-plugin\/plugin\.json$/.test(p)).sort((a, b) => a.length - b.length)[0];
  let about = {}; if (manifest) { try { about = JSON.parse(await read(manifest)); } catch { /* the skills can still be used */ } }
  const wanted = [];
  for (const p of paths) {
    if (/(^|\/)(node_modules|examples|tests?|fixtures)\//i.test(p)) continue;
    const kind = /(^|\/)SKILL\.md$/i.test(p) ? "skill" : /(^|\/)commands\/.+\.md$/i.test(p) || /(^|\/)prompts\/[^/]+\.md$/i.test(p) ? "command" : /(^|\/)agents\/[^/]+\.md$/i.test(p) && !/AGENTS\.md$/.test(p) ? "agent" : "";
    if (kind && !(kind !== "skill" && /(^|\/)skills\//.test(p)) && !/readme\.md$/i.test(p)) wanted.push({ p, kind });
  }
  if (!wanted.length) throw new Error("There is no skill, command or agent in it. A plugin needs a SKILL.md, or .md files in a folder called commands or agents.");
  wanted.sort((a, b) => a.p.split("/").length - b.p.split("/").length || a.p.localeCompare(b.p));
  const take = wanted.slice(0, MOST), parts = [];
  for (let i = 0; i < take.length; i += 8) parts.push(...await Promise.all(take.slice(i, i + 8).map(async ({ p, kind }) => {
    const { head, body } = parseFile(await read(p)), own = kind === "skill" ? base(dirOf(p)) : base(p).replace(/\.md$/i, "");
    const name = slug(String(head.name || own || about.name || fallback)); if (!name || !body) return null;
    return { name, kind, about: String(head.description || body.replace(/^#+.*$/m, "").trim().split("\n")[0]).slice(0, 700), hint: String(head["argument-hint"] || "").slice(0, 80), manual: head["disable-model-invocation"] === "true", body: body.slice(0, LONGEST), cut: body.length > LONGEST };
  })));
  const seen = new Set(), use = parts.filter((s) => s && !seen.has(s.name) && seen.add(s.name));
  if (!use.length) throw new Error("Its skills are empty.");
  const not = [["hooks", /(^|\/)hooks\/.*\.json$|(^|\/)hooks\.json$/], ["MCP servers", /(^|\/)\.?mcp\.json$/], ["scripts", /\.(py|sh|js|ts|mjs|rb|ps1)$/]].filter(([, r]) => paths.some((p) => r.test(p))).map(([n]) => n);
  return { id: `${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}`, name: slug(String(about.name || fallback)) || "plugin", version: String(about.version || "").slice(0, 20), about: String(about.description || use[0].about).slice(0, 300), source, on: true, parts: use, not, left: wanted.length - take.length };
}

const STOP = new Set("about above after again also always because been before being could does done each every first from have here into just like make many more most need only other over please same should show some such than that their them then there these they this those through under until used user users uses using very want wants what when where which while will with would your code file files help create creating asks whenever skill write".split(" "));
const words = (t) => new Set((t.toLowerCase().match(/[a-z][a-z0-9+#]{2,}/g) || []).filter((w) => !STOP.has(w)).map((w) => w.length > 4 ? w.replace(/(ing|ed|es|s)$/, "") : w));

/** Which skill fits a message. "/name text" always wins; otherwise the words of its description decide. */
export function pick(text, plugins) {
  const all = plugins.filter((p) => p.on).flatMap((p) => p.parts.map((s) => ({ ...s, plugin: p.name })));
  const m = /^\/([a-z0-9][\w:-]*)(?:\s+([\s\S]*))?$/i.exec(text.trim());
  if (m) { const want = m[1].toLowerCase(), s = all.find((x) => x.name === want || `${x.plugin}:${x.name}` === want); return s ? { skill: s, text: (m[2] || "").trim(), asked: true } : { unknown: m[1] }; }
  const said = words(text.replace(/```[\s\S]*?```/g, " ").slice(0, 1500)), often = {}; let best = null;
  const sets = all.filter((s) => s.kind === "skill" && !s.manual).map((s) => ({ s, named: words(s.name.replace(/-/g, " ")), w: words(`${s.name.replace(/-/g, " ")} ${s.about}`) }));
  for (const { w } of sets) for (const x of w) often[x] = (often[x] || 0) + 1;
  for (const { s, w, named } of sets) {
    const hit = [...said].filter((x) => w.has(x)), score = hit.reduce((a, x) => a + (named.has(x) ? 2 : 1) / Math.sqrt(often[x]), 0);
    if (hit.length >= 2 && score >= 1.9 && (!best || score > best.score)) best = { skill: s, text, score, hit };
  }
  return best || { text };
}

export function fill(skill, text) {
  const args = text.match(/"[^"]*"|\S+/g) || [];
  return skill.body.replace(/\$ARGUMENTS\b/g, () => text).replace(/\$([1-9])\b/g, (_, n) => (args[n - 1] || "").replace(/^"|"$/g, ""));
}

// ---------- Memory ----------
const SECRET = /\b(sk|pk|ghp|gho|hf|npm|xox[bp]|AKIA|AIza)[-_A-Za-z0-9]{12,}|-----BEGIN|\b(password|passwd|secret|api[ _-]?key|token|pin|card number)\b/i;
const LEARN = [/\bmy name is [^.!?\n,;]{2,40}/i, /\bcall me [^.!?\n,;]{2,40}/i, /\bi(?:'m| am) (?:a|an|learning|working on|building|new to) (?:[^.!?\n]|\.(?=\S)){2,120}/i, /\bi (?:always |usually |mostly |only )?(?:use|prefer|work with|write in|like|hate|don't like) (?:[^.!?\n]|\.(?=\S)){2,120}/i, /\b(?:my|our) (?:project|app|team|stack|editor|system|company|website) (?:is|uses|runs|has) (?:[^.!?\n]|\.(?=\S)){2,120}/i, /\b(?:always|never) (?:answer|write|use|reply|explain|show|add) (?:[^.!?\n]|\.(?=\S)){2,120}/i];

/** What a message changes in the memory: { add, drop, refused }. */
export function learn(text, memory) {
  const t = text.replace(/```[\s\S]*?```/g, " ").trim(), out = { add: [], drop: [], refused: false };
  const forget = /^(?:please )?forget (?:that |about )?([^\n]+?)[.!]?$/i.exec(t);
  if (forget) { const w = forget[1].toLowerCase(); out.drop = /^(everything|all|it all)$/.test(w) ? [...memory] : memory.filter((m) => m.text.toLowerCase().includes(w) || [...words(w)].length && [...words(w)].every((x) => words(m.text).has(x))); return out; }
  const asked = /^(?:please )?remember(?: that| this)?[: ]+([\s\S]{3,300})/i.exec(t);
  const found = asked ? [asked[1]] : t.length > 2500 || /^\//.test(t) ? [] : LEARN.map((r) => r.exec(t)?.[0]).filter(Boolean);
  for (let f of found) {
    f = f.trim().replace(/[.\s]+$/, ""); f = f[0].toUpperCase() + f.slice(1);
    if (SECRET.test(f)) { out.refused = true; continue; }
    if (/^my name is|^call me/i.test(f)) out.drop.push(...memory.filter((m) => /^(my name is|call me)/i.test(m.text) && m.text.toLowerCase() !== f.toLowerCase()));
    if (![...memory, ...out.add.map((a) => ({ text: a }))].some((m) => m.text.toLowerCase().includes(f.toLowerCase()))) out.add.push(f);
  }
  return out;
}

// ---------- The message for the model ----------
const BASE = "You are Fenvyr, a free, open-source coding assistant. Answer briefly and correctly, and put code in fenced blocks with the language. When you repair code, show the changed lines and give the reason in one sentence. You run in a web page: you cannot run programs, open files or use the internet, so never say that you did. If you are not sure, say so.";

// The model that fits in a browser gets lost in long instructions. Of these, short ones gave the most right repairs.
const SMALL = "You are Fenvyr, a coding assistant in a web page. Answer briefly. Put code in fenced blocks.", REPAIR = "You are Fenvyr, a coding assistant in a web page. You repair code. Reply with the corrected code in one code block, then one short sentence that names the change.";
const broken = (t) => /```|[{};]\s*$/m.test(t) && /\b(fix|repair|error|exception|bug|wrong|fails?|broken|undefined|panic|traceback)\b|error\[/i.test(t);

export function compose({ history, text, files = [], memory, use, room, small = false }) {
  const code = files.map((f) => `File ${f.name}:\n\`\`\`\n${f.text}\n\`\`\``).join("\n\n"), last = [use ? use.text || "Do this now." : text, code].filter(Boolean).join("\n\n");
  let system = !small ? BASE : !use && broken(last) ? REPAIR : SMALL; const cuts = [];
  if (memory.length) system += `\n\nWhat the user told you earlier. Use it when it helps, without mentioning it:\n${memory.map((m) => `- ${m.text}`).join("\n")}`;
  let plugin = "";
  if (use) {
    plugin = fill(use, use.text ?? text); const most = Math.max(1500, Math.floor((room - system.length) * .55));
    if (plugin.length > most) { plugin = `${plugin.slice(0, most)}\n[The rest was left out]`; cuts.push("plugin"); }
    system += `\n\nFollow these instructions of the ${use.kind} "${use.name}" for the next answer. Steps that need a program, a file or the internet cannot be done here: leave them out and say which ones.\n<${use.kind}>\n${plugin}\n</${use.kind}>`;
  }
  let left = room - system.length - 200, end = last;
  if (end.length > left) { end = `${end.slice(0, Math.max(400, left))}\n[The rest was left out]`; cuts.push("message"); }
  left -= end.length; const past = [];
  for (const m of [...history].reverse()) { if (m.content.length > left) { cuts.push("history"); break; } left -= m.content.length; past.unshift(m); }
  while (past.length && past[0].role !== "user") past.shift();
  return { messages: [{ role: "system", content: system }, ...past, { role: "user", content: end }], cuts, sizes: { plugin: plugin.length, past: past.length, message: end.length } };
}

const EXT = { py: "python", js: "javascript", mjs: "javascript", jsx: "jsx", ts: "typescript", tsx: "tsx", c: "c", h: "c", cpp: "cpp", cc: "cpp", go: "go", rs: "rust", java: "java", php: "php", rb: "ruby", cs: "csharp", kt: "kotlin", swift: "swift", sh: "shell", yml: "yaml", yaml: "yaml", json: "json", toml: "toml" };
export function language(name, text) {
  const e = EXT[(name || "").split(".").pop().toLowerCase()]; if (e) return e;
  const tests = [["php", /<\?php/], ["rust", /\bfn \w+\s*\(|\blet mut\b/], ["go", /^package \w+|\bfunc \w*\(/m], ["python", /^\s*(def |import \w+$|from \w+ import|print\()/m], ["java", /\bpublic (static |class )/], ["c", /#include\s*</], ["javascript", /\b(const|let|var|function|=>)\b|=>/], ["shell", /^#!.*sh|^\s*(sudo|curl|rm) /m]];
  return tests.find(([, r]) => r.test(text))?.[0] || "javascript";
}
