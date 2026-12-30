# DNS: dns.resolveCname(hostname, callback)

* `hostname` {string}
* `callback` {Function}
  * `err` {Error}
  * `addresses` {string\[]}

Uses the DNS protocol to resolve `CNAME` records for the `hostname`. The
`addresses` argument passed to the `callback` function
will contain an array of canonical name records available for the `hostname`
(e.g. `['bar.example.com']`).

---
Source: Node.js documentation, https://nodejs.org/api/dns.html. Licence: MIT.
