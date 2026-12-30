# QUIC: Class: QuicConnection

A `QuicConnection` represents the local side of a QUIC connection: its TLS
state, network path, transport parameters, statistics, and lifecycle.
Application data is carried by a session started on the connection: a
[`QuicSession`][] for raw QUIC, or an [`Http3Session`][] for HTTP/3. Each
session exposes its connection as `session.connection`.

A `QuicConnection` has no `close()` method, as graceful shutdown is defined
differently by each application protocol. Connections can be closed abruptly
instead using [`connection.destroy()`][].

### Starting a session

By default [`sessionOptions.autoStart`][] is `true`, and sessions are started
and provided automatically by both [`quic.connect()`][] and [`quic.listen()`][]
according to the ALPN protocol negotiated on the connection.

If this is set to `false`, both APIs will instead provide a [`QuicConnection`][]
and the session on top must be started manually. When doing so, a server must
start the session within the tick in which its [`quic.listen()`][] callback is
called, and a client must start one in the tick when its [`connection.opened`][]
promise resolves. A connection with no session started by then is closed with
a QUIC transport error: `CONNECTION_REFUSED` from a server, or
`APPLICATION_ERROR` from a client.

```mjs
import { connect, listen, Http3Session } from 'node:quic';

const endpoint = await listen((connection) => {
  // Servers must start the session within the tick of this callback call:
  const session = Http3Session.start(connection);
  session.onstream = handleRequest;
}, {
  alpn: ['h3'],
  autoStart: false,
  sni: { '*': { keys: [key], certs: [cert] } },
});

const connection = await connect(endpoint.address, {
  alpn: 'h3',
  autoStart: false,
  servername: 'example.com',
});

// Clients can inspect the handshake result once `opened` resolves, but must
// start a session within the same tick:
const { protocol } = await connection.opened;
if (protocol === 'h3') {
  const session = Http3Session.start(connection);
  await session.close();
}
```

Starting a session throws `ERR_INVALID_STATE` if the connection already has
one, has been destroyed, or if the local session initialization fails.

### `connection.applicationOptions`

* Type: {quic.ApplicationOptions|null}

The current application-level options for this connection. These include settings
that are specific to the negotiated application protocol (e.g. HTTP/3) and may
be negotiated separately from the transport parameters. This is `null` until a
session has been started on the connection, and after the connection is
destroyed. Read only.
You can use the callback [`http3session.onsettings`][] to be informed, when settings
from the remote arrive.

### `connection.opened`

* Type: {Promise} for an {Object}
  * `local` {net.SocketAddress} The local socket address.
  * `remote` {net.SocketAddress} The remote socket address.
  * `servername` {string} The SNI server name negotiated during the handshake.
  * `protocol` {string} The ALPN protocol negotiated during the handshake.
  * `cipher` {string} The name of the negotiated TLS cipher suite.
  * `cipherVersion` {string} The TLS protocol version of the cipher suite
    (e.g., `'TLSv1.3'`).
  * `validationErrorReason` {string} If certificate validation failed, the
    reason string. Empty string if validation succeeded.
  * `validationErrorCode` {number} If certificate validation failed, the
    error code. `0` if validation succeeded.
  * `earlyDataAttempted` {boolean} Whether 0-RTT early data was attempted.
  * `earlyDataAccepted` {boolean} Whether 0-RTT early data was accepted by
    the server.

A promise that is fulfilled once the TLS handshake completes successfully.
The resolved value contains information about the established connection
including the negotiated protocol, cipher suite, certificate validation
status, and 0-RTT early data status.

If the handshake fails or the connection is destroyed before the handshake
completes, the promise will be rejected.

### `connection.closed`

* Type: {Promise}

A promise that is fulfilled once the connection is destroyed.

### `connection.closing`

* Type: {boolean}

True if the connection is closing gracefully, after [`session.close()`][] was
called on its session, and has not yet been destroyed. Read only.

### `connection.destroy([error[, options]])`

* `error` {any}
* `options` {Object}
  * `code` {bigint|number} The error code to include in the `CONNECTION_CLOSE`
    frame sent to the peer. Must be a non-negative 62-bit unsigned varint
    (`0n <= code <= 2n ** 62n - 1n`). **Default:** `0`.
  * `type` {string} Either `'transport'` or `'application'`. **Default:**
    `'transport'`.
  * `reason` {string} An optional human-readable reason string included in
    the `CONNECTION_CLOSE` frame. Per RFC 9000, this is for diagnostic purposes
    only and should not be used for machine-readable error descriptions. If its
    UTF-8 encoding exceeds 256 bytes, it is truncated to at most 256 bytes.

Immediately destroy the connection. All streams will be destroyed and the
connection will be closed. This can be called whether or not a session has been
started on the connection.

If `error` is provided, the `connection.closed` promise rejects with it, and if
a session has been started and has an `onerror` callback set (e.g.
[`session.onerror`][]), that callback is invoked with the error before
destruction. Otherwise, `connection.closed` resolves.

If the handshake has not yet completed, the `connection.opened` promise rejects
too: with `error` if provided, or otherwise with an `ERR_INVALID_STATE` error.

If `options` is provided, the `CONNECTION_CLOSE` frame sent to the peer will
include the specified error code, type, and reason.

### `connection.destroyed`

* Type: {boolean}

True if `connection.destroy()` has been called. Read only.

### `connection.localTransportParams`

* Type: {quic.TransportParams|null}

The transport parameters advertised by the local endpoint during the handshake.
Returns `null` if the connection has been destroyed. Read only.

### `connection.endpoint`

* Type: {quic.QuicEndpoint|null}

The endpoint that created this connection. Returns `null` if the connection
has been destroyed. Read only.

### `connection.onearlyrejected`

* Type: {Function|undefined}

The callback to invoke when the server rejects 0-RTT early data. When
this fires, all streams that were opened during the 0-RTT phase have
been destroyed. The application should re-open streams if needed.
Read/write.

This callback only fires on the client side when the server rejects
the client's 0-RTT attempt. The connection falls back to 1-RTT and
continues normally.

### `connection.onpathvalidation`

* Type: {quic.OnPathValidationCallback}

The callback to invoke when the path validation is updated. Read/write.

### `connection.onsessionticket`

* Type: {quic.OnSessionTicketCallback}

The callback to invoke when a new session ticket is received. Read/write.

### `connection.onversionnegotiation`

* Type: {quic.OnVersionNegotiationCallback}

The callback to invoke when a version negotiation is initiated. Read/write.

### `connection.onhandshake`

* Type: {quic.OnHandshakeCallback}

The callback to invoke when the TLS handshake is completed. Read/write.

### `connection.onnewtoken`

* Type: {quic.OnNewTokenCallback}

The callback to invoke when a NEW\_TOKEN token is received from the server.
The token can be passed as the `token` option on a future connection to
the same server to skip address validation. Read/write.

### `connection.onkeylog`

* Type: {quic.OnKeylogCallback}

The callback to invoke when TLS key material is available. Requires
[`sessionOptions.keylog`][] to be `true`. Each invocation receives a single
line of [NSS Key Log Format][] text (including a trailing newline). This is
useful for decrypting packet captures with tools like Wireshark. Read/write.

Can also be set via the `onkeylog` option in [`quic.connect()`][] or
[`quic.listen()`][].

### `connection.onqlog`

* Type: {quic.OnQlogCallback}

The callback to invoke when qlog data is available. Requires
[`sessionOptions.qlog`][] to be `true`. The callback receives a string
chunk of [JSON-SEQ][] formatted qlog data and a boolean `fin` flag. When
`fin` is `true`, the chunk is the final qlog output for this connection and
the concatenated chunks form a complete qlog trace. Read/write.

Qlog data arrives during the connection lifecycle. The first chunk contains
the qlog header with format metadata. Subsequent chunks contain trace
events. The final chunk (with `fin` set to `true`) is emitted during
connection destruction and completes the JSON-SEQ output.

Can also be set via the `onqlog` option in [`quic.connect()`][] or
[`quic.listen()`][].

### `connection.path`

* Type: {Object|undefined}
  * `local` {net.SocketAddress}
  * `remote` {net.SocketAddress}

The local and remote socket addresses associated with the connection. Read only.

### `connection.remoteTransportParams`

* Type: {quic.TransportParams|null|undefined}

The transport parameters advertised by the remote peer during the handshake.
Returns `null` if the connection has been destroyed, `undefined` if the
handshake has not yet completed and the remote parameters are not yet
available. Read only.

### `connection.servername`

* Type: {string|boolean|null}

The SNI (Server Name Indication) host name associated with the connection. This is
`null` before the client hello is processed. Once the hello has been
processed, this is either the host name string or `false` if the handshake
had no SNI.

### `connection.alpnProtocol`

* Type: {string|null}

The negotiated ALPN protocol. This is `null` before the client hello is
processed. Once ALPN has been negotiated, this is the protocol string. ALPN
is mandatory in QUIC so this is never `false` on successful connections,
unlike `node:tls` where this is optional.

### `connection.certificate`

* Type: {crypto.X509Certificate|undefined}

The local certificate as a [`crypto.X509Certificate`][] instance. Server
connections return the certificate configured for the negotiated SNI host.
Client connections return `undefined` unless a client certificate was sent.
Returns `undefined` if the connection is destroyed.

### `connection.peerCertificate`

* Type: {crypto.X509Certificate|undefined}

The peer's certificate as a [`crypto.X509Certificate`][] instance. Returns
`undefined` if the peer did not present a certificate or the connection is
destroyed.

### `connection.ephemeralKeyInfo`

* Type: {Object|undefined}

The ephemeral key information for the connection, with properties such as
`type`, `name`, and `size`. Only available on client connections. Returns
`undefined` for server connections or if the connection is destroyed.

### `connection.stats`

* Type: {quic.QuicConnection.Stats}

Return the current statistics for the connection. Read only.

### `connection.updateKey()`

Initiate a key update for the connection.

### `connection[Symbol.asyncDispose]()`

Calls `connection.destroy()`. To close gracefully, dispose of the session
started on the connection instead.

---
Source: Node.js documentation, https://nodejs.org/api/quic.html. Licence: MIT.
