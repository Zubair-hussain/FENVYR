# Profiler

> This is experimental.

The **`Profiler`** interface of the [JS Self-Profiling API](https://developer.mozilla.org/en-US/docs/Web/API/JS_Self-Profiling_API) enables you to create a [profile](https://developer.mozilla.org/en-US/docs/Web/API/JS_Self-Profiling_API/Profile_content_and_format) of some part of your web application's execution.

## Constructor

- `Profiler()` (experimental)
  - : Creates a new `Profiler` object, and starts collecting samples.

## Instance methods

- `Profiler.stop()` (experimental)
  - : Stops the profiler, returning a `Promise` that resolves to the [profile](https://developer.mozilla.org/en-US/docs/Web/API/JS_Self-Profiling_API/Profile_content_and_format).

## Events

- `samplebufferfull`
  - : Fired when the profile has recorded enough samples to fill its internal buffer.

## Examples

### Recording a profile

The following code profiles the `doWork()` operation, and logs the result.

```js
const profiler = new Profiler({ sampleInterval: 10, maxBufferSize: 10000 });

doWork();

const profile = await profiler.stop();
console.log(JSON.stringify(profile));
```

### Profiling page load

The following code profiles the time between the script first running and the window's `load` event firing.

```js
const profiler = new Profiler({ sampleInterval: 10, maxBufferSize: 10000 });

window.addEventListener("load", async () => {
  const profile = await profiler.stop();
  console.log(JSON.stringify(profile));
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Profiler. Licence: CC BY-SA 2.5, code examples CC0.
