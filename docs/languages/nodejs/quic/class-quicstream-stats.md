# QUIC: Class: QuicStream.Stats

### `streamStats.ackedAt`

* Type: {bigint}

### `streamStats.bytesAccumulated`

* Type: {bigint}

The current number of bytes sitting in the stream's receive accumulation
buffer, awaiting delivery to the application. A value near zero indicates
the reader is keeping up with incoming data. A value near the stream's
flow control window indicates the application is not consuming data fast
enough.

### `streamStats.bytesReceived`

* Type: {bigint}

### `streamStats.bytesSent`

* Type: {bigint}

### `streamStats.createdAt`

* Type: {bigint}

### `streamStats.destroyedAt`

* Type: {bigint}

### `streamStats.finalSize`

* Type: {bigint}

### `streamStats.isConnected`

* Type: {bigint}

### `streamStats.maxBytesAccumulated`

* Type: {bigint}

The peak number of bytes that were accumulated in the stream's receive
buffer at any point during the stream's lifetime. This value only
increases monotonically. It is useful for diagnosing whether a stream
experienced backpressure episodes and whether the accumulation buffer
sizing is appropriate for the workload.

### `streamStats.maxOffset`

* Type: {bigint}

### `streamStats.maxOffsetAcknowledged`

* Type: {bigint}

### `streamStats.maxOffsetReceived`

* Type: {bigint}

### `streamStats.openedAt`

* Type: {bigint}

### `streamStats.receivedAt`

* Type: {bigint}

---
Source: Node.js documentation, https://nodejs.org/api/quic.html. Licence: MIT.
