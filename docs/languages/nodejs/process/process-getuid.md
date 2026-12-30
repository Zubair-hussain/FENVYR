# Process: process.getuid()

* Returns: {integer}

The `process.getuid()` method returns the numeric user identity of the process.
(See getuid(2).)

```mjs
import process from 'node:process';

if (process.getuid) {
  console.log(`Current uid: ${process.getuid()}`);
}
```

```cjs
if (process.getuid) {
  console.log(`Current uid: ${process.getuid()}`);
}
```

This function not available on Windows.

---
Source: Node.js documentation, https://nodejs.org/api/process.html. Licence: MIT.
