# Error: Static methods

- `Error.captureStackTrace()`
  - : A non-standard function that creates the `stack` property on the provided object.
- `Error.isError()`
  - : Returns `true` if the argument is an error, or `false` otherwise.
- `Error.prepareStackTrace()` (not standard) (optional)
  - : A non-standard function that, if provided by user code, is called by the JavaScript engine for thrown exceptions, allowing the user to provide custom formatting for stack traces. See the [V8 Stack Trace API](https://v8.dev/docs/stack-trace-api#customizing-stack-traces) docs.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Error. Licence: CC BY-SA 2.5, code examples CC0.
