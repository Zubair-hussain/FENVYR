# Virtual File System: Use with Single Executable Applications

When running as a [Single Executable Application][] built with
`"useVfs": true` in the SEA configuration, the bundled assets are
automatically mounted as a read-only virtual file system and the injected
main script is executed from the root of the mount. No additional setup is
required. Since the mount point is reserved and chosen at runtime, bundled
code accesses the assets through `__dirname`-relative paths and relative
`require()` calls rather than through a fixed path:

```cjs
// In the SEA main script, __dirname is the root of the mounted assets.
const fs = require('node:fs');
const path = require('node:path');

const config = JSON.parse(
  fs.readFileSync(path.join(__dirname, 'config.json'), 'utf8'));
const template = fs.readFileSync(
  path.join(__dirname, 'templates/index.html'), 'utf8');
```

ESM entry points (`"mainFormat": "module"`) are supported: the main module
is loaded from inside the mount through the ESM loader, and
`import.meta.dirname` points at the mount root.

`"useVfs"` cannot be used together with `"useSnapshot"`; the SEA
configuration parser will error if the combination is detected. With
`"useCodeCache"`, every module in the mount is compiled at build time and its
code cache is embedded into the executable.

Instead of listing individual `"assets"`, the SEA configuration can point
`"vfsArchive"` at a prebuilt ZIP archive; the mount is then backed by a
[`ZipProvider`][] over the embedded archive, and each file is inflated when
it is read. See [Serving the assets from a ZIP archive][] for details.

See the [Single Executable Application][] documentation for more information
on creating SEA builds with assets.

---
Source: Node.js documentation, https://nodejs.org/api/vfs.html. Licence: MIT.
