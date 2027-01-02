# Run the service

[Documentation](../README.md) · Cloud models

For the owner. The service is in [`cloud/`](https://github.com/Zubair-hussain/FENVYR/blob/main/cloud) and runs on Cloudflare Workers.

```
npx wrangler deploy --config cloud/wrangler.toml
npx wrangler secret put GATE_SECRET --config cloud/wrangler.toml
node cloud/keys.mjs https://fenvyr-gate.NAME.workers.dev new "Name of the customer"
```

`cloud/balanced` and `cloud/strong` need the Workers Paid plan. Cloudflare allows an account on standard billing [20 questions a minute](https://developers.cloudflare.com/workers-ai/platform/limits/) for models of that kind, for all customers together.

`DOLLARS_A_MONTH_EACH` and `DOLLARS_A_MONTH_ALL` in `cloud/wrangler.toml` are the most that the models may cost in a month, for one key and for all of them. What a question can cost is set aside before it is asked, so the limits also hold for many questions at once. Before you change a model in `cloud/models.mjs`, check its price on Cloudflare's page.

`node cloud/keys.mjs URL` lists the keys and what each has used. `renew ID` adds 30 days and `off ID` ends a key. Payments are not connected yet: you make a key by hand after someone has paid.

```
node --test cloud/gate.test.mjs cloud/models.test.mjs
```

[Source of this page: docs/CLOUD.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/CLOUD.md)
