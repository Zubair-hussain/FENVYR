# LockManager

The **`LockManager`** interface of the [Web Locks API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Locks_API) provides methods for requesting a new `Lock` object and querying for an existing `Lock` object. To get an instance of `LockManager`, call `navigator.locks`.

## Instance methods

- `LockManager.request()`
  - : Requests a `Lock` object with parameters specifying its name and characteristics.
- `LockManager.query()`
  - : Returns a `Promise` that resolves with an object that contains information about held and pending locks.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/LockManager. Licence: CC BY-SA 2.5, code examples CC0.
