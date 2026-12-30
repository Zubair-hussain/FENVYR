# SharedStorageWorkletGlobalScope

> This is not standard.

The **`SharedStorageWorkletGlobalScope`** interface of the `Shared Storage API` represents the global scope of a `SharedStorageWorklet` module.

## Instance properties

- `sharedStorage` (read-only) (deprecated) (not standard)
  - : Contains an instance of the `WorkletSharedStorage` object, representing the shared storage for a particular origin as exposed in a worklet context.

## Instance methods

- `register()` (deprecated) (not standard)
  - : Registers an `operation` defined inside the current worklet module.

## Examples

```js
// ab-testing-worklet.js
class SelectURLOperation {
  async run(urls, data) {
    // Read the user's experiment group from shared storage
    const experimentGroup = await this.sharedStorage.get("ab-testing-group");

    // Return the group number
    return experimentGroup;
  }
}

register("ab-testing", SelectURLOperation);
```

See the [Shared Storage API](https://developer.mozilla.org/en-US/docs/Web/API/Shared_Storage_API) landing page for a walkthrough of this example and links to other examples.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SharedStorageWorkletGlobalScope. Licence: CC BY-SA 2.5, code examples CC0.
