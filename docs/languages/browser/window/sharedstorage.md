# Window: sharedStorage property

> This is not standard.

The global read-only **`sharedStorage`** property returns the `WindowSharedStorage` object for the current origin. This is the main entry point for writing data to shared storage using the [Shared Storage API](https://developer.mozilla.org/en-US/docs/Web/API/Shared_Storage_API).

> [!NOTE]
> `sharedStorage` is not available inside workers. It is implemented by `Window` and is also available in shared storage worklets (see `SharedStorageWorkletGlobalScope.sharedStorage`, which returns `WorkletSharedStorage`).

## Value

A `WindowSharedStorage` object instance.

## Examples

```js
window.sharedStorage
  .set("ab-testing-group", "0")
  .then(() => console.log("Value saved to shared storage"));
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/sharedStorage. Licence: CC BY-SA 2.5, code examples CC0.
