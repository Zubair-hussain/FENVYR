# Zlib: Threadpool usage and performance considerations

All `zlib` APIs, except those that are explicitly synchronous, use the Node.js
internal threadpool. This can lead to surprising effects and performance
limitations in some applications.

Creating and using a large number of zlib objects simultaneously can cause
significant memory fragmentation.

```mjs
import zlib from 'node:zlib';
import { Buffer } from 'node:buffer';

const payload = Buffer.from('This is some data');

// WARNING: DO NOT DO THIS!
for (let i = 0; i < 30000; ++i) {
  zlib.deflate(payload, (err, buffer) => {});
}
```

```cjs
const zlib = require('node:zlib');

const payload = Buffer.from('This is some data');

// WARNING: DO NOT DO THIS!
for (let i = 0; i < 30000; ++i) {
  zlib.deflate(payload, (err, buffer) => {});
}
```

In the preceding example, 30,000 deflate instances are created concurrently.
Because of how some operating systems handle memory allocation and
deallocation, this may lead to significant memory fragmentation.

It is strongly recommended that the results of compression
operations be cached to avoid duplication of effort.

Because the asynchronous `zlib` APIs run on the internal threadpool, the
input and output buffers are accessed by a worker thread through raw pointers
for the duration of the operation. The underlying `ArrayBuffer` of a buffer
passed to (or produced by) an asynchronous compress/decompress operation must
not be detached (for example with `ArrayBuffer.prototype.transfer()`),
transferred via a structured clone or `postMessage()`, or resized (with
`ResizableArrayBuffer.prototype.resize()`) until the operation has completed.
Doing so invalidates the memory the worker thread is reading or writing and
causes the operation to fail with an error.

---
Source: Node.js documentation, https://nodejs.org/api/zlib.html. Licence: MIT.
