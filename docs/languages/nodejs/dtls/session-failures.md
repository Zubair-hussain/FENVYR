# DTLS: Session failures

A session fails when its handshake fails, or when it fails after the
handshake, for example on a fatal alert from its peer or on a record it
cannot accept. A failed session is destroyed, and its error is reported in
three places:

* [`session.onerror`][] is called with it.
* `session.opened` rejects with it, if the handshake had not completed.
* `session.closed` rejects with it, whether or not the handshake had
  completed. It resolves only when the session ends without an error: by
  [`session.close()`][], a `close_notify` from its peer, its endpoint
  closing, or [`session.destroy()`][] called without one.

`session.opened` also rejects, with `ERR_INVALID_STATE`, when the session is
closed or destroyed before its handshake completes. That includes a server
session whose handshake is still in progress when its endpoint is closed.
[`session.destroy()`][] called with an error, and [`endpoint.destroy()`][]
called with one, reject `session.closed` with that error, and
`session.opened` too if the handshake had not completed.

A failure is handled if either of these is true:

* `session.onerror` is set to a function. That marks both promises as
  handled, so an application that handles failures there does not also have
  to observe them.
* The promise for the phase the failure happened in is observed:
  `session.opened` for a failure during the handshake, `session.closed` for
  one after it. During the handshake `session.closed` still rejects, but is
  marked as handled, so awaiting `session.opened` alone is enough.

Otherwise the rejection is an unhandled rejection, reported as the
[`--unhandled-rejections`][] mode says, which by default ends the process.
Unlike `node:quic`, which treats every rejection of these promises as
handled, `node:dtls` does not lose a failure that nothing handles.

A session that the application closes before its handshake completes has not
failed: `session.opened` rejects with `ERR_INVALID_STATE`, but is marked as
handled. That covers [`session.close()`][] and [`endpoint.close()`][], and
[`session.destroy()`][] and [`endpoint.destroy()`][] called without an error.

A remote peer can make a server session fail at will: by sending an alert, a
certificate the server rejects, a pre-shared key identity it does not know,
or by abandoning the handshake. A server should therefore set `onerror` on
every session in its [`dtls.listen()`][] callback, before returning from it,
or observe `session.opened` and, once that resolves, `session.closed`.
Otherwise a single misbehaving client can end the process.

The same applies to an endpoint: `endpoint.closed` rejects with the error
passed to [`endpoint.destroy()`][], and setting [`endpoint.onerror`][] to a
function marks it as handled.

```mjs
import { connect, listen } from 'node:dtls';
import { readFileSync } from 'node:fs';

const endpoint = listen((session) => {
  // Marks session.opened and session.closed as handled.
  session.onerror = (error) => {
    console.error('Session from', session.remoteAddress, 'failed:', error);
  };
}, {
  cert: readFileSync('server-cert.pem'),
  key: readFileSync('server-key.pem'),
  port: 4433,
});

const session = connect('127.0.0.1', 4433, {
  ca: [readFileSync('ca-cert.pem')],
});
try {
  await session.opened;
  // ...
  await session.close();
} catch (error) {
  // A failed handshake rejects opened, and this handles it. Once opened has
  // resolved, a failure rejects closed instead, and close() returns closed.
  console.error('Connection failed:', error);
}
```

---
Source: Node.js documentation, https://nodejs.org/api/dtls.html. Licence: MIT.
