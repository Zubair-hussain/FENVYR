# DTLS: Handshake timeout

A handshake that never finishes is abandoned after `handshakeTimeout`
milliseconds, and its session error is `DTLS handshake timeout`.

OpenSSL already gives up on its own, but only after twelve retransmits on a
doubling backoff capped at 60 seconds -- around eight minutes in total. Until
then the session holds its place against `maxSessions` (see
[Denial of service][]),
so handshakes that are started and abandoned can occupy an endpoint for the
cost of starting them. That needs no spoofing: the peer completes the cookie
exchange and then simply stops.

The two limits coexist and whichever comes first ends the handshake. The
retransmit schedule itself is untouched, deliberately -- compressing it to
force earlier failure would cause spurious retransmissions on exactly the
lossy links DTLS is meant for.

The timeout covers resumed and PSK handshakes as well, and stops applying once
the handshake completes; it is not an idle timeout.

A handshake can stall without either peer being at fault or aware.
DTLS discards records it cannot authenticate rather than answering them
(RFC 6347 section 4.1.2.1), so under DTLS 1.2 a mismatched pre-shared key or a
cipher list with nothing in common produces silence rather than an alert. This
timeout is what ends those.

---
Source: Node.js documentation, https://nodejs.org/api/dtls.html. Licence: MIT.
