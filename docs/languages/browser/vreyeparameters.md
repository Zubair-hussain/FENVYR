# VREyeParameters

> This is not standard.

The **`VREyeParameters`** interface of the [WebVR API](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API) represents all the information required to correctly render a scene for a given eye, including field of view information.

> [!NOTE]
> This interface was part of the old [WebVR API](https://immersive-web.github.io/webvr/spec/1.1/). It has been superseded by the [WebXR Device API](https://immersive-web.github.io/webxr/).

This interface is accessible through the `VRDisplay.getEyeParameters()` method.

> [!WARNING]
> The values in this interface should not be used to compute view or projection matrices. In order to ensure the widest possible hardware compatibility use the matrices provided by `VRFrameData`.

## Instance properties

- `VREyeParameters.offset` (deprecated) (read-only) (not standard)
  - : Represents the offset from the center point between the user's eyes to the center of the eye, measured in meters.
- `VREyeParameters.fieldOfView` (deprecated) (read-only) (not standard)
  - : Describes the current field of view for the eye, which can vary as the user adjusts their interpupillary distance (IPD).
- `VREyeParameters.maximumFieldOfView` (deprecated) (read-only) (not standard)
  - : Describes the maximum supported field of view for the current eye.
- `VREyeParameters.minimumFieldOfView` (deprecated) (read-only) (not standard)
  - : Describes the minimum supported field of view for the current eye.
- `VREyeParameters.renderWidth` (deprecated) (read-only) (not standard)
  - : Describes the recommended render target width of each eye viewport, in pixels.
- `VREyeParameters.renderHeight` (deprecated) (read-only) (not standard)
  - : Describes the recommended render target height of each eye viewport, in pixels.

## Examples

```js
navigator.getVRDisplays().then((displays) => {
  // If a display is available, use it to present the scene
  vrDisplay = displays[0];
  console.log("Display found");
  // Starting the presentation when the button is clicked:
  //   It can only be called in response to a user gesture
  btn.addEventListener("click", () => {
    vrDisplay.requestPresent([{ source: canvas }]).then(() => {
      console.log("Presenting to WebVR display");

      // Set the canvas size to the size of the vrDisplay viewport

      const leftEye = vrDisplay.getEyeParameters("left");
      const rightEye = vrDisplay.getEyeParameters("right");

      canvas.width = Math.max(leftEye.renderWidth, rightEye.renderWidth) * 2;
      canvas.height = Math.max(leftEye.renderHeight, rightEye.renderHeight);

      drawVRScene();
    });
  });
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/VREyeParameters. Licence: CC BY-SA 2.5, code examples CC0.
