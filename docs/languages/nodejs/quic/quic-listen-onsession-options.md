# QUIC: quic.listen(onsession[, options])

* `onsession` {quic.OnSessionCallback}
* `options` {quic.SessionOptions}
* Returns: {Promise} a promise for a {quic.QuicEndpoint}

Configures the endpoint to listen as a server. When a new session is initiated by
a remote peer, the given `onsession` callback will be invoked with the created
session.

```mjs
import { listen } from 'node:quic';

const endpoint = await listen((session) => {
  // ... handle the session
}, { alpn: ['h3'] });

// Closing the endpoint allows any sessions open when close is called
// to complete naturally while preventing new sessions from being
// initiated. Once all existing sessions have finished, the endpoint
// will be destroyed. The call returns a promise that is resolved once
// the endpoint is destroyed.
await endpoint.close();
```

A server that offers more than one ALPN protocol will receive different
types of session instance, depending on the protocol negotiated on each
connection by the client:

```mjs
import { listen, Http3Session } from 'node:quic';

const endpoint = await listen((session) => {
  if (session instanceof Http3Session) {
    // The client negotiated 'h3'.
  } else {
    // A raw QuicSession for 'my-protocol'.
  }
}, { alpn: ['h3', 'my-protocol'] }); // Two offered protocols
```

By default, every call to `listen(...)` will create a new local
`QuicEndpoint` instance bound to a new random local IP port. To
specify the exact local address to use, or to multiplex multiple
QUIC sessions over a single local port, pass the `endpoint` option
with either a `QuicEndpoint` or `EndpointOptions` as the argument.

At most, any single `QuicEndpoint` can only be configured to listen as
a server once.

---
Source: Node.js documentation, https://nodejs.org/api/quic.html. Licence: MIT.
