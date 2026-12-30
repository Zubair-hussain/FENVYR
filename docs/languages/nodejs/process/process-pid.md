# Process: process.pid

* Type: {integer}

The `process.pid` property returns the PID of the process.

```mjs
import { pid } from 'node:process';

console.log(`This process is pid ${pid}`);
```

```cjs
const { pid } = require('node:process');

console.log(`This process is pid ${pid}`);
```

---
Source: Node.js documentation, https://nodejs.org/api/process.html. Licence: MIT.
