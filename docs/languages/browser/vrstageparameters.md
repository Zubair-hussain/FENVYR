# VRStageParameters

> This is not standard.

The **`VRStageParameters`** interface of the [WebVR API](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API) represents the values describing the stage area for devices that support room-scale experiences.

> [!NOTE]
> This interface was part of the old [WebVR API](https://immersive-web.github.io/webvr/spec/1.1/). It has been superseded by the [WebXR Device API](https://immersive-web.github.io/webxr/).

This interface is accessible through the `VRDisplay.stageParameters` property.

## Instance properties

- `VRStageParameters.sittingToStandingTransform` (deprecated) (read-only) (not standard)
  - : Contains a matrix that transforms the sitting-space view matrices of `VRFrameData` to standing-space.
- `VRStageParameters.sizeX` (deprecated) (read-only) (not standard)
  - : _Returns the width_ of the play-area bounds in meters.
- `VRStageParameters.sizeZ` (deprecated) (read-only) (not standard)
  - : _Returns the depth_ of the play-area bounds in meters.

## Examples

```js
const info = document.querySelector("p");
let vrDisplay;

navigator.getVRDisplays().then((displays) => {
  vrDisplay = displays[0];
  const stageParams = vrDisplay.stageParameters;
  // stageParams is a VRStageParameters object

  if (stageParams === null) {
    info.textContent =
      "Your VR Hardware does not support room-scale experiences.";
  } else {
    info.innerText = `
Sitting to standing transform: ${stageParams.sittingToStandingTransform}
Play area width (m): ${stageParams.sizeX}
Play area depth (m): ${stageParams.sizeZ}`;
    info.insertBefore(
      document.createElement("strong"),
      info.firstChild,
    ).textContent = "Display stage parameters";
  }
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/VRStageParameters. Licence: CC BY-SA 2.5, code examples CC0.
