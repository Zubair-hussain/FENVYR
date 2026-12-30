# VRLayerInit

> This is not standard.

The **`VRLayerInit`** dictionary of the [WebVR API](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API) represents a content layer (an `HTMLCanvasElement` or `OffscreenCanvas`) that you want to present in a VR display.

> [!NOTE]
> This dictionary was part of the old [WebVR API](https://immersive-web.github.io/webvr/spec/1.1/). It has been superseded by the [WebXR Device API](https://immersive-web.github.io/webxr/).

You can retrieve `VRLayerInit` objects using `VRDisplay.getLayers()`, and present them using the `VRDisplay.requestPresent()` method.

## Instance properties

- `VRLayerInit.leftBounds` (deprecated)
  - : Defines the left texture bounds of the canvas whose contents will be presented by the `VRDisplay`.
- `VRLayerInit.rightBounds` (deprecated)
  - : Defines the right texture bounds of the canvas whose contents will be presented by the `VRDisplay`.
- `VRLayerInit.source` (deprecated)
  - : Defines the canvas whose contents will be presented by the `VRDisplay` when `VRDisplay.submitFrame()` is called.

## Examples

```js
// currently returns an empty array
let layers = vrDisplay.getLayers();

if (navigator.getVRDisplays) {
  console.log("WebVR 1.1 supported");
  // Then get the displays attached to the computer
  navigator.getVRDisplays().then((displays) => {
    // If a display is available, use it to present the scene
    if (displays.length > 0) {
      vrDisplay = displays[0];
      console.log("Display found");
      // Starting the presentation when the button is clicked: It can only be called in response to a user gesture
      btn.addEventListener("click", () => {
        vrDisplay.requestPresent([{ source: canvas }]).then(() => {
          console.log("Presenting to WebVR display");

          // Here it returns an array of VRLayerInit objects
          layers = vrDisplay.getLayers();

          // …
        });
      });
    }
  });
}
```

`VRLayerInit` objects look something like this:

```js
const init = {
  leftBounds: [/* … */],
  rightBounds: [/* … */],
  source: canvasReference,
};
```

> [!NOTE]
> The `canvasReference` refers to the `<canvas>` element itself, not the WebGL context associated with the canvas. The other two members are arrays

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/VRLayerInit. Licence: CC BY-SA 2.5, code examples CC0.
