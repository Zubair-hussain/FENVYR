# Element: beforexrselect event

> This is experimental.

The **`beforexrselect`** event is fired before WebXR select events (`select`, `selectstart`, `selectend`) are dispatched. It can be used to suppress XR world input events while the user is interacting with a DOM overlay UI.

This event [bubbles](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Scripting/Event_bubbling), is [cancelable](https://developer.mozilla.org/en-US/docs/Web/API/Event/cancelable) and is [composed](https://developer.mozilla.org/en-US/docs/Web/API/Event/composed).

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("beforexrselect", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onbeforexrselect = (event) => { }
```

## Event type

An `XRSessionEvent`. Inherits from `Event`.

## Event availability

The **`beforexrselect`** event is a global event and available to the following interfaces:

- `Window`
- `Document`
- `HTMLElement`
- `SVGElement`
- `MathMLElement`

## Examples

To suppress WebXR select events (`select`, `selectstart`, `selectend`), an application can listen for the `beforexrselect` event. The event bubbles, so a call to `preventDefault()` on the DOM overlay element will prevent any WebXR select events within this container allowing interaction with the DOM element and avoiding duplicate event input to the XR world.

```js
document
  .getElementById("xr-overlay")
  .addEventListener("beforexrselect", (ev) => ev.preventDefault());
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/beforexrselect_event. Licence: CC BY-SA 2.5, code examples CC0.
