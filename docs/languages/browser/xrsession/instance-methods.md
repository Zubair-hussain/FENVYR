# XRSession: Instance methods

_`XRSession` provides the following methods in addition to those inherited from its parent interface, `EventTarget`._

- `cancelAnimationFrame()` (experimental)
  - : Removes a callback from the animation frame painting callback from `XRSession`'s set of animation frame rendering callbacks, given the identifying handle returned by a previous call to `requestAnimationFrame()`.
- `end()` (experimental)
  - : Ends the WebXR session. Returns a `Promise` which resolves when the session has been shut down.
- `requestAnimationFrame()` (experimental)
  - : Schedules the specified method to be called the next time the user agent is working on rendering an animation frame for the WebXR device. Returns an integer value which can be used to identify the request for the purposes of canceling the callback using `cancelAnimationFrame()`. This method is comparable to the `Window.requestAnimationFrame()` method.
- `requestHitTestSource()` (experimental)
  - : Requests an `XRHitTestSource` object that handles hit test subscription.
- `requestHitTestSourceForTransientInput()` (experimental)
  - : Requests an `XRTransientInputHitTestSource` object that handles hit test subscription for a transient input source.
- `requestLightProbe()` (experimental)
  - : Requests an `XRLightProbe` that estimates lighting information at a given point in the user's environment.
- `requestReferenceSpace()` (experimental)
  - : Requests that a new `XRReferenceSpace` of the specified type be created. Returns a promise which resolves with the `XRReferenceSpace` or `XRBoundedReferenceSpace` which was requested, or throws a `NotSupportedError` `DOMException` if the requested space type isn't supported by the device.
- `updateRenderState()` (experimental)
  - : Updates the properties of the session's render state.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XRSession. Licence: CC BY-SA 2.5, code examples CC0.
