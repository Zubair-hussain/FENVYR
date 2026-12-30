# DTLS: Session resumption

A resumed handshake skips the server's certificate, which matters more here
than it does over TCP: the `Certificate` flight is fragmented across several
datagrams, and losing any one of them costs a retransmission timeout. Measured
on loopback, a full handshake has the server send 1850 bytes in 4 packets
against 280 bytes in 3 for a resumed one.

A client reads [`session.session`][] once the session is open and passes it to
a later [`dtls.connect()`][]:

```mjs
import { connect } from 'node:dtls';

const first = connect('192.0.2.1', 5684, { ca, servername: 'device.example' });
first.onerror = console.error;
await first.opened;
const ticket = first.session;        // Buffer.
await first.close();

const second = connect('192.0.2.1', 5684, {
  ca,
  servername: 'device.example',
  session: ticket,
});
second.onerror = console.error;
await second.opened;
console.log(second.reused);          // True.
```

Under DTLS 1.3 the server sends its tickets once the handshake has completed,
so there is nothing to resume with when `opened` settles. Set
[`session.onsessionticket`][], which is called with each ticket as it arrives
under either version:

```mjs
const first = connect('192.0.2.1', 5684, {
  ca, servername: 'device.example', maxVersion: 'DTLSv1.3',
});
first.onerror = console.error;
first.onsessionticket = (ticket) => saveForLater(ticket);
await first.opened;
```

A session that the server will not accept -- expired, or issued by a different
endpoint -- is not an error. The handshake simply proceeds in full, and
[`session.reused`][] is `false`.

The cookie exchange still happens for a resumed handshake, so resumption is not
a way around the address validation described under [Denial of service][].

### Binding to the authenticated host

A session may only be resumed against the identity it was authenticated for --
the `servername`, or the host when there is none. Reusing it for anything else
throws.

This is not a convenience check. A resumed handshake does not re-send or
re-verify the peer's certificate; it inherits the authenticated identity of the
original session. Replaying a session against a different host would therefore
skip verification while appearing to succeed. For the same reason a `session`
that did not come from [`session.session`][] is rejected outright: nothing
records which identity it belongs to, so it cannot be checked.

### Resuming under `rejectUnauthorized`

A session carries the verification result it was established with, so a session
established with `rejectUnauthorized: false` cannot be resumed by a connection
that asked for a verified peer. The handshake fails:

```mjs
import { connect } from 'node:dtls';

// Connected without verifying anything.
const first = connect('192.0.2.1', 5684, { rejectUnauthorized: false });
first.onerror = console.error;
await first.opened;
console.log(first.authorized);         // False.
const ticket = first.session;
await first.close();

const second = connect('192.0.2.1', 5684, {
  rejectUnauthorized: true,
  session: ticket,
});
second.onerror = console.error;
await second.opened;                   // Rejects: verification failed.
```

The host is the same in both, so binding the session to its authenticated
identity does not cover this on its own; what differs is whether the caller
asked for the peer to be verified. Because a resumed handshake runs no
verification of its own, the recorded result is re-checked once it completes,
and a session whose peer never verified is refused wherever verification is
required. [`session.authorized`][] and [`session.authorizationError`][] report
the recorded result on a resumed session either way.

### Ticket keys

The key that encrypts session tickets is generated at random for each context,
so by default a ticket is only good for the endpoint that issued it and only
until the process restarts. Give every endpoint the same `ticketKeys` to let
tickets be resumed across a restart or a cluster:

```mjs
import { listen } from 'node:dtls';
import { randomBytes } from 'node:crypto';

const ticketKeys = randomBytes(80);    // Share this between processes.
const endpoint = listen(onsession, { cert, key, port: 5684, ticketKeys });
```

The length is OpenSSL's: a key name followed by an HMAC key and an AES key. It
differs from the 48 bytes [`tls.createServer()`][] uses, which is a layout
`node:tls` defines for itself. Supplying the wrong length throws and reports
the length expected.

Ticket keys are long-lived secrets. Anyone holding them can decrypt tickets and
recover the sessions they protect, so treat them as key material and rotate
them.

---
Source: Node.js documentation, https://nodejs.org/api/dtls.html. Licence: MIT.
