# Worker threads: worker_threads.isInternalThread

* Type: {boolean}

Always `false`. Node.js no longer runs user-visible code in internal [`Worker`][]
threads, so this is retained only for backward compatibility.

```mjs
// main.js
import { isInternalThread } from 'node:worker_threads';
console.log(isInternalThread);  // false
```

```cjs
// main.js
const { isInternalThread } = require('node:worker_threads');
console.log(isInternalThread);  // false
```

---
Source: Node.js documentation, https://nodejs.org/api/worker_threads.html. Licence: MIT.
