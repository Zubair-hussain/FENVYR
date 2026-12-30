# GPUSupportedLimits: Description

The `GPUSupportedLimits` object for the current adapter is accessed via the `GPUAdapter.limits` property.

Instead of reporting the exact limits of each GPU, browsers typically report different tier values of different limits (to reduce the unique information available to drive-by fingerprinting).
For example, the tiers of a certain limit might be 2048, 8192, and 32768.
If your GPU's actual limit is 16384, the browser will still report 8192.

Given that different browsers will handle this differently and the tier values may change over time, it is hard to provide an accurate account of what limit values to expect — thorough testing is advised.

Note that when calling `GPUAdapter.requestDevice()` to request a `GPUDevice` that meets some minimum requirements ("limits"), you pass an object that has the same property names as `GPUSupportedLimits`.

### Storage buffer and texture limits outside compatibility mode

When creating a device, requested `maxStorageBuffersInFragmentStage`, `maxStorageBuffersInVertexStage`, `maxStorageTexturesInFragmentStage`, and `maxStorageTexturesInVertexStage` limits aren't kept as separate values when [WebGPU compatibility mode](https://developer.mozilla.org/en-US/docs/Web/API/WebGPU_API#webgpu_compatibility_mode) isn't being used. Instead, they raise the `maxStorageBuffersPerShaderStage` and `maxStorageTexturesPerShaderStage` limits if they're higher, and are then adjusted to equal them.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/GPUSupportedLimits. Licence: CC BY-SA 2.5, code examples CC0.
