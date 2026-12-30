# Process: process.loadEnvFile(path)

* `path` {string | URL | Buffer | undefined}. **Default:** `'./.env'`

Loads the `.env` file into `process.env`. Usage of `NODE_OPTIONS`
in the `.env` file will not have any effect on Node.js.
If a variable is already set in `process.env`, its existing value takes
precedence and is not overwritten by the value from the `.env` file.

```cjs
const { loadEnvFile } = require('node:process');
loadEnvFile();
```

```mjs
import { loadEnvFile } from 'node:process';
loadEnvFile();
```

---
Source: Node.js documentation, https://nodejs.org/api/process.html. Licence: MIT.
