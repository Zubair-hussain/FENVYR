# Virtual File System: vfs.create([provider][, options])

* `provider` {VirtualProvider} The provider to use. **Default:**
  `new MemoryProvider()`.
* `options` {Object}
  * `emitExperimentalWarning` {boolean} Whether to emit an experimental warning
    when an instance is created. **Default:** `true`. Loading `node:vfs` emits
    the warning regardless of this option.
* Returns: {VirtualFileSystem}

Convenience factory equivalent to `new VirtualFileSystem(provider, options)`.

```cjs
const vfs = require('node:vfs');

// Default in-memory provider
const memoryVfs = vfs.create();

// Explicit provider
const realVfs = vfs.create(new vfs.RealFSProvider('/tmp/vfs-root'));
```

---
Source: Node.js documentation, https://nodejs.org/api/vfs.html. Licence: MIT.
