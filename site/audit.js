// The sightaud rules, running in the page. The app reads code with a real
// tokenizer; this small version blanks out comments and strings line by line.
window.sightaud = (source, lang, rules) => {
  const hash = ["python", "ruby", "shell", "yaml", "toml"].includes(lang), c = !hash && !["json", "text"].includes(lang), quotes = lang === "rust" ? '"' : lang === "go" || ["javascript", "typescript", "jsx", "tsx"].includes(lang) ? "\"'`" : "\"'";
  let code = "", text = "", i = 0;
  const put = (s, inCode, inText) => { const blank = s.replace(/[^\n]/g, " "); code += inCode ? s : blank; text += inText ? s : blank; };
  while (i < source.length) {
    const rest = source.slice(i, i + 3), ch = source[i];
    if ((hash && ch === "#") || (c && rest.startsWith("//")) || (lang === "php" && ch === "#")) { const e = source.indexOf("\n", i), end = e < 0 ? source.length : e; put(source.slice(i, end), false, false); i = end; continue; }
    if (c && rest.startsWith("/*")) { const e = source.indexOf("*/", i + 2), end = e < 0 ? source.length : e + 2; put(source.slice(i, end), false, false); i = end; continue; }
    if (quotes.includes(ch)) {
      const long = lang === "python" && rest === ch.repeat(3), mark = long ? rest : ch; let j = i + mark.length;
      while (j < source.length && !source.startsWith(mark, j) && !(source[j] === "\n" && !long && ch !== "`")) j += source[j] === "\\" ? 2 : 1;
      const end = Math.min(source.length, source.startsWith(mark, j) ? j + mark.length : j), all = source.slice(i, end);
      code += mark + all.slice(mark.length, all.length - mark.length).replace(/[^\n]/g, " ") + (all.length > mark.length ? all.slice(-mark.length) : ""); text += all; i = end; continue;
    }
    code += ch; text += ch; i++;
  }
  const regex = (p, flags) => new RegExp(p, flags);
  const lines = source.split("\n"), codeLines = code.split("\n"), found = [];
  for (const r of rules) {
    if (!r.languages.includes(lang)) continue;
    const hay = r.match === "text" ? text : code, skip = r.unless ? regex(r.unless, "") : null;
    for (const m of hay.matchAll(regex(r.pattern, "gm"))) {
      const line = source.slice(0, m.index + (m[0].length - m[0].trimStart().length)).split("\n").length;
      if (skip?.test(lines[line - 1]) || (r.id === "C006" && m[1] !== m[2])) continue;
      const hushed = (l = "") => { const [, after] = l.split("sightaud:ignore"); return after !== undefined && (!after.trim() || after.includes(r.id) || !/\d/.test(after)); };
      if (hushed(lines[line - 1]) || (!codeLines[line - 2]?.trim() && hushed(lines[line - 2]))) continue;
      if (!found.some((f) => f.id === r.id && f.line === line)) found.push({ ...r, line, text: r.cwe === 798 ? "(hidden: this line holds a secret)" : lines[line - 1].trim() });
    }
  }
  const rank = ["critical", "high", "medium", "low"];
  return found.sort((a, b) => rank.indexOf(a.severity) - rank.indexOf(b.severity) || a.line - b.line);
};
