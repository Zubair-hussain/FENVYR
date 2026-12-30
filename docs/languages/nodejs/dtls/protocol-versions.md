# DTLS: Protocol versions

DTLS 1.2 ([RFC 6347][]) and DTLS 1.3 ([RFC 9147][]) are supported. DTLS 1.0 is
not: it is deprecated by [RFC 8996][] and has no AEAD cipher suites. Each side
offers the range from `minVersion` to `maxVersion`, and the newest version both
allow is negotiated; with none in common the handshake fails with a
`protocol_version` alert. Both versions are enabled by default.

DTLS 1.3 requires OpenSSL 4.1.1 or later, which corrects defects in earlier
releases' DTLS 1.3 support that `node:dtls` depends on. The OpenSSL bundled
with Node.js meets this. A Node.js built against an older shared OpenSSL
offers only DTLS 1.2 by default, and `minVersion` or `maxVersion` set to
`'DTLSv1.3'` throws [`ERR_INVALID_ARG_VALUE`][]. `process.versions.openssl`
names the OpenSSL in use.

```mjs
import { connect, listen } from 'node:dtls';

const endpoint = listen(onsession, { cert, key, port: 5684 });

const session = connect('192.0.2.1', 5684, { ca });
session.onerror = console.error;
const { protocol } = await session.opened;   // 'DTLSv1.3'

// A peer that only speaks DTLS 1.2 is still served; to offer only that:
const legacy = connect('192.0.2.2', 5684, { ca, maxVersion: 'DTLSv1.2' });
legacy.onerror = console.error;
```

What changes under DTLS 1.3:

* A server validates the peer's address with a cookie in a
  HelloRetryRequest rather than a HelloVerifyRequest; see
  [Denial of service][].
* The server chooses the cipher suite from the first ClientHello, before the
  peer's address is validated, because the HelloRetryRequest commits to it.
  A client the server refuses at that point, for want of a common cipher
  suite or because it offered a pre-shared key identity the server does not
  know, is sent an alert, but no session is created for it. An exception
  thrown by the `psk` callback of a server without a certificate at that
  point is reported on [`endpoint.onerror`][]; see [Pre-shared keys][].
* The server issues resumption tickets after the handshake rather than during
  it, so [`session.session`][] is `undefined` when `session.opened` settles.
  Use [`session.onsessionticket`][]; see [Session resumption][].
* A missing client certificate is refused with a `certificate_required`
  alert rather than `handshake_failure`. The server sends it after the client
  has finished its side of the handshake, but a DTLS 1.3 client waits for the
  server to acknowledge that flight, so its `session.opened` still rejects.
* A wrong pre-shared key is rejected at once with a `decrypt_error` alert,
  rather than stalling; see [Pre-shared keys][]. There is no identity hint,
  and a client's `psk` callback is called when the first ClientHello is
  built, on the tick after `dtls.connect()` returns. An `onerror` handler
  set on the returned session in the same tick therefore hears of an error
  it throws, as `session.opened` does.
* [`session.send()`][] accepts at most 16383 bytes, and
  [`session.exportKeyingMaterial()`][] at most 255 hash lengths. The first
  limit is a byte lower than the protocol allows; see [Known issues][].
* DTLS 1.3 has its own cipher suites, named like TLS 1.3's. As in `node:tls`,
  the names in `ciphers` that begin `TLS_` configure them and the rest
  configure DTLS 1.2. A string without any `TLS_` names leaves the default
  DTLS 1.3 suites in place, so it does not restrict a DTLS 1.3 handshake. One
  with only `TLS_` names raises `minVersion` to `'DTLSv1.3'`, since DTLS 1.2
  would have nothing to negotiate, and throws if DTLS 1.3 is not enabled.

---
Source: Node.js documentation, https://nodejs.org/api/dtls.html. Licence: MIT.
