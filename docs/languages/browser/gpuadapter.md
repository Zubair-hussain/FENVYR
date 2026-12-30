# GPUAdapter

The **`GPUAdapter`** interface of the `WebGPU API` represents a GPU adapter. From this you can request a `GPUDevice`, adapter info, features, and limits.

A `GPUAdapter` object is requested using the `GPU.requestAdapter()` method.

## Instance properties

- `features` (read-only)
  - : A `GPUSupportedFeatures` object that describes additional functionality supported by the adapter.
- `info` (read-only)
  - : A `GPUAdapterInfo` object containing identifying information about the adapter.
- `limits` (read-only)
  - : A `GPUSupportedLimits` object that describes the limits supported by the adapter.

### Deprecated properties

- `isFallbackAdapter` (read-only) (deprecated) (not standard)
  - : A boolean value. Returns `true` if the adapter is a [fallback adapter](https://developer.mozilla.org/en-US/docs/Web/API/GPU/requestAdapter#fallback_adapters), and `false` if not. This property has been removed from the web platform. Use `GPUAdapterInfo.isFallbackAdapter` instead.

## Instance methods

- `requestAdapterInfo()` (deprecated) (not standard)
  - : Returns a `Promise` that fulfills with a `GPUAdapterInfo` object containing identifying information about the adapter.
- `requestDevice()`
  - : Returns a `Promise` that fulfills with a `GPUDevice` object, which is the primary interface for communicating with the GPU.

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
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/GPUAdapter. Licence: CC BY-SA 2.5, code examples CC0.
