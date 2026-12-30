# Iterable Streams: Sources

### `from(input)`

* `input` {string|ArrayBuffer|ArrayBufferView|Iterable|AsyncIterable|Object}
  Must not be `null` or `undefined`.
* Returns: {AsyncIterable} whose chunks fulfill with {Uint8Array\[]}.

Create an async byte stream from the given input. Strings are UTF-8 encoded.
`ArrayBuffer` and `ArrayBufferView` values are wrapped as `Uint8Array`, or
copied if they are shared or resizable (see [Byte streams][]). Arrays
and iterables in `input` are recursively flattened and normalized. Flattened
values may be split across implementation-defined bounded batches.

Objects implementing `Symbol.for('Stream.toAsyncStreamable')` or
`Symbol.for('Stream.toStreamable')` are converted via those protocols. The
`toAsyncStreamable` protocol takes precedence over `toStreamable`, which takes
precedence over the iteration protocols (`Symbol.asyncIterator`,
`Symbol.iterator`). A value that needs more than 100 of these conversions one
after the other (for example, an object whose conversion returns the object
itself) is rejected with a `RangeError` whose code is `ERR_INVALID_ARG_VALUE`.

The readable of a [`push()`][] stream without transforms, the iterables
returned by [`fromReadable()`][], and the results of `from()` itself already
yield normalized batches, so `from()` returns them unchanged.

Calls to the iterator's `next()` and `throw()` are handled in order: a call
made while an earlier one is pending (for example, while a promise in `input`
is awaited) waits for it. `return()` does not wait: every `next()` call still
pending fulfills with `{ done: true, value: undefined }` at once, every
`throw()` call still waiting rejects with its argument, `return()` fulfills at
once, and the iterator of `input` (and of any nested iterable being read) is
closed by calling its `return()` without waiting for it to settle. Results
that arrive later are discarded, and later `next()` calls fulfill with
`{ done: true, value: undefined }`.

A `throw(error)` call therefore waits until the `next()` calls made before it
have settled: they fulfill or reject as they would have, not with `error`.
It then closes the iterator of `input` as `return()` would, ignoring an error
from closing it, and rejects with `error`. If the pending `next()` never
settles, for example because `input` never produces another value, neither
does `throw()`: call `return()` to stop reading at once.

```mjs
import { Buffer } from 'node:buffer';
import { from, text } from 'node:stream/iter';

console.log(await text(from('hello')));       // 'hello'
console.log(await text(from(Buffer.from('hello')))); // 'hello'
```

```cjs
const { Buffer } = require('node:buffer');
const { from, text } = require('node:stream/iter');

async function run() {
  console.log(await text(from('hello')));       // 'hello'
  console.log(await text(from(Buffer.from('hello')))); // 'hello'
}

run().catch(console.error);
```

### `fromSync(input)`

* `input` {string|ArrayBuffer|ArrayBufferView|Iterable|Object}
  Must not be `null` or `undefined`.
* Returns: {Iterable} whose chunks return {Uint8Array\[]}

Synchronous version of [`from()`][]. Returns a sync iterable. Cannot accept
async iterables or promises. Objects implementing
`Symbol.for('Stream.toStreamable')` are converted via that protocol (takes
precedence over `Symbol.iterator`). The `toAsyncStreamable` protocol is not
used: an object that implements only `Symbol.for('Stream.toAsyncStreamable')`
is rejected with a `TypeError`, and an object that also implements
`Symbol.for('Stream.toStreamable')` or `Symbol.iterator` is converted through
those.

```mjs
import { fromSync, textSync } from 'node:stream/iter';

console.log(textSync(fromSync('hello'))); // 'hello'
```

```cjs
const { fromSync, textSync } = require('node:stream/iter');

console.log(textSync(fromSync('hello'))); // 'hello'
```

---
Source: Node.js documentation, https://nodejs.org/api/stream_iter.html. Licence: MIT.
