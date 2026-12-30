# Util: util.parseEnv(content)

* `content` {string}

The raw contents of a `.env` file.

* Returns: {Object}

Given an example `.env` file:

```cjs
const { parseEnv } = require('node:util');

parseEnv('HELLO=world\nHELLO=oh my\n');
// Returns: { HELLO: 'oh my' }
```

```mjs
import { parseEnv } from 'node:util';

parseEnv('HELLO=world\nHELLO=oh my\n');
// Returns: { HELLO: 'oh my' }
```

---
Source: Node.js documentation, https://nodejs.org/api/util.html. Licence: MIT.
