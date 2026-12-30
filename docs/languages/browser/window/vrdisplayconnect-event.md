# Window: vrdisplayconnect event

> This is not standard.

The **`vrdisplayconnect`** event of the [WebVR API](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API) is fired when a compatible VR display is connected to the computer.

> [!NOTE]
> This event was part of the old [WebVR API](https://immersive-web.github.io/webvr/spec/1.1/). It has been superseded by the [WebXR Device API](https://immersive-web.github.io/webxr/).

This event is not cancelable and does not bubble.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("vrdisplayconnect", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onvrdisplayconnect = (event) => { }
```

## Event type

A `VRDisplayEvent`. Inherits from `Event`.

## Examples

You can use the `vrdisplayconnect` event in an [`addEventListener`](https://developer.mozilla.org/en-US/docs/Web/API/EventTarget/addEventListener) method:

```js
window.addEventListener("vrdisplayconnect", () => {
  info.textContent = "Display connected.";
  reportDisplays();
});
```

Or use the `onvrdisplayconnect` event handler property (but note that this replaces other event listeners added using `onvrdisplayconnect`, if any):

```js
window.onvrdisplayconnect = () => {
  info.textContent = "Display connected.";
  reportDisplays();
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/vrdisplayconnect_event. Licence: CC BY-SA 2.5, code examples CC0.
