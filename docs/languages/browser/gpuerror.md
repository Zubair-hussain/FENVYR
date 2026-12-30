# GPUError

The **`GPUError`** interface of the `WebGPU API` is the base interface for errors surfaced by `GPUDevice.popErrorScope` and the `uncapturederror` event.

## Instance properties

- `message` (read-only)
  - : A string providing a human-readable message that explains why the error occurred.

## Examples

For usage examples of error objects based on `GPUError`, see:

- [`GPUDevice.popErrorScope`](https://developer.mozilla.org/en-US/docs/Web/API/GPUDevice/popErrorScope#examples)
- [The `GPUDevice uncapturederror` event](https://developer.mozilla.org/en-US/docs/Web/API/GPUDevice/uncapturederror_event#examples)
- `GPUInternalError`, `GPUOutOfMemoryError`, and `GPUValidationError`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/GPUError. Licence: CC BY-SA 2.5, code examples CC0.
