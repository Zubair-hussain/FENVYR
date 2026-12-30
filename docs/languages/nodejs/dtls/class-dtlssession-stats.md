# DTLS: Class: DTLSSession.Stats

A view of the collected statistics for a session.

### `sessionStats.createdAt`

* Type: {bigint} A timestamp indicating when the session was created. Read only.

### `sessionStats.destroyedAt`

* Type: {bigint} A timestamp indicating when the session was destroyed. Read only.

### `sessionStats.closingAt`

* Type: {bigint} A timestamp indicating when `close()` was called. Read only.

### `sessionStats.handshakeCompletedAt`

* Type: {bigint} A timestamp indicating when the DTLS handshake completed. Read only.

### `sessionStats.bytesReceived`

* Type: {bigint} The total number of application data bytes received. Read only.

### `sessionStats.bytesSent`

* Type: {bigint} The total number of application data bytes sent. Read only.

### `sessionStats.messagesReceived`

* Type: {bigint} The total number of application messages received. Read only.

### `sessionStats.messagesSent`

* Type: {bigint} The total number of application messages sent. Read only.

### `sessionStats.retransmitCount`

* Type: {bigint} The total number of DTLS handshake retransmissions. Read only.

### `sessionStats.isConnected`

* Type: {boolean}

`true` if the stats object is still connected to the underlying session.
Once the session is destroyed, the stats become a stale snapshot.

---
Source: Node.js documentation, https://nodejs.org/api/dtls.html. Licence: MIT.
