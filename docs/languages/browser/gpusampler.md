# GPUSampler

The **`GPUSampler`** interface of the `WebGPU API` represents an object that can control how shaders transform and filter texture resource data.

A `GPUSampler` object instance is created using the `GPUDevice.createSampler()` method.

## Instance properties

- `label`
  - : A string providing a label that can be used to identify the object, for example in `GPUError` messages or console warnings.

## Examples

The following snippet creates a `GPUSampler` that does trilinear filtering and repeats texture coordinates:

```js
// …
const sampler = device.createSampler({
  addressModeU: "repeat",
  addressModeV: "repeat",
  magFilter: "linear",
  minFilter: "linear",
  mipmapFilter: "linear",
});
```

The WebGPU samples [Shadow Mapping sample](https://webgpu.github.io/webgpu-samples/samples/shadowMapping/) uses comparison samplers to sample from a depth texture to render shadows.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/GPUSampler. Licence: CC BY-SA 2.5, code examples CC0.
