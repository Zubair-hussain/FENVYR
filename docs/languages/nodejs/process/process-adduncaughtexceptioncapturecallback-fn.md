# Process: process.addUncaughtExceptionCaptureCallback(fn)

> Stability: 1 - Experimental

* `fn` {Function}

The `process.addUncaughtExceptionCaptureCallback()` function adds a callback
that will be invoked when an uncaught exception occurs, receiving the exception
value as its first argument.

Unlike [`process.setUncaughtExceptionCaptureCallback()`][], this function allows
multiple callbacks to be registered and does not conflict with the
[`domain`][] module. Callbacks are called in reverse order of registration
(most recent first). If a callback returns `true`, subsequent callbacks
and the default uncaught exception handling are skipped.

```mjs
import process from 'node:process';

process.addUncaughtExceptionCaptureCallback((err) => {
  console.error('Caught exception:', err.message);
  return true; // Indicates exception was handled
});
```

```cjs
process.addUncaughtExceptionCaptureCallback((err) => {
  console.error('Caught exception:', err.message);
  return true; // Indicates exception was handled
});
```

---
Source: Node.js documentation, https://nodejs.org/api/process.html. Licence: MIT.
