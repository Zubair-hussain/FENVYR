# DTLS: Class: DTLSEndpoint

Manages a UDP socket and multiplexes DTLS sessions.

### `endpoint.address`

* Returns: {Object} `{ address, family, port }`

The local address the endpoint is bound to.

### `endpoint.stats`

* Type: {DTLSEndpoint.Stats}

The statistics collected for this endpoint. Read only. The stats object is
live and updated as data flows through the endpoint.

### `endpoint.busy`

* {boolean}

When `true`, the endpoint rejects new incoming connections. Can be set
to implement backpressure.

### `endpoint.close()`

* Returns: {Promise} Resolves when the endpoint is fully closed.

Gracefully closes the endpoint. All active sessions are closed with
`close_notify` alerts before the UDP socket is released. A session whose
handshake had not completed rejects `session.opened` with
`ERR_INVALID_STATE`, which is marked as handled. See [Session failures][].

### `endpoint.destroy([error])`

* `error` {Error}

Immediately destroys the endpoint without sending `close_notify` alerts. Its
sessions are destroyed too. When `error` is given, `endpoint.closed` rejects
with it, as do the `closed` promise of each of those sessions and the
`opened` promise of any whose handshake had not completed. For a session,
only `opened` is reported as an unhandled rejection if its handshake had not
completed, and `closed` if it had, unless [`session.onerror`][] is set or that
promise is observed. `endpoint.closed` is reported unless
[`endpoint.onerror`][] is set or it is observed. See [Session failures][].

### `endpoint.destroyed`

* {boolean} True once the endpoint has been destroyed.

### `endpoint.closed`

* {Promise} Resolves when the endpoint has fully closed, or rejects with the
  error passed to [`endpoint.destroy()`][].

Unless [`endpoint.onerror`][] is set, a rejection that nothing awaits or
catches is an unhandled rejection. See [Session failures][].

### `endpoint[Symbol.asyncDispose]()`

Equivalent to calling `endpoint.close()`.

### `endpoint.onerror`

* {Function}
  * `error` {Error}

Set to receive errors that belong to the endpoint rather than to any one
session. Neither closes the endpoint. They are:

* A failure reported by the UDP socket while receiving.
* An exception thrown by the `psk` callback of a server without a
  certificate for a DTLS 1.3 client whose address has not yet been
  validated. Such a server asks the callback about the client's opening
  ClientHello, before there is a session to report to (see
  [Pre-shared keys][]), so the exception is passed here, as thrown, and the
  client is refused. A peer that has not proven its address can cause this
  once for each ClientHello it sends, so the handler should be cheap.

Without a handler these errors are discarded.

Setting the handler to a function also marks [`endpoint.closed`][] as
handled, so a rejection from [`endpoint.destroy()`][] that nothing observes
is not reported as an unhandled rejection. Removing the handler later does not
undo that.

---
Source: Node.js documentation, https://nodejs.org/api/dtls.html. Licence: MIT.
