# Worker threads: worker_threads.isMainThread

* Type: {boolean}

Is `true` if this code is not running inside of a [`Worker`][] thread.

```mjs
import { Worker, isMainThread } from 'node:worker_threads';

if (isMainThread) {
  // This re-loads the current file inside a Worker instance.
  new Worker(new URL(import.meta.url));
} else {
  console.log('Inside Worker!');
  console.log(isMainThread);  // Prints 'false'.
}
```

```cjs
const { Worker, isMainThread } = require('node:worker_threads');

if (isMainThread) {
  // This re-loads the current file inside a Worker instance.
  new Worker(__filename);
} else {
  console.log('Inside Worker!');
  console.log(isMainThread);  // Prints 'false'.
}
```

---
Source: Node.js documentation, https://nodejs.org/api/worker_threads.html. Licence: MIT.
