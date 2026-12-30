# Iterable Streams: Push streams

### `push([...transforms][, options])`

* `...transforms` {Function|Object} Optional transforms applied to the
  readable side.
* `options` {Object}
  * `budget` {number} Maximum number of buffered bytes before
    backpressure is applied. Must be a positive integer.
    **Default:** `16384`.
  * `backpressure` {string} Backpressure policy: `'strict'`, `'unbounded'`,
    `'drop-oldest'`, or `'drop-newest'`. **Default:** `'strict'`.
  * `signal` {AbortSignal} Abort the stream. The signal remains active while
    buffered data drains after `writer.end()`; aborting during that time fails
    the writer and rejects the pending `end()` promise.
* Returns: {Object}
  * `writer` {Writable} The writer side.
  * `readable` {AsyncIterable} whose chunks fulfill with {Uint8Array\[]}

Create a push stream with backpressure. The writer pushes data in; the
readable side is consumed as an async iterable.

```mjs
import { push, text } from 'node:stream/iter';

const { writer, readable } = push();

// Producer and consumer must run concurrently. With strict backpressure
// (the default), awaited writes block until the consumer reads.
const producing = (async () => {
  await writer.write('hello');
  await writer.write(' world');
  await writer.end();
})();

console.log(await text(readable)); // 'hello world'
await producing;
```

```cjs
const { push, text } = require('node:stream/iter');

async function run() {
  const { writer, readable } = push();

  // Producer and consumer must run concurrently. With strict backpressure
  // (the default), awaited writes block until the consumer reads.
  const producing = (async () => {
    await writer.write('hello');
    await writer.write(' world');
    await writer.end();
  })();

  console.log(await text(readable)); // 'hello world'
  await producing;
}

run().catch(console.error);
```

The writer returned by `push()` conforms to the \[Writer interface]\[].

Zero-length chunks are accepted without being buffered: they are not delivered
to the consumer, and `writeSync()` and `write()` report success for them even
when backpressure is active.

Calling `throw(error)` on the readable's iterator waits until the reads made
before it have settled: they get the data written, the end, or the writer's
error, as they would have. It then stops the consumer as `return()` does, and
rejects with `error`. The writer sees the consumer stop as after `return()`,
not `error`: its pending and later writes reject with an `ERR_INVALID_STATE`
`TypeError`, `writer.signal` aborts with that error, and drain waiters resolve
with `false`. Later reads fulfill with `{ done: true, value: undefined }`. With
no read pending, `throw()` acts at once; a `return()` made while it waits
settles the pending reads with `{ done: true, value: undefined }`, and the
`throw()` then rejects with `error`.

When `readable` has transforms, its iterator's `return()` stops them as
[`pull()`][]'s `return()` does: their `signal` is aborted, a pending read
fulfills with `{ done: true, value: undefined }` at once, later reads report
the end, and no transform receives the flush signal (`null`). The writer is
then cancelled, as when a consumer without transforms stops reading.

---
Source: Node.js documentation, https://nodejs.org/api/stream_iter.html. Licence: MIT.
