# Navigator: gpu property

The **`Navigator.gpu`** read-only property returns the `GPU` object for the current browsing context, which is the entry point for the `WebGPU API`.

## Value

A `GPU` object.

## Examples

```js
async function init() {
  if (!navigator.gpu) {
    throw Error("WebGPU not supported.");
  }

  const adapter = await navigator.gpu.requestAdapter();
  if (!adapter) {
    throw Error("Couldn't request WebGPU adapter.");
  }

  const device = await adapter.requestDevice();

  // …
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/gpu. Licence: CC BY-SA 2.5, code examples CC0.
