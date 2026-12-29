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
const api = async (path, o = {}) => { const r = await fetch('/api/' + path, { ...o, headers: { 'X-Fenvyr-Key': key } }); if (!r.ok) throw Error((await r.text()).trim()); return r };

let home = { projects: [], chats: [] }, chat = null, run = null, spoken = null, own = {}, models = [], model = '', trusted = false, attached = null, opened = null;

