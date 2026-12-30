# Iterable Streams: The stream/iter module

Most functions are available both as named exports and as properties of the
`Stream` namespace object. The classic stream adapters (`fromReadable()`,
`fromWritable()`, `toReadable()`, `toReadableSync()`, and `toWritable()`) and
the static helper objects (`Broadcast`, `Share`, and `SyncShare`) are named
exports only.

```mjs
// Named exports
import { from, pull, bytes, Stream } from 'node:stream/iter';

// Namespace access
Stream.from('hello');
```

Options dictionaries defined by the Iterable Streams API use Web IDL
conversion semantics. `null` is treated as an empty dictionary, unknown
members are ignored, and known members are converted to their declared types
before the operation runs. Conversion failures use Node.js error codes such as
`ERR_INVALID_ARG_TYPE`, `ERR_INVALID_ARG_VALUE`, and `ERR_OUT_OF_RANGE`.

```cjs
// Named exports
const { from, pull, bytes, Stream } = require('node:stream/iter');

// Namespace access
Stream.from('hello');
```

Including the `node:` prefix on the module specifier is optional.

---
Source: Node.js documentation, https://nodejs.org/api/stream_iter.html. Licence: MIT.
