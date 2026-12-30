# GPUDeviceLostInfo

The **`GPUDeviceLostInfo`** interface of the `WebGPU API` represents the object returned when the `GPUDevice.lost` `Promise` resolves. This provides information as to why a device has been lost.

See the `GPUDevice.lost` page for more information about "lost" state.

## Instance properties

- `message` (read-only)
  - : A string providing a human-readable message that explains why the device was lost.
- `reason` (read-only)
  - : An enumerated value that defines the reason the device was lost in a machine-readable way.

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

  // Create a GPUDevice
  let device = await adapter.requestDevice(descriptor);

  // Use lost to handle lost devices
  device.lost.then((info) => {
    console.error(`WebGPU device was lost: ${info.message}`);
    device = null;
    if (info.reason !== "destroyed") {
      init();
    }
  });
  // …
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/GPUDeviceLostInfo. Licence: CC BY-SA 2.5, code examples CC0.
