# Logger: logger.setDefaultProvider(provider)

* `provider` {Object} The provider to use by default.

Sets the provider used when a logger is created without an explicit provider.
Existing loggers retain their provider.

```cjs
const create = require('node:logger');

create.setDefaultProvider(new create.EventProvider());
const logger = create();
```

When `provider` differs from the current default, the process emits the
[`'defaultLoggerProviderChanged'`][] event with `provider` and the current
default provider. This event allows an application to detect when a dependency
changes the default provider. If the application does not wish to allow the
default provider to be changed, it can throw an error synchronously which will
be propagated up to the code that called `setDefaultProvider()`.

Calling `setDefaultProvider()` from a `'defaultLoggerProviderChanged'` listener
throws an `ERR_INVALID_STATE` error.

### Event: `'defaultLoggerProviderChanged'`

* `provider` {Object} The new default logger provider.
* `defaultProvider` {Object|undefined} The default logger provider at the time
  the event is emitted.

Emitted on `process`, synchronously, when [`logger.setDefaultProvider()`][] is
called with a provider that differs from the current default provider.

```cjs
process.on('defaultLoggerProviderChanged', (provider, defaultProvider) => {
  throw new Error('The default logger provider is managed by the application');
});
```

---
Source: Node.js documentation, https://nodejs.org/api/logger.html. Licence: MIT.
