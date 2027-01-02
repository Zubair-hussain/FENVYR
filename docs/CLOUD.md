# Cloud models

Three stronger coding models that run on a server instead of your computer. They need a paid key and the internet, and no download. Without a key nothing changes: Fenvyr uses the models on your computer and sends nothing.

| Name | Model | For |
|---|---|---|
| `cloud/fast` | GLM 4.7 Flash | Quick answers. Uses the least of your plan |
| `cloud/balanced` | DeepSeek V4.1 Flash | Everyday coding |
| `cloud/strong` | GLM 5.3 | Hard problems. Uses the most of your plan |

They have not been measured with [FenvyrBench](BENCHMARKS.md) yet, so there is no number here that says how much better they repair code.

## Use them

In the app window, open the model menu and choose **Stronger models in the cloud**. In a terminal:

```powershell
fenvyr cloud connect ADDRESS
```

It asks for the key, so the key does not end up in your terminal's history. Then choose a model in the menu, with `/model cloud/strong`, or with `--model cloud/strong`. **Auto** keeps using the models on your computer. Only when none is installed does it use `cloud/balanced`.

`fenvyr cloud` shows how much of this month is used and until when the key works. `fenvyr cloud off` removes the key.

## What leaves your computer

- Your question, and the parts of files that Fenvyr would show to a model on your computer. Nothing is sent in the background.
- Passwords and keys found in that text are replaced by a name such as `FENVYR_HIDDEN_0_`, and put back into the answer on your computer. This finds the usual forms, not every one.
- Every question is listed on the Watchdog page with its size, without its text.
- The service passes questions on and does not store or log them. Cloudflare, which runs the models, [says](https://developers.cloudflare.com/workers-ai/platform/data-usage/) that it does not keep them after answering and does not train models with them.
- The service keeps the name the owner gave your key, when it ends, and how much was used. It keeps the key itself only as a hash.

The key is in `~/.fenvyr/cloud.json`.

## Run the service

For the owner. The service is in [`cloud/`](../cloud) and runs on Cloudflare Workers.

```powershell
npx wrangler deploy --config cloud/wrangler.toml
npx wrangler secret put GATE_SECRET --config cloud/wrangler.toml
node cloud/keys.mjs https://fenvyr-gate.NAME.workers.dev new "Name of the customer"
```

`cloud/balanced` and `cloud/strong` need the Workers Paid plan. Cloudflare allows an account on standard billing [20 questions a minute](https://developers.cloudflare.com/workers-ai/platform/limits/) for models of that kind, for all customers together.

`DOLLARS_A_MONTH_EACH` and `DOLLARS_A_MONTH_ALL` in `cloud/wrangler.toml` are the most that the models may cost in a month, for one key and for all of them. What a question can cost is set aside before it is asked, so the limits also hold for many questions at once. Before you change a model in `cloud/models.mjs`, check its price on Cloudflare's page.

`node cloud/keys.mjs URL` lists the keys and what each has used. `renew ID` adds 30 days and `off ID` ends a key. Payments are not connected yet: you make a key by hand after someone has paid.

```powershell
node --test cloud/gate.test.mjs cloud/models.test.mjs
```
