// Counts what every key has used, in millionths of a dollar. There is one Meter for the
// whole service, so two questions at the same time can never pass a limit together.
// It knows a key only by its hash: whoever reads this storage cannot use the keys.
const DAY = 86_400_000, AT_ONCE = 2, A_MINUTE = 30, LOST = 15 * 60_000;
const month = (now) => new Date(now).toISOString().slice(0, 7);
const dollars = (v, usual) => Math.round((Number.isFinite(Number(v)) && Number(v) > 0 ? Number(v) : usual) * 1e6);

export class Meter {
  constructor(state, env) { this.store = state.storage; this.env = env; this.last = Promise.resolve(); this.now = () => Date.now(); }

  async fetch(request) {
    const q = await request.json(), does = { account: this.account, begin: this.begin, end: this.end, make: this.make, list: this.list, change: this.change }[q.do];
    if (!does) return new Response(null, { status: 400 });
    // One after the other.
    const turn = this.last.then(() => does.call(this, q)); this.last = turn.catch(() => {});
    return Response.json(await turn);
  }

  async key(hash) {
    const k = await this.store.get("key:" + hash), m = month(this.now());
    return k && k.month !== m ? { ...k, month: m, spent: 0 } : k;
  }
  async all() {
    const a = (await this.store.get("all")) ?? { spent: 0, holds: {} }, m = month(this.now());
    if (a.month !== m) { a.month = m; a.spent = 0; }
    // An answer that never reported back is counted in full.
    for (const [id, h] of Object.entries(a.holds)) if (this.now() - h.at > LOST) await this.settle(a, id, h.cost);
    return a;
  }
  async settle(a, id, cost) {
    const h = a.holds[id]; if (!h) return;
    delete a.holds[id]; a.spent += cost;
    const k = await this.key(h.hash); if (k) { k.spent += cost; await this.store.put("key:" + h.hash, k); }
    await this.store.put("all", a);
  }

  async account({ hash }) {
    const k = await this.key(hash); if (!k || k.off) return { no: "unknown" };
    return { until: new Date(k.until).toISOString(), used: Math.min(100, Math.round(k.spent / k.most * 100)) };
  }
  async begin({ hash, cost }) {
    if (!(await this.store.get("key:" + hash))) return { no: "unknown" };
    const a = await this.all(), k = await this.key(hash), now = this.now();
    if (k.off) return { no: "unknown" };
    if (k.until < now) return { no: "ended" };
    const sum = (l) => l.reduce((n, h) => n + h.cost, 0), holds = Object.values(a.holds), mine = holds.filter((h) => h.hash === hash);
    const minute = Math.floor(now / 60_000); if (k.minute !== minute) { k.minute = minute; k.count = 0; }
    if (mine.length >= AT_ONCE || k.count >= A_MINUTE) return { no: "busy" };
    if (k.spent + sum(mine) + cost > k.most) return { no: "used" };
    if (a.spent + sum(holds) + cost > dollars(this.env.DOLLARS_A_MONTH_ALL, 20)) return { no: "full" };
    const hold = crypto.randomUUID(); k.count++; a.holds[hold] = { hash, cost, at: now };
    await this.store.put("key:" + hash, k); await this.store.put("all", a);
    return { hold };
  }
  async end({ hold, cost }) { await this.settle(await this.all(), hold, Math.max(0, Math.ceil(cost) || 0)); return {}; }

  // Only the owner gets here, through the gate.
  async make({ hash, name, days, most }) {
    const k = { id: hash.slice(0, 8), name: String(name ?? "").slice(0, 80), until: this.now() + (Number(days) > 0 ? Number(days) : 30) * DAY, most: dollars(most ?? this.env.DOLLARS_A_MONTH_EACH, 10), month: month(this.now()), spent: 0 };
    await this.store.put("key:" + hash, k); return this.show(k);
  }
  show(k) { return { id: k.id, name: k.name, until: new Date(k.until).toISOString().slice(0, 10), off: !!k.off, spent: k.spent / 1e6, most: k.most / 1e6 }; }
  async list() {
    const a = await this.all(), keys = [];
    for (const n of (await this.store.list({ prefix: "key:" })).keys()) keys.push(this.show(await this.key(n.slice(4))));
    return { month: a.month, spent: a.spent / 1e6, most: dollars(this.env.DOLLARS_A_MONTH_ALL, 20) / 1e6, keys };
  }
  async change({ id, off, days }) {
    for (const n of (await this.store.list({ prefix: "key:" })).keys()) {
      const k = await this.key(n.slice(4)); if (k.id !== id) continue;
      if (typeof off === "boolean") k.off = off;
      if (Number(days) > 0) k.until = Math.max(k.until, this.now()) + Number(days) * DAY;
      await this.store.put(n, k); return this.show(k);
    }
    return { no: "unknown" };
  }
}
