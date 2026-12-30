# DTLS: DTLS vs TLS

DTLS is designed for UDP transport and differs from TLS in several key ways:

* No stream guarantees: Messages may arrive out of order or be lost.
  DTLS preserves datagram semantics.
* One socket, many peers: A single UDP socket can serve multiple DTLS
  sessions. The `DTLSEndpoint` manages this multiplexing.
* Cookie exchange: DTLS servers validate a new peer's address with a cookie
  (HelloVerifyRequest in DTLS 1.2, HelloRetryRequest in DTLS 1.3) before
  committing to a handshake, to prevent denial-of-service amplification
  attacks.
* Retransmission: DTLS handles handshake retransmission internally since
  UDP does not guarantee delivery.

---
Source: Node.js documentation, https://nodejs.org/api/dtls.html. Licence: MIT.
