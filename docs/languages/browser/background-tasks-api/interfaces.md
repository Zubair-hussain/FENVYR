# Background Tasks API: Interfaces

The Background Tasks API adds only one new interface:

- `IdleDeadline`
  - : An object of this type is passed to the idle callback to provide an estimate of how long the idle period is expected to last, as well as whether or not the callback is running because its timeout period has expired.

The `Window` interface is also augmented by this API to offer the new `requestIdleCallback()` and `cancelIdleCallback()` methods.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Background_Tasks_API. Licence: CC BY-SA 2.5, code examples CC0.
