(() => {
  const $ = (s) => document.querySelector(s), REPO = "https://github.com/Zubair-hussain/FENVYR";
  const make = (tag, props = {}, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
  const still = matchMedia("(prefers-reduced-motion: reduce)");

  // ---------- The painting and the film ----------
  const hero = $(".hero"), film = $("#film"), intro = $("#intro");
  const scroll = () => {
    const room = hero.offsetHeight - innerHeight, t = Math.min(1, Math.max(0, scrollY / (room * 0.82))), p = t * t * (3 - 2 * t);
    hero.style.setProperty("--p", p.toFixed(4)); $(".float").classList.toggle("on", scrollY > hero.offsetHeight * 0.8); film.classList.toggle("big", p > 0.6);
  };
  addEventListener("scroll", scroll, { passive: true }); addEventListener("resize", scroll); scroll();
  hero.addEventListener("pointermove", (e) => { if (still.matches || e.pointerType !== "mouse") return; hero.style.setProperty("--mx", `${(0.5 - e.clientX / innerWidth) * 18}px`); hero.style.setProperty("--my", `${(0.5 - e.clientY / innerHeight) * 12}px`); });
  $("#sound").addEventListener("click", () => {
    intro.muted = false; intro.loop = false; intro.controls = true; intro.currentTime = 0; film.classList.add("loud"); intro.play().catch(() => {});
    if (!film.classList.contains("big")) scrollTo({ top: (hero.offsetHeight - innerHeight) * 0.86, behavior: still.matches ? "auto" : "smooth" });
  });
  new IntersectionObserver(([e]) => { if (!e.isIntersecting) intro.pause(); else if (!still.matches && !film.classList.contains("loud")) intro.play().catch(() => {}); }).observe(film);

  // ---------- The solid objects ----------
  const TELL = {
    fox: ["Ask about anything", "It answers questions about your project and shows the lines it used. Coding answers come from documentation on your computer.", "fenvyr my-project"],
    fix: ["It fixes, then proves it", "Real compilers find the errors. Three methods try to fix each one, and only a change that passes a check is kept. /undo takes it back.", "/fix"],
    image: ["Describe a picture", "It draws it, up to 4K. Then change it with a sentence, and compare before and after.", "/image a red fox in the snow, 4k"],
    video: ["Turn pictures into a film", "Give it a title and a length. You get moving pictures with captions and music, ready to post.", "/video 20s the fox finds its way home"],
    audit: ["56 checks for risky code", "It looks for leaked keys, unsafe commands and weak encryption, and tells you how to fix each one. No model needed.", "/sightaud"],
    offline: ["The light stays on", "After the download it works without the internet. Your code, questions and pictures stay on your computer.", "/docs how do I read a file in go"],
  };
  const tell = (id) => { [$("#tell-title").textContent, $("#tell-text").textContent, $("#tell-code").textContent] = TELL[id]; };
  addEventListener("toy", (e) => tell(e.detail)); tell("fox");

  // ---------- The videos ----------
  const cards = [...document.querySelectorAll("[data-film]")], cinema = $("#cinema"), player = $("#player"); let now = 0;
  function show(i) {
    now = (i + cards.length) % cards.length; const c = cards[now]; player.poster = c.querySelector("img").src; player.src = c.href; $("#now").textContent = c.querySelector("strong").textContent;
    intro.pause(); if (!cinema.open) cinema.showModal(); player.play().catch(() => {});
  }
  cards.forEach((c, i) => c.addEventListener("click", (e) => { if (e.ctrlKey || e.metaKey || e.shiftKey) return; e.preventDefault(); show(i); }));
  $("#prev").addEventListener("click", () => show(now - 1)); $("#next").addEventListener("click", () => show(now + 1)); $("#shut").addEventListener("click", () => cinema.close());
  cinema.addEventListener("click", (e) => { if (e.target === cinema) cinema.close(); }); cinema.addEventListener("close", () => player.pause());
  player.addEventListener("ended", () => { if (now + 1 < cards.length) show(now + 1); });

  // ---------- What it can do ----------
  $("#compare input").addEventListener("input", (e) => $("#compare").style.setProperty("--cut", `${e.target.value}%`));
  const loops = new IntersectionObserver((all) => all.forEach((e) => { if (e.isIntersecting && !still.matches) e.target.play().catch(() => {}); else e.target.pause(); }));
  document.querySelectorAll(".loop").forEach((v) => loops.observe(v));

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
  const RAW = "https://raw.githubusercontent.com/Zubair-hussain/FENVYR/main", SH = `curl -fsSL ${RAW}/install.sh | sh`;
  const SYSTEMS = {
    windows: { name: "Windows", say: "Open PowerShell, paste this line and press Enter. For Windows 10 and 11, 64-bit.", cmd: `irm ${RAW}/install.ps1 | iex`, files: [["Windows", "windows-x64.zip"]] },
    mac: { name: "macOS", say: "Open Terminal, paste this line and press Enter. On a Mac with an Intel chip, run “brew install llama.cpp” first.", cmd: SH, files: [["Apple chip", "macos-arm64.tar.gz"], ["Intel chip", "macos-x64.tar.gz"]] },
    linux: { name: "Linux", say: "Open a terminal, paste this line and press Enter.", cmd: SH, files: [["x64", "linux-x64.tar.gz"], ["arm64", "linux-arm64.tar.gz"]] },
    npm: { name: "npm", say: "If you have Node.js, this works in every terminal, on Windows, macOS and Linux. Then type fenvyr in your project.", cmd: "npm install -g fenvyr", files: [["npm package", "npm.tgz"]] },
  };
  const phone = /Android|iPhone|iPad/i.test(navigator.userAgent), here = /Mac/i.test(navigator.userAgent) ? "mac" : /Linux|X11/i.test(navigator.userAgent) ? "linux" : "windows";
  function system(k) {
    const s = SYSTEMS[k]; $("#where").textContent = s.say; $("#command").textContent = s.cmd;
    $("#files").replaceChildren(...s.files.map(([n, f]) => make("a", { href: `${REPO}/releases/latest/download/fenvyr-${f}`, textContent: n })));
    document.querySelectorAll("[data-system]").forEach((b) => b.setAttribute("aria-selected", String(b.dataset.system === k)));
  }
  document.querySelectorAll("[data-system]").forEach((b) => b.addEventListener("click", () => system(b.dataset.system))); system(here);
  if (!phone) $("#get").textContent = `Download for ${SYSTEMS[here].name}`;
  async function copy(button, text) {
    const old = button.textContent;
    try { await navigator.clipboard.writeText(text); button.textContent = "Copied"; } catch { button.textContent = "Select it and copy"; }
    setTimeout(() => { button.textContent = old; }, 1800);
  }
  $("#copy").addEventListener("click", (e) => copy(e.target, $("#command").textContent));
  $("#share").addEventListener("click", (e) => { const url = document.querySelector("link[rel=canonical]").href; navigator.share && phone ? navigator.share({ title: "Fenvyr", url }).catch(() => {}) : copy(e.target, url); });

  // ---------- Feedback ----------
  const open = (path, values) => window.open(`${REPO}/${path}?${new URLSearchParams(values)}`, "_blank", "noopener");
  $("#report").addEventListener("submit", (e) => {
    e.preventDefault(); const f = new FormData(e.target), kind = f.get("kind");
    open("issues/new", { template: `${kind}.yml`, title: f.get("title"), [kind === "idea" ? "wish" : "what"]: f.get("text") });
  });
  $("#comment").addEventListener("submit", (e) => { e.preventDefault(); const text = new FormData(e.target).get("text").trim(); open("discussions/new", { category: "general", title: text.split("\n")[0].slice(0, 80), body: text }); });
})();
