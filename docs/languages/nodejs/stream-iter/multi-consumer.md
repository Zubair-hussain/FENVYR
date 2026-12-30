# Iterable Streams: Multi-consumer

### `broadcast([options])`

* `options` {Object}
  * `budget` {number} Buffer size in bytes. Must be a positive integer.
    **Default:** `65536`.
  * `backpressure` {string} `'strict'`, `'unbounded'`, `'drop-oldest'`, or
    `'drop-newest'`. **Default:** `'strict'`.
  * `signal` {AbortSignal}
* Returns: {Object}
  * `writer` {Writable}
  * `broadcast` {BroadcastChannel}

Create a push-model multi-consumer broadcast channel. A single writer pushes
data to multiple consumers. Each consumer has an independent cursor into a
shared buffer.

After `writer.fail()`, each consumer, including one added later, still reads
the data buffered for it, then rejects with the `fail()` reason.

`writer.end()` with no consumers completes at once if no write is pending;
consumers added later read the buffered data and then the end. If a write is
pending, the writer is closing instead: `end()` fulfills once no write is
pending and every consumer registered while the writer is closing, including
ones added after `end()` was called, has read past the end or detached. Until
a consumer is added, `end()` and the pending write stay pending.

Aborting `signal` fails the writer and then cancels the broadcast, both with
the abort reason: pending writes and a pending `writer.end()` reject with the
reason, as do later writes (`writeSync()` and `writevSync()` return `false`),
and every consumer rejects with the reason.

```mjs
import { broadcast, text } from 'node:stream/iter';

const { writer, broadcast: bc } = broadcast();

// Create consumers before writing
const c1 = bc.push();  // Consumer 1
const c2 = bc.push();  // Consumer 2

// Producer and consumers must run concurrently. Awaited writes
// block when the buffer fills until consumers read.
const producing = (async () => {
  await writer.write('hello');
  await writer.end();
})();

const [r1, r2] = await Promise.all([text(c1), text(c2)]);
console.log(r1); // 'hello'
console.log(r2); // 'hello'
await producing;
```

```cjs
const { broadcast, text } = require('node:stream/iter');

async function run() {
  const { writer, broadcast: bc } = broadcast();

  // Create consumers before writing
  const c1 = bc.push();  // Consumer 1
  const c2 = bc.push();  // Consumer 2

  // Producer and consumers must run concurrently. Awaited writes
  // block when the buffer fills until consumers read.
  const producing = (async () => {
    await writer.write('hello');
    await writer.end();
  })();

  const [r1, r2] = await Promise.all([text(c1), text(c2)]);
  console.log(r1); // 'hello'
  console.log(r2); // 'hello'
  await producing;
}

run().catch(console.error);
```

#### `broadcast.cancel([reason])`

* `reason` {any}

Cancel the broadcast. If `reason` is provided and is not `undefined`, all
consumers reject with that exact reason. A consumer with transforms is then
stopped as when its `signal` aborts: the transforms' `signal` aborts with
`reason`, the stateful transforms' iterators are closed, and its pending and
later reads reject with `reason`. If it is omitted or `undefined`,
consumers complete normally, as if their iterator's `return()` had been
called: a pending read fulfills with `{ done: true, value: undefined }`, and
no transform receives the flush signal (`null`).

Cancelling also closes the paired writer: afterwards its `canWrite` is `null`.
This lets a [`Broadcast.from()`][] pump stop pulling from its source. Writes
still pending are not written: they reject with `reason`, or if none is given
with an `ERR_INVALID_STATE` `TypeError`, the same object that
[`writer.signal`][]'s `reason` is. Later `write()`, `writev()`, and `end()`
calls reject with that same value, and `endSync()` returns `-1`, so
[`pipeTo()`][] and [`pipeToSync()`][] into the cancelled writer both report
it.

The buffered data is discarded. Consumers created with `broadcast.push()`
after cancelling are not registered and read none of the buffered data: their
first read rejects with `reason` if one was provided, or with the error
described below, and otherwise completes with `{ done: true }`.

If `writer.end()` had been called and the data written has not all been
delivered to every consumer, that data is discarded, and the promise that
`end()` returned rejects with the value that the pending writes reject with.
If all of it had been delivered, the promise fulfills with the number of
bytes written.

If the writer had already failed when `cancel()` is called without a reason
(including by `broadcast[Symbol.dispose]()`), the error is kept: the consumers
still read the data buffered for them, then reject with the `fail()` reason,
and consumers created later reject with it too. Such consumers stay counted in
`consumerCount` until they detach.

#### `broadcast.consumerCount`

* {number}

The number of active consumers.

#### `broadcast.push([...transforms][, options])`

* `...transforms` {Function|Object}
* `options` {Object}
  * `signal` {AbortSignal}
* Returns: {AsyncIterable} whose chunks fulfill with {Uint8Array\[]}

Create a new consumer. Optional transforms are applied to this consumer's view
of the data.

Calling `return()` on the consumer's iterator detaches it at once, so it no
longer counts in `consumerCount` or for backpressure, even while a read is
pending: that read, and any read queued after it, fulfills with
`{ done: true, value: undefined }` at once. With transforms, the pipeline is
stopped as by [`pull()`][]'s `return()`: no transform receives the flush
signal (`null`).

Calling `throw(error)` on the consumer's iterator waits until the reads made
before it have settled: they get their data, the end, or their own error, as
they would have. It then stops the consumer as `return()` does, and rejects
with `error`. Later reads fulfill with `{ done: true, value: undefined }`.
With no read pending, `throw()` acts at once. A `return()` made while it
waits detaches the consumer at once, and the `throw()` then rejects with
`error`.

#### `broadcast[Symbol.dispose]()`

Alias for `broadcast.cancel()`.

### `Broadcast.from(input[, options])`

* `input` {AsyncIterable|Iterable|BroadcastChannel}
* `options` {Object} Same as `broadcast()`.
* Returns: {BroadcastChannel|Object} A `broadcastProtocol` input returns its
  {BroadcastChannel} directly. Other inputs return `{ writer, broadcast }`.

Create a {BroadcastChannel} from an existing source. The source is consumed
automatically and pushed to all subscribers.

### `broadcastFrom(input[, options])`

* `input` {AsyncIterable|Iterable|BroadcastChannel|string|ArrayBuffer|ArrayBufferView|Object}
* `options` {Object} Same as `broadcast()`.
* Returns: {BroadcastChannel}

Create a {BroadcastChannel} fed from `input`, and return it. Unlike
[`Broadcast.from()`][], no writer is returned: the data comes from `input`.

If `input` implements `Symbol.for('Stream.broadcastProtocol')`, that method is
called with `options` and its result is returned; it must be an object.
Otherwise, `input` is normalized with [`from()`][] and written to a new
[`broadcast()`][] channel created with `options`. The source is read as the
consumers make room in the buffer. Cancelling the broadcast (including by
aborting `options.signal`) stops reading the source and closes it. If reading
the source fails, the consumers reject with the error.

`options` are converted before `input` is normalized. If `options.signal` is
already aborted, the returned broadcast is already cancelled with
`signal.reason`, and `input` is not normalized, so an invalid `input` does not
throw: every consumer rejects with `signal.reason`. The same applies to
[`Broadcast.from()`][], whose writer is then already failed.

```mjs
import { broadcastFrom, text } from 'node:stream/iter';

const bc = broadcastFrom(['hello', ' ', 'world']);
const [a, b] = await Promise.all([text(bc.push()), text(bc.push())]);
console.log(a); // 'hello world'
console.log(b); // 'hello world'
```

```cjs
const { broadcastFrom, text } = require('node:stream/iter');

async function run() {
  const bc = broadcastFrom(['hello', ' ', 'world']);
  const [a, b] = await Promise.all([text(bc.push()), text(bc.push())]);
  console.log(a); // 'hello world'
  console.log(b); // 'hello world'
}

run().catch(console.error);
```

### `share(source[, options])`

* `source` {AsyncIterable} The source to share.
* `options` {Object}
  * `budget` {number} Buffer size in bytes. Must be a positive integer.
    **Default:** `65536`.
  * `backpressure` {string} `'strict'`, `'unbounded'`, `'drop-oldest'`, or
    `'drop-newest'`. **Default:** `'strict'`.
  * `signal` {AbortSignal}
* Returns: {Share}

Create a pull-model multi-consumer shared stream. Unlike `broadcast()`, the
source is only read when a consumer pulls. Multiple consumers share a single
buffer.

If `source` implements `Symbol.for('Stream.shareProtocol')`, that method is
called with `options`, before they are validated, and its result is returned;
it must be an object.

Otherwise, `options` are converted before `source` is normalized. If
`options.signal` is already aborted, the returned share is already cancelled
with `signal.reason`, and `source` is not normalized, so an invalid `source`
does not throw: every consumer rejects with `signal.reason`.

A consumer created with `share.pull()` starts reading at the oldest entry still
in the buffer. Entries are released once every consumer has read them. When
every consumer has detached, the buffered data is kept for consumers that
attach later, and the source is not closed. Call `share.cancel()` (or dispose
the share) to release the source once it is no longer needed.

With `'strict'` backpressure, a consumer that needs to pull from the source
while the buffer is at or above `budget` is rejected with `ERR_OUT_OF_RANGE`
and detached; further reads from that consumer complete with `{ done: true }`.
Detaching keeps a consumer that is not retried (for example, one read with
`for await...of`, which does not call `return()` when a read rejects) from
holding buffered data and blocking the other consumers.

With `'unbounded'`, such a consumer waits until the slowest consumer releases
budget. With `'drop-newest'`, the entry pulled from the source is discarded
and the consumer then waits in the same way, so in both cases a stalled
consumer also stalls the consumers that are ahead of it. Only `'drop-oldest'`
lets consumers that are ahead continue, by discarding the oldest buffered
entries that the slowest consumer has not read yet. A batch pulled from the
source that is larger than `budget` is split into smaller entries first, so
eviction keeps the newest chunks that fit within the budget.

```mjs
import { from, share, text } from 'node:stream/iter';

const shared = share(from('hello'));

const c1 = shared.pull();
const c2 = shared.pull();

// Consume concurrently to avoid deadlock with small buffers.
const [r1, r2] = await Promise.all([text(c1), text(c2)]);
console.log(r1); // 'hello'
console.log(r2); // 'hello'
```

```cjs
const { from, share, text } = require('node:stream/iter');

async function run() {
  const shared = share(from('hello'));

  const c1 = shared.pull();
  const c2 = shared.pull();

  // Consume concurrently to avoid deadlock with small buffers.
  const [r1, r2] = await Promise.all([text(c1), text(c2)]);
  console.log(r1); // 'hello'
  console.log(r2); // 'hello'
}

run().catch(console.error);
```

### Class: `Share`

#### Static method: `Share.from(input[, options])`

* `input` {AsyncIterable|Shareable}
* `options` {Object} Same as `share()`.
* Returns: {Share}

Create a {Share} from an existing source.

#### `share.cancel([reason])`

* `reason` {any}

Cancel the share. If `reason` is provided and is not `undefined`, all consumers
reject with that exact reason; a consumer with transforms is stopped as for
[`broadcast.cancel()`][]. If it is omitted or `undefined`, consumers complete
normally.

Consumers created with `share.pull()` after cancelling are not registered:
their first read rejects with `reason` if one was provided, or with the error
described below, and otherwise completes with `{ done: true }`.

If the source had already failed when `cancel()` is called without a reason
(including by `share[Symbol.dispose]()`), the error is kept: the consumers
still read the data buffered for them, then reject with the source's error,
and consumers created later reject with it too.

#### `share.consumerCount`

* {number}

The number of active consumers.

#### `share.pull([...transforms][, options])`

* `...transforms` {Function|Object}
* `options` {Object}
  * `signal` {AbortSignal}
* Returns: {AsyncIterable} whose chunks fulfill with {Uint8Array\[]}

Create a new consumer of the shared source.

Calling `return()` on the consumer's iterator detaches it at once, so it no
longer counts in `consumerCount` or for backpressure, even while a read is
pending: that read, and any read queued after it, fulfills with
`{ done: true, value: undefined }` at once. With transforms, the pipeline is
stopped as by [`pull()`][]'s `return()`: no transform receives the flush
signal (`null`). If the read was waiting for the source, that read of the
source still completes: its result is buffered as any other, for the other
consumers and for consumers that attach later (unless the share has been
cancelled by then), and an error it reports is stored.

Calling `throw(error)` on the consumer's iterator waits until the reads made
before it have settled: they get their data, the end, or their own error, as
they would have. It then stops the consumer as `return()` does, and rejects
with `error`. Later reads fulfill with `{ done: true, value: undefined }`.
With no read pending, `throw()` acts at once. A `return()` made while it
waits detaches the consumer at once, and the `throw()` then rejects with
`error`.

#### `share[Symbol.dispose]()`

Alias for `share.cancel()`.

### Interface: `Shareable`

#### `sharable[Symbol.for('Stream.shareProtocol')]`

* {Function} that returns a {Share}.

### Interface: `SyncShareable`

#### `sharable[Symbol.for('Stream.shareSyncProtocol')]`

* {Function} that returns a {SyncShare}.

### `shareSync(source[, options])`

* `source` {Iterable} The sync source to share.
* `options` {Object}
  * `budget` {number} Must be a positive integer.
    **Default:** `65536`.
  * `backpressure` {string} `'strict'` or `'drop-oldest'`.
    **Default:** `'strict'`.
* Returns: {SyncShare}

Synchronous version of [`share()`][]. If `source` implements
`Symbol.for('Stream.shareSyncProtocol')`, that method is called with `options`
and its result is returned; it must be an object.

A synchronous consumer cannot wait for the slowest consumer to release budget,
and the slowest consumer cannot advance while another consumer's read is
running. `'unbounded'` and `'drop-newest'` are therefore not supported and
throw `ERR_INVALID_ARG_VALUE`.

When the source throws, each consumer still reads the data buffered for it
first, and then throws the source's error.

### Class: `SyncShare`

#### Static method: `SyncShare.fromSync(input[, options])`

* `input` {Iterable|SyncShareable}
* `options` {Object}
* Returns: {SyncShare}

#### `share.cancel([reason])`

* `reason` {any}

Cancel the share. If `reason` is provided and is not `undefined`, all consumers
throw that exact reason. If it is omitted or `undefined`, consumers complete
normally.

Consumers created with `share.pull()` after cancelling are not registered:
their first read throws `reason` if one was provided, or the error described
below, and otherwise completes with `{ done: true }`.

If the source had already failed when `cancel()` is called without a reason
(including by `share[Symbol.dispose]()`), the error is kept: the consumers
still read the data buffered for them, then throw the source's error, and
consumers created later throw it too.

#### `share.consumerCount`

* {number}

The number of active consumers.

#### `share.pull([...transforms])`

* `...transforms` {Function|Object}
* Returns: {Iterable} whose chunks return {Uint8Array\[]}

Create a new consumer of the shared source.

Calling `return()` on the consumer's iterator detaches the consumer. Calling
`throw(error)` detaches it the same way, then throws `error`. Later reads
return `{ done: true, value: undefined }`.

#### `share[Symbol.dispose]()`

Alias for `share.cancel()`.

---
Source: Node.js documentation, https://nodejs.org/api/stream_iter.html. Licence: MIT.
