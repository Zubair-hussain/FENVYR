# Logger: Provider contract

A provider is an object with a synchronous `log(event, context)` method. It may also
implement `isEnabled(level, context)` to prevent events from being composed:

```cjs
class CustomProvider {
  isEnabled(level, context) {
    return level.value >= 30;
  }

  log(event, context) {
    // Handle the structured event.
  }
}
```

The `level` passed to `isEnabled()` is a level descriptor, which is frozen for
built-in levels. The same `context` object is passed to both methods for every
event from a logger and contains the logger's `name` and `bindings`. Providers
should not modify it. Only an exact `false` return value disables the event. A
provider without `isEnabled()` receives every event.

Provider methods run synchronously in the logging call. Exceptions propagate to
the caller. A provider that performs asynchronous work must enqueue or copy the
event synchronously. A provider that serializes the `message` must either do so
synchronously or do so on a copy of the `message` that was created
synchronously.

---
Source: Node.js documentation, https://nodejs.org/api/logger.html. Licence: MIT.
