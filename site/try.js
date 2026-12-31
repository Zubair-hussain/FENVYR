// The Try page: a chat with memory and plugins. Chats, memories and plugins stay in this browser.
import { buildPlugin, compose, language, learn, pick, repoOf } from "./try-core.js";

// See try-worker.js. The page loads itself once more, before anything is typed.
if (!window.crossOriginIsolated && "serviceWorker" in navigator && !sessionStorage.getItem("fenvyr-again")) { try { await navigator.serviceWorker.register("try-worker.js"); await navigator.serviceWorker.ready; sessionStorage.setItem("fenvyr-again", "1"); location.reload(); await new Promise(() => {}); } catch { /* it works without, only slower */ } }

const $ = (s) => document.querySelector(s), body = document.body, log = $("#log"), q = $("#q");
const el = (tag, props = {}, ...kids) => { const n = Object.assign(document.createElement(tag), props); n.append(...kids.filter((k) => k != null)); return n; };
const icon = (d) => { const NS = "http://www.w3.org/2000/svg", v = document.createElementNS(NS, "svg"), l = document.createElementNS(NS, "path"); v.setAttribute("viewBox", "0 0 20 20"); l.setAttribute("d", d); v.append(l); return v; };
const COPY = "M7 7h9v9H7zM4 13V4h9", AGAIN = "M16 10a6 6 0 1 1-2-4.500M14.500 2.500v3.500H11", CROSS = "M6 6l8 8M14 6l-8 8", kb = (n) => n < 1000 ? `${n} letters` : `${(n / 1000).toFixed(1)}k letters`;

// ---------- What is kept, and only here ----------
const KEY = "fenvyr-try", BUILT = [
  { id: "sightaud", name: "sightaud", about: "Checks code with 56 security rules. It needs no model.", source: "Comes with Fenvyr", on: true, parts: [{ name: "sightaud", kind: "built in", about: "Check pasted code or files for risky lines", hint: "code or a file", manual: true, body: "" }], not: [], left: 0 },
  { id: "review", name: "review", about: "Reviews code: likely bugs first, then unclear code", source: "Comes with Fenvyr", on: true, parts: [{ name: "review", kind: "command", about: "Name at most five real problems in some code", hint: "code or a file", manual: true, body: "You review code for a colleague. Name at most five real problems, most serious first, each with its line and one sentence on how to fix it. If the code is fine, say so. Do not invent problems and do not praise." }], not: [], left: 0 }];
let state = { chats: [], memory: [], learns: true, plugins: BUILT, engine: "" };
try { state = { ...state, ...JSON.parse(localStorage.getItem(KEY) || "{}") }; } catch { /* start fresh */ }
let storageFull = false;
const save = () => { try { localStorage.setItem(KEY, JSON.stringify(state)); storageFull = false; } catch { while (state.chats.length > 5) state.chats.pop(); try { localStorage.setItem(KEY, JSON.stringify(state)); } catch { storageFull = true; } } counts(); };
const id = () => Date.now().toString(36) + Math.random().toString(36).slice(2, 6);
let chat = null, files = [], busy = null, open = "", shown = null, waiting = false;

// ---------- The two places a model can run ----------
const SPACE = window.FENVYR_SPACE || "https://zubairh123-fenvyr.hf.space", MODEL = window.FENVYR_MODEL || "https://huggingface.co/zubairH123/fenvyr-coder-0.5b/resolve/main/fenvyr-coder-0.5b-q4_k_m.gguf";
const hosted = {
  id: "hosted", name: "Hugging Face", room: 42000, ready: null,
  where: "Your message goes to a free shared computer at Hugging Face, which answers and forgets it. Do not send passwords.",
  async check() { try { this.ready = (await fetch(`${SPACE}/config`, { signal: AbortSignal.timeout(6000) })).ok; } catch { this.ready = false; } return this.ready; },
  async* run(messages, signal) {
    const r = await fetch(`${SPACE}/gradio_api/call/chat`, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ data: [JSON.stringify(messages), "chat", 900] }), signal });
    if (!r.ok) throw new Error(r.status === 429 ? "Too many people are asking right now. Try again in a minute." : `Hugging Face did not answer (${r.status}).`);
    const { event_id } = await r.json(), s = await fetch(`${SPACE}/gradio_api/call/chat/${event_id}`, { signal }), reader = s.body.pipeThrough(new TextDecoderStream()).getReader(); let rest = "";
    for (;;) {
      const { done, value } = await reader.read(); if (done) return; rest += value; const parts = rest.split("\n\n"); rest = parts.pop();
      for (const p of parts) { const kind = /^event: (.*)$/m.exec(p)?.[1], data = /^data: (.*)$/m.exec(p)?.[1]; if (kind === "error") throw new Error(JSON.parse(data || "null")?.error || "The free time on Hugging Face is used up for now. Try again later."); if (data && /generating|complete/.test(kind)) { const d = JSON.parse(data); if (d) yield d[0]; } }
    }
  },
};
const local = {
  id: "local", name: "This browser", room: 9000, ready: false, w: null,
  where: "The model runs inside this page. Your messages stay on your computer.",
  async start(progress) {
    const { Wllama, LoggerWithoutDebug } = await import("./run/wllama.js"); this.w = new Wllama({ default: new URL("run/wllama.wasm", import.meta.url).href }, { logger: LoggerWithoutDebug, suppressNativeLog: true, allowOffline: true });
    await this.w.loadModelFromUrl(MODEL, { n_ctx: 4096, ...window.FENVYR_LOAD, progressCallback: ({ loaded, total }) => progress(loaded, total) }); this.ready = true;
  },
  async* run(messages, signal) {
    let text = ""; const s = await this.w.createChatCompletion({ messages, max_tokens: 700, temperature: 0, stream: true, cache_prompt: true, abortSignal: signal });
    for await (const c of s) { text += c.choices?.[0]?.delta?.content || ""; yield text; }
  },
};
const engines = { hosted, local }; let engine = null;

// ---------- Answers are drawn piece by piece, never as HTML ----------
function inline(text) {
  const out = [];
  for (const p of text.split(/(`[^`\n]+`|\*\*[^*\n]+\*\*|\[[^\]\n]+\]\(https?:\/\/[^\s)]+\))/)) {
    if (/^`.+`$/.test(p)) out.push(el("code", { textContent: p.slice(1, -1) })); else if (/^\*\*.+\*\*$/.test(p)) out.push(el("strong", { textContent: p.slice(2, -2) }));
    else { const l = /^\[([^\]]+)\]\((https?:[^\s)]+)\)$/.exec(p); out.push(l ? el("a", { href: l[2], textContent: l[1], title: l[2], target: "_blank", rel: "noopener noreferrer nofollow" }) : p); }
  }
  return out;
}
function draw(text) {
  const out = [], lines = text.split("\n"); let para = [], list = null;
  const flush = () => { if (para.length) out.push(el("p", {}, ...para.flatMap((l, i) => i ? [el("br"), ...inline(l)] : inline(l)))); para = []; list = null; };
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i], fence = /^\s*(```+)\s*([\w+#-]*)/.exec(l); let m;
    if (fence) { flush(); const code = []; while (++i < lines.length && !lines[i].trim().startsWith(fence[1])) code.push(lines[i]); const t = code.join("\n"), b = el("button", { type: "button", textContent: "Copy", onclick: () => copy(b, t) }); out.push(el("div", { className: "code" }, el("header", {}, fence[2] || "code", b), el("pre", {}, el("code", { textContent: t })))); }
    else if ((m = /^#{1,6}\s+(.*)/.exec(l))) { flush(); out.push(el("h3", {}, ...inline(m[1]))); }
    else if ((m = /^\s*([-*]|\d+[.)])\s+(.*)/.exec(l))) { const tag = /\d/.test(m[1]) ? "ol" : "ul"; if (para.length || !list || list.localName !== tag) { flush(); list = el(tag); if (tag === "ol") list.start = parseInt(m[1], 10); out.push(list); } list.append(el("li", {}, ...inline(m[2]))); }
    else if (!l.trim()) { if (para.length) flush(); }
    else if (list && /^\s{2,}/.test(l)) list.lastChild.append(" ", ...inline(l.trim())); else { if (list) flush(); para.push(l); }
  }
  flush(); return out;
}
async function copy(b, text) { const old = b.textContent; try { await navigator.clipboard.writeText(text); b.textContent = "Copied"; } catch { b.textContent = "Not allowed"; } setTimeout(() => { b.textContent = old; }, 1500); }

function userBox(m) { return el("div", { className: "user" }, el("div", {}, m.show ?? m.content, m.files?.length ? el("small", { textContent: m.files.join(", ") }) : null)); }
function answerBox(m, last) {
  const did = el("div"), said = el("div", { className: "said" }), box = el("div", {}, did, said), t = m.trace;
  const put = () => {
    did.replaceChildren(); const line = (words, to, name) => did.append(el("p", { className: "did" }, words, to ? el("button", { type: "button", textContent: name, onclick: () => show(to, m) }) : null));
    if (t?.plugin) line(t.asked ? "Used " : "Chose ", "path", `${t.plugin}`);
    if (t?.added?.length) line("Memory updated: ", "memory", t.added.join("; ")); if (t?.dropped) line("", "memory", `Forgot ${t.dropped} ${t.dropped === 1 ? "memory" : "memories"}`); if (t?.refused) line("Not saved to memory, because it looks like a secret.");
    if (m.finds) said.replaceChildren(...m.finds.map((f) => el("div", { className: `find ${f.severity}` }, el("span", { textContent: `${f.severity[0].toUpperCase()}${f.severity.slice(1)}, ${f.file ? `${f.file}, ` : ""}line ${f.line}` }), el("strong", { textContent: f.title }), el("div", { textContent: f.fix })))); else said.replaceChildren(...draw(m.content));
    if (m.finds) said.prepend(...draw(m.content));
    if (m.error) said.append(el("p", { className: "bad", textContent: m.error })); if (m.live && !m.content) said.append(el("p", { className: "did wait", textContent: `${m.live} ` }));
    box.querySelector(".after")?.remove();
    if (!m.live) { const c = el("button", { type: "button", className: "icon", title: "Copy the answer", ariaLabel: "Copy the answer", onclick: () => navigator.clipboard?.writeText(m.content) }, icon(COPY)), a = el("div", { className: "after" }, c); if (last && !m.finds) a.append(el("button", { type: "button", className: "icon", title: "Try again", ariaLabel: "Try again", onclick: again }, icon(AGAIN))); if (t) a.append(el("button", { type: "button", className: "quiet", textContent: "What was sent", onclick: () => show("path", m) })); box.append(a); }
  };
  put(); box.put = put; return box;
}
function render() {
  body.classList.toggle("empty", !chat); $("#title").textContent = chat ? chat.title : ""; log.replaceChildren(...(chat?.messages || []).map((m, i, a) => m.role === "user" ? userBox(m) : answerBox(m, i === a.length - 1))); log.scrollTop = log.scrollHeight;
  $("#chats").replaceChildren(...state.chats.map((c) => el("div", { className: `line${c === chat ? " on" : ""}` }, el("span", { textContent: c.title, role: "button", tabIndex: 0, onclick: () => go(c), onkeydown: (e) => { if (e.key === "Enter") go(c); } }), el("button", { type: "button", className: "x", ariaLabel: `Delete the chat ${c.title}`, onclick: () => { if (busy) return; state.chats = state.chats.filter((x) => x !== c); if (chat === c) chat = null; save(); render(); } }, icon(CROSS)))));
}
function go(c) { if (busy) return; chat = c; if (innerWidth < 760) body.classList.add("closed"); render(); q.focus(); }
function counts() { const n = state.plugins.filter((p) => p.on).length; $("#nplugins").textContent = n || ""; $("#nmemory").textContent = state.memory.length || ""; }
function status() {
  $("#engine").textContent = engine ? engine.name : hosted.ready === null ? "Looking for a model" : "Start the model";
  $("#fine").textContent = storageFull ? "This browser has no space left for chats. Delete some to keep new ones." : engine ? `${engine.where.split(". ")[0].replace(/\.$/, "")}. This small model is often wrong, so check its code.` : "Free, without an account. /sightaud works without a model.";
  $("#send").disabled = !!busy || !(q.value.trim() || files.length);
}

// ---------- One message ----------
async function send(text) {
  text = text.trim(); if (busy || !(text || files.length)) return;
  const use = pick(text, state.plugins), mine = files, first = !chat;
  if (use.unknown && !/^\/\//.test(text)) { note(`There is no plugin called /${use.unknown}. Type / to see yours.`); return; }
  const audit = use.skill?.name === "sightaud" && use.skill.kind === "built in"; if (!audit && !engine) { waiting = true; show("engine"); return; }
  if (first) { chat = { id: id(), title: "", messages: [] }; state.chats.unshift(chat); } else state.chats = [chat, ...state.chats.filter((c) => c !== chat)];
  chat.title ||= (text || mine[0].name).replace(/\s+/g, " ").slice(0, 60); const history = chat.messages.filter((m) => m.content && !m.error && !m.finds).map(({ role, content }) => ({ role, content }));
  const change = state.learns ? learn(text, state.memory) : { add: [], drop: [] }; state.memory = [...state.memory.filter((m) => !change.drop.includes(m)), ...change.add.map((t) => ({ id: id(), text: t.slice(0, 300), when: new Date().toISOString().slice(0, 10) }))].slice(-60);
  const asked = { role: "user", content: [use.asked ? use.text : text, ...mine.map((f) => `File ${f.name}:\n\`\`\`\n${f.text}\n\`\`\``)].filter(Boolean).join("\n\n") || text, show: text, files: mine.map((f) => f.name) }, said = { role: "assistant", content: "", live: audit ? "Checking" : "Reading", trace: { added: change.add, dropped: change.drop.length, refused: change.refused, plugin: use.skill ? `/${use.skill.name}` : "", asked: use.asked, hit: use.hit } };
  chat.messages.push(asked, said); files = []; chips(); q.value = ""; size(); save(); render();
  if (audit) { check(use.text, mine, said); return finish(said); }
  const made = compose({ history, text: use.text, files: mine, memory: state.memory, use: use.skill && { ...use.skill, text: use.text }, room: engine.room, small: engine === local });
  await answer(made, said);
}
async function answer(made, said) {
  const box = log.lastElementChild, t0 = performance.now(), t = said.trace, stop = busy = new AbortController(); t.sent = made.messages; t.cuts = made.cuts; t.sizes = made.sizes; t.memory = state.memory.length; t.engine = engine.id; $("#stop").hidden = false; $("#send").hidden = true; status(); if (open === "path") show("path", said);
  let next = 0;
  try {
    for await (const text of engine.run(made.messages, stop.signal)) { if (!text) continue; if (!t.first) t.first = performance.now() - t0; said.content = text; const now = performance.now(); if (now > next) { next = now + 70; const end = log.scrollHeight - log.scrollTop - log.clientHeight < 90; box.put(); if (end) log.scrollTop = log.scrollHeight; } }
    if (!said.content) said.error = "The model gave no answer. Try again, or ask in other words.";
  } catch (e) { if (!stop.signal.aborted) said.error = e.message || "Something went wrong."; else if (!said.content) said.error = "Stopped."; }
  t.took = performance.now() - t0; finish(said);
}
function finish(said) { delete said.live; busy = null; $("#stop").hidden = true; $("#send").hidden = false; save(); render(); status(); if (open) show(open, open === "path" ? said : undefined); q.focus(); }
async function again() { if (busy || !engine) return; const m = chat.messages, said = m.at(-1), made = said.trace.sent; if (!made) return; m[m.length - 1] = { role: "assistant", content: "", live: "Reading", trace: { ...said.trace, added: [], dropped: 0, first: 0 } }; render(); await answer({ messages: made, cuts: said.trace.cuts, sizes: said.trace.sizes }, m.at(-1)); }
function check(text, mine, said) {
  const fence = /```([\w+#-]*)\n([\s\S]*?)```/.exec(text), parts = [...mine]; if (text) parts.push({ name: "", text: fence ? fence[2] : text });
  if (!parts.length) { const last = [...chat.messages].slice(0, -2).reverse().find((m) => /```/.test(m.content)); if (last) parts.push({ name: "", text: /```[\w+#-]*\n([\s\S]*?)```/.exec(last.content)?.[1] || "" }); }
  if (!parts.length) { said.content = "Paste some code after `/sightaud`, or add a file with the plus button."; return; }
  const order = ["critical", "high", "medium", "low"]; said.finds = parts.flatMap((p) => window.sightaud(p.text, language(p.name, p.text), window.RULES).map((f) => ({ severity: f.severity, line: f.line, title: f.title, fix: f.fix, file: p.name }))).sort((a, b) => order.indexOf(a.severity) - order.indexOf(b.severity)).slice(0, 60);
  const n = said.finds.length; said.content = n ? `I found ${n} ${n === 1 ? "problem" : "problems"}.` : `Nothing found by these rules in ${[...new Set(parts.map((p) => language(p.name, p.text)))].join(", ")} code. That does not prove it is safe.`; said.trace.engine = "rules"; said.trace.checked = parts.reduce((a, p) => a + p.text.split("\n").length, 0);
}
let noted; function note(t) { $("#fine").textContent = t; clearTimeout(noted); noted = setTimeout(status, 5000); }

// ---------- The panel on the right ----------
const TITLES = { plugins: "Plugins", memory: "Memory", path: "What was sent", engine: "Where the model runs" };
function show(what, m) { open = what; $("#panel").hidden = false; $("#ptitle").textContent = TITLES[what]; if (what === "path") shown = m || (chat?.messages.includes(shown) ? shown : chat?.messages.findLast((x) => x.trace)); $("#pbody").replaceChildren(...PANELS[what]()); }
const PANELS = {
  engine() {
    const out = [], bar = el("progress", { max: 1, value: 0, hidden: true }), say = el("p");
    if (waiting) out.push(el("p", { textContent: "Your message is kept, and is sent as soon as the model runs." }));
    if (hosted.ready) out.push(el("div", { className: "item" }, el("div", {}, el("strong", { textContent: "Hugging Face" }), hosted.ready ? el("button", { type: "button", className: "solid", textContent: engine === hosted ? "In use" : "Use", disabled: engine === hosted, onclick: () => choose(hosted) }) : null), el("p", { textContent: hosted.ready ? hosted.where : hosted.ready === null ? "Looking for it." : "Not available right now." })));
    const b = el("button", { type: "button", className: "solid", textContent: engine === local ? "In use" : local.ready ? "Use" : "Start", disabled: engine === local, onclick: async () => {
      if (local.ready) return choose(local); b.disabled = true; bar.hidden = false; say.textContent = "Getting the model";
      try { await local.start((a, all) => { bar.value = all ? a / all : 0; say.textContent = a < all ? `${Math.round(a / 1e6)} of ${Math.round(all / 1e6)} MB` : "Starting the model"; }); choose(local); } catch (e) { say.textContent = `It did not start: ${e.message}`; say.className = "bad"; b.disabled = false; bar.hidden = true; }
    } });
    out.push(el("div", { className: "item" }, el("div", {}, el("strong", { textContent: "This browser" }), b), el("p", { textContent: `${local.where} ${local.ready ? "" : "Press Start to download Fenvyr Coder 0.5B from Hugging Face, 398 MB. The browser keeps it for next time. A computer works better than a phone, and long plugins are shortened to fit."}` }), bar, say), el("p", { textContent: "In our check of eight small errors, this model repaired five. The installed app uses a larger model and proves each repair with your compiler." })); return out;
  },
  memory() {
    const add = el("input", { placeholder: "I use Python 3.12", ariaLabel: "New memory", maxLength: 300 }), sw = el("input", { type: "checkbox", className: "switch", checked: state.learns, ariaLabel: "Learn from my messages", onchange: () => { state.learns = sw.checked; save(); } });
    return [el("p", { textContent: "Every message to the model carries these lines. They are kept in this browser only." }), el("div", { className: "item" }, el("div", {}, el("strong", { textContent: "Learn from my messages" }), sw), el("p", { textContent: "It notices sentences such as “I use Go” or “remember that…”. Say “forget…” to remove one." })),
      el("form", { className: "field", onsubmit: (e) => { e.preventDefault(); const t = add.value.trim(); if (!t) return; const c = learn(`remember ${t}`, state.memory); if (c.refused) { note("Not saved, because it looks like a secret."); return; } state.memory.push(...c.add.map((x) => ({ id: id(), text: x, when: new Date().toISOString().slice(0, 10) }))); save(); show("memory"); } }, add, el("button", { className: "solid", textContent: "Add" })),
      ...state.memory.map((m) => el("div", { className: "item" }, el("div", {}, el("strong", { textContent: m.text }), el("button", { type: "button", className: "icon", ariaLabel: `Forget: ${m.text}`, onclick: () => { state.memory = state.memory.filter((x) => x !== m); save(); show("memory"); } }, icon(CROSS))), el("p", { textContent: `Saved ${m.when}` }))), state.memory.length ? null : el("p", { textContent: "Nothing yet." })].filter(Boolean);
  },
  plugins() {
    const where = el("input", { placeholder: "owner/repo or a GitHub address", ariaLabel: "GitHub repository of the plugin", spellcheck: false }), say = el("p"), folder = el("input", { type: "file", hidden: true, webkitdirectory: true });
    const add = async (work) => { say.className = ""; say.textContent = "Reading the plugin"; try { const p = await work(); state.plugins = [...state.plugins.filter((x) => x.name !== p.name || BUILT.some((b) => b.id === x.id)), p]; save(); show("plugins"); } catch (e) { say.className = "bad"; say.textContent = e.message; } };
    folder.onchange = () => add(() => fromFolder([...folder.files]));
    return [el("p", { textContent: "Plugins and skills made for Claude Code and Codex work here. Fenvyr reads their instructions and gives them to the model. Hooks, scripts and MCP servers do not run in a web page." }),
      el("form", { className: "field", onsubmit: (e) => { e.preventDefault(); add(() => fromGitHub(where.value)); } }, where, el("button", { className: "solid", textContent: "Add" })), el("p", {}, "Try ", ...["blader/humanizer", "anthropics/skills/skills/frontend-design"].flatMap((r, i) => [i ? " or " : "", el("button", { type: "button", className: "quiet", textContent: r.split("/").at(-1), onclick: () => { where.value = r; add(() => fromGitHub(r)); } })]), ". ", el("button", { type: "button", className: "quiet", textContent: "Open a folder", onclick: () => folder.click() }), folder), say,
      ...state.plugins.map((p) => { const sw = el("input", { type: "checkbox", className: "switch", checked: p.on, ariaLabel: `Use ${p.name}`, onchange: () => { p.on = sw.checked; save(); } }), own = BUILT.some((b) => b.id === p.id); return el("div", { className: "item" }, el("div", {}, el("strong", { textContent: p.name }), own ? null : el("button", { type: "button", className: "icon", ariaLabel: `Remove ${p.name}`, onclick: () => { state.plugins = state.plugins.filter((x) => x !== p); save(); show("plugins"); } }, icon(CROSS)), sw), el("p", { textContent: p.about }), el("p", { textContent: [p.source, p.version && `version ${p.version}`, p.not.length && `not run here: ${p.not.join(", ")}`, p.left && `${p.left} more were left out`].filter(Boolean).join(" · ") }), el("details", { open: p.parts.length < 3 }, el("summary", { textContent: `${p.parts.length} ${p.parts.length === 1 ? "command" : "commands"}` }), ...p.parts.map((s) => el("button", { type: "button", textContent: `/${s.name}`, title: s.about, onclick: () => { q.value = `/${s.name} `; size(); status(); q.focus(); } })))); })];
  },
  path() {
    const m = shown, t = m?.trace, out = [], step = (h, p) => out.push(el("div", { className: "step" }, el("i"), el("div", {}, el("strong", { textContent: h }), el("p", { textContent: p }))));
    if (!t) return [el("p", { textContent: "Send a message, and each step it takes is shown here with the real text." })];
    step("Your message", "It starts in this page. Nothing is sent while you type.");
    step("Memory", t.added?.length ? `Learned: ${t.added.join("; ")}.` : t.dropped ? `Removed ${t.dropped}.` : t.engine === "rules" ? "No change." : t.memory ? `${t.memory} saved ${t.memory === 1 ? "line goes" : "lines go"} with it.` : "Nothing saved yet.");
    step("Plugin", !t.plugin ? "None was needed." : t.asked ? `You asked for ${t.plugin}.${t.sizes ? ` Its instructions are ${kb(t.sizes.plugin)}.` : ""}` : `${t.plugin} was chosen, because its description shares these words with your message: ${t.hit?.join(", ")}. Instructions: ${kb(t.sizes?.plugin || 0)}.`);
    if (t.engine === "rules") step("Rules", `56 rules read ${t.checked} lines in this page. No model was used and nothing was sent.`);
    else if (t.sent) { step("One text for the model", `Instructions, ${t.sizes.past} earlier ${t.sizes.past === 1 ? "message" : "messages"} and yours: ${kb(t.sent.reduce((a, x) => a + x.content.length, 0))}.${t.cuts.length ? ` Shortened to fit: ${[...new Set(t.cuts)].join(", ")}.` : ""}`); step(t.engine === "local" ? "The model in this browser" : "Hugging Face", t.engine === "local" ? "The text stays on your computer." : "The text travels encrypted, is answered and is not stored by our program."); step("The answer", t.first ? `First word after ${(t.first / 1000).toFixed(1)} s${t.took ? `, finished after ${(t.took / 1000).toFixed(1)} s` : ""}.` : m.error || "Waiting for the first word."); out.push(el("details", {}, el("summary", { textContent: "Exactly what the model received" }), el("pre", { className: "raw", textContent: t.sent.map((x) => `[${x.role}]\n${x.content}`).join("\n\n") }))); }
    return out;
  },
};
function choose(e) { engine = e; state.engine = e.id; save(); status(); if (open === "engine") $("#shut").click(); if (waiting) { waiting = false; send(q.value); } }

// ---------- Getting plugins ----------
async function fromGitHub(text) {
  const r = repoOf(text); if (!r) throw new Error("Write it as owner/repo, or paste the address of a repository on GitHub.");
  const a = await fetch(`https://api.github.com/repos/${r.owner}/${r.repo}/git/trees/${encodeURIComponent(r.ref)}?recursive=1`);
  if (!a.ok) throw new Error(a.status === 404 ? "GitHub has no public repository with this name." : a.status === 403 || a.status === 429 ? "GitHub allows 60 of these an hour. Try again later, or open a folder." : `GitHub answered with ${a.status}.`);
  const tree = await a.json(), at = r.folder ? `${r.folder}/` : "", paths = tree.tree.filter((t) => t.type === "blob" && t.path.startsWith(at) && t.size < 400000).map((t) => t.path.slice(at.length)); if (!paths.length) throw new Error("This folder does not exist in the repository.");
  const read = async (p) => { const f = await fetch(`https://raw.githubusercontent.com/${r.owner}/${r.repo}/${r.ref}/${(at + p).split("/").map(encodeURIComponent).join("/")}`); if (!f.ok) throw new Error(`GitHub did not send ${p}.`); return f.text(); };
  return buildPlugin(paths, read, `${r.owner}/${r.repo}${r.folder ? `/${r.folder}` : ""}`, r.folder.split("/").pop() || r.repo);
}
function fromFolder(list) { const cut = (f) => f.webkitRelativePath.split("/").slice(1).join("/"), by = new Map(list.map((f) => [cut(f), f])), name = list[0]?.webkitRelativePath.split("/")[0] || "plugin"; return buildPlugin([...by.keys()], (p) => by.get(p).text(), "From your computer", name); }

// ---------- The message box ----------
const size = () => { q.style.height = "auto"; q.style.height = `${Math.min(q.scrollHeight, innerHeight * .38)}px`; };
function chips() { $("#files").replaceChildren(...files.map((f) => el("button", { type: "button", textContent: `${f.name}  ×`, title: "Remove this file", onclick: () => { files = files.filter((x) => x !== f); chips(); status(); } }))); }
async function attach(list) { for (const f of [...list].slice(0, 6)) { if (f.size > 200000) { note(`${f.name} is larger than 200 KB.`); continue; } const t = await f.text(); if (t.includes("\0")) { note(`${f.name} is not a text file.`); continue; } files.push({ name: f.name, text: t }); } chips(); status(); }
let at = 0;
function menu() {
  const m = /^\/([\w:-]*)$/.exec(q.value), all = m ? state.plugins.filter((p) => p.on).flatMap((p) => p.parts.map((s) => ({ ...s, plugin: p.name }))).filter((s) => s.name.includes(m[1].toLowerCase()) || s.plugin.includes(m[1].toLowerCase())).slice(0, 40) : [];
  $("#menu").hidden = !all.length; at = Math.min(at, Math.max(0, all.length - 1));
  $("#menu").replaceChildren(...all.map((s, i) => el("button", { type: "button", role: "option", className: i === at ? "on" : "", onclick: () => { q.value = `/${s.name} `; q.placeholder = s.hint || q.placeholder; menu(); size(); status(); q.focus(); } }, el("strong", { textContent: `/${s.name}` }), el("span", { textContent: s.about })))); $("#menu .on")?.scrollIntoView({ block: "nearest" });
}
q.addEventListener("input", () => { at = 0; size(); menu(); status(); });
q.addEventListener("keydown", (e) => {
  const list = $("#menu").children; if (!$("#menu").hidden) { if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); at = (at + (e.key === "ArrowDown" ? 1 : list.length - 1)) % list.length; menu(); return; } if (e.key === "Tab" || (e.key === "Enter" && !e.shiftKey)) { e.preventDefault(); list[at].click(); return; } if (e.key === "Escape") { $("#menu").hidden = true; return; } }
  if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); send(q.value); }
});
$("#ask").addEventListener("submit", (e) => { e.preventDefault(); send(q.value); }); $("#stop").onclick = () => busy?.abort();
$("#attach").onclick = () => $("#file").click(); $("#file").onchange = (e) => { attach(e.target.files); e.target.value = ""; };
addEventListener("dragover", (e) => e.preventDefault()); addEventListener("drop", (e) => { e.preventDefault(); if (e.dataTransfer.files.length) attach(e.dataTransfer.files); });
$("#new").onclick = () => { if (busy) return; chat = null; shown = null; if (innerWidth < 760) body.classList.add("closed"); render(); if (open === "path") show("path"); q.focus(); };
$("#fold").onclick = $("#unfold").onclick = () => body.classList.toggle("closed"); $("#shut").onclick = () => { open = ""; $("#panel").hidden = true; };
document.querySelectorAll("[data-open]").forEach((b) => b.addEventListener("click", () => { if (b.closest("aside") && innerWidth < 760) body.classList.add("closed"); if (open === b.dataset.open) $("#shut").click(); else show(b.dataset.open); }));
for (const [name, text] of [["Check code for security holes", `/sightaud\n\`\`\`python\n${window.SAMPLES.python}\n\`\`\``], ["Repair an error", "Repair this Rust error.\n\nerror[E0594]: cannot assign to `self.lit`, which is behind a `&` reference\n\n```rust\nimpl Lantern {\n    fn light(&self) {\n        self.lit = true;\n    }\n}\n```"], ["Write a test", "Write a short pytest test for this function.\n\n```python\ndef slug(title):\n    return \"-\".join(title.lower().split())\n```"]]) $("#ideas").append(el("button", { type: "button", textContent: name, onclick: () => { q.value = text; size(); status(); q.focus(); } }));
if (innerWidth < 760) body.classList.add("closed"); counts(); render(); status(); q.focus({ preventScroll: true });
hosted.check().then((ok) => { if (ok && !engine) choose(hosted); status(); if (open === "engine") show("engine"); });
window.tryPage = { get state() { return state; }, get engine() { return engine; }, send };
