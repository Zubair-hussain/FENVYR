'use strict';
const $ = i => document.getElementById(i), key = location.hash.slice(1);
// Everything from a project or a model goes in as text, never as HTML.
const el = (t, c, ...k) => { const e = document.createElement(t); if (c) e.className = c; e.append(...k.filter(x => x != null)); return e };
const icon = n => { const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'), u = document.createElementNS('http://www.w3.org/2000/svg', 'use'); u.setAttribute('href', '#i-' + n); s.append(u); return s };
const press = (c, f, ...k) => { const b = el('button', c, ...k); b.type = 'button'; b.onclick = f; return b };
const tool = (n, label, f) => { const b = press('icon', f, icon(n)); b.title = label; b.setAttribute('aria-label', label); return b };
const base = p => p.replace(/[\\/]+$/, '').split(/[\\/]/).pop() || p;
const many = (n, w) => `${n.toLocaleString()} ${w}${n == 1 ? '' : 's'}`;
const tidy = s => (s || '').replace(/ in \.$/, '').replace(/\b1 files\b/, '1 file');
const first = s => (s || '').trim().split('\n')[0];
/** The key itself is never sent. Every request gets a code of its own that works once: see sign.go. */
const bytes = new TextEncoder(), hex = b => [...new Uint8Array(b)].map(x => x.toString(16).padStart(2, '0')).join('');
const signer = crypto.subtle.importKey('raw', bytes.encode(key || '-'), { name: 'HMAC', hash: 'SHA-256' }, false, ['sign']);
const api = async (path, o = {}) => {
  const body = new Uint8Array(await new Response(o.body ?? '').arrayBuffer()), sum = hex(await crypto.subtle.digest('SHA-256', body));
  const at = new URL('/api/' + path, location.origin), time = Date.now(), nonce = hex(crypto.getRandomValues(new Uint8Array(16)));
  const code = hex(await crypto.subtle.sign('HMAC', await signer, bytes.encode([o.method || 'GET', at.pathname + at.search, time, nonce, sum].join('\n'))));
  const r = await fetch(at, { method: o.method, body: o.body == null ? undefined : body, headers: { 'X-Fenvyr-Sign': [time, nonce, sum, code].join('.') } });
  if (!r.ok) throw Error((await r.text()).trim()); return r
};

let home = { projects: [], chats: [] }, chat = null, run = null, spoken = null, own = {}, fresher = null, later = '', updating = false, models = [], model = '', trusted = false, attached = null, opened = null;

/* ---------- Text ---------- */
const words = /(\/\/.*|#(?!\[).*|\/\*[\s\S]*?\*\/)|("(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|`(?:\\.|[^`\\])*`)|\b(fn|let|mut|pub|impl|struct|enum|match|use|mod|trait|func|package|import|type|var|const|def|class|return|if|else|elif|for|while|loop|in|not|and|or|from|as|async|await|function|new|this|self|None|True|False|null|nil|true|false|try|except|catch|throw|raise|with|yield|break|continue|static|void|int|string|public|private|final|interface|extends|where|move|unsafe|go|defer|range|switch|case|default|export)\b|\b(\d[\d_.]*\w*)\b/g;
function code(text, to) { let at = 0; for (const m of text.matchAll(words)) { to.append(text.slice(at, m.index), el('span', m[1] ? 'c' : m[2] ? 's' : m[3] ? 'k' : 'n', m[0])); at = m.index + m[0].length } to.append(text.slice(at)); return to }
function block(text, lang) { const c = tool('copy', 'Copy', () => copy(text, c)); return el('div', 'code', el('div', '', el('span', '', lang || 'text'), c), el('pre', '', code(text, el('code')))) }
function copy(text, b) { navigator.clipboard.writeText(text).then(() => { b.replaceChildren(icon('check')); setTimeout(() => b.replaceChildren(icon('copy')), 1300) }) }
/** A link to a website. It opens in the user's own browser, and pointing at it shows where it really leads. */
function away(url, text) { const a = el('a', 'f', text); a.href = a.title = url; a.target = '_blank'; a.rel = 'noopener noreferrer'; return a }
function inline(s, to) {
  let at = 0;
  for (const m of s.matchAll(/`([^`\n]+)`|\*\*([^*\n]+)\*\*|\[([^\]\n]+)\]\((https:\/\/[^\s()]+)\)/g)) {
    to.append(s.slice(at, m.index)); at = m.index + m[0].length;
    if (m[2]) to.append(el('b', '', m[2]));
    else if (m[4]) to.append(away(m[4], m[3]));
    else { const f = /^([\w./\\-]+\.(?:rs|go|py|jsx?|tsx?|mjs|c|h|cc|cpp|hpp|java|cs|kt|php|rb|swift|sh|json|toml|ya?ml|md|html|css|sql))(?::(\d+))?$/.exec(m[1]); to.append(f ? link(f[1], +f[2]) : el('code', '', m[1])) }
  }
  to.append(s.slice(at)); return to;
}
/** The small part of Markdown that models use. */
function md(text) {
  const out = el('div', 'md'); let list = null, para = null;
  const lines = text.split('\n');
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i], fence = /^\s*```(\w*)/.exec(l), head = /^#{1,6}\s+(.*)/.exec(l), item = /^\s*(?:([-*•])|(\d+)[.)])\s+(.*)/.exec(l);
    if (fence) { const c = []; while (++i < lines.length && !/^\s*```/.test(lines[i])) c.push(lines[i]); out.append(block(c.join('\n'), fence[1])); list = para = null }
    else if (head) { out.append(inline(head[1], el('h3'))); list = para = null }
    else if (item) { const t = item[2] ? 'OL' : 'UL'; if (list?.tagName != t) { out.append(list = el(t)); if (item[2]) list.start = +item[2] } list.append(inline(item[3], el('li'))); para = null }
    else if (!l.trim()) para = null;
    else if (list && /^\s{2,}/.test(l)) inline(' ' + l.trim(), list.lastChild);
    else { if (para) para.append(el('br')); else out.append(para = el('p')); inline(l, para); list = null }
  }
  return out;
}
const link = (file, line) => press('f', () => showFile(file, line), file + (line ? ':' + line : ''));
/** One quiet line about what was done. With `inside`, it opens. */
function act(verb, rest, inside, open) {
  const top = [el('b', '', verb), ...[].concat(rest)];
  if (!inside) return el('div', 'act', el('div', '', ...top));
  const d = el('details', 'act', el('summary', '', ...top, icon('right')), el('div', 'in', ...[].concat(inside))); d.open = !!open; return d;
}

/* ---------- Pictures and videos ---------- */
const cache = new Map();
/** The code travels in a header, so a file is fetched first and shown from memory. */
const url = name => { if (!cache.has(name)) { const p = api('media?name=' + encodeURIComponent(name)).then(r => r.blob()).then(b => URL.createObjectURL(b)); p.catch(() => cache.delete(name)); cache.set(name, p) } return cache.get(name) };
const isFilm = n => /\.mp4$/i.test(n);
function media(name, play) { const e = el(isFilm(name) ? 'video' : 'img'); if (isFilm(name)) { e.controls = !!play; e.loop = true; e.preload = 'metadata' } e.classList.add('coming'); e.onload = e.onloadedmetadata = () => { e.classList.remove('coming'); if (!isFilm(name)) e.alt = name }; url(name).then(u => { e.src = u }, x => e.replaceWith(el('p', 'bad', x.message))); return e }
function showMedia(name) {
  $('ptitle').textContent = name;
  $('pact').replaceChildren(...isFilm(name) ? [] : [press('btn', () => { attach(name); if (innerWidth <= 1000) close() }, icon('wrench'), 'Edit')]);
  $('pbody').replaceChildren(media(name, true)); panel(true);
}

/* ---------- Side panel ---------- */
function panel(on) { $('panel').hidden = !on; $('toggle').hidden = false; $('toggle').classList.toggle('open', on) }
const close = () => panel(false);
/** Turns a unified diff into numbered lines. */
function lines(diff) {
  const g = el('div', 'src'); let n = 0, o = 0, plus = 0, minus = 0, seen = false;
  for (const l of diff.replace(/\n$/, '').split('\n')) {
    const h = /^@@ -(\d+)(?:,\d+)? \+(\d+)/.exec(l);
    if (h) { o = +h[1]; n = +h[2]; if (seen) g.append(el('div', 'gap', '⋯')); seen = true; continue }
    if (!seen || l[0] == '\\') continue;
    const k = l[0] == '+' ? 'plus' : l[0] == '-' ? 'minus' : '';
    g.append(el('i', k, String(k == 'minus' ? o : n)), code(l.slice(1) || ' ', el('span', k)));
    if (k == 'plus') { n++; plus++ } else if (k == 'minus') { o++; minus++ } else { n++; o++ }
  }
  return { g, plus, minus };
}
const count = (p, m) => el('span', '', el('span', 'good', '+' + p), ' ', el('span', 'bad', '-' + m));
function showChanges(fixes) {
  $('ptitle').textContent = 'Changes';
  $('pact').replaceChildren(press('btn', () => send('/undo', 'Undo the newest fix'), icon('undo'), 'Undo'));
  $('pbody').replaceChildren(...fixes.map(x => { const d = lines(x.diff); return el('section', '', el('div', 'fname', link(x.target.file, x.target.line), count(d.plus, d.minus)), d.g) }));
  $('pbody').scrollTop = 0; panel(true);
}
async function showFile(file, line) {
  let text; try { text = await (await api('file?path=' + encodeURIComponent(file.replaceAll('\\', '/')))).text() } catch (e) { $('ptitle').textContent = file; $('pact').replaceChildren(); $('pbody').replaceChildren(el('p', 'none', e.message)); return panel(true) }
  const g = el('div', 'src'); let mark;
  text.replace(/\r/g, '').split('\n').slice(0, 20000).forEach((l, i) => { const here = i + 1 == line ? 'here' : '', a = el('i', here, String(i + 1)); if (here) mark = a; g.append(a, text.length < 300000 ? code(l || ' ', el('span', here)) : el('span', here, l || ' ')) });
  $('ptitle').textContent = file + (line ? ':' + line : '');
  $('pact').replaceChildren(press('btn', () => send('/explain ' + file + ':' + (line || 1), `Explain ${file}:${line || 1}`), 'Explain'));
  $('pbody').replaceChildren(g); panel(true); mark ? mark.scrollIntoView({ block: 'center' }) : $('pbody').scrollTop = 0;
}

/* ---------- Results ---------- */
const sev = s => el('span', 'sev ' + ({ critical: 'bad', high: 'bad', error: 'bad', medium: 'warn', warning: 'warn' }[s] || 'mute'), s);
const hits = (list, text) => list.length ? el('div', 'card', ...list.slice(0, 60).map(h => el('div', 'r', el('div', '', link(h.file, h.line), el('p', 'cut', text(h)))))) : md('Nothing found.');
/** Shows a few rows and keeps the rest behind a button. */
function rows(all, n) { const c = el('div', 'card', ...all.slice(0, n)); if (all.length > n) { const m = el('div', 'r', press('btn', () => m.replaceWith(...all.slice(n)), `Show ${all.length - n} more`)); c.append(m) } return c }
const frames = f => [...(f.frames || []).map(x => el('p', '', link(x.file, x.line), ' ', el('code', '', first(x.text)))), ...(f.docs || []).map(d => el('details', '', el('summary', '', d.title, ' ', el('span', 'mute', d.source)), el('pre', '', d.body)))];
const draw = {
  index: r => [md(`Read ${many(r.files, 'file')}: ${r.lines.toLocaleString()} lines and ${r.symbols.toLocaleString()} names, in ${r.seconds.toFixed(2)} seconds.`)],
  search: r => [act('Searched', 'the project'), hits(r.hits, h => h.text)],
  symbol: r => [act('Looked up', 'where it is defined'), hits(r.symbols, h => h.kind + ' ' + h.name)],
  errors(r) {
    const bad = r.diagnostics.filter(d => d.severity == 'error').length, rest = r.diagnostics.length - bad, out = [];
    out.push(act(r.ran.length ? 'Ran' : 'Checked', r.ran.map(tidy).join(', ') || 'nothing', r.skipped.length ? r.skipped.map(s => el('p', '', 'Not checked: ' + s)) : null, !r.ran.length));
    out.push(md(bad ? `I found **${many(bad, 'error')}**${rest ? ` and ${many(rest, 'warning')}` : ''}.` : rest ? `There are no errors, and ${many(rest, 'warning')}.` : r.ran.length ? 'There are no errors.' : 'I could not check this project.'));
    if (r.diagnostics.length) out.push(rows(r.diagnostics.map(d => el('div', 'r', sev(d.severity), el('div', '', inline(first(d.message), el('span')), inline(d.help ? '  ' + first(d.help) : '', el('p', '', link(d.file, d.line)))), d.severity == 'error' ? press('btn', () => send('/fix ' + d.file + ':' + d.line, 'Fix ' + d.file + ':' + d.line), 'Fix') : null)), 8));
    if (bad > 1) out.push(el('div', 'btns', press('btn', () => send('/fix', 'Fix all of them'), icon('wrench'), 'Fix all of them')));
    if (r.skipped.length && !r.trusted) out.push(el('div', 'btns', press('btn', access, icon('shield'), 'Allow builds for a full check')));
    return out;
  },
  fix(r) {
    const out = [], tries = [], done = r.results.filter(x => x.fixed);
    for (const x of r.results) {
      for (const t of x.attempts) tries.push(el('p', '', el('span', t.ok ? 'good' : 'bad', t.ok ? 'Worked' : 'Failed'), ` ${x.target.file}:${x.target.line}, ${t.method}, ${t.seconds.toFixed(1)}s  `, first(t.reason)));
      if (x.fixed) { const d = lines(x.diff); out.push(el('div', 'act', el('div', '', el('b', '', 'Edited'), press('f', () => showChanges([x]), x.target.file), count(d.plus, d.minus)))) }
    }
    if (tries.length) out.push(act('Checked', many(tries.length, 'attempt') + ' with the compiler', tries));
    out.push(md(r.message || (!r.total ? 'There are no errors to fix.' : done.length == r.total ? `I fixed ${r.total == 1 ? 'the error' : `all ${r.total} errors`}. The check passes now.` : done.length ? `I fixed **${done.length} of ${r.total}** errors.` : 'I could not fix this one. Your files are unchanged.')));
    if (r.results.length) out.push(rows(r.results.map(x => el('div', 'r', el('span', 'sev ' + (x.fixed ? 'good' : 'bad'), x.fixed ? 'Fixed' : 'Not fixed'), el('div', '', inline(first(x.target.message), el('span')), el('p', '', link(x.target.file, x.target.line), x.fixed ? '  Proved by ' + tidy(x.verified_by) : '  ' + (first(x.note) || 'Your file is unchanged here'))))), 8));
    if (done.length) out.push(el('div', 'btns', press('btn', () => showChanges(done), 'Review changes'), press('btn', () => send('/undo', 'Undo the newest fix'), icon('undo'), 'Undo')), el('p', 'mute', 'A change can pass the check and still be wrong. Read it before you keep it.'));
    return out;
  },
  sightaud(r) {
    const c = r.counts, safety = !r.plugin || r.plugin == 'sightaud';
    return [act('Checked', `${many(r.files, 'file')} against ${r.rules} rules`), md(r.findings.length ? `**${c.critical} critical, ${c.high} high**, ${c.medium} medium and ${c.low} low.` : safety ? 'Nothing suspicious found.' : 'These rules found nothing to improve.'),
      r.findings.length ? rows(r.findings.slice(0, 300).map(f => el('div', 'r', sev(f.severity), el('div', '', f.title, el('p', '', link(f.file, f.line), `  ${f.fix} (${f.rule}${f.cwe ? ', CWE-' + f.cwe : ''})`)))), 10) : null,
      el('p', 'mute', safety ? 'These rules show where to look. A clean result does not prove that a project is safe.' : 'These rules read the files, not the finished page. What a script adds later is not seen.')];
  },
  docs: r => [act('Read', 'the offline documentation'), ...(r.docs || []).length ? r.docs.map(d => el('div', '', md('### ' + d.title), el('p', 'mute', d.source), md(d.body))) : [md('Nothing found.')]],
  ask: r => [r.sources?.length ? act('Read', many(r.sources.length, 'file'), r.sources.map(s => { const m = /^(.*?\.\w+)(?::(\d+))?/.exec(s); return el('p', '', m && !s.includes(' ') ? link(m[1], +m[2]) : s) })) : null, r.name ? figure(r.name) : null, r.answer ? md(r.answer) : null],
  image: r => [figure(r.name), el('div', 'btns', press('btn', () => attach(r.name), icon('wrench'), 'Edit'), press('btn', () => put(`/video 15s --pictures `, r.name), icon('film'), 'Make a video')), el('p', 'mute', `${r.width} × ${r.height}, drawn in ${time(r.seconds)}, saved in ${home.gallery}`)],
  video: r => [figure(r.name), el('p', 'mute', `${Math.round(r.length)} seconds long, made in ${time(r.seconds)}, saved in ${home.gallery}`)],
  undo: r => [act('Restored', r.restored.join(', ')), md('I took back the newest change.')],
  models: r => [r.models.length ? el('div', 'card', ...r.models.map(m => el('div', 'r', el('div', '', m.name), el('span', 'mute', (m.bytes / 1e9).toFixed(1) + ' GB')))) : md('No models are installed.')],
  plugins: () => [md('Plugins are in the sidebar.')],
  trust: () => [md('Builds are allowed in this project now, so I can check it fully.')],
  untrust: () => [md('Builds are no longer allowed in this project.')],
};
draw.find = draw.search; draw.explain = draw.chat = draw.ask;
const time = s => s < 60 ? Math.round(s) + 's' : `${Math.floor(s / 60)}m ${Math.round(s % 60)}s`;
const figure = n => el('figure', '', press('', () => showMedia(n), media(n, isFilm(n))));

/* ---------- One question and its answer ---------- */
function turn(it) {
  const t = el('section', 'turn'), u = el('div', 'user');
  if (it.picture) u.append(media(it.picture)); u.append(el('div', 'b', it.text)); t.append(u);
  const f = it.facts, live = run?.item == it, r = it.result, as = r?.as || it.method;
  if (f) { const inside = frames(f); if (inside.length) t.append(act('Looked at', [f.frames?.length ? many(f.frames.length, 'place') : '', f.docs?.length ? many(f.docs.length, 'page') + ' of documentation' : ''].filter(Boolean).join(' and '), inside)) }
  if (it.shots?.length) t.append(el('div', 'strip', ...it.shots.map(s => el('figure', '', press('', () => showMedia(s.name), media(s.name)), el('figcaption', '', s.caption)))));
  if (r) { try { t.append(...((draw[as] || draw.ask)({ ...r, answer: it.answer || r.answer })).filter(Boolean)) } catch (e) { t.append(el('p', 'bad', 'This result cannot be shown: ' + e.message)) } }
  else if (it.answer) t.append(md(it.answer));
  if (live && !it.answer) { if (/image|edit/.test(it.method) || /drawing|picture|pixels|4K/.test(it.step || '')) t.append(el('div', 'wait')); t.append(el('div', 'work', el('span', '', sentence(it.step) || 'Thinking'), el('i', 'clock', ''))) }
  if (it.error) t.append(it.error == 'stopped' ? el('p', 'mute', 'Stopped') : el('div', 'card', el('div', 'r', el('span', 'sev bad', 'Failed'), el('div', '', it.error), press('btn', () => send(it.asked || it.text, it.text), 'Try again'))));
  if (!live && !it.error) { const said = it.answer || r?.answer; const c = said ? tool('copy', 'Copy', () => copy(said, c)) : null; t.append(el('div', 'foot', c, el('span', '', [it.seconds >= 1 && !r?.name ? 'Took ' + time(it.seconds) : '', r?.usage?.model].filter(Boolean).join(' · ')))) }
  return t;
}
const sentence = s => { s = (s || '').replace(/^loading (\S+)$/, (_, m) => 'loading ' + nice(m)); return s ? s[0].toUpperCase() + s.slice(1) : '' };
const low = () => { const l = $('log'); return l.scrollHeight - l.scrollTop - l.clientHeight < 90 };
let due = 0;
/** Draws the running answer again, at most once per frame. */
function refresh() { if (due) return; due = requestAnimationFrame(() => { due = 0; const i = run ? chat?.items.indexOf(run.item) : -1; if (i == null || i < 0 || !$('log').children[i]?.classList.contains('turn')) return; const stay = low(); $('log').children[i].replaceWith(turn(run.item)); tick(); if (stay) $('log').scrollTo(0, 1e9) }) }
function tick() { const c = document.querySelector('.clock'); if (c && run) c.textContent = time((Date.now() - run.at) / 1000) }
setInterval(tick, 1000);

function show() {
  const empty = !chat?.items.length; $('main').classList.toggle('start', empty);
  $('title').textContent = empty ? '' : chat.title; document.title = empty ? 'Fenvyr' : chat.title + ' · Fenvyr';
  $('log').replaceChildren(...(chat?.items || []).map(turn)); tick(); $('log').scrollTo(0, 1e9);
  document.querySelectorAll('#side nav button').forEach(b => b.classList.remove('on')); side(); state();
}
function page(id, title, about, ...body) { $('main').classList.remove('start'); $('title').textContent = ''; $('log').replaceChildren(el('div', 'page', el('h1', '', title), el('p', '', about), ...body)); $('log').scrollTop = 0; chat = null; side(); document.querySelectorAll('#side nav button').forEach(b => b.classList.toggle('on', b.id == id)) }

/* ---------- Sidebar ---------- */
function ago(t) { const m = (Date.now() - new Date(t)) / 60000; return m < 1 ? 'now' : m < 60 ? Math.floor(m) + 'm' : m < 1440 ? Math.floor(m / 60) + 'h' : m < 10080 ? Math.floor(m / 1440) + 'd' : Math.floor(m / 10080) + 'w' }
/** A line in the sidebar. A button cannot hold another button, so it is a div that acts as one. */
function entry(label, f, on, ...k) { const e = el('div', 'line' + (on ? ' on' : ''), ...k); e.tabIndex = 0; e.setAttribute('role', 'button'); e.title = label; if (on) e.setAttribute('aria-current', 'true'); e.onclick = f; e.onkeydown = v => { if (v.target == e && (v.key == 'Enter' || v.key == ' ')) { v.preventDefault(); f() } }; return e }
function side() {
  $('projects').replaceChildren(...home.projects.slice(0, 6).map(p => entry(p, () => open(p), p == home.root, icon('folder'), el('span', 't', base(p)))));
  const list = home.chats.filter(c => c.project == home.root);
  $('chats').replaceChildren(...list.length ? list.map(c => entry(c.title, () => load(c.id), c.id == chat?.id, el('span', 't', c.title), el('time', '', run?.chat.id == c.id ? '●' : ago(c.updated)), tool('trash', 'Delete this chat', async e => { e.stopPropagation(); if (run?.chat.id == c.id || !await question('Delete this chat?', `“${c.title}” will be removed from this computer. Pictures, videos and code changes stay.`, 'Delete')) return; await api('chat/' + c.id, { method: 'DELETE' }); if (chat?.id == c.id) fresh(); await again() }))) : [el('div', 'none', 'Chats about this project appear here')]);
  $('where').children[1].textContent = home.root ? base(home.root) : '';
}
async function again() { home = await (await api('home')).json(); side() }
function fresh() { chat = { id: [...crypto.getRandomValues(new Uint8Array(12))].map(b => b.toString(16).padStart(2, '0')).join(''), title: '', project: home.root, items: [] }; close(); $('toggle').hidden = true; attach(null); show(); narrow(); $('q').focus() }
async function load(id) { if (run?.chat.id == id) chat = run.chat; else try { chat = await (await api('chat/' + id)).json() } catch { return again() } close(); show(); narrow(); $('q').focus() }
async function save(c) { await api('chat/' + c.id, { method: 'PUT', body: JSON.stringify({ title: c.title, project: c.project, items: c.items }) }); await again() }
const narrow = () => { if (innerWidth <= 760) document.body.classList.add('closed') };

async function open(path) {
  if (run) { if (!await question('Stop the current work?', 'Opening another project ends what is running now.', 'Stop and open')) return; api('cancel', { method: 'POST' }) }
  if (path) await api('open', { method: 'POST', body: JSON.stringify({ path }) });
  spoken = null; opened = null; await again(); fresh(); start();
}
/** Learns which commands the plugins and the connected services add. */
async function learn() { const p = await quiet('plugins'); own = Object.fromEntries([...(p?.plugins || []), ...(p?.connectors || [])].map(g => [g.command, g])); ideas(); return p }
async function start() {
  const s = await quiet('status'); if (s) { trusted = s.trusted; models = s.models } state();
  await learn();
  $('local').textContent = 'Reading the project'; const x = await quiet('index'); opened = x;
  $('local').textContent = x ? `${many(x.files, 'file')}, ${x.lines.toLocaleString()} lines. On this computer` : 'Runs on this computer';
}

/* ---------- Asking ---------- */
async function stream(method, params, on) {
  const r = await api('call', { method: 'POST', body: JSON.stringify({ method, params }) });
  const rd = r.body.pipeThrough(new TextDecoderStream()).getReader(); let buf = '', got;
  for (; ;) { const { value, done } = await rd.read(); if (done) break; buf += value; let i; while ((i = buf.indexOf('\n')) >= 0) { const v = JSON.parse(buf.slice(0, i)); buf = buf.slice(i + 1); if (v.error) throw Error(v.error); if (v.result) got = v.result; else on?.(v.event, v.data) } }
  if (!got) throw Error('the engine stopped before it finished'); return got;
}
const quiet = (m, p = {}) => stream(m, p).catch(() => null);
const known = /^\/(errors|fix|undo|image|edit|video|chat|explain|search|find|symbol|docs|index|models)(?:\s+([\s\S]*))?$/;
/** Turns what was typed into an engine method and its settings. */
function plan(t, picture) {
  if (picture && !t.startsWith('/')) return ['edit', { text: `"${picture}" ${t}` }];
  let c = known.exec(t);
  if (c) { const [, m, rest = ''] = c; if (m == 'fix') return [m, !rest || rest == 'all' ? { all: true } : rest.startsWith('run ') ? { run: rest.slice(4).replace(/^"|"$/g, '') } : { text: rest }]; const v = m == 'video' && /^([\s\S]*?)\s*--pictures\s+(\S+)\s*$/.exec(rest); return v ? [m, { text: v[1] || 'My video', pictures: v[2] }] : [m, { text: rest }] }
  c = /^\/([a-z0-9-]+)\s*([\s\S]*)$/.exec(t); if (c) return ['plugin_run', { command: c[1], text: c[2] }];
  return [/traceback|panicked at|error\[E|\w*(error|exception)\b.*:|TS\d{4}|\.\w{1,4}:\d+:\d+/i.test(t) ? 'explain' : 'talk', { text: t }];
}
/** A chat is named after its first message; a bare command after what it does. */
function title(t) { const n = /^\/([a-z0-9-]+)\s*([\s\S]*)$/.exec(t), about = n && ([...commands, ...Object.values(own).map(g => [g.command, g.about])].find(c => c[0] == n[1]) || [])[1]; return first(n ? n[2].replace(/\s*--.*/s, '') || about?.split(':')[0] || t : t).slice(0, 60) }
async function send(text, label) {
  text = text.trim(); if (!text || run || updating) return; if (text == '/new') return fresh(); if (text == '/plugins') return plugins();
  if (!chat) fresh();
  const c = chat, picture = attached, [method, params] = plan(text, picture), it = { text: label || text, asked: text, picture, method, answer: '' }; if (model) params.model = model;
  if (!c.items.length) c.title = title(it.text);
  c.items.push(it); run = { chat: c, item: it, at: Date.now() }; attach(null); show();
  try {
    // The engine remembers one conversation. Give it this one when it changes.
    if (spoken != c.id) { await stream('new', { history: c.items.flatMap(i => i.result?.as == 'chat' ? [[true, i.text], [false, i.answer || i.result.answer]] : []) }); spoken = c.id }
    it.result = await stream(method, params, (e, d) => { if (e == 'progress') it.step = d; else if (e == 'token') it.answer += d; else if (e == 'facts') it.facts = d; else if (e == 'shot') (it.shots ||= []).push(d); refresh() });
  } catch (e) { it.error = e.message; if (e.message != 'stopped') spoken = null }
  it.seconds = (Date.now() - run.at) / 1000; delete it.step; run = null; $('say').textContent = it.error ? 'Failed' : 'Done';
  if (chat == c) { const stay = low(); show(); if (!stay) $('log').scrollTo(0, 1e9); const done = it.result?.as == 'fix' && it.result.results.filter(x => x.fixed); if (done?.length && innerWidth > 1150) showChanges(done) } else state();
  save(c).catch(e => { $('note').textContent = 'This chat could not be saved: ' + e.message });
}

/* ---------- Message box ---------- */
function state() {
  $('go').hidden = !!run; $('stop').hidden = !run; $('go').disabled = !$('q').value.trim();
  $('access').className = 'chip' + (trusted ? ' full' : ''); $('access').children[1].textContent = trusted ? 'Builds allowed' : 'Ask before builds';
  $('model').firstChild.textContent = model ? nice(model) : 'Auto'; $('q').placeholder = attached ? 'Say what to change in this picture' : chat?.items.length ? 'Ask for a follow-up' : 'Ask about your code, or describe a picture or video';
}
const nice = n => n.replace(/\.gguf$/i, '').replace(/[-_](instruct|q\d\w*)/gi, '').replace(/-/g, ' ');
function grow() { const q = $('q'); q.style.height = 'auto'; q.style.height = q.scrollHeight + 'px' }
function put(t, tail = '') { $('q').value = t + tail; grow(); state(); $('q').focus(); $('q').setSelectionRange(t.length, t.length + tail.length); menu() }
function attach(name) { attached = name; $('added').hidden = !name; $('added').replaceChildren(); if (name) { const x = press('', () => attach(null), icon('x')); x.setAttribute('aria-label', 'Remove the picture'); $('added').append(el('div', '', media(name), x)); $('q').focus() } state() }
async function upload(f) { if (!f) return; try { attach((await (await api('upload', { method: 'POST', body: f })).json()).name) } catch (e) { $('note').textContent = e.message; $('note').className = 'bad' } }

const commands = [['image', 'Draw a picture', 'image', 'a red fox in the snow'], ['edit', 'Change the newest picture', 'wrench', 'make it night'], ['video', 'Make a short film', 'film', '15s a fox finds the sea'], ['errors', 'Find errors in the project', 'bug'], ['fix', 'Fix errors, and check the result', 'wrench'], ['undo', 'Take back the newest fix', 'undo'], ['explain', 'Explain a line or an error', 'search', 'src/main.rs:1'], ['search', 'Find code by what it is about', 'search', 'where is the total worked out'], ['find', 'Find exact text', 'search', 'text'], ['symbol', 'Find where a name is defined', 'search', 'name'], ['docs', 'Read the offline documentation', 'folder', 'E0382']];
let pick = 0;
const options = () => { const m = /^\/([a-z0-9-]*)$/.exec($('q').value); return !m ? [] : [...commands, ...Object.values(own).filter(g => g.on).map(g => [g.command, g.about, 'plug', g.args && g.args[0] != '[' ? g.args : ''])].filter(c => c[0].startsWith(m[1])) };
function menu() { const o = options(); $('menu').hidden = !o.length; pick = Math.min(pick, Math.max(o.length - 1, 0)); $('menu').replaceChildren(...o.map((c, i) => { const b = press('opt' + (i == pick ? ' on' : ''), () => choose(c), icon(c[2]), el('b', '', '/' + c[0]), el('span', '', c[1])); b.setAttribute('role', 'option'); b.setAttribute('aria-selected', i == pick); return b })); $('menu').children[pick]?.scrollIntoView({ block: 'nearest' }) }
function choose(c) { if (c[3]) put('/' + c[0] + ' ', c[3]); else { $('q').value = ''; grow(); menu(); send('/' + c[0], c[1].split(':')[0]) } }

function pop(at, up, ...k) { const p = $('pop'), shown = !p.hidden && p.from == at; shut(); if (shown) return; p.replaceChildren(...k); p.from = at; p.hidden = false; at.classList.add('open'); const r = at.getBoundingClientRect(); p.style.left = Math.max(8, Math.min(r.left, innerWidth - p.offsetWidth - 8)) + 'px'; p.style.top = Math.max(8, up && r.top > p.offsetHeight + 8 ? r.top - p.offsetHeight - 6 : r.bottom + 6) + 'px'; p.querySelector('button')?.focus({ preventScroll: true }) }
function shut() { $('pop').hidden = true; $('pop').from?.classList.remove('open') }
const opt = (n, title, about, f, on) => press('opt', () => { shut(); f() }, icon(n), el('div', '', el('b', '', title), about ? el('span', '', about) : null), on ? icon('check') : null);

/** Asks in a window of its own. With `field`, returns the text that was typed. */
function question(title, text, yes, field, test) {
  const d = $('ask'), [h, p, i, bad, row] = d.firstChild.children; h.textContent = title; p.textContent = text; row.lastChild.textContent = yes; bad.textContent = ''; i.hidden = field == null; i.value = field || '';
  return new Promise(done => { let ok = false; row.firstChild.onclick = () => d.close(); d.firstChild.onsubmit = async e => { e.preventDefault(); if (test) try { await test(i.value) } catch (x) { bad.textContent = sentence(x.message); return } ok = true; d.close() }; d.onclose = () => done(ok && (field == null || i.value)); d.showModal(); if (field != null) i.focus() });
}
const folder = () => question('Open a folder', 'Paste the full path of a project. It opens here, and nothing in it is changed.', 'Open', '', path => open(path));
async function access() {
  if (run) return;
  if (!trusted && !await question('Allow builds in this project?', 'A full check starts the project’s own build, and a build can run code that belongs to the project. Only allow it for projects you trust.', 'Allow builds')) return;
  const r = await quiet(trusted ? 'untrust' : 'trust'); if (r) trusted = !trusted; state();
}
/** Asks for the keys of a service, in a window of its own. They are kept on this computer and never shown again. */
function join(c) {
  const d = el('dialog'), bad = el('p', 'bad'), step = el('p'), go = el('button', 'solid', 'Connect'), site = away(c.link, 'Open ' + new URL(c.link).hostname);
  let busy = false;
  const boxes = c.fields.map(f => { const i = el('input'); i.name = f.name; i.type = f.secret ? 'password' : 'text'; i.required = true; i.spellcheck = false; i.autocomplete = 'off'; return i });
  const form = el('form', '', el('h3', '', 'Connect ' + c.title), el('p', '', c.how), el('p', '', site), ...boxes.map((i, n) => el('label', '', c.fields[n].label, i)), step, bad, el('div', '', press('', () => d.close(), 'Cancel'), go));
  form.onsubmit = async e => {
    e.preventDefault(); if (busy) return; busy = go.disabled = true; bad.textContent = ''; step.textContent = 'Checking…';
    try { await stream('connect', { name: c.name, fields: Object.fromEntries(boxes.map(i => [i.name, i.value])) }, (e, v) => { if (e == 'progress') step.textContent = sentence(v) }); busy = false; d.close(); plugins() }
    catch (x) { bad.textContent = sentence(x.message); step.textContent = ''; busy = go.disabled = false }
  };
  d.onclose = () => { if (busy) api('cancel', { method: 'POST' }); d.remove() };
  d.append(form); document.body.append(d); d.showModal(); boxes[0].focus();
}
const service = c => el('div', 'r', icon('globe'), el('div', '', el('b', '', c.title), el('p', '', c.about), c.on ? el('p', '', el('span', 'good', 'Connected'), c.from ? ` with ${c.from}` : '', `. Use it with /${c.command}`) : null),
  !c.on ? press('btn', () => run || join(c), 'Connect') : c.from ? null : press('btn', async () => { if (!run && await question(`Disconnect ${c.title}?`, 'Its key is removed from this computer. You can connect it again at any time.', 'Disconnect') && await quiet('disconnect', { name: c.name })) plugins() }, 'Disconnect'));
async function plugins() {
  const at = $('log').querySelector('.page h1')?.textContent == 'Plugins' ? $('log').scrollTop : 0, r = await learn(); if (!r) return;
  page('plug', 'Plugins', 'Everything here adds a command. Type / in a chat to use it.',
    el('h2', '', 'Connectors'), el('p', 'mute', 'Connectors use your own account with an online service. A service gets only what you write after its command, and the files you name with @.'), el('div', 'card', ...(r.connectors || []).map(service)),
    el('h2', '', 'On this computer'), el('p', 'mute', 'These work without the internet.'), el('div', 'card', ...r.plugins.map(g => { const s = press('switch', async () => { if (await quiet('plugin', { text: (g.on ? 'off ' : 'on ') + g.name })) { await start(); plugins() } }); s.setAttribute('role', 'switch'); s.setAttribute('aria-checked', g.on); s.setAttribute('aria-label', g.name); return el('div', 'r', icon('plug'), el('div', '', el('b', '', '/' + g.command), el('p', '', g.about)), s) })), el('p', 'mute', 'To add one of your own, run this in a terminal:'), block('fenvyr plugin add FOLDER', 'terminal')); narrow(); $('log').scrollTop = at;
}
async function gallery() {
  const all = await (await api('gallery')).json(), g = el('div', 'grid', ...all.map(m => { const b = press('', () => showMedia(m.name), isFilm(m.name) ? icon('film') : null); b.title = m.name; b.name = m.name; return b }));
  page('made', 'Images and videos', all.length ? 'Everything you made, newest first. Saved in ' + home.gallery : 'Nothing here yet. Describe a picture in a new chat to make the first one.', g); narrow();
  // Only what is on screen is loaded: a 4K picture is several megabytes.
  const see = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) { see.unobserve(e.target); e.target.prepend(media(e.target.name)) } }), { root: $('log'), rootMargin: '200px' }); [...g.children].forEach(b => see.observe(b));
}
function ideas() { $('ideas').replaceChildren(...[['wrench', 'Find and fix the errors in this project', () => send('/fix', 'Find and fix the errors in this project')], ['image', 'Draw a red fox with a lantern in a snowy forest', () => put('Draw a red fox with a lantern in a snowy forest')], ['film', 'Make a 20 second video about the first snow', () => put('Make a 20 second video about the first snow')], own.sightaud?.on ? ['shield', 'Check this project for security problems', () => send('/sightaud', 'Check this project for security problems')] : null].filter(Boolean).map(([i, t, f]) => press('', f, icon(i), t))) }

/* ---------- New versions ---------- */
async function look() { if (updating) return; try { fresher = await (await api('update')).json() } catch { return } offer() }
/** Asks the user to update, until they do or say later. */
function offer(wrong) {
  const f = fresher, on = updating || !!f?.newer && later != f.latest; $('update').hidden = $('newer').hidden = !on; if (!on) return;
  $('newer').textContent = updating ? 'Updating…' : 'Update';
  $('update').replaceChildren(el('b', '', updating ? `Updating to ${f.latest}…` : `Fenvyr ${f.latest} is ready`),
    el('p', wrong ? 'bad' : '', wrong || (updating ? 'This window opens again by itself.' : `You have ${f.current}. Your chats and settings stay as they are.`)),
    updating ? '' : el('div', 'btns', press('solid', update, 'Update now'), press('btn', () => window.open(f.notes, '_blank', 'noopener'), 'What’s new'), press('btn', () => { later = f.latest; offer() }, 'Later')));
}
async function update() {
  if (updating) return; if (run) return offer('Fenvyr is still working. Update when it is done.');
  updating = true; offer(); let v;
  try { v = (await (await api('update', { method: 'POST' })).json()).version } catch (e) { updating = false; return offer(sentence(e.message)) }
  sessionStorage.setItem('back', JSON.stringify({ chat: chat?.items.length ? chat.id : '', text: $('q').value }));
  // The new version answers at the same address, and the page asks it which one it is.
  for (let i = 0; i < 120; i++) { await new Promise(r => setTimeout(r, 500)); try { if ((await (await api('update')).json()).current == v) return location.reload() } catch { } }
  updating = false; $('update').replaceChildren(el('b', '', `Fenvyr ${v} is installed`), el('p', '', 'Close this window and start Fenvyr again to use it.'));
}
$('newer').onclick = update;
setInterval(look, 15 * 60e3);

$('new').onclick = fresh; $('made').onclick = gallery; $('plug').onclick = plugins; $('openp').onclick = folder;
$('hide').onclick = $('show').onclick = () => document.body.classList.toggle('closed'); $('pclose').onclick = close; $('toggle').onclick = () => panel($('panel').hidden);
$('stop').onclick = () => api('cancel', { method: 'POST' }); $('access').onclick = access; $('file').onchange = e => { upload(e.target.files[0]); e.target.value = '' };
$('where').onclick = () => pop($('where'), false, ...home.projects.map(p => opt('folder', base(p), p, () => p == home.root || open(p), p == home.root)), el('hr'), opt('plus', 'Open a folder', '', folder));
$('model').onclick = () => pop($('model'), true, opt('mark', 'Auto', 'The coding model for code, the general one for the rest', () => { model = ''; state() }, !model), ...models.map(m => opt('mark', nice(m.name), (m.bytes / 1e9).toFixed(1) + ' GB, on this computer', () => { model = m.name; state() }, model == m.name)));
$('plus').onclick = () => pop($('plus'), true, opt('image', 'Add a picture', 'PNG or JPEG, to change it', () => $('file').click()), el('hr'), ...commands.slice(0, 5).map(c => opt(c[2], c[1], '', () => choose(c))));
$('box').onsubmit = e => { e.preventDefault(); if (run || updating) return; const t = $('q').value; $('q').value = ''; grow(); menu(); send(t) };
$('q').oninput = () => { pick = 0; grow(); state(); menu() };
$('q').onpaste = e => { const f = [...e.clipboardData.files].find(f => f.type.startsWith('image/')); if (f) { e.preventDefault(); upload(f) } };
$('box').ondragover = e => e.preventDefault(); $('box').ondrop = e => { e.preventDefault(); upload(e.dataTransfer.files[0]) };
$('q').onkeydown = e => {
  const o = options();
  if (o.length && (e.key == 'ArrowDown' || e.key == 'ArrowUp')) { e.preventDefault(); pick = (pick + (e.key == 'ArrowDown' ? 1 : -1) + o.length) % o.length; menu() }
  else if (o.length && e.key == 'Tab') { e.preventDefault(); put('/' + o[pick][0] + ' ', o[pick][3] || '') }
  else if (e.key == 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); o.length ? choose(o[pick]) : $('box').requestSubmit() }
};
addEventListener('keydown', e => { if (e.ctrlKey && e.key == 'b') { e.preventDefault(); document.body.classList.toggle('closed') } else if (e.key == 'Escape' && !document.querySelector('dialog[open]')) { if (!$('pop').hidden) shut(); else if (!$('menu').hidden) { $('q').value = ''; menu(); state() } else if (run) $('stop').click(); else if (!$('panel').hidden) close() } });
addEventListener('mousedown', e => { if (!$('pop').hidden && !$('pop').contains(e.target) && !$('pop').from.contains(e.target)) shut() });
narrow(); (async () => { try { await again(); fresh(); look();
  // After an update, go on where the page was.
  const back = JSON.parse(sessionStorage.getItem('back') || 'null'); sessionStorage.removeItem('back'); if (back?.chat) await load(back.chat); if (back?.text) put(back.text);
  await start() } catch (e) { $('note').textContent = 'Fenvyr is not answering: ' + e.message } })();
