# Logger: Class: Logger

### `new Logger([provider][, options])`

* `provider` {Object} The provider that receives log events. **Default:**
  The value returned by [`logger.getDefaultProvider()`][].
* `options` {Object}
  * `name` {string} The logger name.
  * `bindings` {Object} Attributes included in every event from the logger.

Equivalent to [`logger.create()`][].

### `logger.provider`

* {Object}

The provider used by the logger. The property is read-only.

### `logger.name`

* {string|undefined}

The logger name.

### `logger.bindings`

* {Object}

The shallowly frozen bindings associated with the logger.

### `logger.trace(message[, attributes])`

### `logger.debug(message[, attributes])`

### `logger.info(message[, attributes])`

### `logger.warn(message[, attributes])`

### `logger.error(message[, attributes])`

### `logger.fatal(message[, attributes])`

* `message` {any} The log message value.
* `attributes` {Object} Attributes associated with this event. **Default:** `{}`.

Creates a structured event at the corresponding level and passes it to the
provider if the provider enables that level.

When the provider is a [`ConsoleProvider`][], an [`EventProvider`][], or an
[`AggregateProvider`][] made up only of those providers and providers without
`isEnabled()`, these methods are resolved when the logger is created and again
whenever a provider's `level` changes. Methods for disabled levels are then a
shared no-op function, so calling them does not consult the provider. The
JavaScript engine can usually optimize such calls away entirely. Because of
this, methods for disabled levels do not validate their receiver or arguments.
For other providers, including providers that override `isEnabled()`, each call
checks `isEnabled()`.

```cjs
const { ConsoleProvider, create } = require('node:logger');

const provider = new ConsoleProvider({ level: 'info' });
const logger = create(provider);
logger.debug('not logged'); // No-op.
provider.level = 'debug';
logger.debug('logged');
```

```cjs
logger.info('request completed', {
  method: 'GET',
  statusCode: 200,
});
```

### `logger.log(level, message[, attributes])`

* `level` {string|Object} A built-in level name or an object containing a
  `name` {string} and integer `value` {number}.
* `message` {any} The log message value.
* `attributes` {Object} Attributes associated with this event. **Default:** `{}`.

Creates an event at a built-in or custom level.

```cjs
logger.log({ name: 'notice', value: 35 }, 'configuration reloaded');
```

### `logger.isEnabled(level)`

* `level` {string|Object} A built-in level name or custom level descriptor.
* Returns: {boolean}

Returns whether the provider enables the level for this logger.

### `logger.child(bindings[, options])`

* `bindings` {Object} Additional logger bindings.
* `options` {Object}
  * `name` {string} A name for the child. **Default:** The parent logger's name.
* Returns: {Logger}

Creates a logger that uses the same provider and adds to the parent's bindings.
Child bindings with the same key replace parent bindings.

---
Source: Node.js documentation, https://nodejs.org/api/logger.html. Licence: MIT.
