# WebVR API: Concepts and usage

Any VR devices attached to your computer will be returned by the `Navigator.getVRDisplays()` method; each one will be represented by a `VRDisplay` object.

![Sketch of a person in a chair with wearing goggles labeled "Head mounted display (HMD)" facing a monitor with a webcam labeled "Position sensor"](hw-setup.png)

`VRDisplay` is the central interface in the WebVR API — via its properties and methods you can access functionality to:

- Retrieve useful information to allow us to identify the display, what capabilities it has, controllers associated with it, and more.
- Retrieve [frame data](https://developer.mozilla.org/en-US/docs/Web/API/VRFrameData) for each frame of content you want to present in a display, and submit those frames for display at a consistent rate.
- Start and stop presenting to the display.

A typical (simple) WebVR app would work like so:

1. `Navigator.getVRDisplays()` is used to get a reference to your VR display.
2. `VRDisplay.requestPresent()` is used to start presenting to the VR display.
3. WebVR's dedicated `VRDisplay.requestAnimationFrame()` method is used to run the app's rendering loop at the correct refresh rate for the display.
4. Inside the rendering loop, you grab the data required to display the current frame (`VRDisplay.getFrameData()`), draw the displayed scene twice — once for the view in each eye, then submit the rendered view to the display to show to the user (`VRDisplay.submitFrame()`).

In addition, WebVR 1.1 adds a number of events on the `Window` object to allow JavaScript to respond to changes to the status of the display.

> [!NOTE]
> You can find a lot more out about how the API works in our [Using the WebVR API](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API/Using_the_WebVR_API) and [WebVR Concepts](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API/Concepts) articles.

### API availability

The WebVR API, which was never ratified as a web standard, has been deprecated in favor of the [WebXR API](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API), which is well on track toward finishing the standardization process. As such, you should try to update existing code to use the newer API instead. Generally the transition should be fairly painless.

Additionally, on some devices and/or browsers, WebVR requires that the page be loaded using a secure context, over an HTTPS connection. If the page is not fully secure, the WebVR methods and functions will not be available. You can easily test for this by checking to see if the `Navigator` method `getVRDisplays()` is `NULL`:

```js
if (!navigator.getVRDisplays) {
  console.error("WebVR is not available");
} else {
  /* Use WebVR */
}
```

### Using controllers: Combining WebVR with the Gamepad API

Many WebVR hardware setups feature controllers that go along with the headset. These can be used in WebVR apps via the [Gamepad API](https://developer.mozilla.org/en-US/docs/Web/API/Gamepad_API), and specifically the [Gamepad Extensions API](https://developer.mozilla.org/en-US/docs/Web/API/Gamepad_API#experimental_gamepad_extensions) that adds API features for accessing [controller pose](https://developer.mozilla.org/en-US/docs/Web/API/GamepadPose), [haptic actuators](https://developer.mozilla.org/en-US/docs/Web/API/GamepadHapticActuator), and more.

> [!NOTE]
> Our [Using VR controllers with WebVR](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API/Using_VR_controllers_with_WebVR) article explains the basics of how to use VR controllers with WebVR apps.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebVR_API. Licence: CC BY-SA 2.5, code examples CC0.
