// 3D objects printed as dots, and the movement of the page. Built into motion.js with gsap 3.15, three 0.188 and esbuild:
// npx esbuild site/motion.src.mjs --bundle --minify --format=iife --target=es2020 --legal-comments=eof --outfile=site/motion.js
import { gsap } from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import { BoxGeometry, CatmullRomCurve3, CircleGeometry, Color, CylinderGeometry, DirectionalLight, ExtrudeGeometry, Group, HemisphereLight, Mesh, MeshStandardMaterial, OrthographicCamera, PerspectiveCamera, PlaneGeometry, Scene, ShaderMaterial, Shape, TorusGeometry, TubeGeometry, Vector2, Vector3, WebGLRenderer, WebGLRenderTarget } from "three";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";

const all = (q) => [...document.querySelectorAll(q)], still = matchMedia("(prefers-reduced-motion: reduce)").matches;
const paint = (v, rough = 0.55) => new MeshStandardMaterial({ color: new Color(v, v, v), roughness: rough, metalness: 0.1 });
const DARK = paint(0.13), MID = paint(0.42), PALE = paint(0.85), GLOW = new MeshStandardMaterial({ color: 0, emissive: 0xffffff, emissiveIntensity: 0.95 });
const put = (parent, geometry, material, x = 0, y = 0, z = 0, turn = [0, 0, 0]) => { const m = new Mesh(geometry, material); m.position.set(x, y, z); m.rotation.set(...turn); parent.add(m); return m; };
const box = (w, h, d, r = 0.06) => new RoundedBoxGeometry(w, h, d, 3, r);

// Each maker fills a group and returns what opens or closes: a function of a number from 0 to 1.
const MAKE = {
  laptop(g) {
    put(g, box(3.3, 0.13, 2.2), DARK, 0, 0, 0);
    for (let r = 0; r < 5; r++) for (let c = 0; c < 12; c++) put(g, new BoxGeometry(0.19, 0.04, 0.17), MID, -1.32 + c * 0.24, 0.075, -0.78 + r * 0.23);
    put(g, new BoxGeometry(1.05, 0.02, 0.58), MID, 0, 0.07, 0.68);
    const lid = new Group(); lid.position.set(0, 0.06, -1.08); g.add(lid);
    put(lid, box(3.3, 2.15, 0.09), DARK, 0, 1.08, 0); put(lid, new PlaneGeometry(3.08, 1.92), paint(0.03), 0, 1.1, 0.05);
    [[0.9, 0], [1.5, 0.2], [1.1, 0.2], [0.7, 0.4], [1.6, 0.4], [1.2, 0.2], [0.5, 0]].forEach(([w, x], i) => put(lid, new BoxGeometry(w, 0.075, 0.01), GLOW, -1.35 + x + w / 2, 1.82 - i * 0.23, 0.06));
    // The head of the fox on the back.
    const s = new Shape(); [[-0.34, 0.32], [-0.17, 0.17], [0.17, 0.17], [0.34, 0.32], [0.3, -0.06], [0, -0.32], [-0.3, -0.06]].forEach(([x, y], i) => (i ? s.lineTo(x, y) : s.moveTo(x, y)));
    put(lid, new ExtrudeGeometry(s, { depth: 0.02, bevelEnabled: false }), GLOW, 0, 1.12, -0.047, [0, Math.PI, 0]);
    g.position.y = -0.75; return (t) => { lid.rotation.x = Math.PI / 2 - t * (Math.PI / 2 + 0.36); };
  },
  search(g) {
    put(g, new TorusGeometry(0.92, 0.15, 20, 64), DARK, -0.3, 0.35, 0); put(g, new CircleGeometry(0.86, 48), paint(0.6, 0.2), -0.3, 0.35, 0); put(g, new CircleGeometry(0.86, 48), paint(0.6, 0.2), -0.3, 0.35, -0.01, [0, Math.PI, 0]);
    put(g, new CylinderGeometry(0.13, 0.17, 1.35, 24), DARK, 0.83, -0.78, 0, [0, 0, Math.PI / 4]); [0.42, 0.18, -0.1].forEach((y, i) => put(g, box(0.9 - i * 0.2, 0.09, 0.05, 0.02), DARK, -0.34 - i * 0.08, y + 0.2, 0.05));
    return () => {};
  },
  manual(g) {
    const cover = new Group(); cover.position.set(-0.95, 0, 0.2); g.add(cover);
    put(cover, box(1.95, 2.5, 0.09), DARK, 0.95, 0, 0.05); [[1.1, 0.6], [0.8, 0.38]].forEach(([w, y]) => put(cover, box(w, 0.1, 0.03, 0.015), PALE, 0.95, y, 0.11)); put(cover, box(0.5, 0.5, 0.03, 0.02), GLOW, 0.95, -0.35, 0.11);
    put(g, box(1.95, 2.5, 0.09), DARK, 0, 0, -0.25); put(g, box(0.1, 2.5, 0.54), DARK, -0.95, 0, 0);
    put(g, new BoxGeometry(1.78, 2.32, 0.4), PALE, 0, 0, 0); [0.9, 0.62, 0.34, 0.06, -0.22].forEach((y, i) => put(g, new BoxGeometry(i % 2 ? 0.9 : 1.25, 0.07, 0.01), DARK, -0.1 - (i % 2) * 0.17, y, 0.21));
    return (t) => { cover.rotation.y = -t * 1.15; };
  },
  audit(g) {
    put(g, box(1.9, 1.55, 0.7, 0.16), DARK, 0, -0.5, 0); put(g, new CylinderGeometry(0.2, 0.2, 0.06, 32), GLOW, 0, -0.38, 0.35, [Math.PI / 2, 0, 0]); put(g, box(0.15, 0.5, 0.05, 0.02), GLOW, 0, -0.68, 0.35);
    const bow = new Group(); g.add(bow); put(bow, new TorusGeometry(0.6, 0.15, 20, 48, Math.PI), MID, 0, 0.7, 0); [-0.6, 0.6].forEach((x) => put(bow, new CylinderGeometry(0.15, 0.15, 0.75, 24), MID, x, 0.35, 0));
    return (t) => { bow.position.y = (1 - t) * 0.42; bow.rotation.y = (1 - t) * 0.5; };
  },
  plugin(g) {
    put(g, new CylinderGeometry(0.72, 0.72, 0.85, 40), DARK, 0, 0.1, 0); put(g, new CylinderGeometry(0.72, 0.34, 0.5, 40), DARK, 0, -0.56, 0); [-0.3, 0.3].forEach((x) => put(g, box(0.16, 0.75, 0.28, 0.05), PALE, x, 0.85, 0));
    put(g, new TorusGeometry(0.73, 0.05, 12, 48), GLOW, 0, 0.2, 0, [Math.PI / 2, 0, 0]);
    put(g, new TubeGeometry(new CatmullRomCurve3([[0, -0.75, 0], [0, -1.15, 0], [0.45, -1.4, 0.1], [0.95, -1.05, 0.2], [1.25, -0.5, 0.1]].map((p) => new Vector3(...p))), 50, 0.12, 14), MID);
    return () => {};
  },
  film(g) {
    put(g, box(2.7, 1.6, 0.16), DARK, 0, -0.45, 0); [0.0, -0.4].forEach((y) => put(g, new BoxGeometry(2.4, 0.03, 0.02), PALE, 0, y, 0.09)); put(g, new BoxGeometry(0.03, 0.8, 0.02), PALE, 0.2, -0.8, 0.09);
    const bar = (parent, y) => { put(parent, box(2.7, 0.32, 0.18), DARK, 1.35, y, 0); for (let i = 0; i < 5; i++) put(parent, new BoxGeometry(0.26, 0.27, 0.01), GLOW, 0.35 + i * 0.52, y, 0.095, [0, 0, -0.35]); };
    const low = new Group(), high = new Group(); low.position.set(-1.35, 0.5, 0); high.position.set(-1.35, 0.68, 0); g.add(low, high); bar(low, 0); bar(high, 0.17); return (t) => { high.rotation.z = (1 - t) * 0.5; };
  },
};
const POSE = { laptop: [0.2, 2.62], search: [0.1, -0.45], manual: [0.3, 0.5], audit: [0.14, -0.5], plugin: [0.25, 0.4], film: [0.12, -0.45] };

function objects() {
  const canvases = all("canvas[data-object]"); if (!canvases.length) return [];
  let gl; try { gl = new WebGLRenderer({ alpha: true, antialias: false, powerPreference: "low-power", preserveDrawingBuffer: true }); } catch { return []; }
  const scene = new Scene(), camera = new PerspectiveCamera(28, 1, 0.1, 50), target = new WebGLRenderTarget(16, 16, { samples: 4 }), key = new DirectionalLight(0xffffff, 4.6), rim = new DirectionalLight(0xffffff, 1.6);
  key.position.set(-3, 5, 6); rim.position.set(5, 2, -4); scene.add(key, rim, new HemisphereLight(0xffffff, 0x444444, 1.5));
  // The dots: their size follows the light on the object, read once per cell.
  const look = new ShaderMaterial({ transparent: true, depthTest: false, uniforms: { t: { value: target.texture }, size: { value: new Vector2() }, cell: { value: 7 }, ink: { value: new Color("#1a1f1e") }, paper: { value: new Color("#ffffff") } },
    vertexShader: "varying vec2 v; void main(){ v = uv; gl_Position = vec4(position.xy, 0., 1.); }",
    fragmentShader: `varying vec2 v; uniform sampler2D t; uniform vec2 size; uniform float cell; uniform vec3 ink; uniform vec3 paper;
      void main(){ vec4 here = texture2D(t, v); vec2 p = v * size / cell, c = (floor(p) + .5) * cell / size; vec4 m = texture2D(t, c);
        float l = pow(clamp(m.r * .3 + m.g * .59 + m.b * .11, 0., 1.), .62), r = l * .66; float d = length(fract(p) - .5), w = .9 / cell;
        float on = smoothstep(r + w, r - w, d) * step(.06, l) * step(.5, m.a); gl_FragColor = vec4(mix(ink, paper, on), here.a); }` });
  const page = new Scene(), flat = new OrthographicCamera(-1, 1, 1, -1, 0, 1); page.add(new Mesh(new PlaneGeometry(2, 2), look));
  const list = canvases.map((canvas) => {
    const kind = canvas.dataset.object, group = new Group(), body = new Group(), move = MAKE[kind](body), [rx, ry] = POSE[kind]; group.add(body); group.visible = false; scene.add(group);
    const o = { canvas, kind, group, move, rx, ry, open: still ? 1 : 0, spin: 0, tilt: 0, px: 0, py: 0, vx: 0, held: false, seen: false, pen: canvas.getContext("2d"), dirty: true };
    new IntersectionObserver(([e]) => { o.seen = e.isIntersecting; o.dirty = true; }, { rootMargin: "80px" }).observe(canvas); new ResizeObserver(() => { o.dirty = true; }).observe(canvas);
    let last; canvas.addEventListener("pointerdown", (e) => { o.held = true; last = [e.clientX, e.clientY]; canvas.setPointerCapture(e.pointerId); canvas.classList.add("held"); });
    canvas.addEventListener("pointermove", (e) => { if (!o.held) return; o.vx = (e.clientX - last[0]) * 0.011; o.spin += o.vx; o.tilt = Math.max(-0.9, Math.min(0.9, o.tilt + (e.clientY - last[1]) * 0.007)); last = [e.clientX, e.clientY]; o.dirty = true; });
    const drop = () => { o.held = false; canvas.classList.remove("held"); if (still) return; const home = Math.round(o.spin / (Math.PI * 2)) * Math.PI * 2; gsap.to(o, { spin: home, tilt: 0, duration: 1.8, ease: "elastic.out(1, .6)", delay: 0.5, overwrite: "auto" }); };
    canvas.addEventListener("pointerup", drop); canvas.addEventListener("pointercancel", drop);
    return o;
  });
  const mouse = { x: 0, y: 0 }; if (!still) addEventListener("pointermove", (e) => { if (e.pointerType === "mouse") { mouse.x = e.clientX / innerWidth - 0.5; mouse.y = e.clientY / innerHeight - 0.5; } }, { passive: true });
  let turn = 0;
  function draw(o, time) {
    const ratio = Math.min(devicePixelRatio || 1, 2), w = Math.round(o.canvas.clientWidth * ratio), h = Math.round(o.canvas.clientHeight * ratio); if (!w || !h) return;
    if (o.canvas.width !== w || o.canvas.height !== h) { o.canvas.width = w; o.canvas.height = h; }
    o.px += (mouse.x - o.px) * 0.08; o.py += (mouse.y - o.py) * 0.08; const sway = still ? 0 : Math.sin(time * 0.7 + o.ry) * 0.07;
    o.group.rotation.set(o.rx + o.tilt + o.py * 0.25, o.ry + o.spin + o.px * 0.6 + sway, 0); o.group.position.y = still ? 0 : Math.sin(time * 0.9 + o.ry * 2) * 0.03; o.move(o.open);
    camera.aspect = w / h; camera.position.z = (o.kind === "laptop" ? 9.7 : 7.4) / Math.min(1, w / h); camera.updateProjectionMatrix();
    gl.setPixelRatio(1); gl.setSize(w, h, false); target.setSize(w, h); look.uniforms.size.value.set(w, h); look.uniforms.cell.value = Math.max(4, (o.kind === "laptop" ? 7 : 5.5) * ratio);
    for (const other of list) other.group.visible = other === o; gl.setRenderTarget(target); gl.setClearColor(0, 0); gl.clear(); gl.render(scene, camera); gl.setRenderTarget(null); gl.clear(); gl.render(page, flat);
    o.pen.clearRect(0, 0, w, h); o.pen.drawImage(gl.domElement, 0, 0); o.dirty = false; if (!o.ready) { o.ready = true; o.canvas.parentElement.classList.add("live"); }
  }
  gsap.ticker.add((time) => { turn++; if (document.hidden) return; for (const o of list) if (o.seen && (o.dirty || (!still && turn % 2 === 0))) draw(o, time); });
  return list;
}

const things = objects();
if (!still) {
  gsap.registerPlugin(ScrollTrigger); gsap.defaults({ ease: "power3.out" }); const over = (trigger, extra = {}) => ({ trigger, start: "top bottom", end: "bottom top", scrub: 0.6, ...extra });
  for (const o of things) {
    if (o.kind === "laptop") { gsap.to(o, { open: 1, duration: 1.7, delay: 0.25, ease: "power2.inOut" }); gsap.to(o, { ry: o.ry - 0.75, ease: "none", scrollTrigger: { trigger: ".hero", start: "top top", end: "bottom top", scrub: 0.6 } }); }
    else gsap.fromTo(o, { open: 0, ry: o.ry - 2.2 }, { open: 1, ry: o.ry, duration: 1.6, scrollTrigger: { trigger: o.canvas, start: "top 85%" } });
  }
  if (document.querySelector(".hero")) {
    gsap.from(".hero .fox", { xPercent: 9, duration: 1.5 }); gsap.to(".hero .fox", { yPercent: 7, ease: "none", scrollTrigger: { trigger: ".hero", start: "top top", end: "bottom top", scrub: true } });
    gsap.fromTo(".langs ul", { yPercent: 6 }, { yPercent: -26, ease: "none", scrollTrigger: over(".langs") });
  }
  all(".dots:not(.down, .sky)").forEach((d) => gsap.fromTo(d, { scaleY: 0.6, transformOrigin: "50% 100%" }, { scaleY: 1, ease: "none", scrollTrigger: over(d, { end: "bottom 60%" }) }));
  all(".slip").forEach((s, i) => { const lean = parseFloat(getComputedStyle(s).getPropertyValue("--lean")); gsap.fromTo(s, { rotation: lean + (i % 2 ? 16 : -16), y: 90 }, { rotation: lean, y: 0, duration: 1.7, ease: "elastic.out(1, .55)", scrollTrigger: { trigger: s, start: "top 92%" } }); });
  if (document.querySelector(".tree")) gsap.fromTo(".tree", { yPercent: 6 }, { yPercent: 0, ease: "none", scrollTrigger: over("#errors", { end: "bottom bottom" }) });
  all(".cards, .grid").forEach((c) => gsap.from(c.children, { y: 46, duration: 0.9, stagger: 0.07, scrollTrigger: { trigger: c, start: "top 90%" } }));
  all("[data-depth]").forEach((l) => gsap.fromTo(l, { yPercent: Number(l.dataset.depth) }, { yPercent: 0, ease: "none", scrollTrigger: { trigger: "footer", start: "top bottom", end: "bottom bottom", scrub: 0.5 } }));
  all("[data-drift]").forEach((l) => gsap.to(l, { xPercent: Number(l.dataset.drift), duration: 40, ease: "sine.inOut", repeat: -1, yoyo: true }));
  addEventListener("load", () => ScrollTrigger.refresh());
}
window.motion = { things, ready: true };
