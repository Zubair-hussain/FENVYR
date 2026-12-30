# Iterable Streams: Pipelines

### `pipeTo(source[, ...transforms], writer[, options])`

* `source` {AsyncIterable|Iterable} The data source.
* `...transforms` {Function|Object} Zero or more transforms to apply.
* `writer` {Object} Destination with `write(chunk)` method.
* `options` {Object}
  * `signal` {AbortSignal} Abort the pipeline. Aborting fails the destination
    writer unless `preventFail` is `true`. The signal is passed to the
    writer's `write()`, `writev()` and `end()` in an options object, the same
    object for every call.
  * `preventClose` {boolean} If `true`, do not call `writer.end()` when
    the source ends. **Default:** `false`.
  * `preventFail` {boolean} If `true`, do not call `writer.fail()` on
    error. **Default:** `false`.
* Returns: {Promise} Fulfills with the total number of bytes written.

Pipe a source through transforms into a writer. If the writer has a
`writev(chunks)` method, entire batches are passed in a single call (enabling
scatter/gather I/O).

If the writer implements the optional `*Sync` methods (`writeSync`, `writevSync`,
`endSync`), `pipeTo()` will attempt to use the synchronous methods
first as a fast path, and fall back to the async versions only when the sync
methods indicate they cannot complete (e.g., backpressure or waiting for the
next tick). `fail()` is always called synchronously.

When the pipe fails, `writer.fail()` is called with the error (unless
`preventFail` is `true`) only if the writer is still open. A writer whose
`canWrite` is `null` because it is closing (for example, because another
producer called `writer.end()`), closed, or errored is left as it is, so that
a closing writer can still deliver its data. The returned promise rejects with
the error either way. A writer that was open when `pipeTo()` called its
`endSync()` or `end()` is closing because of the pipe, so an error after that,
for example `signal` aborting while `end()` is pending, still fails it.

```mjs
import { from, pipeTo } from 'node:stream/iter';
import { compressGzip } from 'node:zlib/iter';
import { open } from 'node:fs/promises';

const fh = await open('output.gz', 'w');
const totalBytes = await pipeTo(
  from('Hello, world!'),
  compressGzip(),
  fh.writer({ autoClose: true }),
);
```

```cjs
const { from, pipeTo } = require('node:stream/iter');
const { compressGzip } = require('node:zlib/iter');
const { open } = require('node:fs/promises');

async function run() {
  const fh = await open('output.gz', 'w');
  const totalBytes = await pipeTo(
    from('Hello, world!'),
    compressGzip(),
    fh.writer({ autoClose: true }),
  );
}

run().catch(console.error);
```

### `pipeToSync(source[, ...transforms], writer[, options])`

* `source` {Iterable} The sync data source.
* `...transforms` {Function|Object} Zero or more sync transforms.
* `writer` {Object} Destination with a `writeSync(chunk)` method.
* `options` {Object}
  * `failOnIncompleteClose` {boolean} If `true`, call `writer.fail()` when
    `writer.endSync()` cannot close the writer synchronously. Ignored when
    `preventFail` is `true`. This option is a Node.js extension.
    **Default:** `false`.
  * `preventClose` {boolean} **Default:** `false`.
  * `preventFail` {boolean} **Default:** `false`.
* Returns: {number} Total bytes written.

Synchronous version of [`pipeTo()`][]. The `source`, all transforms, and the
`writer` must be synchronous. Cannot accept async iterables or promises.

The `writer` must have a `writeSync()` method. The other methods are
optional: `writevSync()` is used for batches of more than one chunk if it is
present, `endSync()` is called to close the writer (unless `preventClose` is
`true`), and `fail()` is called if the pipe fails (unless `preventFail` is
`true`). A writer without `endSync()` is not closed.

`pipeToSync()` never falls back to the asynchronous writer methods. If
`writer.endSync()` returns `-1` because the writer cannot close synchronously
(for example, a `push()` writer whose consumer has not read all of the data
yet), `pipeToSync()` throws `ERR_INVALID_STATE`. All of the data was accepted
by then, so by default the writer is not failed: it can still be closed, for
example with `await writer.end()`. If the writer cannot be closed any other
way (for example, it has no `end()` method), or the caller will not close it,
set `failOnIncompleteClose` to fail it with the thrown error instead.

If `writeSync()` or `writevSync()` returns `false`, `pipeToSync()` throws an
`ERR_OUT_OF_RANGE` `RangeError`, since the writer's byte budget is exhausted.
When a write is refused, or `endSync()` returns `-1`, because the writer has
stopped (for example, it was failed, or its consumer stopped reading),
`pipeToSync()` instead throws the reason the writer stopped: if
[`writer.signal`][] is an aborted {AbortSignal}, its `reason` is thrown in place
of the `RangeError` or `TypeError`. `writer.signal` is read only in these cases,
so a writer that creates it lazily does not create it for a pipe that succeeds.

If a write is refused by a writer that has not stopped but whose `canWrite` is
`null` because it is closed or closing, `pipeToSync()` throws an
`ERR_INVALID_STATE` `TypeError` saying that the writer is closed, instead of
the `RangeError`. `canWrite` is read only once a write was refused.

As for [`pipeTo()`][], only a writer that is still open is failed when the
pipe fails: a writer that is closing, closed, or errored is left as it is, and
`pipeToSync()` throws the error. `failOnIncompleteClose` is an explicit
request, so it still fails a writer that `endSync()` left closing.

### `pull(source[, ...transforms][, options])`

* `source` {AsyncIterable|Iterable} The data source.
* `...transforms` {Function|Object} Zero or more transforms to apply.
* `options` {Object}
  * `signal` {AbortSignal} Abort the pipeline.
* Returns: {AsyncIterable} whose chunks fulfill with {Uint8Array\[]}

Create a lazy async pipeline. Source conversion and streamable protocol
dispatch occur when `pull()` is called, but data is not read from `source`
until the returned iterable is consumed. Transforms are applied in order.

When `signal` aborts, the pending read (or the next one) rejects with
`signal.reason`, and so does every later read. If `signal` is already aborted,
`pull()` still returns an iterable; reading from it rejects with
`signal.reason` without reading from `source`. Once the iterator's `return()`
has been called, or a `throw()` has run (see below), reads fulfill with
`{ done: true, value: undefined }` instead. The same applies to the consumers
that [`broadcast.push()`][] and [`share.pull()`][] create with a `signal` that
is already aborted.

If the iterator's `return()` is called while a read is pending, the
transforms' `signal` is aborted, the pending read (and any read queued after
it) fulfills with `{ done: true, value: undefined }` at once, as does
`return()`, and the iterators of the stateful transforms and then the
source's are closed, outermost first, by calling their `return()` without
waiting for it to settle. The same order is used when `signal` aborts while a
read is pending. A result that
arrives later is discarded, and later reads fulfill with
`{ done: true, value: undefined }`. No transform receives the flush signal
(`null`) once `return()` has been called, even if the source ends afterwards.

The iterator's `throw(error)` is handled in order with `next()`, as for
[`from()`][]: it waits until the reads made before it have settled, which
fulfill or reject as they would have, not with `error`. It then stops the
pipeline as a `return()` made at that time would (the transforms' `signal`
aborts with an `AbortError` {DOMException}, and the transforms and the source
are closed, errors from closing them ignored), and rejects with `error`. Later
reads fulfill with `{ done: true, value: undefined }`. A `return()` made while
a `throw()` waits stops the pipeline at once: the pending reads fulfill with
`{ done: true, value: undefined }`, and the `throw()` rejects with its
argument.

```mjs
import { from, pull, text } from 'node:stream/iter';

const asciiUpper = (chunks) => {
  if (chunks === null) return null;
  return chunks.map((c) => {
    for (let i = 0; i < c.length; i++) {
      c[i] -= (c[i] >= 97 && c[i] <= 122) * 32;
    }
    return c;
  });
};

const result = pull(from('hello'), asciiUpper);
console.log(await text(result)); // 'HELLO'
```

```cjs
const { from, pull, text } = require('node:stream/iter');

const asciiUpper = (chunks) => {
  if (chunks === null) return null;
  return chunks.map((c) => {
    for (let i = 0; i < c.length; i++) {
      c[i] -= (c[i] >= 97 && c[i] <= 122) * 32;
    }
    return c;
  });
};

async function run() {
  const result = pull(from('hello'), asciiUpper);
  console.log(await text(result)); // 'HELLO'
}

run().catch(console.error);
```

Using an `AbortSignal`:

```mjs
import { pull } from 'node:stream/iter';

const ac = new AbortController();
const result = pull(source, transform, { signal: ac.signal });
ac.abort(); // Pipeline throws AbortError on next iteration
```

```cjs
const { pull } = require('node:stream/iter');

const ac = new AbortController();
const result = pull(source, transform, { signal: ac.signal });
ac.abort(); // Pipeline throws AbortError on next iteration
```

### `pullSync(source[, ...transforms])`

* `source` {Iterable} The sync data source.
* `...transforms` {Function|Object} Zero or more sync transforms.
* Returns: {Iterable} whose chunks return {Uint8Array\[]}

Synchronous version of [`pull()`][]. Source conversion and streamable protocol
dispatch occur when `pullSync()` is called. All transforms must be synchronous.

---
Source: Node.js documentation, https://nodejs.org/api/stream_iter.html. Licence: MIT.
