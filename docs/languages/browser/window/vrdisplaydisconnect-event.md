# Window: vrdisplaydisconnect event

> This is not standard.

The **`vrdisplaydisconnect`** event of the [WebVR API](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API) is fired when a compatible VR display is disconnected from the computer.

This event is not cancelable and does not bubble.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("vrdisplaydisconnect", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onvrdisplaydisconnect = (event) => { }
```

## Event type

A `VRDisplayEvent`. Inherits from `Event`.

## Examples

You can use the `vrdisplaydisconnect` event in an [`addEventListener`](https://developer.mozilla.org/en-US/docs/Web/API/EventTarget/addEventListener) method:

> [!NOTE]
> This event was part of the old [WebVR API](https://immersive-web.github.io/webvr/spec/1.1/). It has been superseded by the [WebXR Device API](https://immersive-web.github.io/webxr/).

```js
window.addEventListener("vrdisplaydisconnect", () => {
  info.textContent = "Display disconnected.";
  reportDisplays();
});
```

Or use the `onvrdisplaydisconnect` event handler property (but note that this replaces other event listeners added using `onvrdisplaydisconnect`, if any):

```js
window.onvrdisplaydisconnect = () => {
  info.textContent = "Display disconnected.";
  reportDisplays();
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/vrdisplaydisconnect_event. Licence: CC BY-SA 2.5, code examples CC0.
