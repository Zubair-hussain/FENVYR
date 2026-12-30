# QUIC: Types

### type: `ApplicationOptions`

* Type: {Object}

The application specific options, configured for HTTP/3 with
[`Http3Session.start()`][].

#### `applicationOptions.maxHeaderPairs`

* Type: {bigint|number}

Maximum number of header name-value pairs accepted per header block.
Headers beyond this limit are silently dropped. **Default:** `128`

#### `applicationOptions.maxHeaderLength`

* Type: {bigint|number}

Maximum total byte length of all header names and values combined per header
block. Headers that would push the total over this limit are silently
dropped. **Default:** `8192`

#### `applicationOptions.maxFieldSectionSize`

* Type: {bigint|number}

Maximum size of a compressed header field section (QPACK). `0` means
unlimited. **Default:** `0`

#### `applicationOptions.qpackMaxDTableCapacity`

* Type: {bigint|number}

QPACK dynamic table capacity in bytes. Set to `0` to disable the dynamic
table. **Default:** `4096`

#### `applicationOptions.qpackEncoderMaxDTableCapacity`

* Type: {bigint|number}

QPACK encoder maximum dynamic table capacity. **Default:** `4096`

#### `applicationOptions.qpackBlockedStreams`

* Type: {bigint|number}

Maximum number of streams that can e blocked waiting for QPACK dynamic table
updates. **Default:** `100`

#### `applicationOptions.enableConnectProtocol`

* Type: {boolean}

Enable the extended CONNECT protocol (RFC 9220). **Default:** `false`

#### `applicationOptions.enableDatagrams`

* Type: {boolean}

Enable HTTP/3 datagrams (RFC 9297). **Default:** `false`

### Type: `EndpointOptions`

* Type: {Object}

The endpoint configuration options passed when constructing a new `QuicEndpoint` instance.

#### `endpointOptions.address`

* Type: {net.SocketAddress | string} The local UDP address and port the endpoint should bind to.

If not specified the endpoint will bind to IPv4 `localhost` on a random port.

#### `endpointOptions.blockList`

* Type: {net.BlockList}

An optional [`net.BlockList`][] instance for filtering incoming packets by
source address. When configured, every received UDP packet is checked against
the block list before any QUIC processing occurs, minimizing resource
expenditure on blocked sources. The block list is evaluated live — rules
added to the `BlockList` object after the endpoint is created take effect
immediately.

See [`endpointOptions.blockListPolicy`][] for how matches are interpreted.

#### `endpointOptions.blockListPolicy`

* Type: {string} One of `'deny'` or `'allow'`.
* **Default:** `'deny'`

Controls how the [`endpointOptions.blockList`][] is interpreted:

* `'deny'` — Packets from addresses matching the block list are dropped.
  All other addresses are accepted. This is the typical blocklist mode.
* `'allow'` — Only packets from addresses matching the block list are
  accepted. All other addresses are dropped. This is an allowlist mode
  for restricting access to known clients.

If no block list is configured, this option has no effect.

#### `endpointOptions.blockReflectionPorts`

* Type: {boolean}
* **Default:** `true`

When `true`, packets from the source ports of UDP services that are commonly
abused for reflection attacks are dropped instead of being answered or creating
a new session. The ports are 0, 17 (Quote of the Day), 19 (Chargen), 53 (DNS),
111 (Portmap), 123 (NTP), 137 and 138 (NetBIOS), 161 (SNMP), 389 (CLDAP),
500 (IKE), 1900 (SSDP), 3702 (WS-Discovery), 5353 (mDNS), 5355 (LLMNR) and
11211 (memcached). A packet with a spoofed source address could otherwise make
the endpoint send a response to one of those services
([RFC 9308 Section 8.1][]). Packets for existing sessions are not affected.
Dropped packets are counted in [`endpointStats.reflectionPacketsBlocked`][].

QUIC clients should not send from these ports, but a small number of
legitimate clients may still do so: some client implementations can pick one
of these ports, and NAT devices, including carrier-grade NAT, can remap a
client's source port to one of them. Such clients cannot connect while this
option is enabled. If [`endpointStats.reflectionPacketsBlocked`][] grows while
the endpoint is not under attack, consider setting this option to `false`.

#### `endpointOptions.addressLRUSize`

* Type: {bigint|number}

The endpoint maintains two internal caches: one of validated socket addresses,
and one of per-host rate limiting state. This option sets the maximum number of
entries in each. The value must be greater than `0`. This is an advanced option
that users typically won't have need to specify.

#### `endpointOptions.disableStatelessReset`

* Type: {boolean}

When `true`, the endpoint will not send stateless reset packets in response
to packets from unknown connections. Stateless resets allow a peer to detect
that a connection has been lost even when the server has no state for it.
Disabling them may be useful in testing or when stateless resets are handled
at a different layer.

#### `endpointOptions.idleTimeout`

* Type: {number}
* Default: `0`

The number of seconds an endpoint will remain alive after all sessions have
closed and it is no longer listening. A value of `0` (default) means the
endpoint is only destroyed when explicitly closed via `endpoint.close()` or
`endpoint.destroy()`. A positive value starts an idle timer when the endpoint
becomes idle; if no new sessions are created before the timer fires, the
endpoint is automatically destroyed. This is useful for connection pooling
where endpoints should linger briefly for reuse by future `connect()` calls.

#### `endpointOptions.ipv6Only`

* Type: {boolean}

When `true`, indicates that the endpoint should bind only to IPv6 addresses.

#### `endpointOptions.reusePort`

* Type: {boolean}
* Default: `false`

When `true`, allows multiple endpoints (across separate processes) to bind to
the same address and port. The kernel will load-balance incoming UDP datagrams
across all sockets bound with this option. This enables horizontal scaling of
QUIC servers by running multiple Node.js processes on the same port.

Supported on Linux 3.9+ and DragonFlyBSD 3.6+. On unsupported platforms, the
bind will fail with an error.

#### `endpointOptions.maxConnectionsPerHost`

* Type: {number}
* Default: `0` (unlimited)

Specifies the maximum number of concurrent sessions allowed per remote host:
the IP address regardless of port and, for IPv6, the address's `/64` prefix
(see [Rate limiting][]). A value of `0` disables the limit. The maximum value
is `65535`.

Only sessions from clients whose address has been validated count toward the
limit: a client is validated when it presents a valid token or address
validation retry, or when its handshake completes. This prevents packets with
a spoofed source address from using up the limit of the host they appear to
come from. When the limit is reached, a new client from the same host whose
address has been validated is refused with `CONNECTION_REFUSED`, and one that
has not been validated is sent a retry packet first. When
[`endpointOptions.validateAddress`][] is `false`, no retry packet is sent and
the client is refused.

The limit is disabled by default because many clients can share one address.
Behind a load balancer or proxy that does not preserve the client address,
every connection appears to come from a few addresses. Even when clients
connect to the endpoint directly, carrier-grade NAT and other shared networks
put many users behind a single address, and the endpoint cannot tell when that
is the case. Any value is therefore a limit on all users that share an
address, not on a single client: choose it with that in mind, and expect some
legitimate connections to be refused. To deny specific addresses or ranges,
use [`endpointOptions.blockList`][], which can be updated at any time.

This limit can also be changed dynamically after construction via
[`endpoint.maxConnectionsPerHost`][].

#### `endpointOptions.maxConnectionsTotal`

* Type: {number}
* Default: `10000`

Specifies the maximum total number of concurrent sessions across all remote
addresses. When the limit is reached, new connections are refused with
`CONNECTION_REFUSED`. A value of `0` disables the limit. The maximum value is
`65535`.

This limit can also be changed dynamically after construction via
[`endpoint.maxConnectionsTotal`][].

#### `endpointOptions.retryRate`

* Type: {number}
* **Default:** `10000`

The maximum number of QUIC retry packets the endpoint will send per second.
This is a global rate limit that caps the total server-wide retry response
rate, preventing spoofed-source floods from consuming unbounded resources.
Setting this or [`endpointOptions.retryBurst`][] to `0` disables the limit.

#### `endpointOptions.retryBurst`

* Type: {number}
* **Default:** `20000`

The maximum burst of retry packets allowed before rate limiting takes effect.
Setting this or [`endpointOptions.retryRate`][] to `0` disables the limit.

#### `endpointOptions.statelessResetRate`

* Type: {number}
* **Default:** `100`

The maximum number of stateless reset packets the endpoint will send per second.
This is a global limit. Independently of it, the endpoint sends at most one
stateless reset per second to each remote address (see [Rate limiting][]).
Setting this or [`endpointOptions.statelessResetBurst`][] to `0` disables the limit.

#### `endpointOptions.statelessResetBurst`

* Type: {number}
* **Default:** `200`

The maximum burst of stateless reset packets allowed before rate limiting
takes effect.
Setting this or [`endpointOptions.statelessResetRate`][] to `0` disables the limit.

#### `endpointOptions.versionNegotiationRate`

* Type: {number}
* **Default:** `100`

The maximum number of version negotiation packets the endpoint will send per
second.
Setting this or [`endpointOptions.versionNegotiationBurst`][] to `0` disables the limit.

#### `endpointOptions.versionNegotiationBurst`

* Type: {number}
* **Default:** `200`

The maximum burst of version negotiation packets allowed before rate limiting
takes effect.
Setting this or [`endpointOptions.versionNegotiationRate`][] to `0` disables the limit.

#### `endpointOptions.immediateCloseRate`

* Type: {number}
* **Default:** `100`

The maximum number of immediate connection close packets the endpoint will
send per second.
Setting this or [`endpointOptions.immediateCloseBurst`][] to `0` disables the limit.

#### `endpointOptions.immediateCloseBurst`

* Type: {number}
* **Default:** `200`

The maximum burst of immediate connection close packets allowed before rate
limiting takes effect.
Setting this or [`endpointOptions.immediateCloseRate`][] to `0` disables the limit.

#### `endpointOptions.sessionCreationRate`

* Type: {number}
* **Default:** `0`

The maximum number of new sessions that a single remote host can create per
second (see [Rate limiting][] for how hosts are identified). It prevents a host
from churning through sessions (rapidly opening and abandoning connections)
faster than the server can handle.
Setting this or [`endpointOptions.sessionCreationBurst`][] to `0` disables the limit.

The limit is disabled by default because many clients can share one address,
for example behind a load balancer or proxy that does not preserve the client
address, or behind carrier-grade NAT. Every new session from those clients
would count against the same limit.

#### `endpointOptions.sessionCreationBurst`

* Type: {number}
* **Default:** `100`

The maximum burst of new session creations allowed from a single remote host
before rate limiting takes effect.
Setting this or [`endpointOptions.sessionCreationRate`][] to `0` disables the limit.

#### `endpointOptions.retryTokenExpiration`

* Type: {bigint|number}

Specifies the length of time a QUIC retry token is considered valid.

#### `endpointOptions.resetTokenSecret`

* Type: {ArrayBufferView}

Specifies the 16-byte secret used to generate QUIC retry tokens.

#### `endpointOptions.tokenExpiration`

* Type: {bigint|number}

Specifies the length of time a QUIC token is considered valid.

#### `endpointOptions.tokenSecret`

* Type: {ArrayBufferView}

Specifies the 16-byte secret used to generate QUIC tokens.

#### `endpointOptions.udpReceiveBufferSize`

* Type: {number}

#### `endpointOptions.udpSendBufferSize`

* Type: {number}

#### `endpointOptions.udpTTL`

* Type: {number}

#### `endpointOptions.validateAddress`

* Type: {boolean|string}
* **Default:** `'auto'`

Whether the endpoint validates the address of a new client by sending it a
retry packet before creating a session. A client that presents a valid token
from an earlier connection is not sent a retry packet.

* `true`: Every client that has not been validated is sent a retry packet.
  This costs the client one extra round trip on its first connection, but means
  that no session state is created for a spoofed source address.
* `'auto'`: Retry packets are only sent while at least
  [`endpointOptions.retryThreshold`][] server sessions have handshakes in
  progress. Under normal load clients connect without the extra round trip;
  under a flood of connection attempts the endpoint falls back to validating
  every new client.
* `false`: Clients are never sent retry packets. This should only be used in
  trusted, closed environments.

#### `endpointOptions.retryThreshold`

* Type: {number|bigint}
* **Default:** `100`

When [`endpointOptions.validateAddress`][] is `'auto'`, the number of server
sessions with handshakes in progress at which the endpoint starts sending retry
packets to clients that have not been validated. It has no effect otherwise.

### Type: `SessionOptions`

#### `sessionOptions.alpn`

* Type: {string} (client) | {string\[]} (server)

The ALPN (Application-Layer Protocol Negotiation) identifier(s).

For **client** sessions, this is a single string specifying the protocol
the client wants to use (e.g. `'h3'`).

For **server** sessions, this is a non-empty array of protocol names in
preference order that the server supports (e.g. `['h3', 'h3-29']`).
During the TLS handshake, the server selects the first protocol from its
list that the client also supports.

This option is required; omitting it throws `ERR_MISSING_OPTION`.

#### `sessionOptions.application`

* Type: {quic.ApplicationOptions}

Application-specific options, such as the HTTP/3 settings of an
[`Http3Session`][], for the session started by [`sessionOptions.autoStart`][].
When `autoStart` is `false`, pass the settings to [`Http3Session.start()`][]
instead.

```mjs
const { listen } = await import('node:quic');

await listen((session) => { /* ... */ }, {
  alpn: ['h3'],
  application: {
    maxHeaderPairs: 64,
    qpackMaxDTableCapacity: 8192,
    enableDatagrams: true,
  },
  // ... other session options
});
```

#### `sessionOptions.autoStart`

* Type: {boolean}
* **Default:** `true`

When `true`, calls to [`quic.connect()`][] or [`quic.listen()`][] will expose
connections as session instances automatically - either an [`Http3Session`][]
or a raw [`QuicSession`][], depending on the negotiated ALPN value.

Set this to `false` to receive a [`QuicConnection`][] from both APIs instead.
In this case, no session will be started automatically, and the application
protocol session must be selected & started manually instead, see
[Starting a session][] for details.

The `onerror`, `onstream`, `ondatagram`, `ondatagramstatus`, and `application`
options only configure the automatically started sessions, and so these will
throw an error if provided with `autoStart: false`.

#### `sessionOptions.ca`

* Type: {ArrayBuffer|ArrayBufferView|ArrayBuffer\[]|ArrayBufferView\[]}

The CA certificates to use for sessions.

#### `sessionOptions.cc`

* Type: {string}

Specifies the congestion control algorithm that will be used.
Must be set to one of either `'reno'`, `'cubic'`, or `'bbr'`.

This is an advanced option that users typically won't have need to specify.

#### `sessionOptions.certs` (client only)

* Type: {ArrayBuffer|ArrayBufferView|ArrayBuffer\[]|ArrayBufferView\[]}

The TLS certificates to use for client sessions. For server sessions,
certificates are specified per-identity in the [`sessionOptions.sni`][] map.

#### `sessionOptions.certificateCompression`

* Type: {string\[]} One or more of `'zlib'`, `'brotli'`, or `'zstd'`, in
  preference order.

Enables TLS certificate compression ([RFC 8879][]) for this session. When
omitted, certificate compression is disabled.

On the server side, the certificate chain is compressed using the first
listed algorithm that the client advertises support for. On the client side,
the listed algorithms are advertised to the server so that the server may
compress its certificate. When client authentication is in use, the option
also controls compression of the client's certificate.

Compressing the certificate chain is especially useful for QUIC because it
reduces the size of the server's first flight, which is bounded by the
anti-amplification limit (see [Certificate size and handshake
performance][]). Certificate compression requires TLS 1.3, which QUIC always
uses.

At most three algorithms may be specified. The option is silently ignored if
Node.js was built against a shared OpenSSL that lacks certificate compression
support.

#### `sessionOptions.ciphers`

* Type: {string}

The list of supported TLS 1.3 cipher algorithms.

#### `sessionOptions.crl`

* Type: {ArrayBuffer|ArrayBufferView|ArrayBuffer\[]|ArrayBufferView\[]}

The CRL to use for sessions.

#### `sessionOptions.enableEarlyData`

* Type: {boolean} **Default:** `true`

When `true`, enables TLS 0-RTT early data for this session. Early data
allows the client to send application data before the TLS handshake
completes, reducing latency on reconnection when a valid session ticket
is available. Set to `false` to disable early data support.

#### `sessionOptions.groups`

* Type: {string}

The list of supported TLS 1.3 cipher groups.

#### `sessionOptions.keylog`

* Type: {boolean}

When `true`, enables TLS key logging for the session. Key material is
delivered to the [`connection.onkeylog`][] callback in [NSS Key Log Format][].
Each callback invocation receives a single line of key material. The output
can be used with tools such as Wireshark to decrypt captured QUIC traffic.

#### `sessionOptions.keys` (client only)

* Type: {KeyObject|KeyObject\[]}

The TLS crypto keys to use for client sessions. For server sessions,
keys are specified per-identity in the [`sessionOptions.sni`][] map.

#### `sessionOptions.maxPayloadSize`

* Type: {bigint|number}
* **Default:** `1200`

Specifies the maximum UDP packet payload size. The valid range is `1200` to
`65527`.

#### `sessionOptions.maxStreamWindow`

* Type: {bigint|number}

Specifies the maximum stream flow-control window size.

#### `sessionOptions.maxWindow`

* Type: {bigint|number}

Specifies the maximum session flow-control window size.

#### `sessionOptions.minVersion`

* Type: {number}

The minimum QUIC version number to allow. This is an advanced option that users
typically won't have need to specify.

#### `sessionOptions.preferredAddressPolicy`

* Type: {string} One of `'use'`, `'ignore'`, or `'default'`.
* **Default:** `'ignore'`

When the remote peer advertises a preferred address, this option specifies whether
to use it or ignore it. The default is `'ignore'` because honoring a server's
preferred address causes the client to migrate its connection to a different IP
address, which can be exploited for data exfiltration attacks that are
indistinguishable from legitimate QUIC connection migration at the network level.
Set to `'use'` only when connecting to trusted servers that require preferred
address migration.

#### `sessionOptions.qlog`

* Type: {boolean}

When `true`, enables [qlog][] diagnostic output for the session. Qlog data
is delivered to the [`connection.onqlog`][] callback as chunks of [JSON-SEQ][]
formatted text. The output can be analyzed with qlog visualization tools
such as [qvis][].

#### `sessionOptions.sessionTicket`

* Type: {ArrayBufferView} A session ticket to use for 0RTT session resumption.

#### `sessionOptions.datagramDropPolicy`

* Type: {string}
* **Default:** `'drop-oldest'`

Controls which datagram to drop when the pending datagram queue
(sized by [`session.maxPendingDatagrams`][]) is full. Must be one of
`'drop-oldest'` (discard the oldest queued datagram to make room) or
`'drop-newest'` (reject the incoming datagram). Dropped datagrams are
reported as lost via the `ondatagramstatus` callback.

This option is immutable after session creation.

#### `sessionOptions.streamIdleTimeout`

* Type: {bigint|number}
* **Default:** `30000` (30 seconds)

The maximum time in milliseconds that a peer-initiated stream can be idle
(no data received) before it is automatically destroyed. This protects
against slowloris-style attacks where a remote peer opens streams but never
sends data, holding server resources indefinitely. Only peer-initiated
streams are checked — locally-initiated streams are the application's
responsibility. Set to `0` to disable.

The idle check runs as part of the normal send processing loop, so it adds
no additional timers or event loop overhead. The
`session.stats.streamsIdleTimedOut` counter tracks how many streams have been
destroyed by this mechanism.

#### `sessionOptions.maxDatagramSendAttempts`

* Type: {number}
* **Default:** `5`

The maximum number of `SendPendingData` cycles a datagram can survive
without being sent before it is abandoned. When a datagram cannot be
sent due to congestion control or packet size constraints, it remains
in the queue and the attempt counter increments. Once the limit is
reached, the datagram is dropped and reported as `'abandoned'` via the
`ondatagramstatus` callback. Valid range: `1` to `255`.

#### `sessionOptions.drainingPeriodMultiplier`

* Type: {number}
* **Default:** `3`

A multiplier applied to the Probe Timeout (PTO) to compute the draining
period duration after receiving a `CONNECTION_CLOSE` frame from the peer.
RFC 9000 Section 10.2 requires the draining period to persist for at least
three times the current PTO. The valid range is `3` to `255`. Values below
`3` are clamped to `3`.

#### `sessionOptions.handshakeTimeout`

* Type: {bigint|number}

Specifies the maximum number of milliseconds a TLS handshake is permitted to take
to complete before timing out.

#### `sessionOptions.initialRtt`

* Type: {bigint|number}
* **Default:** `0` (use ngtcp2 default of 333ms)

Specifies the initial round-trip time estimate in milliseconds. This value is
used for probe timeout (PTO) computation, initial pacing, and early loss
detection before the first actual RTT sample is collected from the connection.
The default of 333ms is appropriate for the general internet. For low-latency
environments such as loopback or same-rack deployments, setting a value closer
to the actual RTT (e.g., `1`) avoids unnecessarily conservative initial
behavior.

#### `sessionOptions.keepAlive`

* Type: {bigint|number}
* **Default:** `0` (disabled)

Specifies the keep-alive timeout in milliseconds. When set to a non-zero
value, PING frames will be sent automatically to keep the connection alive
before the idle timeout fires. The value should be less than the effective
idle timeout (`maxIdleTimeout` transport parameter) to be useful.

#### `sessionOptions.truncatedReads`

* Type: {string} One of `'error'` or `'ignore'`.
* **Default:** `'error'`

Controls how reading a stream reports a truncated read. A stream's read side
can end without receiving a QUIC FIN, meaning the peer never signalled that
the whole stream had been sent and the data received may be incomplete. This
selects how the stream's async iterator reports this:

* `'error'` - The default. Peers are expected to always send a FIN to end
  their data explicitly, and so any truncation is an error. The iterator yields
  the data that did arrive and then throws, so an incomplete stream can never
  be mistaken for a complete one. Incomplete streams will either throw a
  `ERR_QUIC_STREAM_RESET` carrying the peer's error code, a connection error,
  or `ERR_QUIC_STREAM_ABORTED` for other cases.

* `'ignore'` - The truncation itself is ignored: only a stream or connection
  error is reported, and any clean abort/cancellation or similar simply ends
  the stream. A peer reset or local stop-sending with an application code that
  represents an error, or a connection error, still fails, but a truncation
  with no error at all (an idle timeout, a graceful close, or a plain
  `stopSending()`) ends the read cleanly with the data received. This matches
  `stream.closed`, which rejects only on an error.

#### `sessionOptions.verifyPeer` (client only)

* Type: {string} One of `'strict'`, `'auto'`, or `'manual'`.
* **Default:** `'auto'`

Controls how the client handles server certificate validation:

* `'strict'` — OpenSSL aborts the TLS handshake immediately if the server's
  certificate fails validation. The `session.opened` promise rejects with a
  TLS error. The application cannot inspect the certificate or the error
  details. This is the most secure mode.

* `'auto'` — The TLS handshake completes regardless of validation result.
  If validation fails, the `session.opened` promise is rejected with an error
  containing the validation reason, and the session is destroyed. The
  `onhandshake` callback (if set) fires before rejection, allowing diagnostic
  logging. This is the default and matches the behavior of `tls.connect()`
  with `rejectUnauthorized: true`.

* `'manual'` — The TLS handshake completes regardless of validation result.
  The `session.opened` promise resolves with the handshake info, which includes
  `validationErrorReason` and `validationErrorCode` if validation failed. The
  application is responsible for checking these values and deciding whether to
  continue. Use this mode for custom validation logic, certificate pinning, or
  intentionally accepting self-signed certificates.

#### `sessionOptions.servername` (client only)

* Type: {string}

The peer server name to target (SNI). Defaults to `'localhost'`.

#### `sessionOptions.sni` (server only)

* Type: {Object}

An object mapping host names to TLS identity options for Server Name
Indication (SNI) support. This is required for server sessions and must
contain at least one entry. The special key `'*'` specifies the optional
default/fallback identity used when no other host name matches. If no
wildcard entry is provided, connections with unrecognized server names
will be rejected with a TLS `unrecognized_name` alert. Each entry may
contain:

* `keys` {KeyObject|KeyObject\[]} The TLS private keys. **Required.**
* `certs` {ArrayBuffer|ArrayBufferView|ArrayBuffer\[]|ArrayBufferView\[]}
  The TLS certificates. **Required.**
* `verifyPrivateKey` {boolean} Verify the private key. Default: `false`.
* `port` {number} The port to advertise in ORIGIN frames (RFC 9412) for
  this host name. **Default:** `443`. Only used for HTTP/3 sessions.
* `authoritative` {boolean} Whether to include this host name in ORIGIN
  frames. **Default:** `true`. Set to `false` to exclude a host name
  from ORIGIN advertisements. Wildcard (`'*'`) entries are always
  excluded regardless of this setting.

```mjs
const endpoint = await listen(callback, {
  alpn: ['h3'],
  sni: {
    '*': { keys: [defaultKey], certs: [defaultCert] },
    'api.example.com': { keys: [apiKey], certs: [apiCert], port: 8443 },
    'www.example.com': { keys: [wwwKey], certs: [wwwCert] },
    'internal.example.com': { keys: [intKey], certs: [intCert], authoritative: false },
  },
});
```

Shared TLS options (such as `ciphers`, `groups`, `keylog`, and `verifyClient`)
are specified at the top level of the session options and apply to all
identities. Each SNI entry overrides only the per-identity certificate
fields.

The SNI map can be replaced at runtime using `endpoint.setSNIContexts()`,
which atomically swaps the map for new sessions while existing sessions
continue to use their original identity.

#### `sessionOptions.tlsTrace`

* Type: {boolean}

True to enable TLS tracing output.

#### `sessionOptions.token` (client only)

* Type: {ArrayBufferView}

An opaque address validation token previously received from the server
via the [`connection.onnewtoken`][] callback. Providing a valid token on
reconnection allows the client to skip the server's address validation,
reducing handshake latency.

#### `sessionOptions.transportParams`

* Type: {quic.TransportParams}

The QUIC transport parameters to use for the session.

#### `sessionOptions.unacknowledgedPacketThreshold`

* Type: {bigint|number}

Specifies the maximum number of unacknowledged packets a session should allow.

#### `sessionOptions.rejectUnauthorized`

* Type: {boolean} **Default:** `true`

If `true`, the peer certificate is verified against the list of supplied CAs.
An error is emitted if verification fails; the error can be inspected via
the `validationErrorReason` and `validationErrorCode` fields in the
handshake callback. If `false`, peer certificate verification errors are
ignored.

#### `sessionOptions.reuseEndpoint`

* Type: {boolean}
* Default: `true`

When `true` (the default), `connect()` will attempt to reuse an existing
endpoint rather than creating a new one for each session. This provides
connection pooling behavior — multiple sessions can share a single UDP
socket. The reuse logic will not return an endpoint that is listening on
the same address as the connect target (to prevent CID routing conflicts).

Set to `false` to force creation of a new endpoint for the session. This
is useful when endpoint isolation is required (e.g., testing stateless
reset behavior where source port identity matters).

#### `sessionOptions.verifyClient`

* Type: {boolean}

True to require verification of TLS client certificate.

#### `sessionOptions.verifyPrivateKey` (client only)

* Type: {boolean}

True to require private key verification for client sessions. For server
sessions, this option is specified per-identity in the
[`sessionOptions.sni`][] map.

#### `sessionOptions.version`

* Type: {number}

The QUIC version number to use. This is an advanced option that users typically
won't have need to specify.

### Type: `TransportParams`

The `TransportParams` type represents the QUIC transport parameters that are
negotiated during session establishment. These parameters are used when
creating a session. The negotiated values can be observed via the
`connection.localTransportParams` and `connection.remoteTransportParams` properties.

#### `transportParams.initialSCID`

* Type: {string}

The initial source connection ID (SCID) specified. This field is ignored on
creation of the session and is provided for informational purposes only when
available in the `connection.localTransportParams` and
`connection.remoteTransportParams` properties.

#### `transportParams.originalDCID`

* Type: {string}

The original destination connection ID (DCID) specified. This field is
ignored on creation of the session and is provided for informational
purposes only when available in the `connection.localTransportParams` and
`connection.remoteTransportParams` properties.

#### `transportParams.preferredAddressIpv4`

* Type: {net.SocketAddress} The preferred IPv4 address to advertise (only
  used by servers).

#### `transportParams.preferredAddressIpv6`

* Type: {net.SocketAddress} The preferred IPv6 address to advertise (only
  used by servers)

#### `transportParams.initialMaxStreamDataBidiLocal`

* Type: {bigint|number}

#### `transportParams.initialMaxStreamDataBidiRemote`

* Type: {bigint|number}

#### `transportParams.initialMaxStreamDataUni`

* Type: {bigint|number}

#### `transportParams.initialMaxData`

* Type: {bigint|number}

#### `transportParams.initialMaxStreamsBidi`

* Type: {bigint|number}

#### `transportParams.initialMaxStreamsUni`

* Type: {bigint|number}

#### `transportParams.maxIdleTimeout`

* Type: {bigint|number}

#### `transportParams.activeConnectionIDLimit`

* Type: {bigint|number}

#### `transportParams.ackDelayExponent`

* Type: {bigint|number}

#### `transportParams.maxAckDelay`

* Type: {bigint|number}

#### `transportParams.maxDatagramFrameSize`

* Type: {bigint|number}
* **Default:** `1200`

The maximum size in bytes of a DATAGRAM frame payload that this endpoint
is willing to receive. Set to `0` to disable datagram support. The peer
will not send datagrams larger than this value. The actual maximum size of
a datagram that can be _sent_ is determined by the peer's
`maxDatagramFrameSize`, not this endpoint's value.

#### `transportParams.retrySCID`

* Type: {string}

The retry connection ID specified. This field is ignored on creation
of the session and is provided for informational purposes only when
available in the `connection.localTransportParams` and
`connection.remoteTransportParams` properties.

---
Source: Node.js documentation, https://nodejs.org/api/quic.html. Licence: MIT.
