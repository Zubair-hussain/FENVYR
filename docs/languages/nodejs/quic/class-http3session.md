# QUIC: Class: Http3Session

An HTTP/3 session, started on a [`QuicConnection`][]. HTTP/3 interprets the
data on the connection's streams and exposes APIs to allow you to use HTTP/3
over QUIC. The streams that this session exposes are still `QuicStream`
instances, but they gain HTTP/3 APIs, functionality, and semantics from the
application.

The HTTP/3 session API exposes the HTTP/3 session details: the settings,
statistics, and HTTP/3-level events. The connection details underneath (e.g.
the TLS identity and negotiated ALPN, paths, transport parameters, and key
updates) are on the QUIC connection, accessible as
[`http3session.connection`][].

### `Http3Session.start(connection[, options])`

* `connection` {quic.QuicConnection} The connection to start HTTP/3 on.
* `options` {Object}
  * `settings` {quic.ApplicationOptions} The HTTP/3 settings to use.
    Defaults apply to anything left out.
  * `ongoaway` {Function} See [`http3session.ongoaway`][].
  * `onorigin` {Function} See [`http3session.onorigin`][].
  * `onsettings` {Function} See [`http3session.onsettings`][].
* Returns: {quic.Http3Session}

Starts HTTP/3 on a connection that has no session yet. See
[Starting a session][].

### `Http3Session` members forwarded to the connection

Each of the following behaves exactly as the member of the same name on the
underlying [`QuicConnection`][]: `closed`, `closing`, `destroy()`,
`destroyed`, `opened`, and `stats`.

The datagram members `sendDatagram()`, `ondatagram`, `ondatagramstatus`,
`maxDatagramSize`, and `maxPendingDatagrams` behave as on a [`QuicSession`][].

Any callback set through the `Http3Session` - `onerror` and the
HTTP/3-specific ones below - is invoked with the `Http3Session` as `this`.

### `http3session.onerror`

* Type: {Function|undefined}

The HTTP/3 session's error handler, invoked with the error the session is
destroyed with. It behaves as [`session.onerror`][]. Read/write.

### `http3session.close([options])`

* `options` {Object} The same options as [`session.close()`][].
* Returns: {Promise}

Initiates a graceful shutdown of the HTTP/3 session, sending a `GOAWAY` frame to
the peer. Requests already in progress are allowed to complete, but no new ones
can be started. Once they have all finished, the connection is closed. The
returned promise behaves as for [`session.close()`][].

### `http3session.createBidirectionalStream([options])`

* Returns: {quic.QuicStream}

Opens an HTTP/3 request stream. Takes the same options as
[`session.createBidirectionalStream()`][].

HTTP/3 has no server-initiated request streams, so calling this on a server
session throws `ERR_INVALID_STATE`.

### `http3session.ongoaway`

* Type: {Function}

The callback to invoke when the peer sends an HTTP/3 GOAWAY frame,
indicating it is initiating a graceful shutdown. The callback receives
`(lastStreamId)` where `lastStreamId` is a `{bigint}`:

* When `lastStreamId` is `-1n`, the peer sent a shutdown notice (intent
  to close) without specifying a stream boundary. All existing streams
  may still be processed.
* When `lastStreamId` is `>= 0n`, it is the highest stream ID the peer
  may have processed. Streams with IDs above this value were NOT
  processed and can be safely retried on a new connection.

After GOAWAY is received, `http3session.createBidirectionalStream()` will
throw `ERR_INVALID_STATE`. Existing streams continue until they
complete or the session closes. Read/write.

### `http3session.onorigin`

* Type: {quic.OnOriginCallback}

The callback to invoke when an ORIGIN frame (RFC 9412) is received from
the server, indicating which origins the server is authoritative for.
Read/write.

At most 256 origins, totaling at most 64 KiB, are kept from a single ORIGIN
frame. Any further origins in the frame are ignored. Origins are only collected
while a callback is set.

### `http3session.onstream`

* Type: {Function}

Called as `onstream(stream)` with each request stream the client opens.
HTTP/3 has no server-initiated requests, so this is never called on a client
session. See [`session.onstream`][]. Read/write.

### `http3session.onsettings`

* Type: {quic.OnApplicationCallback}

The callback to invoke when the peer's HTTP/3 SETTINGS arrive, which may be
after the session opens. See [`http3session.settings`][]. Read/write.

### `http3session.connection`

* Type: {quic.QuicConnection}

The QUIC connection on which this HTTP/3 session is running.

### `http3session.settings`

* Type: {quic.ApplicationOptions|null}

The HTTP/3 settings in effect, including any update received from the peer's
SETTINGS frame, which may arrive after the session opens. `null` once the
session is destroyed. Read only.

---
Source: Node.js documentation, https://nodejs.org/api/quic.html. Licence: MIT.
