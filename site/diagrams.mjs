// Draws the diagrams for the page and the documentation: node site/diagrams.mjs
import { mkdirSync, writeFileSync } from "node:fs";
const at = (p) => new URL(p, import.meta.url), esc = (t) => t.replace(/&/g, "&amp;").replace(/</g, "&lt;");
const C = { ink: "#1d2221", soft: "#56605e", line: "#a9bab8", pine: "#265c5f", fox: "#c4502c", pale: "#e3eeed", add: "#dcf3e3", cut: "#fbe3df" };
const box = (x, y, w, h, title, lines = [], fill = "#fff", ink = C.ink) => {
  const top = y + (h - (lines.length * 20 + 20)) / 2 + 16;
  return `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="10" fill="${fill}" stroke="${fill === "#fff" ? C.line : "none"}" stroke-width="1.5"/><text x="${x + w / 2}" y="${top}" text-anchor="middle" font-weight="650" font-size="17" fill="${ink}">${esc(title)}</text>` +
    lines.map((l, i) => `<text x="${x + w / 2}" y="${top + 22 + i * 20}" text-anchor="middle" font-size="14" fill="${ink === C.ink ? C.soft : "#cfe2e0"}">${esc(l)}</text>`).join("");
};
const arrow = (d, color = C.ink) => `<path d="${d}" fill="none" stroke="${color}" stroke-width="2" marker-end="url(#${color === C.fox ? "f" : "a"})"/>`;
const note = (x, y, t, color = C.soft, anchor = "middle") => `<text x="${x}" y="${y}" text-anchor="${anchor}" font-size="14" fill="${color}">${esc(t)}</text>`;
const head = (id, c) => `<marker id="${id}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0 10 5 0 10z" fill="${c}"/></marker>`;
mkdirSync(at("diagrams"), { recursive: true });
const draw = (name, w, h, title, body) => writeFileSync(at(`diagrams/${name}.svg`), `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}" role="img" aria-label="${esc(title)}" font-family="Inter, 'Segoe UI', system-ui, sans-serif"><title>${esc(title)}</title><defs>${head("a", C.ink)}${head("f", C.fox)}</defs><rect width="${w}" height="${h}" rx="14" fill="#fff"/>\n${body.join("\n")}\n</svg>\n`);

draw("repair", 1120, 400, "How Fenvyr repairs an error", [
  box(40, 120, 200, 96, "Find the error", ["compiler, parser", "or your tests"], C.pine, "#fff"),
  arrow("M240 168H296"),
  box(300, 60, 300, 216, "", [], C.pale), `<text x="450" y="92" text-anchor="middle" font-weight="650" font-size="17" fill="${C.ink}">Suggest a change</text>`,
  ...["1  the compiler's own fix", "2  the lines around the error", "3  the whole function and guide", "4  try, read the result, try again"].map((t, i) => `<rect x="320" y="${108 + i * 39}" width="260" height="32" rx="6" fill="#fff"/><text x="334" y="${129 + i * 39}" font-size="14.500" fill="${C.ink}">${esc(t)}</text>`),
  arrow("M600 168H656"),
  box(660, 120, 190, 96, "Check it", ["with the same tool", "that found the error"], C.pine, "#fff"),
  arrow("M850 150C880 150 880 100 906 100"), arrow("M850 186C880 186 880 240 906 240"),
  box(910, 62, 170, 76, "Keep it", ["/undo takes it back"], C.add), box(910, 202, 170, 76, "Take it back", ["the file is restored"], C.cut),
  arrow("M995 278V338H450V280", C.fox), note(722, 362, "try the next method, until none is left", C.fox),
]);
draw("architecture", 1120, 560, "The parts of Fenvyr, all on your computer", [
  `<rect x="24" y="24" width="1072" height="440" rx="14" fill="none" stroke="${C.pine}" stroke-width="2" stroke-dasharray="7 6"/>`, `<text x="48" y="58" font-size="16" font-weight="650" fill="${C.pine}">Your computer</text>`,
  box(56, 196, 200, 104, "Interface", ["terminal or app window", "Go"], C.pale), arrow("M260 236H356"), arrow("M352 264H264"), note(308, 222, "JSON lines"),
  box(360, 92, 330, 312, "", [], C.pine), `<text x="525" y="128" text-anchor="middle" font-weight="650" font-size="19" fill="#fff">Engine, written in Rust</text>`,
  ...["Index and search", "Find errors", "Repair and undo", "Manuals and error guide", "Plugins and sightaud", "Pictures and films"].map((t, i) => `<rect x="384" y="${148 + i * 40}" width="282" height="32" rx="6" fill="#ffffff1c"/><text x="525" y="${169 + i * 40}" text-anchor="middle" font-size="14.500" fill="#fff">${t}</text>`),
  ...[["Your project files", "read, changed, restored"], ["Your compilers and tests", "cargo, go, node, python, clang"], ["Local language model", "llama.cpp on 127.0.0.1"], ["Offline manuals", "18,057 pages in one file"]].flatMap(([t, l], i) => [box(800, 84 + i * 88, 264, 68, t, [l]), arrow(`M694 ${118 + i * 88}H796`)]),
  box(320, 492, 410, 52, "Internet: once, to install it and get a model", [], "#fff"), arrow("M525 490V408", C.fox),
]);
draw("testing", 1120, 420, "How a release of Fenvyr is tested", [
  box(40, 156, 180, 96, "New version", ["a tag on GitHub"], C.pine, "#fff"), 
  ...[["Windows", "x64"], ["macOS", "Apple chip, macOS 15"], ["Linux", "x64"], ["Linux", "arm64"]].flatMap(([t, l], i) => [arrow(`M220 204C262 204 262 ${68 + i * 90} 300 ${68 + i * 90}`), box(304, 34 + i * 90, 210, 68, t, [l], C.pale), arrow(`M514 ${68 + i * 90}C552 ${68 + i * 90} 552 204 588 204`)]),
  box(592, 118, 250, 172, "The same test on each", ["install it like a user", "find an error and repair it", "run the repaired program", "audit a project", "ask the model a question"], C.pine, "#fff"),
  arrow("M842 204H896"), box(900, 150, 184, 108, "Publish", ["GitHub, then npm", "only if all four pass"], C.add),
]);
