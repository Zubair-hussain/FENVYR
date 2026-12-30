# DNS: dns.resolveTlsa(hostname, callback)

* `hostname` {string}
* `callback` {Function}
  * `err` {Error}
  * `records` {Object\[]}

Uses the DNS protocol to resolve certificate associations (`TLSA` records) for
the `hostname`. The `records` argument passed to the `callback` function is an
array of objects with these properties:

* `certUsage`
* `selector`
* `match`
* `data`

```js
({
  certUsage: 3,
  selector: 1,
  match: 1,
  data: [ArrayBuffer],
});
```

---
Source: Node.js documentation, https://nodejs.org/api/dns.html. Licence: MIT.
