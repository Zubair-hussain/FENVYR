# VRDisplayEvent

> This is not standard.

The **`VRDisplayEvent`** interface of the [WebVR API](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API) represents the event object of WebVR-related events (see the [list of WebVR window extensions](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API#window_events)).

> [!NOTE]
> This interface was part of the old [WebVR API](https://immersive-web.github.io/webvr/spec/1.1/). It has been superseded by the [WebXR Device API](https://immersive-web.github.io/webxr/).

## Constructor

- `VRDisplayEvent()` (deprecated) (not standard)
  - : Creates a `VRDisplayEvent` object instance.

## Instance properties

_`VRDisplayEvent` also inherits properties from its parent object, `Event`._

- `VRDisplayEvent.display` (deprecated) (read-only) (not standard)
  - : The `VRDisplay` associated with this event.
- `VRDisplayEvent.reason` (deprecated) (read-only) (not standard)
  - : A human-readable reason why the event was fired.

## Examples

```js
window.addEventListener("vrdisplaypresentchange", (e) => {
  console.log(
    `Display ${e.display.displayId} presentation has changed. Reason given: ${e.reason}.`,
  );
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/VRDisplayEvent. Licence: CC BY-SA 2.5, code examples CC0.
