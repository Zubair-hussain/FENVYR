// Writes site/data.js, the story pages and the cards on the front page, and checks that every rule also works in the page: node site/build.mjs
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import stories from "./stories.mjs";
const at = (p) => new URL(p, import.meta.url), rules = JSON.parse(readFileSync(at("../plugins/sightaud/rules.json"), "utf8"));
globalThis.window = globalThis; await import("./audit.js");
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

// The day the page went online. A story can have its own `date`.
const DAY = "2026-12-29", site = "https://zubair-hussain.github.io/FENVYR/", repo = "https://github.com/Zubair-hussain/FENVYR";
const maker = { "@type": "Organization", name: "Fenvyr", url: site, logo: `${site}icon-512.png`, sameAs: [repo] };
const data = (o) => `<script type="application/ld+json">${JSON.stringify(o).replaceAll("<", "\\u003c")}</script>`;
const FILMS = [["01-what-it-is", "What it is", 36, "Fenvyr in 36 seconds: a free assistant for code, pictures and films that runs on your own computer."], ["02-set-up", "Set it up", 50, "Install Fenvyr on Windows, Mac or Linux with one command."], ["03-find-errors", "Find errors", 35, "Find the errors in a project with real compilers."], ["04-fix-errors", "Fix errors", 40, "Repair a whole project with one command, and undo it if you wish."], ["05-three-methods", "Three methods", 46, "Fenvyr tries three repair methods in a row and keeps only what passes a check."], ["06-audit", "Audit a project", 28, "Find leaked keys and risky code with the /sightaud plugin."], ["07-millions-of-lines", "Search millions of lines", 47, "Search 11.26 million lines of code on an old laptop."], ["08-explain", "Explain code", 30, "Paste an error or point to a line and ask what it means."], ["09-app-window", "The app window", 34, "Use Fenvyr in a window instead of a terminal."], ["10-pictures-and-videos", "Pictures and films", 55, "Draw and edit pictures, and turn them into short films."], ["11-how-good-is-it", "How good is it?", 40, "The measured results of Fenvyr, good and bad."]];
const time = (s) => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
const film = (file, poster, name, seconds, description) => ({ "@type": "VideoObject", name: `Fenvyr: ${name}`, description, thumbnailUrl: `${site}posters/${poster}.jpg`, contentUrl: `${site}videos/${file}.mp4`, uploadDate: `${DAY}T00:00:00Z`, duration: `PT${seconds}S` });
const parts = {
  data: [data({ "@context": "https://schema.org", "@graph": [
    { "@type": "SoftwareApplication", name: "Fenvyr", url: site, description: "A free, open-source coding assistant that runs on your own computer.", applicationCategory: "DeveloperApplication", operatingSystem: "Windows, macOS, Linux", softwareVersion: readFileSync(at("../engine/Cargo.toml"), "utf8").match(/^version = "(.+)"/m)[1], downloadUrl: `${repo}/releases/latest`, license: "https://opensource.org/license/mit", isAccessibleForFree: true, offers: { "@type": "Offer", price: "0", priceCurrency: "USD" }, image: `${site}share.jpg`, screenshot: `${site}art/app.png`, publisher: maker },
    film("intro", "intro", "the introduction film", 30, "Meet Fenvyr in 30 seconds: it fixes your code, draws your pictures and makes your films, on your own computer."),
    ...FILMS.map(([f, name, s, about]) => film(f, f, name, s, about)),
  ] })],
  films: FILMS.map(([f, name, s]) => `<a class="film-card" href="../videos/${f}.mp4" data-film><span><img src="posters/${f}.jpg" alt="" width="1280" height="720" loading="lazy"><time>${time(s)}</time></span><strong>${name}</strong></a>`),
  cases: stories.filter((s) => s.kind === "Case study").map((s) => `<a class="case" href="stories/${s.id}.html"><img src="art/${s.art}.jpg" alt="" width="1100" height="619" loading="lazy"><div><h3>${s.title}</h3><p>${s.intro}</p><u>Read the case study</u></div></a>`),
  posts: stories.filter((s) => s.kind === "Article").map((s) => `<a class="post" href="stories/${s.id}.html"><img src="art/${s.art}.jpg" alt="" width="1100" height="619" loading="lazy"><h3>${s.title}</h3><p>${s.intro}</p></a>`),
};
let home = readFileSync(at("index.html"), "utf8");
for (const [k, v] of Object.entries(parts)) home = home.replace(new RegExp(`<!-- ${k} -->[\\s\\S]*?<!-- /${k} -->`), () => `<!-- ${k} -->\n${v.join("\n")}\n<!-- /${k} -->`);
writeFileSync(at("index.html"), home);
mkdirSync(at("stories"), { recursive: true });
const plain = (t) => t.replace(/<[^>]+>/g, "").replace(/"/g, "&quot;");
stories.forEach((s, i) => {
  const next = stories[(i + 1) % stories.length];
  writeFileSync(at(`stories/${s.id}.html`), `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${s.title} | Fenvyr</title>
<meta name="description" content="${plain(s.intro)}">
<meta name="robots" content="index, follow, max-image-preview:large">
<link rel="canonical" href="${site}stories/${s.id}.html">
<meta property="og:type" content="article">
<meta property="og:site_name" content="Fenvyr">
<meta property="og:title" content="${s.title}">
<meta property="og:description" content="${plain(s.intro)}">
<meta property="og:url" content="${site}stories/${s.id}.html">
<meta property="og:image" content="${site}art/${s.art}.jpg">
<meta property="article:published_time" content="${s.date ?? DAY}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${s.title}">
<meta name="twitter:description" content="${plain(s.intro)}">
<meta name="twitter:image" content="${site}art/${s.art}.jpg">
<meta name="theme-color" content="#2f0805">
<link rel="icon" href="../favicon.ico" sizes="48x48">
<link rel="icon" href="../icon.svg" sizes="any" type="image/svg+xml">
<link rel="apple-touch-icon" href="../apple-touch-icon.png">
<link rel="manifest" href="../site.webmanifest">
<link rel="stylesheet" href="../style.css">
${data({ "@context": "https://schema.org", "@graph": [
    { "@type": "Article", headline: s.title, description: plain(s.intro), image: `${site}art/${s.art}.jpg`, datePublished: s.date ?? DAY, dateModified: s.date ?? DAY, mainEntityOfPage: `${site}stories/${s.id}.html`, author: maker, publisher: maker },
    { "@type": "BreadcrumbList", itemListElement: [{ "@type": "ListItem", position: 1, name: "Fenvyr", item: site }, { "@type": "ListItem", position: 2, name: s.title, item: `${site}stories/${s.id}.html` }] },
  ] })}
</head>
<body class="story">
<header class="bar"><a class="mark" href="../index.html" aria-label="Fenvyr, front page"><i>Fen</i><b>vyr</b></a><nav aria-label="Page"><a href="../index.html#cases">Case studies</a><a href="../index.html#blog">Blog</a><a href="../index.html#feedback">Feedback</a><a href="../index.html#download" class="pill small">Download</a></nav></header>
<main>
<div class="cover"><img src="../art/${s.art}.jpg" alt="" width="1100" height="619"><img class="cloud" src="../clouds.webp" alt="" width="1800" height="675"></div>
<article>
<h1>${s.title}</h1>
<p class="intro">${s.intro}</p>
<p class="when"><time datetime="${s.date ?? DAY}">${new Date(s.date ?? DAY).toLocaleDateString("en", { dateStyle: "long", timeZone: "UTC" })}</time></p>
${s.body}
</article>
<a class="onward" href="${next.id}.html"><img src="../art/${next.art}.jpg" alt="" width="1100" height="619" loading="lazy"><span>Read next</span><b>${next.title}</b></a>
</main>
</body>
</html>
`);
});
// For search engines.
const pages = ["", ...stories.map((s) => `stories/${s.id}.html`)];
writeFileSync(at("sitemap.xml"), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${pages.map((p) => `  <url><loc>${site}${p}</loc><lastmod>${DAY}</lastmod></url>`).join("\n")}\n</urlset>\n`);
console.log(`${stories.length} stories, ${FILMS.length} videos`);
console.log(`${rules.length} rules, ${wrong} wrong`); process.exit(wrong ? 1 : 0);
