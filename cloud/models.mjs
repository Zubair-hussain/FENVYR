// The coding models people can use with a paid key. They run on Cloudflare Workers AI.
//
//   GET  /v1/account             how long the key works, and how much of this month is used
//   POST /v1/chat/completions    { model, messages, max_tokens, temperature } -> a stream
//
// Questions, code and answers are passed on and never stored or logged here.
const text = new TextEncoder(), LARGEST = 250_000;

/**
 * Dollars per million tokens, from the model's page at
 * developers.cloudflare.com/workers-ai/models on 2 January 2027. Check them before you
 * change a model: a price that is too low here means that you pay the difference.
 * `thinking` is room for what the model works out before it answers, which costs money too.
 */
export const MODELS = {
  "cloud/fast": { id: "@cf/zai-org/glm-4.7-flash", read: 0.0605, write: 0.4, thinking: 0, extra: { chat_template_kwargs: { enable_thinking: false } } },
  "cloud/balanced": { id: "@cf/deepseek-ai/deepseek-v4.1-flash-1214", read: 0.3, write: 1.2, thinking: 4000, extra: { reasoning_effort: "low" } },
  "cloud/strong": { id: "@cf/zai-org/glm-5.3", read: 1.4, write: 4.4, thinking: 6000, extra: { reasoning_effort: "low" } },
};
/** In millionths of a dollar: dollars per million tokens, times tokens. */
export const cost = (m, read, write) => Math.ceil(m.read * read + m.write * write);

const say = (status, error) => Response.json({ error }, { status, headers: { "cache-control": "no-store" } });
const WHY = {
  ended: [402, "this key has ended. Renew your plan to go on"],
  used: [402, "this month's share of your plan is used up. It starts again on the first of the month"],
  full: [503, "the cloud models have reached their limit for this month. The models on your computer still work"],
  busy: [429, "too many questions at once. Wait a moment"],
};

export const hash = async (key) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", text.encode(key)))].map((x) => x.toString(16).padStart(2, "0")).join("");
export async function meter(env, what) {
  const r = await env.METER.get(env.METER.idFromName("meter")).fetch("https://meter/", { method: "POST", body: JSON.stringify(what) });
  return r.json();
}

/** What a request asks for, or a sentence about what is wrong with it. */
function read(body) {
  let q; try { q = JSON.parse(body); } catch { return "that is not valid JSON"; }
  const m = Object.hasOwn(MODELS, q?.model ?? "") && MODELS[q.model];
  if (!m) return "there is no such model";
  if (!Array.isArray(q.messages) || !q.messages.length || q.messages.length > 100) return "messages are missing";
  const messages = [];
  for (const x of q.messages) {
    if (!["system", "user", "assistant"].includes(x?.role) || typeof x.content !== "string") return "a message is not valid";
    messages.push({ role: x.role, content: x.content });
  }
  const number = (v, low, high, usual) => Math.min(high, Math.max(low, Number.isFinite(v) ? v : usual));
  const most = Math.round(number(q.max_tokens, 1, 4000, 1000)) + m.thinking;
  const input = { ...m.extra, messages, stream: true, stream_options: { include_usage: true }, max_completion_tokens: most, temperature: number(q.temperature, 0, 1.5, 0.2) };
  if (q.response_format?.type === "json_schema") input.response_format = { type: "json_schema", json_schema: q.response_format.json_schema };
  return { m, input, most, length: messages.reduce((n, x) => n + x.content.length, 0) + JSON.stringify(input.response_format ?? "").length };
}

/** Answers a person with a key. Null means: as if this page did not exist. */
export async function customer(request, url, env, ctx) {
  const key = /^Bearer (fv_[\w-]{43})$/.exec(request.headers.get("authorization") ?? "")?.[1];
  if (!key || !env.METER) return null;
  const who = await hash(key);
  if (request.method === "GET" && url.pathname === "/v1/account") {
    const a = await meter(env, { do: "account", hash: who });
    return a.no ? null : Response.json({ until: a.until, used: a.used, models: Object.keys(MODELS) }, { headers: { "cache-control": "no-store" } });
  }
  if (request.method !== "POST" || url.pathname !== "/v1/chat/completions") return null;
  if (Number(request.headers.get("content-length") ?? 0) > LARGEST) return say(413, "that is too long for one question");
  const body = await request.text();
  if (body.length > LARGEST) return say(413, "that is too long for one question");
  const q = read(body);
  if (typeof q === "string") return say(400, q);

  // The most this answer can cost is set aside first, so many questions at once cannot pass the limit.
  const held = cost(q.m, Math.ceil(q.length / 2) + 50, q.most);
  const go = await meter(env, { do: "begin", hash: who, cost: held });
  if (go.no) return WHY[go.no] ? say(...WHY[go.no]) : null;
  let paid = false;
  const pay = (c) => { if (paid) return; paid = true; ctx.waitUntil(meter(env, { do: "end", hold: go.hold, cost: c })); };
  let from;
  try { from = (await env.AI.run(q.m.id, q.input)).getReader(); }
  catch (e) {
    pay(0);
    // The message can repeat the question, so only its kind is kept.
    console.log("model failed", q.m.id, e?.name);
    return say(503, "the model is busy. Try again in a moment");
  }

  const out = new TextDecoder(); let rest = "", usage = null, written = 0;
  /** Without numbers from the model, as after Stop, the length has to do. */
  const price = () => usage ? cost(q.m, usage.prompt_tokens ?? 0, usage.completion_tokens ?? 0) : Math.min(held, cost(q.m, q.length / 3, written / 3));
  const line = (l) => {
    if (!l.startsWith("data:")) return "";
    let v; try { v = JSON.parse(l.slice(5)); } catch { return ""; }
    if (v.usage) usage = v.usage;
    const d = v.choices?.[0]?.delta ?? {}, t = d.content ?? (typeof v.response === "string" ? v.response : "");
    const thought = d.reasoning_content ?? d.reasoning ?? "";
    written += t.length + thought.length;
    // Thinking is not shown. A sign of life keeps the connection open and lets Stop work.
    return t ? `data: ${JSON.stringify({ choices: [{ delta: { content: t } }] })}\n\n` : thought ? ": thinking\n\n" : "";
  };
  const stream = new ReadableStream({
    async pull(to) {
      try {
        for (;;) {
          const { value, done } = await from.read();
          rest += done ? out.decode() + "\n" : out.decode(value, { stream: true });
          const lines = rest.split("\n"); rest = lines.pop();
          const ready = lines.map(line).join("");
          if (ready) to.enqueue(text.encode(ready));
          if (done) { to.enqueue(text.encode(`data: ${JSON.stringify({ usage })}\n\ndata: [DONE]\n\n`)); pay(price()); to.close(); return; }
          if (ready) return;
        }
      } catch { pay(price()); to.enqueue(text.encode(`data: {"error":"the model stopped in the middle of an answer"}\n\n`)); to.close(); }
    },
    async cancel() { pay(price()); await from.cancel().catch(() => {}); },
  });
  return new Response(stream, { headers: { "content-type": "text/event-stream", "cache-control": "no-store" } });
}
