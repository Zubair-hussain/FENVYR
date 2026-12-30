# XRTransientInputHitTestSource

> This is experimental.

The **`XRTransientInputHitTestSource`** interface of the [WebXR Device API](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API) handles transient input hit test subscriptions. You can get an `XRTransientInputHitTestSource` object by calling the `XRSession.requestHitTestSourceForTransientInput()`.

This object doesn't itself contain transient input hit test results, but it is used to compute hit tests for each `XRFrame` by calling `XRFrame.getHitTestResultsForTransientInput()`, which returns `XRTransientInputHitTestResult` objects.

## Instance properties

None.

## Instance methods

- `XRTransientInputHitTestSource.cancel()` (experimental)
  - : Unsubscribes from the transient input hit test.

## Examples

### Getting an `XRTransientInputHitTestSource` object for a session

Use the `XRSession.requestHitTestSourceForTransientInput()` method to get a transient input hit test source.

```js
const xrSession = navigator.xr.requestSession("immersive-ar", {
  requiredFeatures: ["local", "hit-test"],
});

let transientHitTestSource = null;

xrSession
  .requestHitTestSourceForTransientInput({
    profile: "generic-touchscreen",
    offsetRay: new XRRay(),
  })
  .then((touchScreenHitTestSource) => {
    transientHitTestSource = touchScreenHitTestSource;
  });

// frame loop
function onXRFrame(time, xrFrame) {
  let hitTestResults = xrFrame.getHitTestResultsForTransientInput(
    transientHitTestSource,
  );

  // do things with the transient hit test results
}
```

### Unsubscribe from a transient input hit test

To unsubscribe from a transient input hit test source, use the `XRTransientInputHitTestSource.cancel()` method. Since the object will no longer be usable, you can clean up and set the `XRTransientInputHitTestSource` object to [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null).

```js
transientHitTestSource.cancel();
transientHitTestSource = null;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XRTransientInputHitTestSource. Licence: CC BY-SA 2.5, code examples CC0.
