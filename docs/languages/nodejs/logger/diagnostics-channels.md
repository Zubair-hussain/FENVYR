# Logger: Diagnostics channels

Every enabled log event is traced through the `nodejs:logger:log`
[`TracingChannel`][] while it is delivered to the logger's provider, whenever
the channel has subscribers. Tools such as APM agents only need to subscribe;
no change to how the application configures its loggers or providers is
needed. The underlying channels are:

* `tracing:nodejs:logger:log:start`: Published before the provider's `log()`
  method is called.
* `tracing:nodejs:logger:log:end`: Published after the provider's `log()`
  method returns or throws.
* `tracing:nodejs:logger:log:error`: Published, before `end`, if the
  provider's `log()` method throws.

The message published to each channel is an object with the following
properties:

* `event` {Object} The [log event][] passed to the provider. This is the real
  event object, not a copy.
* `context` {Object} The context passed to the provider, containing the
  logger's `name` and `bindings`.
* `error` {any} Set if the provider's `log()` method throws.
* `result` {any} Set to the return value of the provider's `log()` method.

The same message object is published to every channel for a given event, so
`start` subscribers can modify the event before the provider receives it, and
`end` subscribers can restore it afterwards. When the channel has subscribers,
`event.attributes` is always a new, mutable object, even if no attributes were
passed. `event.bindings` may be the logger's shared, frozen bindings, so it must
be replaced rather than modified:

```cjs
const { tracingChannel } = require('node:diagnostics_channel');

const original = new WeakMap();
tracingChannel('nodejs:logger:log').subscribe({
  start(message) {
    const { event } = message;
    event.attributes.traceId = getCurrentTraceId();
    original.set(message, event.bindings);
    event.bindings = { ...event.bindings, service: 'checkout' };
  },
  end(message) {
    message.event.bindings = original.get(message);
  },
  asyncStart() {},
  asyncEnd() {},
  error() {},
});
```

Stores bound to the `start` channel with [`channel.bindStore()`][] are active
while the provider runs.

Only events that the logger's provider enables are published. Events for
disabled levels are discarded before an event is composed, so they never reach
the channel.

---
Source: Node.js documentation, https://nodejs.org/api/logger.html. Licence: MIT.
