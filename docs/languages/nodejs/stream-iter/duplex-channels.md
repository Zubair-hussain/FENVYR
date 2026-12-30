# Iterable Streams: Duplex channels

### `duplex([options])`

* `options` {Object}
  * `budget` {number} Buffer size in bytes for both directions.
    Must be a positive integer, even if `a` and `b` both override it.
    **Default:** `16384`.
  * `backpressure` {string} Policy for both directions.
    **Default:** `'strict'`.
  * `signal` {AbortSignal} Cancellation signal for both channels.
  * `a` {Object} Options specific to the A-to-B direction. Overrides
    shared options.
    * `budget` {number}
    * `backpressure` {string}
  * `b` {Object} Options specific to the B-to-A direction. Overrides
    shared options.
    * `budget` {number}
    * `backpressure` {string}
* Returns: {Array} A pair `[channelA, channelB]` of duplex channels.

Create a pair of connected duplex channels for bidirectional communication,
similar to `socketpair()`. Data written to one channel's writer appears in
the other channel's readable.

Each channel has:

* `writer` — a \[Writer interface]\[] object for sending data to the peer.
* `readable` — an {AsyncIterable} for reading data from the peer.
* `close()` — close this end of the channel gracefully (idempotent). The
  returned promise fulfills once the peer has read everything written to
  `writer`, and rejects if `writer` is errored.
* `abort([reason])` — close this end of the channel at once with an error,
  without waiting for the peer. See [`channel.abort()`][].
* `[Symbol.asyncDispose]()` — async dispose support for `await using`. Calls
  `close()`.

```mjs
import { duplex, text } from 'node:stream/iter';

const [client, server] = duplex();

// Server echoes back
const serving = (async () => {
  for await (const chunks of server.readable) {
    await server.writer.writev(chunks);
  }
  await server.writer.end();
})();

await client.writer.write('hello');
await client.writer.end();

console.log(await text(client.readable)); // 'hello'
await serving;
```

```cjs
const { duplex, text } = require('node:stream/iter');

async function run() {
  const [client, server] = duplex();

  // Server echoes back
  const serving = (async () => {
    for await (const chunks of server.readable) {
      await server.writer.writev(chunks);
    }
    await server.writer.end();
  })();

  await client.writer.write('hello');
  await client.writer.end();

  console.log(await text(client.readable)); // 'hello'
  await serving;
}

run().catch(console.error);
```

#### `channel.abort([reason])`

* `reason` {any} **Default:** a new `AbortError` {DOMException}.
* Returns: {Promise} Fulfills with `undefined`.

Close this end of the duplex channel at once with an error. `abort()` fails
this end's `writer` with `reason`, and stops this end's `readable`: it yields
no more data, and the peer's writer is errored with `reason`, so the peer's
pending and later writes and its [`ondrain()`][] waiters reject with `reason`.
If either writer has already closed, it is not affected. If the peer's writer
is closing and this end has already read all of its data, the peer's writer
closes instead, as when a consumer stops reading after the final batch (see
[`writer.end()`][]). Data already written
to this end's `writer` is still delivered to the peer before it observes
`reason`, as for `writer.fail()`.

`abort()` does not wait for the peer, and the returned promise is already
fulfilled. Calling `abort()` again has no effect. A pending `close()` promise
rejects with `reason` (it fulfills if the writer had already closed), and
`close()` called after `abort()` returns that same promise. If `close()` was
not called before `abort()`, `close()` returns a promise that fulfills with
`undefined`, so that an `await using` declaration disposing an aborted channel
does not throw.

```mjs
import { duplex } from 'node:stream/iter';

const [client, server] = duplex();
await using channel = client;

await channel.writer.write('request');
// Give up without waiting for the server to read.
await channel.abort(new Error('timed out'));

try {
  for await (const batch of server.readable);
} catch (err) {
  console.log(err.message); // 'timed out'
}
```

```cjs
const { duplex } = require('node:stream/iter');

async function run() {
  const [client, server] = duplex();
  await using channel = client;

  await channel.writer.write('request');
  // Give up without waiting for the server to read.
  await channel.abort(new Error('timed out'));

  try {
    for await (const batch of server.readable);
  } catch (err) {
    console.log(err.message); // 'timed out'
  }
}

run().catch(console.error);
```

---
Source: Node.js documentation, https://nodejs.org/api/stream_iter.html. Licence: MIT.
