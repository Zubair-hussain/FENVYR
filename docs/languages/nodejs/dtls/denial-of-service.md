# DTLS: Denial of service

A server does not commit to a handshake, or announce a session, until the peer
has returned a cookie from the address it claims to be sending from. With only
DTLS 1.2 enabled this is stateless: nothing is kept for a peer until its
cookie comes back. With DTLS 1.3 enabled the server keeps a small pending
handshake for each new peer while the exchange completes, because a DTLS 1.3
ClientHello often spans several datagrams and the second ClientHello cannot be
verified without it. Pending handshakes are not visible to JavaScript and do
not count against `maxSessions`; at most 1024 are kept, the oldest giving way
to a new one, and each expires after 10 seconds. Nothing is sent to a peer
that has not completed the exchange except replies to datagrams it sent, each
smaller than what it answers.

Cookie exchange proves a peer can receive at its claimed address, but it does
not limit how many sessions that peer may then establish, and each session
holds a TLS state machine, two buffers and a timer. `maxSessions` bounds the
total; `maxSessionsPerHost` is what prevents one peer from taking all of it.
A peer refused by either cap is answered with silence rather than an alert,
because replying to an address that has not completed cookie exchange would
create an amplification vector; a legitimate client retransmits and is
admitted once there is room. Refusals are counted by
[`endpointStats.serverRefusedCount`][].

Deployments serving many clients behind a single NAT may need to raise
`maxSessionsPerHost`.

---
Source: Node.js documentation, https://nodejs.org/api/dtls.html. Licence: MIT.
