# Logger: logger.create([provider][, options])

* `provider` {Object} The provider that receives log events. **Default:**
  The value returned by [`logger.getDefaultProvider()`][].
* `options` {Object}
  * `name` {string} The logger name.
  * `bindings` {Object} Attributes included in every event from the logger.
    **Default:** `{}`.
* Returns: {Logger}

Creates a logger. If the first argument does not implement the provider
contract, it is treated as `options`.

```cjs
const { create, EventProvider } = require('node:logger');

const defaultLogger = create();

const provider = new EventProvider();
provider.on('log', (event) => {
  // Handle the structured event.
});
const eventLogger = create(provider, {
  name: 'api',
  bindings: { service: 'users' },
});
```

---
Source: Node.js documentation, https://nodejs.org/api/logger.html. Licence: MIT.
