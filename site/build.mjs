// Writes site/data.js, the story pages and the cards on the front page, and checks that every rule also works in the page: node site/build.mjs
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import stories from "./stories.mjs";
import faq from "./faq.mjs";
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
const DAY = "2026-12-29", CHANGED = "2027-01-01", site = "https://zubair-hussain.github.io/FENVYR/", repo = "https://github.com/Zubair-hussain/FENVYR";
const VERSION = readFileSync(at("../engine/Cargo.toml"), "utf8").match(/^version = "(.+)"/m)[1];
const maker = { "@type": "Organization", name: "Fenvyr", url: site, logo: `${site}icon-512.png`, sameAs: [repo] };
const data = (o) => `<script type="application/ld+json">${JSON.stringify(o).replaceAll("<", "\\u003c")}</script>`;
const FILMS = [["01-what-it-is", "What it is", 36, "Fenvyr in 36 seconds: a free assistant for code, pictures and films that runs on your own computer."], ["02-set-up", "Set it up", 50, "Install Fenvyr on Windows, Mac or Linux with one command."], ["03-find-errors", "Find errors", 35, "Find the errors in a project with real compilers."], ["04-fix-errors", "Fix errors", 40, "Repair a whole project with one command, and undo it if you wish."], ["05-three-methods", "Three methods", 46, "Fenvyr tries three repair methods in a row and keeps only what passes a check."], ["06-audit", "Audit a project", 28, "Find leaked keys and risky code with the /sightaud plugin."], ["07-millions-of-lines", "Search millions of lines", 47, "Search 11.26 million lines of code on an old laptop."], ["08-explain", "Explain code", 30, "Paste an error or point to a line and ask what it means."], ["09-app-window", "The app window", 34, "Use Fenvyr in a window instead of a terminal."], ["10-pictures-and-videos", "Pictures and films", 55, "Draw and edit pictures, and turn them into short films."], ["11-how-good-is-it", "How good is it?", 40, "The measured results of Fenvyr, good and bad."]];
const time = (s) => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
const film = (file, poster, name, seconds, description) => ({ "@type": "VideoObject", name: `Fenvyr: ${name}`, description, thumbnailUrl: `${site}posters/${poster}.jpg`, contentUrl: `${site}videos/${file}.mp4`, uploadDate: `${DAY}T00:00:00Z`, duration: `PT${seconds}S` });
const card = (s) => `<a class="card" href="stories/${s.id}.html"><img src="art/${s.id}.jpg" alt="${s.alt}" width="1200" height="630" loading="lazy" decoding="async"><h3>${s.title}</h3><p>${s.intro}</p></a>`;
const parts = {
  data: [data({ "@context": "https://schema.org", "@graph": [
    { "@type": "WebSite", name: "Fenvyr", url: site, inLanguage: "en", publisher: maker },
    { "@type": "SoftwareApplication", name: "Fenvyr", url: site, description: faq[0][1], applicationCategory: "DeveloperApplication", operatingSystem: "Windows, macOS, Linux", softwareVersion: VERSION, dateModified: CHANGED, downloadUrl: `${repo}/releases/latest`, license: "https://opensource.org/license/mit", isAccessibleForFree: true, offers: { "@type": "Offer", price: "0", priceCurrency: "USD" }, image: `${site}share.jpg`, screenshot: `${site}art/app-1600.webp`, codeRepository: repo, softwareHelp: `${repo}/blob/main/docs/TUTORIAL.md`, featureList: ["Finds errors with your own compilers", "Repairs code with a local model and checks every change", "Works offline with 18,057 pages of manuals", "Security audit with 56 rules", "Searches millions of lines", "Draws pictures and makes short films"], publisher: maker },
    film("intro", "intro", "the introduction film", 30, "Meet Fenvyr in 30 seconds: it fixes your code, draws your pictures and makes your films, on your own computer."),
    ...FILMS.map(([f, name, s, about]) => film(f, f, name, s, about)),
    { "@type": "FAQPage", mainEntity: faq.map(([name, text]) => ({ "@type": "Question", name, acceptedAnswer: { "@type": "Answer", text } })) },
  ] })],
  films: FILMS.map(([f, name, s, about]) => `<a class="film-card" href="../videos/${f}.mp4" data-film title="${about}"><span><img src="posters/${f}.jpg" alt="First picture of the video: ${name}" width="1280" height="720" loading="lazy" decoding="async"><time>${time(s)}</time></span><strong>${name}</strong></a>`),
  cases: stories.filter((s) => s.kind === "Case study").map(card),
  posts: stories.filter((s) => s.kind === "Article").map(card),
  faq: faq.map(([q, a]) => `<div><h3>${q}</h3><p>${a}</p></div>`),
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
<meta property="og:image" content="${site}art/${s.id}.jpg">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${s.alt}">
<meta property="article:published_time" content="${s.date ?? DAY}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${s.title}">
<meta name="twitter:description" content="${plain(s.intro)}">
<meta name="twitter:image" content="${site}art/${s.id}.jpg">
<meta name="theme-color" content="#f4f7f5">
<link rel="icon" href="../favicon.ico" sizes="48x48">
<link rel="icon" href="../icon.svg" sizes="any" type="image/svg+xml">
<link rel="apple-touch-icon" href="../apple-touch-icon.png">
<link rel="manifest" href="../site.webmanifest">
<link rel="stylesheet" href="../style.css">
${data({ "@context": "https://schema.org", "@graph": [
    { "@type": "Article", headline: s.title, description: plain(s.intro), image: `${site}art/${s.id}.jpg`, datePublished: s.date ?? DAY, dateModified: CHANGED, mainEntityOfPage: `${site}stories/${s.id}.html`, author: maker, publisher: maker },
    { "@type": "BreadcrumbList", itemListElement: [{ "@type": "ListItem", position: 1, name: "Fenvyr", item: site }, { "@type": "ListItem", position: 2, name: s.title, item: `${site}stories/${s.id}.html` }] },
  ] })}
</head>
<body class="story">
<header class="bar"><a class="mark" href="../index.html"><img src="../icon.svg" alt="" width="28" height="28">Fenvyr</a><nav aria-label="Page"><a href="../try.html">Try</a><a href="../index.html#features">Features</a><a href="../index.html#install">Install</a><a href="../index.html#stories">Blog</a><a href="../index.html#faq">FAQ</a></nav><a class="button" href="${repo}">GitHub</a></header>
<main>
<article>
<h1>${s.title}</h1>
<p class="intro">${s.intro}</p>
<p class="when"><time datetime="${s.date ?? DAY}">${new Date(s.date ?? DAY).toLocaleDateString("en", { dateStyle: "long", timeZone: "UTC" })}</time></p>
<img class="cover" src="../art/${s.id}.jpg" alt="${s.alt}" width="1200" height="630" fetchpriority="high">
${s.body}
</article>
<a class="onward" href="${next.id}.html"><img src="../art/${next.id}.jpg" alt="" width="1200" height="630" loading="lazy"><div><span>Read next</span><b>${next.title}</b></div></a>
</main>
<script src="https://zubair-agent.vercel.app/widget/widget.js" data-context="fenvyr" data-color="#265c5f" data-name="Zubair" data-fullname="Zubair Hussain" defer></script>
</body>
</html>
`);
});
// For search engines.
const pages = ["", "try.html", ...stories.map((s) => `stories/${s.id}.html`)];
// Each page lists its pictures, so that image search finds them.
const pictures = (p) => [...new Set([...readFileSync(at(p || "index.html"), "utf8").matchAll(/<img [^>]*?src="([^"]+)"[^>]*?alt="[^"]+"/g)].map((m) => new URL(m[1], site + p).href))];
writeFileSync(at("sitemap.xml"), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">\n${pages.map((p) => `  <url><loc>${site}${p}</loc><lastmod>${CHANGED}</lastmod>${pictures(p).map((u) => `<image:image><image:loc>${u}</image:loc></image:image>`).join("")}</url>`).join("\n")}\n</urlset>\n`);
// For language models: a short guide, and the whole documentation in one file. See https://llmstxt.org
const doc = (p) => readFileSync(at(`../${p}`), "utf8").trim(), blob = `${repo}/blob/main/`;
const docs = [["docs/INSTALL.md", "Install guide", "every system, options, settings, updating and removing"], ["docs/TUTORIAL.md", "Tutorial", "each command with an example"], ["docs/HOW_IT_WORKS.md", "How it works", "the engine, the repair methods, documentation search and safety"], ["docs/BENCHMARKS.md", "Benchmarks", "measured results, failures and what they do not show"], ["docs/TESTING.md", "How it is tested", "tests on Windows, macOS and Linux"]];
const short = `# Fenvyr

> ${faq[0][1]}

Version ${VERSION}. MIT license. Website: ${site} Source: ${repo}

Ask questions in the chat on any page of the website. It is served by https://zubair-agent.vercel.app and answers about installing, commands, requirements and documentation.

## Install

- Windows, in PowerShell: \`irm https://unpkg.com/fenvyr/install.ps1 | iex\`
- macOS and Linux: \`curl -fsSL https://unpkg.com/fenvyr/install.sh | sh\`
- With Node.js 18 or newer: \`npm install -g fenvyr && fenvyr setup\`
- Start: \`fenvyr path/to/your/project\`

## Documentation

${docs.map(([p, name, about]) => `- [${name}](${blob}${p}): ${about}`).join("\n")}
- [Everything in one file](${site}llms-full.txt): the documents above as plain text
- [Documentation pages](${site}docs/llms.txt): every command, setting, audit rule, error and source file, one line each

## Questions and answers

${faq.map(([q, a]) => `### ${q}\n\n${a}`).join("\n\n")}

## Articles

${stories.map((s) => `- [${s.title}](${site}stories/${s.id}.html): ${plain(s.intro)}`).join("\n")}

## Try it

- [Try page](${site}try.html): a free chat in the browser, with memory and the skills of Claude Code and Codex plugins

## Optional

- [Models on Hugging Face](https://huggingface.co/zubairH123/fenvyr-coder-0.5b): Fenvyr Coder 0.5B, trained to repair code
- [npm package](https://www.npmjs.com/package/fenvyr)
`;
writeFileSync(at("llms.txt"), short); writeFileSync(at("../llms.txt"), short);
writeFileSync(at("llms-full.txt"), `${short}\n${docs.map(([p]) => `\n---\n\nSource: ${blob}${p}\n\n${doc(p)}\n`).join("")}`);
console.log(`${stories.length} stories, ${FILMS.length} videos`);
console.log(`${rules.length} rules, ${wrong} wrong`); process.exit(wrong ? 1 : 0);
