# Navigator: activeVRDisplays property

> This is not standard.

The **`activeVRDisplays`** read-only property of the
`Navigator` interface returns an array containing every
`VRDisplay` object that is currently presenting
(`VRDisplay.isPresenting` is `true`).

> [!NOTE]
> This property was part of the old [WebVR API](https://immersive-web.github.io/webvr/spec/1.1/). It has been superseded by the [WebXR Device API](https://immersive-web.github.io/webxr/).

## Value

An array of `VRDisplay` objects.

## Examples

```js
function showActive() {
  const displays = navigator.activeVRDisplays;
  for (const display of displays) {
    console.log(`Display ${display.displayId} is active.`);
  }
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/activeVRDisplays. Licence: CC BY-SA 2.5, code examples CC0.
