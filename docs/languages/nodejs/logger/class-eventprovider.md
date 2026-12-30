# Logger: Class: EventProvider

* Extends: {EventEmitter}

For each enabled log event, the `EventProvider` first checks for listeners whose
event name exactly matches the level name. If any exist, it emits the event using
the level name. Otherwise, it emits a `'log'` event. Event selection is based
only on the level name, not its numeric value. The provider does not buffer log
events, so events emitted without a matching or fallback listener are discarded.

### `new EventProvider([options])`

* `options` {Object}
  * `level` {string|Object} The minimum enabled level. **Default:** `'trace'`.

### Event: `'<level name>'`

* `event` {Object} The structured log event.

Emitted synchronously when the provider has a listener for the exact level name.
This event takes precedence over the `'log'` event.

```mjs
import { create, EventProvider } from 'node:logger';

const ep = new EventProvider();

ep.on('warn', (event) => {
  // Receives all warn logs
});

ep.on('log', (event) => {
  // Receives all other logs
});

const logger = create(ep);
logger.warn('warning!');
logger.info('info!');
```

### Event: `'log'`

* `event` {Object} The structured log event.

Emitted synchronously when the provider has no listener for the event's level
name.

### `eventProvider.level`

* {Object}

The minimum level descriptor. Set this property to a built-in level name or a
custom level descriptor to update the minimum level.

---
Source: Node.js documentation, https://nodejs.org/api/logger.html. Licence: MIT.
