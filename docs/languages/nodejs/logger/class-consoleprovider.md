# Logger: Class: ConsoleProvider

The `ConsoleProvider` serializes each event and writes it followed by a newline
to stdout or stderr. Events are serialized as JSON by default.

### `new ConsoleProvider([options])`

* `options` {Object}
  * `destination` {string} Either `'stdout'` or `'stderr'`. **Default:**
    `'stdout'`.
  * `flatten` {boolean} Whether to copy bindings and attributes into the
    top-level serialized record. **Default:** `false`.
  * `level` {string|Object} The minimum enabled level. **Default:** `'info'`.
  * `maxLength` {number} The maximum number of characters to buffer. Records
    are written before the buffer would exceed it, and a record longer than
    `maxLength` by itself is dropped. **Default:** `0`, for no limit.
  * `minLength` {number} When greater than `0`, records are buffered until at
    least this many characters are, and are not written at the end of each
    turn of the event loop. Must be less than 1 MiB. **Default:** `0`.
  * `periodicFlush` {number} The interval in milliseconds at which buffered
    records are written. Useful with `minLength`. **Default:** `0`, for no
    periodic flush.
  * `pid` {boolean} Whether to add the process ID as a top-level `pid` property
    to serialized records. **Default:** `false`.
  * `serializer` {Function} A function that receives a log record and returns
    a string. **Default:** A JSON serializer.
  * `sync` {boolean} Whether each record is written as soon as it is logged.
    **Default:** `false`.

When `flatten` is `true`, bindings are copied into the top-level record first,
followed by attributes. Attributes therefore replace bindings with the same
property name. The level descriptor is emitted as a numeric `level` property and
a string `levelName` property. The `level`, `levelName`, `message`, `name`, and
`timestamp` event properties, along with `pid` when enabled, take precedence
over both. The original `bindings` and `attributes` containers are not included
in the record.

The default serializer follows [`JSON.stringify()`][] semantics, including
calling `toJSON()` methods, with these additions:

* `BigInt` values are serialized as decimal strings.
* `Error` objects include their `name`, `message`, and `stack`, along with
  `code`, `cause`, `errors`, and enumerable properties when present.
* Circular references are serialized as the string `'[Circular]'`.

Values that [`JSON.stringify()`][] normally omits, such as `undefined`,
functions, and symbols used as object properties, are still omitted.

[`util.inspect()`][] can be used when JavaScript-style diagnostic output is
preferred over JSON:

```cjs
const { ConsoleProvider, create } = require('node:logger');
const { inspect } = require('node:util');

const logger = create(new ConsoleProvider({ serializer: inspect }));
logger.info('started', { processId: 1n });
```

### Writing records

Records are buffered, then written synchronously, in a single batch:

* By default, at the end of the current turn of the event loop, or as soon as
  32 KiB of records are buffered.
* With `sync`, as soon as each record is logged.
* With `minLength`, once that many characters are buffered, or on
  `periodicFlush`.
* When [`consoleProvider.flush()`][] or [`consoleProvider.flushSync()`][] is
  called.
* When the process or worker thread exits, including through
  `process.exit()`. Records logged from `'exit'` listeners are written
  immediately.

Since writes are synchronous, they block the thread while the destination is
not accepting data, for example while a pipe is full because its reader is
slow. Records are never written from another thread, and are never dropped
because the destination is slow.

Records still buffered when a worker is stopped with [`worker.terminate()`][]
are lost.

#### Worker threads

Each thread has its own default provider, and its own `ConsoleProvider`
instances. Records written by different threads never interleave, whatever
their size and whatever stdout or stderr refers to. Without coordination, the
operating system only guarantees that small writes to pipes are not interleaved
(up to 4096 bytes on Linux and 512 bytes on macOS), and records split across
writes can be corrupted.

When `node:logger` is loaded in the main thread, it creates a lock shared
with every worker created afterwards, including nested workers. Each thread
takes it while writing a batch to stdout or stderr directly. **For the best
performance, load `node:logger` in the main thread before creating
workers**, even if the main thread does not log:

```cjs
require('node:logger');
const { Worker } = require('node:worker_threads');

new Worker('./worker.js');
```

Workers created before that, and the workers they create, write their batches
through their own `process.stdout` and `process.stderr` instead, which Node.js
forwards to the main thread. This is slower, the batches are written
asynchronously even with `sync`, and records still being forwarded when a
worker is stopped with [`worker.terminate()`][] are lost. In the main thread,
batches are queued after any data pending in `process.stdout` or
`process.stderr`, such as forwarded output or `console.log()` output, rather
than written directly.

The lock covers both stdout and stderr, and is shared with every copy of the
[`@nodejs/logger`][] package that uses the same lock version. Other writers
that use the file descriptors directly from other threads are not coordinated. If a thread stops
while holding the lock, for example because of [`worker.terminate()`][], other
threads take it over after 2 seconds.

### `consoleProvider.destination`

* {string}

The configured destination.

### `consoleProvider.flatten`

* {boolean}

Whether bindings and attributes are flattened into the serialized record.

### `consoleProvider.level`

* {Object}

The minimum level descriptor. Set this property to a built-in level name or a
custom level descriptor to update the minimum level.

### `consoleProvider.pid`

* {boolean}

Whether serialized records include the process ID.

### `consoleProvider.serializer`

* {Function}

The configured serializer.

### `consoleProvider.stream`

* {fs.Utf8Stream}

The underlying [`fs.Utf8Stream`][], used in synchronous mode. Its `'drop'`
event reports records dropped because of `maxLength`, and its `'error'` event
reports write errors, synchronously with `sync` and asynchronously otherwise.
Records that could not be written are discarded. Writing to the stream
directly bypasses the provider's batching and stdio lock.

### `consoleProvider.flush([callback])`

* `callback` {Function} Called with `null`, or the write error, once buffered
  records are written.

Writes buffered records synchronously, then calls `callback` asynchronously.
Without `callback`, a write error is emitted as an `'error'` event on
[`consoleProvider.stream`][].

### `consoleProvider.flushSync()`

Writes buffered records synchronously. Throws write errors.

---
Source: Node.js documentation, https://nodejs.org/api/logger.html. Licence: MIT.
