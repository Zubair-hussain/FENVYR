# VRDisplayCapabilities

> This is not standard.

The **`VRDisplayCapabilities`** interface of the [WebVR API](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API) describes the capabilities of a `VRDisplay` — its features can be used to perform VR device capability tests, for example can it return position information.

> [!NOTE]
> This interface was part of the old [WebVR API](https://immersive-web.github.io/webvr/spec/1.1/). It has been superseded by the [WebXR Device API](https://immersive-web.github.io/webxr/).

This interface is accessible through the `VRDisplay.capabilities` property.

## Instance properties

- `VRDisplayCapabilities.canPresent` (deprecated) (read-only) (not standard)
  - : Returns a boolean value stating whether the VR display is capable of presenting content (e.g., through an HMD).
- `VRDisplayCapabilities.hasExternalDisplay` (deprecated) (read-only) (not standard)
  - : Returns a boolean value stating whether the VR display is separate from the device's primary display.
- `VRDisplayCapabilities.hasOrientation` (deprecated) (read-only) (not standard)
  - : Returns a boolean value stating whether the VR display can track and return orientation information.
- `VRDisplayCapabilities.hasPosition` (deprecated) (read-only) (not standard)
  - : Returns a boolean value stating whether the VR display can track and return position information.
- `VRDisplayCapabilities.maxLayers` (deprecated) (read-only) (not standard)
  - : Returns a number indicating the maximum number of `VRLayerInit`s that the VR display can present at once (e.g., the maximum length of the array that `VRDisplay.requestPresent()` can accept.)

## Examples

```js
function reportDisplays() {
  navigator.getVRDisplays().then((displays) => {
    displays.forEach((display, i) => {
      const cap = display.capabilities;
      // cap is a VRDisplayCapabilities object
      const listItem = document.createElement("li");
      listItem.innerText = `
VR Display ID: ${display.displayId}
VR Display Name: ${display.displayName}
Display can present content: ${cap.canPresent}
Display is separate from the computer's main display: ${cap.hasExternalDisplay}
Display can return position info: ${cap.hasPosition}
Display can return orientation info: ${cap.hasOrientation}
Display max layers: ${cap.maxLayers}`;
      listItem.insertBefore(
        document.createElement("strong"),
        listItem.firstChild,
      ).textContent = `Display ${i + 1}`;
      list.appendChild(listItem);
    });
  });
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/VRDisplayCapabilities. Licence: CC BY-SA 2.5, code examples CC0.
