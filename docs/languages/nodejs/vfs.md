# Virtual File System

> Stability: 1 - Experimental

The `node:vfs` module provides a virtual file system with a `node:fs`-like API.
It is useful for tests, fixtures, embedded assets, and other scenarios where you
need a self-contained file system without touching the actual file-system.

To access it:

```mjs
import vfs from 'node:vfs';
```

```cjs
const vfs = require('node:vfs');
```

This module is only available under the `node:` scheme. Loading it emits an
`ExperimentalWarning`.

---
Source: Node.js documentation, https://nodejs.org/api/vfs.html. Licence: MIT.
