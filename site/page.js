(() => {
  const $ = (s) => document.querySelector(s), REPO = "https://github.com/Zubair-hussain/FENVYR";
  const make = (tag, props = {}, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };

  // ---------- The videos ----------
  const cards = [...document.querySelectorAll("[data-film]")], cinema = $("#cinema"), player = $("#player"); let now = 0;
  function show(i) {
    now = (i + cards.length) % cards.length; const c = cards[now]; player.poster = c.querySelector("img").src; player.src = c.href; $("#now").textContent = c.querySelector("strong").textContent;
    if (!cinema.open) cinema.showModal(); player.play().catch(() => {});
  }
  cards.forEach((c, i) => c.addEventListener("click", (e) => { if (e.ctrlKey || e.metaKey || e.shiftKey) return; e.preventDefault(); show(i); }));
  document.querySelectorAll("[data-intro]").forEach((a) => a.addEventListener("click", (e) => { if (e.ctrlKey || e.metaKey || e.shiftKey) return; e.preventDefault(); now = -1; player.removeAttribute("poster"); player.src = a.href; $("#now").textContent = a.dataset.intro; cinema.showModal(); player.play().catch(() => {}); }));
  $("#prev").addEventListener("click", () => show(now - 1)); $("#next").addEventListener("click", () => show(now + 1)); $("#shut").addEventListener("click", () => cinema.close());
  cinema.addEventListener("click", (e) => { if (e.target === cinema) cinema.close(); }); cinema.addEventListener("close", () => player.pause());
  player.addEventListener("ended", () => { if (now + 1 < cards.length) show(now + 1); });

  $("#compare input").addEventListener("input", (e) => $("#compare").style.setProperty("--cut-at", `${e.target.value}%`));

  // Films in the page play only while they are seen, and not for people who ask for less movement.
  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches, seen = new IntersectionObserver((all) => all.forEach(({ target: v, isIntersecting }) => { if (!isIntersecting) v.pause(); else if (!v.dataset.off) v.play().catch(() => {}); }), { threshold: .25 });
  document.querySelectorAll("[data-play]").forEach((v) => {
    const b = v.nextElementSibling, tell = () => { b.classList.toggle("off", v.paused); b.ariaLabel = v.paused ? "Play this video" : "Pause this video"; }; if (calm) v.dataset.off = "1";
    b.addEventListener("click", () => { if (v.paused) { delete v.dataset.off; v.play(); } else { v.dataset.off = "1"; v.pause(); } }); v.addEventListener("play", tell); v.addEventListener("pause", tell); tell(); seen.observe(v);
  });

  // ---------- The audit ----------
  const LANGS = { python: "Python", javascript: "JavaScript", typescript: "TypeScript", c: "C", cpp: "C++", go: "Go", rust: "Rust", java: "Java", php: "PHP", ruby: "Ruby", csharp: "C#", kotlin: "Kotlin", swift: "Swift", shell: "Shell" };
  const code = $("#code"), lang = $("#lang"), gutter = $("#gutter"), found = $("#found"), count = $("#count");
  for (const [k, v] of Object.entries(LANGS)) lang.append(new Option(v, k));
  function audit() {
    const hits = window.sightaud(code.value, lang.value, window.RULES), marked = new Set(hits.map((h) => h.line)), n = code.value.split("\n").length;
    gutter.replaceChildren(...Array.from({ length: n }, (_, i) => [marked.has(i + 1) ? make("b", { textContent: i + 1 }) : String(i + 1), "\n"]).flat());
    gutter.scrollTop = code.scrollTop;
    count.textContent = !code.value.trim() ? "Paste some code to begin." : !hits.length ? "Nothing found by these rules." : `${hits.length} ${hits.length === 1 ? "problem" : "problems"} found`;
    found.replaceChildren(...hits.map((h) => {
      const b = make("button", { type: "button" }, make("em", { className: h.severity, textContent: `${h.severity[0].toUpperCase() + h.severity.slice(1)}, line ${h.line}` }), make("strong", { textContent: h.title }), make("small", { textContent: h.fix }));
      b.addEventListener("click", () => { const all = code.value.split("\n"), from = all.slice(0, h.line - 1).join("\n").length + (h.line > 1 ? 1 : 0); code.focus(); code.setSelectionRange(from, from + all[h.line - 1].length); code.scrollTop = Math.max(0, (h.line - 6) * 24); });
      return make("li", {}, b);
    }));
  }
  let later; code.addEventListener("input", () => { clearTimeout(later); later = setTimeout(audit, 180); });
  code.addEventListener("scroll", () => { gutter.scrollTop = code.scrollTop; }); lang.addEventListener("change", audit);
  const sample = (k) => { lang.value = k; code.value = window.SAMPLES[k]; code.scrollTop = 0; audit(); };
  document.querySelectorAll("[data-sample]").forEach((b) => b.addEventListener("click", () => sample(b.dataset.sample))); sample("python");

  // ---------- Download ----------
  const RAW = "https://unpkg.com/fenvyr", SH = `curl -fsSL ${RAW}/install.sh | sh`;
  const SYSTEMS = {
    windows: { name: "Windows", say: "Paste it into PowerShell and press Enter.", cmd: `irm ${RAW}/install.ps1 | iex`, files: [["Windows", "windows-x64.zip"]] },
    mac: { name: "macOS", say: "Paste it into Terminal. With an Intel chip, run “brew install llama.cpp” first.", cmd: SH, files: [["Apple chip", "macos-arm64.tar.gz"], ["Intel chip", "macos-x64.tar.gz"]] },
    linux: { name: "Linux", say: "Paste it into a terminal and press Enter.", cmd: SH, files: [["x64", "linux-x64.tar.gz"], ["arm64", "linux-arm64.tar.gz"]] },
    npm: { name: "npm", say: "Works on every system with Node.js 18 or newer.", cmd: "npm install -g fenvyr && fenvyr setup", files: [["npm package", "npm.tgz"]] },
  };
  const phone = /Android|iPhone|iPad/i.test(navigator.userAgent), here = /Mac/i.test(navigator.userAgent) ? "mac" : /Linux|X11/i.test(navigator.userAgent) ? "linux" : "windows";
  function system(k) {
    const s = SYSTEMS[k]; $("#where").textContent = s.say; $("#command").textContent = s.cmd;
    $("#files").replaceChildren(...s.files.map(([n, f]) => make("a", { href: `${REPO}/releases/latest/download/fenvyr-${f}`, textContent: n })));
    document.querySelectorAll("[data-system]").forEach((b) => b.setAttribute("aria-selected", String(b.dataset.system === k)));
  }
  document.querySelectorAll("[data-system]").forEach((b) => b.addEventListener("click", () => system(b.dataset.system))); system(here);
  async function copy(button, text) {
    const old = button.textContent;
    try { await navigator.clipboard.writeText(text); button.textContent = "Copied"; } catch { button.textContent = "Select it and copy"; }
    setTimeout(() => { button.textContent = old; }, 1800);
  }
  $("#copy").addEventListener("click", (e) => copy(e.target, $("#command").textContent));
  document.querySelectorAll("[data-copy]").forEach((b) => b.addEventListener("click", () => copy(b, b.previousElementSibling.textContent)));
  $("#share").addEventListener("click", (e) => { const url = document.querySelector("link[rel=canonical]").href; navigator.share && phone ? navigator.share({ title: "Fenvyr", url }).catch(() => {}) : copy(e.target, url); });

  // ---------- Feedback ----------
  const open = (path, values) => window.open(`${REPO}/${path}?${new URLSearchParams(values)}`, "_blank", "noopener");
  $("#report").addEventListener("submit", (e) => {
    e.preventDefault(); const f = new FormData(e.target), kind = f.get("kind");
    open("issues/new", { template: `${kind}.yml`, title: f.get("title"), [kind === "idea" ? "wish" : "what"]: f.get("text") });
  });
  $("#comment").addEventListener("submit", (e) => { e.preventDefault(); const text = new FormData(e.target).get("text").trim(); open("discussions/new", { category: "general", title: text.split("\n")[0].slice(0, 80), body: text }); });
})();

// The language list: a second copy under the first makes the loop seamless.
for (const list of document.querySelectorAll(".roll ul")) {
  for (const item of [...list.children]) { const copy = item.cloneNode(true); copy.setAttribute("aria-hidden", "true"); list.append(copy); }
  list.classList.add("loop");
}
