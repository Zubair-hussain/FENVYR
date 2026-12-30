# SharedStorage

> This is not standard.

The **`SharedStorage`** interface of the `Shared Storage API` represents the shared storage for a particular origin, defining methods to write data to the shared storage.

`SharedStorage` is the base class for:

- `WindowSharedStorage`, accessed via `Window.sharedStorage`.
- `WorkletSharedStorage`, accessed via `SharedStorageWorkletGlobalScope.sharedStorage`.

## Instance methods

- `append()` (deprecated) (not standard)
  - : Appends a string to the value of an existing key-value pair in the current origin's shared storage.
- `clear()` (deprecated) (not standard)
  - : Clears the current origin's shared storage, removing all data from it.
- `delete()` (deprecated) (not standard)
  - : Deletes an existing key-value pair from the current origin's shared storage.
- `set()` (deprecated) (not standard)
  - : Stores a new key-value pair in the current origin's shared storage or updates an existing one.

## Examples

```js
window.sharedStorage
  .set("ab-testing-group", "0")
  .then(() => console.log("Value saved to shared storage"));
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SharedStorage. Licence: CC BY-SA 2.5, code examples CC0.
