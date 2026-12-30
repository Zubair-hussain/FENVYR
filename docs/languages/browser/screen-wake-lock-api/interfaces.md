# Screen Wake Lock API: Interfaces

- `WakeLock`
  - : Prevents device screens from dimming or locking when an application needs to keep running.
- `WakeLockSentinel`
  - : Provides a handle to the underlying platform wake lock and if referenced can be manually released and reacquired. Get an instance of the object by calling `WakeLock.request`.

### Extensions to other interfaces

- `Navigator.wakeLock` (read-only)
  - : Returns a `WakeLock` object instance, from which all other functionality can be accessed.

- [`Permissions-Policy: screen-wake-lock`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Permissions-Policy/screen-wake-lock)
  - : Access to the API is gated by the [`Permissions-Policy`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Permissions-Policy) directive `screen-wake-lock`.
    See [Security considerations](#security_considerations) below.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Screen_Wake_Lock_API. Licence: CC BY-SA 2.5, code examples CC0.
