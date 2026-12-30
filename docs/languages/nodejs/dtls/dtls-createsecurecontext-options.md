# DTLS: dtls.createSecureContext([options])

* `options` {Object}
  * `alpn` {string\[]} ALPN protocols.
  * `ca` {string|Buffer|Array} CA certificates in PEM format. When omitted,
    the bundled default certificate authorities are used.
  * `cert` {string|Buffer} Certificate in PEM format.
  * `ciphers` {string} OpenSSL cipher list string. Names beginning `TLS_`
    select DTLS 1.3 cipher suites; the rest select DTLS 1.2 cipher suites.
    See [Protocol versions][].
  * `ecdhCurve` {string} Named curve or curve list for ECDH.
  * `isServer` {boolean} Build a context for a server. **Default:** `false`.
  * `key` {string|Buffer} Private key in PEM format.
  * `maxVersion` {string} Newest protocol version to offer. See
    [Protocol versions][].
  * `minVersion` {string} Oldest protocol version to accept. See
    [Protocol versions][].
  * `passphrase` {string} Passphrase for `key`, if it is encrypted.
  * `rejectUnauthorized` {boolean} Verification behaviour, as for
    [`dtls.listen()`][] and [`dtls.connect()`][].
  * `requestCert` {boolean} Request a certificate from the peer. Servers only.
  * `sessionIdContext` {string} Session id context. Servers only.
  * `sni` {Object|Function} Server Name Indication. Servers only. See
    [Server Name Indication][].
  * `psk` {Object|Function} Pre-shared keys. For a server, a map of
    identities to keys, each a {Buffer|TypedArray|DataView} or
    `{ key[, hash] }`, or a function returning one. For a client, as for
    [`dtls.connect()`][]. See [Pre-shared keys][].
  * `pskIdentityHint` {string} Identity hint to advertise, naming which key a
    client should pick. Requires `psk`. Servers only. DTLS 1.3 has no identity
    hint, so it is only sent in a DTLS 1.2 handshake.
  * `srtp` {string} SRTP profile list.
  * `ticketKeys` {Buffer} Session ticket keys, for resuming sessions across
    endpoints and restarts. Servers only. See [Session resumption][].
* Returns: {DTLSSecureContext}

Options marked "Servers only" require `isServer: true`. Passing one to a
client context throws `ERR_INVALID_ARG_VALUE`, rather than being ignored or
applied where it can have no effect.

Creates a reusable secure context. Pass it to [`dtls.listen()`][] or
[`dtls.connect()`][] as `secureContext` in place of the credential options.

A context holds a parsed certificate and key and, when `ca` is given, its own
certificate store; roughly 28 KiB in total. Building one per connection is
therefore expensive in memory rather than in time -- two thousand of them cost
about 54 MiB, against 2 MiB when a single context is shared. Clients opening
many connections should build the context once.

The peer identity checked during verification is **not** part of the context.
It is bound to each connection from `servername` (or the host), so one context
can be used against different peers and still reject the wrong certificate.

`isServer` is fixed when the context is created, because it selects the
underlying OpenSSL method. Passing a server context to [`dtls.connect()`][],
or a client context to [`dtls.listen()`][], throws.

```mjs
import { connect, createSecureContext, listen } from 'node:dtls';
import { readFileSync } from 'node:fs';

const serverContext = createSecureContext({
  cert: readFileSync('server-cert.pem'),
  key: readFileSync('server-key.pem'),
  isServer: true,
});

// One context, several endpoints.
const a = listen(onsession, { secureContext: serverContext, port: 5684 });
const b = listen(onsession, { secureContext: serverContext, port: 5685 });

const clientContext = createSecureContext({
  ca: readFileSync('ca-cert.pem'),
});

// One context, many connections, each verified against its own name.
const s1 = connect('192.0.2.1', 5684, {
  secureContext: clientContext,
  servername: 'a.example.com',
});
const s2 = connect('192.0.2.2', 5684, {
  secureContext: clientContext,
  servername: 'b.example.com',
});
```

---
Source: Node.js documentation, https://nodejs.org/api/dtls.html. Licence: MIT.
