# DTLS: Pre-shared keys

DTLS can authenticate with a key both peers already hold instead of a
certificate (RFC 4279). This is how it is usually deployed to constrained
devices, which frequently have no certificate at all.

A server gives the identities it accepts; a client gives the one it is. No
certificate is needed on either side:

```mjs
import { connect, listen } from 'node:dtls';

const endpoint = listen(onsession, {
  port: 5684,
  psk: { 'device-42': deviceKey },
});

const client = connect('192.0.2.1', 5684, {
  psk: { identity: 'device-42', key: deviceKey },
});
```

Either side may pass a function instead, for keys that are looked up or
derived rather than known up front. A server's is called with the identity the
client offered and returns the key, or nothing to refuse it. A client's is
called with the server's identity hint, if it sent one, and returns
`{ identity, key }`, with a `hash` if it has one (see [PSK hash][]). A DTLS 1.3
client offers its key in its first message, before the server has said
anything, so there the callback is called without a hint, once for each
ClientHello it sends:

```mjs
listen(onsession, {
  port: 5684,
  psk: (identity) => deriveKey(masterSecret, identity),
});
```

The callback runs during the handshake and must return synchronously, so it
cannot consult a database. Where both are given, the map is checked first and
the callback is only reached when the map has no answer -- a configuration
using only the map never runs JavaScript inside the handshake.

Under DTLS 1.3 a server's callback is called once per handshake, and when
depends on whether the server has a certificate. A DTLS 1.3 client offers its
key in its first ClientHello, which the server answers with the cookie that
validates the client's address (see [Denial of service][]). Anyone who can
reach the port can send that ClientHello, from any address they claim.

* A server with a certificate does not call the callback for it. It answers
  with the cookie without the key, and calls the callback for the ClientHello
  that returns the cookie, from a client known to receive at its address.
  The one exception is a client that sends no signature algorithm the
  certificate can be used with, as a client that only wants the pre-shared
  key need not: the server cannot answer that client without the key, and
  calls the callback for its first ClientHello as a server without a
  certificate does.
* A server without a certificate cannot answer the first ClientHello without
  the key, so it calls the callback for it, before the client's address is
  validated, and keeps the answer for the second. Of the identities a
  ClientHello offers, it asks about the first alone, not counting the ticket
  of a session the client also offers to resume: a client that has not
  validated its address can make the server run the callback once per
  datagram it sends, and no more. Keep such a callback cheap, or use the map.

An exception thrown by the callback fails that handshake and is reported to
the session's error handler. It does not reach the process as an uncaught
exception. A server's callback that returns an object without a usable `key`
or `hash` is reported the same way, as a `TypeError`; anything else that is not
a key, such as `undefined`, refuses the identity.

### PSK hash

Under DTLS 1.3 a pre-shared key is bound to one hash, and can only be used with
cipher suites using it (RFC 8446 section 4.2.11). A key that does not say is
bound to SHA-256, which is what RFC 8446 specifies for an external key without
one. A key bound to SHA-384 says so, and both sides must agree:

```mjs
listen(onsession, {
  port: 5684,
  psk: { 'device-42': { key: deviceKey, hash: 'sha384' } },
});

connect('192.0.2.1', 5684, {
  psk: { identity: 'device-42', key: deviceKey, hash: 'sha384' },
});
```

In a server's map a key is given either as itself or as `{ key, hash }`, and a
server's callback may return either. A client gives `hash` beside `identity`
and `key`, in the option or in what its callback returns. `hash` is
`'sha256'` or `'sha384'`, the two hashes DTLS 1.3 cipher suites use.

A server looks the client's identity up before it chooses a cipher suite, and
when it finds a key it chooses among the suites of that key's hash the client
offered. A server with a certificate and a callback does not know the key yet
when it chooses (see [Pre-shared keys][]), and chooses by the hash of the
proof of the key the client sent with it, which is the hash the client's key
is bound to. This holds when the server also has a certificate, which would
otherwise take the client's first suite. A client that offers no suite of the
key's hash is not refused at that point, but the key is not used; a server
with a certificate may still complete the handshake with it.

A key the two sides bind to different hashes cannot be used. If the client
offered a suite of the server's hash, which a client with a callback does, the
server checks the client's proof of the key against that hash and fails the
handshake with a `decode_error` alert, even if it has a certificate. If the
client offered none, or the server's key came from a callback on a server
with a certificate, the key is ignored as described above.

DTLS 1.2 binds a key to no hash: its PSK cipher suites each carry their own.
The hash is accepted and ignored there, so one configuration serves both
versions.

### Cipher suites

The default DTLS 1.2 cipher list excludes PSK, so giving `psk` without `ciphers`
enables the PSK suites. DTLS 1.3 needs no special suites for PSK, but a key can
only be used with suites of its hash (see [PSK hash][]), so a client given
`psk` without `ciphers` offers only those: `TLS_AES_128_GCM_SHA256` and
`TLS_CHACHA20_POLY1305_SHA256` for a SHA-256 key, `TLS_AES_256_GCM_SHA384` for
a SHA-384 key. A client with a `psk` callback does not know the hash until the
callback has run, which is after its suites have been sent, so it offers all
three, the SHA-256 suites first. Supplying `ciphers` disables all of this and
uses exactly what was asked for.

A server chooses a suite of the hash of the client's key whatever order the
client lists its suites in, so a client from another implementation that
prefers a SHA-384 suite is still served with a SHA-256 key. A server from
another implementation may not: one holding a certificate can take the
client's first suite and commit to it in the HelloRetryRequest. A client does
not offer a key of another hash in its second ClientHello, and the server may
then go on with its certificate. Against such a server a client with a
callback can use SHA-256 keys, which match its first suites, but needs
`ciphers` for a SHA-384 key.

A server keeps the certificate suites as well, since it may serve both kinds
of client on one port. A client does not: a client that configured a
pre-shared key and no CA wants the key, and leaving the certificate suites
enabled would let a server choose one, failing the handshake while verifying a
certificate the caller never meant to rely on.

Forward-secret PSK key exchanges are preferred over plain PSK of the same
strength. Plain PSK derives its keys from the shared secret alone, so anyone
who later learns that key can decrypt traffic they recorded earlier. `RSA-PSK`
is excluded: it needs a certificate and adds no forward secrecy.

CoAP requires `TLS_PSK_WITH_AES_128_CCM_8` (RFC 7252), whose 64-bit
authentication tag OpenSSL rejects at security level 1 and above. Node.js
default is above it, so that suite has to be asked for explicitly and with the
security level lowered:

```mjs
listen(onsession, { port: 5684, psk, ciphers: 'PSK-AES128-CCM8@SECLEVEL=0' });
```

### Failure modes

Under DTLS 1.3 a wrong key fails the handshake straight away with a
`decrypt_error` alert, because the client proves it holds the key in its
ClientHello. What follows describes DTLS 1.2.

A wrong key does not produce an error. The identity only names the key, so the
handshake proceeds and the two sides derive different secrets; the first
record that fails authentication is then discarded rather than answered, since
DTLS discards invalid records instead of replying to them (RFC 6347 section
4.1.2.1). Neither peer is told anything and both retransmit.

A cipher list with nothing in common behaves the same way, which is what makes
the `CCM8` case above present as a stall rather than a rejection. Both are
ended by [`handshakeTimeout`][], after 60 seconds by default.

An identity the server does not recognise is refused outright, and the client
sees the handshake fail.

---
Source: Node.js documentation, https://nodejs.org/api/dtls.html. Licence: MIT.
