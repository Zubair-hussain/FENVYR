# Virtual File System: The reserved root directory

While any virtual file system is mounted, the directory that holds the mount
points can be read through [`node:fs`][]. [`vfs.vfsBase()`][] returns its path,
`path.join(os.devNull, 'vfs')`. It contains a directory for every mounted file
system, named like the last segment of its [`vfs.mountPoint`][].

```cjs
const vfs = require('node:vfs');
const fs = require('node:fs');
const path = require('node:path');

const root = vfs.vfsBase();
const assets = vfs.create();
assets.writeFileSync('/logo.svg', '<svg/>');
const mountPoint = assets.mount();

const name = path.basename(mountPoint);
fs.readdirSync(root); // [ name ]
fs.readdirSync(root, { recursive: true }); // [ name, `${name}/logo.svg` ]
```

The root directory itself is read-only. Creating, removing, or changing its
entries fails with `EROFS`, while the file systems its entries lead to can be
written to as usual. When nothing is mounted, the root directory does not exist.

---
Source: Node.js documentation, https://nodejs.org/api/vfs.html. Licence: MIT.
