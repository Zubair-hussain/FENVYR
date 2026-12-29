// Six solid objects you can grab, spin and throw. Plain WebGL, no library.
(() => {
  const canvas = document.getElementById("toys");
  const gl = canvas.getContext("webgl", { antialias: true, alpha: true, premultipliedAlpha: true });
  const chips = [...document.querySelectorAll("[data-toy]")];
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  if (!gl) { canvas.hidden = true; return; }

  // ---------- Shapes ----------
  const GOLD = [0.93, 0.6, 0.24], CREAM = [0.98, 0.89, 0.77], RUST = [0.74, 0.25, 0.12], SEA = [0.32, 0.52, 0.46], INK = [0.12, 0.04, 0.03], SUN = [1, 0.78, 0.35];
  const mesh = () => ({ v: [] });
  const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
  const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const norm = (a) => { const l = Math.hypot(...a) || 1; return a.map((x) => x / l); };
  function tri(m, a, b, c, color, glow = 0, na, nb, nc) {
    const n = norm(cross(sub(b, a), sub(c, a)));
    for (const [p, q] of [[a, na || n], [b, nb || n], [c, nc || n]]) m.v.push(...p, ...q, ...color, glow);
  }
  const area = (p) => p.reduce((s, a, i) => { const b = p[(i + 1) % p.length]; return s + a[0] * b[1] - b[0] * a[1]; }, 0) / 2;
  // Cuts a simple outline into triangles.
  function ears(p) {
    const left = p.map((_, i) => i), out = [];
    const side = (a, b, c) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let guard = 0;
    while (left.length > 3 && guard++ < 5000) {
      let cut = false;
      for (let i = 0; i < left.length; i++) {
        const [x, y, z] = [left[(i + left.length - 1) % left.length], left[i], left[(i + 1) % left.length]], [a, b, c] = [p[x], p[y], p[z]];
        if (side(a, b, c) <= 1e-9) continue;
        if (left.some((k) => k !== x && k !== y && k !== z && side(a, b, p[k]) >= 0 && side(b, c, p[k]) >= 0 && side(c, a, p[k]) >= 0)) continue;
        out.push([x, y, z]); left.splice(i, 1); cut = true; break;
      }
      if (!cut) break;
    }
    if (left.length === 3) out.push([...left]);
    return out;
  }
  // Gives an outline thickness and a rounded edge.
  function solid(m, outline, z0, z1, bevel, color, glow = 0) {
    const p = area(outline) < 0 ? [...outline].reverse() : outline, n = p.length, steps = 5, mid = (z0 + z1) / 2, half = (z1 - z0) / 2;
    const out = p.map((b, i) => {
      const a = p[(i + n - 1) % n], c = p[(i + 1) % n], u = norm([b[1] - a[1], a[0] - b[0], 0]), w = norm([c[1] - b[1], b[0] - c[0], 0]), s = norm([u[0] + w[0], u[1] + w[1], 0]);
      return { s, k: 1 / Math.max(0.45, s[0] * u[0] + s[1] * u[1]) };
    });
    const rings = [];
    for (let e = 0; e <= steps; e++) { const a = (e / steps) * Math.PI / 2; rings.push({ inset: bevel * (1 - Math.cos(a)), z: half - bevel + bevel * Math.sin(a), a }); }
    const all = [...rings.slice().reverse().map((r) => ({ ...r, f: 1 })), ...rings.map((r) => ({ ...r, z: -r.z, a: -r.a, f: -1 }))];
    const at = (i, r) => [p[i][0] - out[i].s[0] * r.inset * out[i].k, p[i][1] - out[i].s[1] * r.inset * out[i].k, mid + r.z];
    const nn = (i, r) => norm([out[i].s[0] * Math.cos(r.a), out[i].s[1] * Math.cos(r.a), Math.sin(r.a)]);
    for (let r = 0; r + 1 < all.length; r++) for (let i = 0; i < n; i++) {
      const j = (i + 1) % n, A = at(i, all[r]), B = at(j, all[r]), C = at(i, all[r + 1]), D = at(j, all[r + 1]);
      tri(m, A, C, B, color, glow, nn(i, all[r]), nn(i, all[r + 1]), nn(j, all[r]));
      tri(m, B, C, D, color, glow, nn(j, all[r]), nn(i, all[r + 1]), nn(j, all[r + 1]));
    }
    const top = p.map((_, i) => at(i, all[0])), low = p.map((_, i) => at(i, all[all.length - 1]));
    for (const [a, b, c] of ears(top)) { tri(m, top[a], top[b], top[c], color, glow); tri(m, low[a], low[c], low[b], color, glow); }
  }
  // Turns a side line round the upright axis.
  function lathe(m, line, color, glow = 0, sides = 36) {
    const nl = line.map((_, i) => { const a = line[Math.max(0, i - 1)], b = line[Math.min(line.length - 1, i + 1)]; return norm([b[1] - a[1], a[0] - b[0], 0]).map((x) => -x); });
    for (let i = 0; i + 1 < line.length; i++) for (let s = 0; s < sides; s++) {
      const q = (k, t) => { const a = (t / sides) * Math.PI * 2; return [[line[k][0] * Math.cos(a), line[k][1], line[k][0] * Math.sin(a)], [nl[k][0] * Math.cos(a), nl[k][1], nl[k][0] * Math.sin(a)]]; };
      const [A, na] = q(i, s), [B, nb] = q(i, s + 1), [C, nc] = q(i + 1, s), [D, nd] = q(i + 1, s + 1);
      tri(m, A, C, B, color, glow, na, nc, nb); tri(m, B, C, D, color, glow, nb, nc, nd);
    }
  }
  function ball(m, c, r, color, glow = 0) {
    const line = []; for (let i = 0; i <= 14; i++) { const a = Math.PI * (i / 14); line.push([Math.sin(a) * r + 1e-5, -Math.cos(a) * r]); }
    const t = mesh(); lathe(t, line, color, glow, 24);
    for (let i = 0; i < t.v.length; i += 10) { t.v[i] += c[0]; t.v[i + 1] += c[1]; t.v[i + 2] += c[2]; }
    m.v.push(...t.v);
  }
  function hoop(m, c, R, r, color, from = 0, to = Math.PI * 2) {
    const N = 40, M = 12, q = (i, j) => { const a = from + (to - from) * (i / N), b = (j / M) * Math.PI * 2, n = [Math.cos(a) * Math.cos(b), Math.sin(a) * Math.cos(b), Math.sin(b)]; return [[c[0] + Math.cos(a) * R + n[0] * r, c[1] + Math.sin(a) * R + n[1] * r, c[2] + n[2] * r], n]; };
    for (let i = 0; i < N; i++) for (let j = 0; j < M; j++) { const [A, a] = q(i, j), [B, b] = q(i + 1, j), [C, d] = q(i, j + 1), [D, e] = q(i + 1, j + 1); tri(m, A, B, C, color, 0, a, b, d); tri(m, B, D, C, color, 0, b, e, d); }
  }
  const curve = (a, b, c, d, n = 14) => Array.from({ length: n }, (_, i) => { const t = (i + 1) / n, u = 1 - t; return [0, 1].map((k) => u * u * u * a[k] + 3 * u * u * t * b[k] + 3 * u * t * t * c[k] + t * t * t * d[k]); });
  const box = (x0, y0, x1, y1, r = 0.08) => [[x1 - r, y0, -90], [x1 - r, y1 - r, 0], [x0 + r, y1 - r, 90], [x0 + r, y0 + r, 180]].flatMap(([cx, cy, s], k) => Array.from({ length: 5 }, (_, i) => { const a = ((s + i * 22.5) * Math.PI) / 180, y = k === 0 ? y0 + r : cy; return [cx + Math.cos(a) * r, y + Math.sin(a) * r]; }));

  function fox() {
    const m = mesh(), T = ([x, y]) => [(x - 12) / 8.6, (12 - y) / 8.6];
    const p = [[4.5, 3.5], [9.5, 8.5], [14.5, 8.5], [19.5, 3.5], [19.5, 12.3], ...curve([19.5, 12.3], [19.5, 16.5], [16.3, 19.6], [12, 20.5]), ...curve([12, 20.5], [7.7, 19.6], [4.5, 16.5], [4.5, 12.3]).slice(0, -1)];
    solid(m, p.map(T), -0.27, 0.27, 0.11, GOLD);
    for (const [x, y, r] of [[9.2, 13, 0.115], [14.8, 13, 0.115], [12, 16.6, 0.125]]) { const [a, b] = T([x, y]); ball(m, [a, b, 0.24], r, [0, 0, 0], 0.9); }
    return m;
  }
  function code() {
    const m = mesh(), arm = (s) => [[-0.95, 0], [-0.35, 0.62], [-0.16, 0.44], [-0.58, 0], [-0.16, -0.44], [-0.35, -0.62]].map(([x, y]) => [s * x, y]);
    solid(m, arm(1), -0.2, 0.2, 0.08, CREAM); solid(m, arm(-1), -0.2, 0.2, 0.08, CREAM);
    solid(m, [[-0.2, -0.68], [0.02, -0.68], [0.2, 0.68], [-0.02, 0.68]], -0.2, 0.2, 0.08, RUST);
    return m;
  }
  function shield() {
    const m = mesh(), p = [[0, 1], [0.8, 0.72], [0.8, 0.05], ...curve([0.8, 0.05], [0.8, -0.5], [0.4, -0.85], [0, -1.02]), ...curve([0, -1.02], [-0.4, -0.85], [-0.8, -0.5], [-0.8, 0.05]).slice(0, -1), [-0.8, 0.05], [-0.8, 0.72]];
    solid(m, p, -0.22, 0.2, 0.1, SEA);
    solid(m, [[-0.44, 0.02], [-0.3, 0.17], [-0.1, -0.04], [0.32, 0.38], [0.47, 0.23], [-0.1, -0.34]], 0.12, 0.36, 0.05, CREAM);
    return m;
  }
  function film() {
    const m = mesh(); solid(m, box(-1, -0.68, 1, 0.68, 0.16), -0.2, 0.16, 0.08, RUST);
    solid(m, [[-0.24, -0.38], [0.42, 0], [-0.24, 0.38]], 0.1, 0.36, 0.06, CREAM);
    for (const y of [-0.55, 0.55]) for (let i = -4; i <= 4; i++) solid(m, box(i * 0.2 - 0.05, y - 0.045, i * 0.2 + 0.05, y + 0.045, 0.02), 0.12, 0.19, 0.012, SUN);
    return m;
  }
  function picture() {
    const m = mesh();
    for (const [a, b, c, d] of [[-1, 0.62, 1, 0.84], [-1, -0.84, 1, -0.62], [-1, -0.7, -0.78, 0.7], [0.78, -0.7, 1, 0.7]]) solid(m, box(a, b, c, d, 0.07), -0.16, 0.2, 0.07, GOLD);
    solid(m, box(-0.85, -0.7, 0.85, 0.7, 0.03), -0.12, 0, 0.02, [0.42, 0.55, 0.62]);
    solid(m, [[-0.8, -0.64], [0.1, -0.64], [-0.3, 0.22]], -0.02, 0.08, 0.03, SEA); solid(m, [[-0.25, -0.64], [0.8, -0.64], [0.32, 0.02]], -0.02, 0.13, 0.03, [0.2, 0.36, 0.33]);
    ball(m, [0.4, 0.33, 0.02], 0.16, SUN, 0.7);
    return m;
  }
  function lantern() {
    const m = mesh();
    lathe(m, [[0.001, -0.98], [0.5, -0.98], [0.54, -0.92], [0.54, -0.78], [0.42, -0.7], [0.4, -0.62], [0.001, -0.6]], INK.map((x) => x + 0.1));
    lathe(m, [[0.36, -0.62], [0.47, -0.36], [0.5, -0.1], [0.44, 0.2], [0.32, 0.42]], SUN, 0.85);
    lathe(m, [[0.001, 0.4], [0.4, 0.4], [0.46, 0.46], [0.4, 0.54], [0.24, 0.66], [0.2, 0.76], [0.001, 0.8]], INK.map((x) => x + 0.1));
    for (let i = 0; i < 6; i++) { const a = (i / 6) * Math.PI * 2, t = mesh(); lathe(t, [[0.028, -0.68], [0.028, 0.46]], GOLD, 0, 8); for (let k = 0; k < t.v.length; k += 10) { t.v[k] += Math.cos(a) * 0.5; t.v[k + 2] += Math.sin(a) * 0.5; } m.v.push(...t.v); }
    hoop(m, [0, 0.72, 0], 0.34, 0.035, GOLD, 0, Math.PI);
    return m;
  }

  // ---------- Drawing ----------
  const shader = (type, src) => { const s = gl.createShader(type); gl.shaderSource(s, src); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s)); return s; };
  const prog = gl.createProgram();
  gl.attachShader(prog, shader(gl.VERTEX_SHADER, `attribute vec3 p,n,c;attribute float g;uniform mat3 R;uniform vec3 T;uniform float S,A,F;varying vec3 N,C,W;varying float G;
    void main(){vec3 w=R*(p*S)+T;W=w;N=R*n;C=c;G=g;float z=9.-w.z;gl_Position=vec4(w.x*F/A,w.y*F,(z-9.)*.12*z,z);}`));
  gl.attachShader(prog, shader(gl.FRAGMENT_SHADER, `precision highp float;varying vec3 N,C,W;varying float G;uniform float H;uniform vec2 M;
    vec3 sky(vec3 d){float y=d.y*.5+.5;vec3 a=mix(vec3(.16,.03,.02),vec3(.75,.28,.12),smoothstep(.1,.5,y));a=mix(a,vec3(1.,.8,.52),smoothstep(.48,.66,y));a=mix(a,vec3(.72,.7,.62),smoothstep(.7,1.,y));return a+vec3(1.,.72,.4)*pow(max(dot(d,normalize(vec3(M*.8,.7))),0.),18.)*.9;}
    void main(){vec3 n=normalize(N),v=normalize(vec3(0.,0.,9.)-W),r=reflect(-v,n);float f=pow(1.-max(dot(n,v),0.),3.);
    vec3 k=normalize(vec3(.45+M.x*.5,.8+M.y*.3,.75));float d=max(dot(n,k),0.);
    vec3 base=C*(sky(n)*.55+vec3(1.,.9,.76)*d*.85);vec3 o=mix(base,sky(r)*mix(vec3(1.),C,.55),.16+.5*f);
    o+=vec3(1.,.93,.8)*pow(max(dot(r,k),0.),46.)*.55;o=mix(o,C*1.35+vec3(.14,.05,0.),G);o+=H*(.05+.25*f)*vec3(1.,.8,.55);gl_FragColor=vec4(o,1.);}`));
  gl.linkProgram(prog); gl.useProgram(prog);
  const U = {}; for (const u of ["R", "T", "S", "A", "F", "H", "M"]) U[u] = gl.getUniformLocation(prog, u);
  const FOCUS = 2.9;
  const names = ["fox", "fix", "image", "video", "audit", "offline"];
  const toys = [fox, code, picture, film, shield, lantern].map((make, i) => {
    const m = make(), b = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(m.v), gl.STATIC_DRAW);
    return { id: names[i], b, count: m.v.length / 10, x: 0, y: 0, z: 0, vx: 0, vy: 0, vz: 0, q: [0, 0, 0, 1], w: [0, 0.3, 0], hx: 0, hy: 0, s: 1, size: 1, hot: 0, seed: i * 1.7 };
  });

  let W = 1, H = 1, aspect = 1, halfX = 3, halfY = 3, held = null, picked = "fox", hover = null, light = [0, 0.2];
  function layout() {
    const r = canvas.getBoundingClientRect(), d = Math.min(devicePixelRatio || 1, 2);
    W = r.width; H = r.height; aspect = W / H; canvas.width = Math.round(W * d); canvas.height = Math.round(H * d);
    gl.viewport(0, 0, canvas.width, canvas.height);
    halfY = 9 / FOCUS; halfX = halfY * aspect;
    const cols = aspect > 1.25 ? 3 : 2, rows = 6 / cols;
    toys.forEach((t, i) => {
      const c = i % cols, w = Math.floor(i / cols);
      t.hx = ((c + 0.5) / cols - 0.5) * 2 * halfX * 0.88 + (w % 2 ? 0.25 : -0.25); t.hy = -((w + 0.5) / rows - 0.5) * 2 * halfY * 0.92;
      t.size = Math.min(1.12, (halfX / cols) * 0.78, (halfY / rows) * 0.8);
      if (!t.placed) { t.x = t.hx; t.y = t.hy; t.placed = true; }
    });
  }
  const mul = (a, b) => [a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]];
  const matrix = ([x, y, z, w]) => [1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w), 2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w), 2 * (x * z + y * w), 2 * (y * z - x * w), 1 - 2 * (x * x + y * y)];
  function spin(t, dt) {
    const l = Math.hypot(...t.w); if (l < 1e-4) return;
    const a = l * dt / 2, s = Math.sin(a) / l, q = mul([t.w[0] * s, t.w[1] * s, t.w[2] * s, Math.cos(a)], t.q), k = Math.hypot(...q);
    t.q = q.map((x) => x / k);
  }
  function step(dt, now) {
    for (const t of toys) {
      const calm = still.matches;
      if (t !== held) {
        const bob = calm ? 0 : Math.sin(now * 0.8 + t.seed) * 0.12;
        t.vx += (t.hx - t.x) * 5 * dt; t.vy += (t.hy + bob - t.y) * 5 * dt; t.vz += -t.z * 9 * dt;
        const drag = Math.exp(-1.5 * dt); t.vx *= drag; t.vy *= drag; t.vz *= Math.exp(-2.4 * dt);
        t.x += t.vx * dt; t.y += t.vy * dt; t.z += t.vz * dt;
        for (const [p, v, h] of [["x", "vx", halfX], ["y", "vy", halfY]]) { const e = h - t.size * 0.8; if (Math.abs(t[p]) > e) { t[p] = Math.sign(t[p]) * e; t[v] *= -0.72; } }
        // It comes to rest turning gently, and looks at you.
        const f = matrix(t.q), face = [f[6], f[7], f[8]], back = cross(face, [Math.sin(calm ? 0.25 : now * 0.5 + t.seed) * 0.5, 0.06, 0.9]);
        const slow = Math.exp(-2.4 * dt); for (let i = 0; i < 3; i++) t.w[i] = t.w[i] * slow + back[i] * 11 * dt;
        const roll = f[1]; t.w[2] -= roll * 9 * dt;
      } else for (let i = 0; i < 3; i++) t.w[i] *= Math.exp(-2.5 * dt);
      spin(t, dt);
      t.hot += ((t === held || t === hover || t.id === picked ? 1 : 0) - t.hot) * Math.min(1, dt * 8);
      t.s += ((t === held ? 1.12 : t.id === picked ? 1.06 : 1) - t.s) * Math.min(1, dt * 9);
    }
    for (let i = 0; i < toys.length; i++) for (let j = i + 1; j < toys.length; j++) {
      const a = toys[i], b = toys[j], dx = b.x - a.x, dy = b.y - a.y, d = Math.hypot(dx, dy) || 1e-4, min = (a.size + b.size) * 0.86;
      if (d >= min) continue;
      const nx = dx / d, ny = dy / d, push = min - d, wa = a === held ? 0 : b === held ? 1 : 0.5;
      a.x -= nx * push * wa; a.y -= ny * push * wa; b.x += nx * push * (1 - wa); b.y += ny * push * (1 - wa);
      const rel = (b.vx - a.vx) * nx + (b.vy - a.vy) * ny;
      if (rel < 0) { const k = -1.6 * rel; if (a !== held) { a.vx -= nx * k * wa; a.vy -= ny * k * wa; a.w[1] += k * 0.8; a.w[0] -= ny * k; } if (b !== held) { b.vx += nx * k * (1 - wa); b.vy += ny * k * (1 - wa); b.w[1] -= k * 0.8; b.w[0] += ny * k; } }
    }
  }
  function draw() {
    gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); gl.enable(gl.DEPTH_TEST); gl.enable(gl.CULL_FACE); gl.frontFace(gl.CCW); gl.disable(gl.CULL_FACE);
    gl.uniform1f(U.A, aspect); gl.uniform1f(U.F, FOCUS); gl.uniform2f(U.M, light[0], light[1]);
    for (const t of toys) {
      gl.bindBuffer(gl.ARRAY_BUFFER, t.b);
      [["p", 3, 0], ["n", 3, 12], ["c", 3, 24], ["g", 1, 36]].forEach(([k, n, o]) => { const l = gl.getAttribLocation(prog, k); gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, n, gl.FLOAT, false, 40, o); });
      gl.uniformMatrix3fv(U.R, false, matrix(t.q)); gl.uniform3f(U.T, t.x, t.y, t.z); gl.uniform1f(U.S, t.size * t.s); gl.uniform1f(U.H, t.hot);
      gl.drawArrays(gl.TRIANGLES, 0, t.count);
    }
  }

  // ---------- Hands ----------
  const place = (e) => { const r = canvas.getBoundingClientRect(); return [((e.clientX - r.left) / r.width * 2 - 1) * halfX, -((e.clientY - r.top) / r.height * 2 - 1) * halfY]; };
  const near = ([x, y]) => toys.map((t) => [Math.hypot(t.x - x, t.y - y) - t.size, t]).sort((a, b) => a[0] - b[0]).find(([d]) => d < 0.12)?.[1] || null;
  let grab = null;
  function choose(id, hop) {
    picked = id; chips.forEach((c) => c.setAttribute("aria-selected", String(c.dataset.toy === id)));
    dispatchEvent(new CustomEvent("toy", { detail: id }));
    const t = toys.find((x) => x.id === id); if (hop && t && !still.matches) { t.vy += 3.4; t.vz += 3; t.w[1] += 16; }
    wake();
  }
  canvas.addEventListener("pointerdown", (e) => {
    const p = place(e), t = near(p); if (!t) return;
    held = t; canvas.setPointerCapture(e.pointerId); canvas.classList.add("holding");
    grab = { dx: t.x - p[0], dy: t.y - p[1], x: e.clientX, y: e.clientY, far: 0, at: performance.now(), trail: [[performance.now(), ...p]] }; wake();
  });
  canvas.addEventListener("pointermove", (e) => {
    const p = place(e); light = [p[0] / halfX, p[1] / halfY];
    if (!held) { hover = e.pointerType === "mouse" ? near(p) : null; canvas.style.cursor = hover ? "grab" : ""; return; }
    const nx = p[0] + grab.dx, ny = p[1] + grab.dy, mx = nx - held.x, my = ny - held.y;
    held.x = Math.max(-halfX, Math.min(halfX, nx)); held.y = Math.max(-halfY, Math.min(halfY, ny));
    held.w[1] += mx * 5; held.w[0] -= my * 5; grab.far += Math.abs(e.clientX - grab.x) + Math.abs(e.clientY - grab.y); grab.x = e.clientX; grab.y = e.clientY;
    grab.trail.push([performance.now(), ...p]); if (grab.trail.length > 6) grab.trail.shift();
  });
  const drop = (e) => {
    if (!held) return;
    const t = held, now = performance.now(), old = grab.trail[0], last = grab.trail.at(-1), dt = Math.max(0.016, (last[0] - old[0]) / 1000), fresh = now - last[0] < 80;
    held = null; canvas.classList.remove("holding");
    if (fresh) { t.vx = Math.max(-26, Math.min(26, (last[1] - old[1]) / dt)); t.vy = Math.max(-26, Math.min(26, (last[2] - old[2]) / dt)); }
    if (e.type === "pointerup") choose(t.id, grab.far < 8);
  };
  canvas.addEventListener("pointerup", drop); canvas.addEventListener("pointercancel", drop);
  canvas.addEventListener("pointerleave", () => { hover = null; });
  chips.forEach((c) => c.addEventListener("click", () => choose(c.dataset.toy, true)));

  // It only runs while it can be seen.
  let seen = false, running = false, before = 0;
  function frame(ms) {
    if (!seen || document.hidden) { running = false; return; }
    const dt = Math.min(0.033, (ms - before) / 1000 || 0.016); before = ms;
    for (let i = 0; i < 2; i++) step(dt / 2, ms / 1000);
    draw(); requestAnimationFrame(frame);
  }
  function wake() { if (seen && !running && !document.hidden) { running = true; before = performance.now(); requestAnimationFrame(frame); } }
  new ResizeObserver(() => { layout(); wake(); }).observe(canvas);
  new IntersectionObserver(([e]) => { seen = e.isIntersecting; wake(); }, { rootMargin: "80px" }).observe(canvas);
  document.addEventListener("visibilitychange", wake);
  layout(); toys.forEach((t) => { t.w = [0, 2, 0]; });
})();
