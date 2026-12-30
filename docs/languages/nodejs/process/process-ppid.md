# Process: process.ppid

* Type: {integer}

The `process.ppid` property returns the PID of the parent of the
current process.

```mjs
import { ppid } from 'node:process';

console.log(`The parent process is pid ${ppid}`);
```

```cjs
const { ppid } = require('node:process');

console.log(`The parent process is pid ${ppid}`);
```

---
Source: Node.js documentation, https://nodejs.org/api/process.html. Licence: MIT.
