# Window: vrdisplaydeactivate event

> This is not standard.

The **`vrdisplaydeactivate`** event of the [WebVR API](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API) is fired when a VR display can no longer be presented to, for example if an HMD has gone into standby or sleep mode due to a period of inactivity.

> [!NOTE]
> This event was part of the old [WebVR API](https://immersive-web.github.io/webvr/spec/1.1/). It has been superseded by the [WebXR Device API](https://immersive-web.github.io/webxr/).

This event is not cancelable and does not bubble.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("vrdisplaydeactivate", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onvrdisplaydeactivate = (event) => { }
```

## Event type

A `VRDisplayEvent`. Inherits from `Event`.

## Examples

You can use the `vrdisplaydeactivate` event in an [`addEventListener`](https://developer.mozilla.org/en-US/docs/Web/API/EventTarget/addEventListener) method:

```js
window.addEventListener("vrdisplaydeactivate", () => {
  info.textContent = "Display deactivated.";
  reportDisplays();
});
```

Or use the `onvrdisplaydeactivate` event handler property (but note that this replaces other event listeners added using `onvrdisplaydeactivate`, if any):

```js
window.onvrdisplaydeactivate = () => {
  info.textContent = "Display deactivated.";
  reportDisplays();
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/vrdisplaydeactivate_event. Licence: CC BY-SA 2.5, code examples CC0.
