# Logger

> Stability: 1.0 - Early development

The `node:logger` module provides a structured logging facade. A logger
composes log events and passes them to a provider. Providers control filtering,
encoding, buffering, and output. Libraries can log through a logger without
deciding where their logs go, and applications choose the provider.

This module is only available under the `node:` scheme, and only when the
[`--experimental-logger`][] flag is enabled.

```mjs
import create from 'node:logger';

const logger = create({ name: 'example' });
logger.info('server started', { port: 3000 });
```

```cjs
const create = require('node:logger');

const logger = create({ name: 'example' });
logger.info('server started', { port: 3000 });
```

The module exports the [`logger.create()`][] function, with the other exports
as properties of it. ES modules can also import each export by name.

The implementation is shared with the [`@nodejs/logger`][] package, and the
two interoperate: see [`logger.getDefaultProvider()`][].

---
Source: Node.js documentation, https://nodejs.org/api/logger.html. Licence: MIT.
