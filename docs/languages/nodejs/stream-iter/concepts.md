# Iterable Streams: Concepts

### Byte streams

All data in this API is represented as {Uint8Array} bytes. Strings
are automatically UTF-8 encoded when passed to `from()`, `push()`, or
`pipeTo()`. This removes ambiguity around encodings and enables zero-copy
transfers between streams and native code.

Like [`Buffer.from()`][] for strings, small strings are encoded into a shared
pool: the resulting {Uint8Array} is a view of a larger {ArrayBuffer}, which
cannot be transferred.

{ArrayBuffer} and {ArrayBufferView} values are used without copying: the
resulting {Uint8Array} is a view of the same memory, so changing that memory
afterwards changes the data in the stream. Memory that another thread or the
owner of the buffer could change or resize is copied instead when it is
received: a {SharedArrayBuffer}, a resizable {ArrayBuffer}, and any view of
one (including a length-tracking view) are copied into a new fixed-length
{ArrayBuffer}, holding the bytes the value covers at that time. Bytes are
received when `from()` or `fromSync()` is called with them, when a value
yielded by a source or a transform is normalized, and when they are passed to
a writer. Receiving bytes from a detached {ArrayBuffer} throws a {TypeError}.

### Batching

Each iteration yields a **batch** -- an {Array} of {Uint8Array} chunks
({Uint8Array\[]}). Batching amortizes the cost of `await` and {Promise} creation
across multiple chunks. A consumer that processes one chunk at a time can
simply iterate the inner array:

```mjs
for await (const batch of source) {
  for (const chunk of batch) {
    handle(chunk);
  }
}
```

```cjs
async function run() {
  for await (const batch of source) {
    for (const chunk of batch) {
      handle(chunk);
    }
  }
}
```

Some iterators of this module return iterator results (`{ done, value }`
objects) that do not inherit from `Object.prototype`. Code should only rely on
their `done` and `value` properties, as `for await...of` does.

### Transforms

Transforms come in two forms:

* **Stateless** -- a function `(chunks, options) => result` called once per
  batch. Receives `Uint8Array[]` (or `null` as the flush signal) and an
  `options` object. Returns `null` (no output) or any value [`from()`][]
  accepts, such as a `Uint8Array[]` batch, a {Uint8Array}, or a string; in an
  async pipeline, it may also return a {Promise} of one.

* **Stateful** -- an object `{ transform(source, options) }` where `transform`
  is a generator (sync or async) that receives the entire upstream iterable
  and an `options` object, and yields output. This form is used for
  compression, encryption, and any transform that needs to buffer across
  batches. Each value it yields is handled like the return value of a
  stateless transform, and `null` values are skipped.

The output of a transform is normalized into a batch as [`from()`][] normalizes
a value in an async pipeline, and as [`fromSync()`][] does in a sync pipeline
([`pullSync()`][] and [`pipeToSync()`][]). Arrays and iterables are flattened,
strings are UTF-8 encoded, shared and resizable memory is copied (see
[Byte streams][]), and objects implementing
`Symbol.for('Stream.toAsyncStreamable')` or `Symbol.for('Stream.toStreamable')`
are converted via those protocols, with the same limit of 100 conversions one
after the other. In an async pipeline, nested promises (for example,
`[Promise.resolve('a')]`) are awaited and nested async iterables are read. In a
sync pipeline, promises, async iterables, and objects that implement only
`toAsyncStreamable` are rejected with a {TypeError}. Output that contains no
chunks produces no batch. How the chunks of the output are divided into
batches is not specified.

Both forms receive an `options` parameter with the following property:

* `options.signal` {AbortSignal} An AbortSignal that fires when the pipeline
  is cancelled, encounters an error, or the consumer stops reading. Transforms
  can check `signal.aborted` or listen for the `'abort'` event to perform
  early cleanup.

A stateless transform is called as a plain function, with `this` undefined.
The `transform` method of a stateful transform is called as a method of its
object.

Each transform of a pipeline receives its own `options` object, the same one
for every call of a stateless transform, so a transform can modify its
`options` without affecting other transforms. The object does not inherit
from `Object.prototype`. The signal is created when `options.signal` is
first read, so a pipeline whose transforms never read it does not create one;
until then, `signal` is an accessor property. It is the same signal for every
transform of the pipeline. Transforms passed to [`pullSync()`][] receive no
`options`.

The flush signal (`null`) is sent after the source ends, giving transforms
a chance to emit trailing data (e.g., compression footers).
It is not sent to the transforms of a consumer of a [`broadcast()`][] or
[`share()`][] that is cancelled without a reason: the consumer ends as if its
iterator's `return()` had been called.

```js
// Stateless: uppercase transform
const upper = (chunks) => {
  if (chunks === null) return null; // flush
  return chunks.map((c) => new TextEncoder().encode(
    new TextDecoder().decode(c).toUpperCase(),
  ));
};

// Stateful: line splitter
const lines = {
  transform: async function*(source) {
    let partial = '';
    for await (const chunks of source) {
      if (chunks === null) {
        if (partial) yield [new TextEncoder().encode(partial)];
        continue;
      }
      for (const chunk of chunks) {
        const str = partial + new TextDecoder().decode(chunk);
        const parts = str.split('\n');
        partial = parts.pop();
        for (const line of parts) {
          yield [new TextEncoder().encode(`${line}\n`)];
        }
      }
    }
  },
};
```

### Pull vs. push

The API supports two models:

* **Pull** -- data flows on demand. `pull()` and `pullSync()` create lazy
  pipelines that only read from the source when the consumer iterates.

* **Push** -- data is written explicitly. `push()` creates a writer/readable
  pair with backpressure. The writer pushes data in; the readable is consumed
  as an async iterable.

### Backpressure

Pull streams have natural backpressure -- the consumer drives the pace, so
the source is never read faster than the consumer can process. Push streams
need explicit backpressure because the producer and consumer run
independently. The `budget` and `backpressure` options on `push()`,
`broadcast()`, and `share()` control how this works.

#### The two-buffer model

Push streams use a two-part buffering system. Think of it like a bucket
(buffer) being filled through a hose (pending writes), with a float valve
that closes when the bucket is full:

```text
                          budget (e.g., 16384)
                                 |
    Producer                     v
       |                    +---------+
       v                    |         |
  [ write() ] ----+    +--->| buffer  |---> Consumer pulls
  [ write() ]     |    |    | (bucket)|     for await (...)
  [ write() ]     v    |    +---------+
              +--------+         ^
              | pending|         |
              | writes |    float valve
              | (hose) |    (backpressure)
              +--------+
                   ^
                   |
          'strict' mode limits this too!
```

* **Buffer (the bucket)** -- data ready for the consumer, capped at
  `budget` bytes. When the consumer pulls, it drains all buffered data
  at once into a single batch.

* **Pending writes (the hose)** -- writes waiting for buffer space. After
  the consumer drains, pending writes are promoted into the now-empty
  buffer and their promises settle.

How each policy uses these buffers:

| Policy          | Buffer limit | Pending writes limit |
| --------------- | ------------ | -------------------- |
| `'strict'`      | `budget`     | 1                    |
| `'unbounded'`   | `budget`     | Unbounded            |
| `'drop-oldest'` | `budget`     | N/A (never waits)    |
| `'drop-newest'` | `budget`     | N/A (never waits)    |

#### Strict (default)

Strict mode catches "fire-and-forget" patterns where the producer calls
`write()` without awaiting, which would cause unbounded memory growth.
It limits the buffer to `budget` bytes and the pending writes queue
to a single entry.

If you properly await each write, you can only ever have one pending
write at a time (yours), so you never hit the pending writes limit.
Unawaited writes accumulate in the pending queue and throw once it
overflows:

```mjs
import { push, text } from 'node:stream/iter';

const { writer, readable } = push({ budget: 16384 });

// Consumer must run concurrently -- without it, the first write
// that fills the buffer blocks the producer forever.
const consuming = text(readable);

// GOOD: awaited writes. The producer waits for the consumer to
// make room when the buffer is full.
for (const item of dataset) {
  await writer.write(item);
}
await writer.end();
console.log(await consuming);
```

```cjs
const { push, text } = require('node:stream/iter');

async function run() {
  const { writer, readable } = push({ budget: 16384 });

  // Consumer must run concurrently -- without it, the first write
  // that fills the buffer blocks the producer forever.
  const consuming = text(readable);

  // GOOD: awaited writes. The producer waits for the consumer to
  // make room when the buffer is full.
  for (const item of dataset) {
    await writer.write(item);
  }
  await writer.end();
  console.log(await consuming);
}

run().catch(console.error);
```

Forgetting to `await` will eventually throw:

```js
// BAD: fire-and-forget. Strict mode throws once both buffers fill.
for (const item of dataset) {
  writer.write(item); // Not awaited -- queues without bound
}
// --> throws "Backpressure violation: too many pending writes"
```

#### Unbounded

Unbounded mode caps buffered bytes at `budget` but places no limit on the
pending writes queue. Awaited writes block until the consumer makes room,
just like strict mode. The difference is that unawaited writes silently
queue forever instead of throwing -- a potential memory leak if the
producer forgets to `await`.

This is the mode that existing Node.js classic streams and Web Streams
default to. Use it when you control the producer and know it awaits
properly, or when migrating code from those APIs.

```mjs
import { push, text } from 'node:stream/iter';

const { writer, readable } = push({
  budget: 16384,
  backpressure: 'unbounded',
});

const consuming = text(readable);

// Safe -- awaited writes block until the consumer reads.
for (const item of dataset) {
  await writer.write(item);
}
await writer.end();
console.log(await consuming);
```

```cjs
const { push, text } = require('node:stream/iter');

async function run() {
  const { writer, readable } = push({
    budget: 16384,
    backpressure: 'unbounded',
  });

  const consuming = text(readable);

  // Safe -- awaited writes block until the consumer reads.
  for (const item of dataset) {
    await writer.write(item);
  }
  await writer.end();
  console.log(await consuming);
}

run().catch(console.error);
```

#### Drop-oldest

Writes never wait. When the slots buffer is full, the oldest buffered
chunk is evicted to make room for the incoming write. The consumer
always sees the most recent data. Useful for live feeds, telemetry, or
any scenario where stale data is less valuable than current data.

```mjs
import { push } from 'node:stream/iter';

// Keep only the most recent ~16 KB of readings
const { writer, readable } = push({
  budget: 16384,
  backpressure: 'drop-oldest',
});
```

```cjs
const { push } = require('node:stream/iter');

// Keep only the most recent ~16 KB of readings
const { writer, readable } = push({
  budget: 16384,
  backpressure: 'drop-oldest',
});
```

#### Drop-newest

Writes never wait. When the slots buffer is full, the incoming write is
silently discarded. The consumer processes what is already buffered
without being overwhelmed by new data. Useful for rate-limiting or
shedding load under pressure.

```mjs
import { push } from 'node:stream/iter';

// Accept up to 16 KB of buffered data; discard anything beyond that
const { writer, readable } = push({
  budget: 16384,
  backpressure: 'drop-newest',
});
```

```cjs
const { push } = require('node:stream/iter');

// Accept up to 16 KB of buffered data; discard anything beyond that
const { writer, readable } = push({
  budget: 16384,
  backpressure: 'drop-newest',
});
```

### Writer interface

A writer is any object conforming to the Writer interface. Only `write()` is
required; all other methods are optional.

Writer arguments use Web IDL conversion semantics. A chunk is a string, which
is UTF-8 encoded, or an {ArrayBuffer}, {SharedArrayBuffer}, or
{ArrayBufferView} (such as a {Buffer}, {DataView}, or any typed array), which
is written as its bytes (see [Byte streams][]). Any other value is converted to
a `USVString` and then UTF-8 encoded. `writev()` and
`writevSync()` accept any iterable object whose values can be converted to
chunks. Writer option dictionaries treat `null` as an empty dictionary and
ignore unknown members.

Arguments are converted before the write itself starts. If the conversion runs
user code (for example a `toString()` method, or the iterator of a `writev()`
argument) that writes to the same writer, those writes are ordered before the
write whose argument is being converted, and they count against the same
backpressure limits.

After `end()` or `endSync()` has been called, and until all buffered data has
been consumed, the writer is _closing_. While closing, `canWrite` is `null`,
`write()` and `writev()` reject with a `TypeError`, `writeSync()` and
`writevSync()` return `false`, `endSync()` returns `-1`, and calling `end()`
again returns the same promise as the first call.

Each async method has a synchronous `*Sync` counterpart designed for a
try-fallback pattern: attempt the fast synchronous path first, and fall back
to the async version only when the synchronous call indicates it could not
complete:

```mjs
if (!writer.writeSync(chunk)) await writer.write(chunk);
if (!writer.writevSync(chunks)) await writer.writev(chunks);
if (writer.endSync() < 0) await writer.end();
writer.fail(err);  // Always synchronous, no fallback needed
```

#### `writer.canWrite`

* {boolean|null}

Returns `true` if the slots buffer has physical capacity (buffered data is
below the configured byte budget), `false` if the budget is exhausted, or
`null` if the writer is closed or the consumer has disconnected.

This reports physical capacity independently of the backpressure policy. With
`'drop-oldest'` or `'drop-newest'`, writes still complete when this is `false`
by evicting buffered data or discarding the incoming data, respectively.

This is a hint, not a guarantee: the state can change between the check and
the write. Use [`ondrain()`][] to wait for capacity rather than polling.

#### `writer.end([options])`

* `options` {Object}
  * `signal` {AbortSignal} Cancel just this operation. The signal cancels only
    the pending `end()` call; it does not fail the writer itself.
* Returns: {Promise} Fulfills with the total number of bytes written.

Signals that no more data will be written. Writes already waiting for buffer
space remain ordered before the end of the stream, while later writes fail. If
data is outstanding, the returned promise fulfills after the consumer pulls
`done: true` beyond the final batch, or once the consumer has read the final
batch and then stops reading (for example, it breaks out of a `for await`
loop): all the data has been delivered. If the consumer stops before reading
all the data, the promise rejects. If no data is buffered or pending, the
writer closes immediately.

#### `writer.endSync()`

* Returns: {number} Total bytes written, or `-1` if ending cannot complete
  synchronously.

Synchronous variant of `writer.end()`. A return value of `-1` only indicates
that the operation could not complete synchronously; no assumption can be made
about whether closing has started or why it could not complete. Use the
try-fallback pattern to await completion:

```cjs
const result = writer.endSync();
if (result < 0) {
  writer.end();
}
```

#### `writer.fail([reason])`

* `reason` {any}

Put the writer into a terminal error state. If the writer is already closed
or errored, this is a no-op. Unlike `write()` and `end()`, `fail()` is
unconditionally synchronous because failing a writer is a pure state
transition with no async work to perform. The reason is stored and propagated
without modification. For the writers created by [`push()`][],
[`broadcast()`][], [`duplex()`][], [`fromWritable()`][],
[`filehandle.writer()`][], and a QUIC [`stream.writer`][], if `reason` is
omitted or `undefined`, the reason is an `AbortError` {DOMException}: later
writes, `end()`, consumers, and `writer.signal` all see that error. Other
falsy reasons, such as `null`, are kept as given.

#### `writer.signal`

* {AbortSignal}

An {AbortSignal} that aborts when the writer stops accepting data for any
reason other than `end()` or `endSync()`. It lets a producer that is not
currently writing learn that it should stop. This property is optional: a
writer that is not created by this module may not have it.

The writers created by [`push()`][], [`broadcast()`][], and [`duplex()`][]
have it. Their signal aborts:

* when the consumer stops reading (for example, it breaks out of a
  `for await` loop, or its iterator's `return()` or `throw()` is called). The
  reason is the error that later writes reject with: an `ERR_INVALID_STATE`
  `TypeError` when the consumer stopped with `return()` or `throw()`, or the
  error of a transform that threw.
* when `writer.fail()` is called, including by an aborted `signal` option of
  `push()`, `broadcast()`, or `duplex()`. The reason is the `fail()` reason:
  if `fail()` was called with no argument, the `AbortError` {DOMException}
  that the writer was failed with.
* for a `broadcast()` writer that is open or closing, when
  [`broadcast.cancel()`][] is called. The reason is the cancel reason, or an
  `ERR_INVALID_STATE` `TypeError` if none is given: the same value that the
  pending writes reject with.

The signal is aborted once the writer's state, pending writes, `end()` promise,
and drain waiters are updated, so abort listeners observe the stopped writer.
A writer that closes normally never aborts its signal.

Every access returns the same {AbortSignal}. It is created on first access, so
a writer whose `signal` is never read does not create one. If the writer has
already stopped when `signal` is first read, the signal is created already
aborted, with the same reason.

```mjs
import { push } from 'node:stream/iter';

const { writer, readable } = push();

// Stop producing when the writer stops, e.g. because the consumer did.
const timer = setInterval(() => writer.writeSync('tick'), 100);
writer.signal.addEventListener('abort', () => clearInterval(timer));

for await (const batch of readable) {
  break; // Aborts writer.signal, which clears the interval.
}
```

```cjs
const { push } = require('node:stream/iter');

async function run() {
  const { writer, readable } = push();

  // Stop producing when the writer stops, e.g. because the consumer did.
  const timer = setInterval(() => writer.writeSync('tick'), 100);
  writer.signal.addEventListener('abort', () => clearInterval(timer));

  for await (const batch of readable) {
    break; // Aborts writer.signal, which clears the interval.
  }
}

run().catch(console.error);
```

#### `writer[Symbol.asyncDispose]()`

If the writer is open, calls `writer.fail()`. If the writer is closing after
`end()` or `endSync()`, waits for buffered data to drain. If the writer is
already closed or errored, resolves immediately.

#### `writer.write(chunk[, options])`

* `chunk` {string|ArrayBuffer|SharedArrayBuffer|ArrayBufferView}
* `options` {Object}
  * `signal` {AbortSignal} Cancel just this write operation. The signal cancels
    only the pending `write()` call; it does not fail the writer itself.
* Returns: {Promise} Fulfills with `undefined` when buffer space is available.

Write a chunk.

#### `writer.writeSync(chunk)`

* `chunk` {string|ArrayBuffer|SharedArrayBuffer|ArrayBufferView}
* Returns: {boolean} `true` if the write was accepted, `false` if the
  buffer is full.

Synchronous write. Does not block; returns `false` if backpressure is active.

#### `writer.writev(chunks[, options])`

* `chunks` {Iterable} of {string|ArrayBuffer|SharedArrayBuffer|ArrayBufferView}
  values
* `options` {Object}
  * `signal` {AbortSignal} Cancel just this write operation. The signal cancels
    only the pending `writev()` call; it does not fail the writer itself.
* Returns: {Promise}

Write multiple chunks as a single batch.

#### `writer.writevSync(chunks)`

* `chunks` {Iterable} of {string|ArrayBuffer|SharedArrayBuffer|ArrayBufferView}
  values
* Returns: {boolean} `true` if the write was accepted, `false` if the
  buffer is full.

Synchronous batch write.

---
Source: Node.js documentation, https://nodejs.org/api/stream_iter.html. Licence: MIT.
