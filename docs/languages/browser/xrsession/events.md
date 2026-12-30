# XRSession: Events

_The following events are delivered to `XRSession` objects._

- `end` (experimental)
  - : Sent to the `XRSession` object after the WebXR session has ended and all hardware-related functions have completed. The event is represented by an object of type `XRSessionEvent`. Also available through the `onend` event handler property.
- `inputsourceschange` (experimental)
  - : An event of type `XRInputSourcesChangeEvent` sent to the `XRSession` when the list of active XR input sources has changed. Also available through the `oninputsourceschange` event handler property.
- `select` (experimental)
  - : An event of type `XRInputSourceEvent` which is sent to the session when one of the session's input sources has successfully completed a [primary action](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API/Inputs#primary_action). This generally corresponds to the user pressing a trigger, touchpad, or button, speaks a command, or performs a recognizable gesture. The `select` event is sent after the `selectstart` event is sent and immediately before the `selectend` event is sent. If `select` is _not_ sent, then the select action was aborted before being completed. Also available through the `onselect` event handler property.
- `selectend` (experimental)
  - : An event of type `XRInputSourceEvent` which gets sent to the session object when one of its input devices finishes its primary action or gets disconnected while in the process of handling a primary action. For example: for button or trigger actions, this means the button has been released; for spoken commands, it means the user has finished speaking. This is the last of the three `select*` events to be sent. Also available through the `onselectend` event handler property.
- `selectstart` (experimental)
  - : An event of type `XRInputSourceEvent` which is sent to the session object when one of its input devices is first engaged by the user in such a way as to cause the primary action to begin. This is the first of the `session*` event to be sent. Also available through the `onselectstart` event handler property.
- `squeeze` (experimental)
  - : An `XRInputSourceEvent` sent to indicate that a [primary squeeze action](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API/Inputs#primary_squeeze_action) has successfully completed. This indicates that the device being squeezed has been released, and may represent dropping a grabbed object, for example. It is sent immediately before the `squeezeend` event is sent to indicate that the squeeze action is over. Also available through the `onsqueeze` event handler property.
- `squeezeend` (experimental)
  - : An `XRInputSourceEvent` sent to the `XRSession` when the [primary squeeze action](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API/Inputs#primary_squeeze_action) ends, whether or not the action was successful. Also available using the `onsqueezeend` event handler property.
- `squeezestart` (experimental)
  - : An event of type `XRInputSourceEvent` which is sent to the `XRSession` when the user initially squeezes a squeezable controller. This may be, for example, a trigger which is used to represent grabbing objects, or might represent actual squeezing when wearing a haptic glove. Also available through the `onsqueezestart` event handler property.
- `visibilitychange` (experimental)
  - : An `XRSessionEvent` which is sent to the session when its visibility state as indicated by the `visibilityState` changes. Also available through the `onvisibilitychange` event handler property.
- `visibilitymaskchange` (experimental)
  - : An `XRVisibilityMaskChangeEvent` which is sent to the session when the portion of the `XRView` visible to the user changes, enabling performance improvements by allowing the browser to draw only the visible part of the updated view. Also available through the `onvisibilitymaskchange` event handler property.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XRSession. Licence: CC BY-SA 2.5, code examples CC0.
