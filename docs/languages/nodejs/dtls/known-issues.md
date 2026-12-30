# DTLS: Known issues

The OpenSSL 4.1 bundled with Node.js has defects and limitations in its DTLS
support that affect `node:dtls`. Each is described here with what Node.js
does about it and what remains visible to an application.

### Records of 16384 bytes under DTLS 1.3

[RFC 8446][] section 5.4 allows a record to carry up to 16384 bytes of data,
followed by one byte holding its content type and optional padding. On
receiving a DTLS 1.3 record, OpenSSL checks its size against 16384 before
removing the content type byte and the padding, so a record carrying 16384
bytes of data counts as 16385 and the receiver ends the association with a
`record_overflow` alert.

[`session.send()`][] therefore accepts at most 16383 bytes under DTLS 1.3,
and 16384 under DTLS 1.2, which is not affected. This also keeps a Node.js
peer from ending the session of any other peer that uses OpenSSL. A peer of
another implementation can still send a full-length record, or pad a record
past 16384 bytes, and a Node.js session that receives one fails: its
[`session.onerror`][] is called with an error whose message includes
`record layer failure`, its `session.closed` rejects with the same error, and
the peer receives the `record_overflow` alert.

### Connection IDs

OpenSSL 4.1 does not support connection IDs ([RFC 9146][] for DTLS 1.2,
[RFC 9147][] section 9 for DTLS 1.3), and neither does `node:dtls`. A
Node.js client never offers them, and a Node.js server ignores the offer
from a client that does, so the session goes ahead without them.

Without connection IDs a session is bound to the address and port of its
peer: an endpoint finds the session a datagram belongs to by the address it
came from. If the peer's address changes during a session, for example when
a NAT rebinds an idle flow to a new port or a client moves to another
network, its datagrams no longer reach the session and what the session
sends goes to the old address. Neither side is told, so an application sees
only silence from the peer. A server drops the datagrams from the new
address, counting them in [`endpointStats.serverRejectedCount`][], and the
old session remains, counting against `maxSessions`, until it is closed or
destroyed.

The client has to connect again; [Session resumption][] makes that cheaper.
Traffic at intervals shorter than the NAT's binding timeout keeps the
binding, and so the address, from changing while a session is idle.

---
Source: Node.js documentation, https://nodejs.org/api/dtls.html. Licence: MIT.
