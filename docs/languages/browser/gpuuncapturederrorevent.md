# GPUUncapturedErrorEvent

The **`GPUUncapturedErrorEvent`** interface of the `WebGPU API` is the event object type for the `GPUDevice` `uncapturederror` event, used for telemetry and to report unexpected errors.

Known error cases should be handled using `pushErrorScope()` and `popErrorScope()`.

## Constructor

- `GPUUncapturedErrorEvent()`
  - : Creates a new `GPUUncapturedErrorEvent` object instance.

## Instance properties

_Inherits properties from its parent, `Event`._

- `error` (read-only)
  - : A `GPUError` object instance providing access to the details of the error.

## Examples

You could use something like the following as a global mechanism to pick up any errors that aren't handled by error scopes and capture them.

```js
// …

device.addEventListener("uncapturederror", (event) => {
  // Re-surface the error
  console.error("A WebGPU error was not captured:", event.error.message);
  reportErrorToServer({
    type: event.error.constructor.name,
    message: event.error.message,
  });
});

// …
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/GPUUncapturedErrorEvent. Licence: CC BY-SA 2.5, code examples CC0.
