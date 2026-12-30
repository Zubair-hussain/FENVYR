# Element: pointerenter event

The `pointerenter` event fires when a pointing device is moved into the hit test boundaries of an element or one of its descendants, including as a result of a `pointerdown` event from a device that does not support hover (see `pointerdown`). Otherwise, `pointerenter` works the same as `mouseenter`, and are dispatched at the same time. They are also dispatched at the same time as `mouseover` and `pointerover` events, if appropriate.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("pointerenter", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onpointerenter = (event) => { }
```

## Event type

A `PointerEvent`. Inherits from `Event`.

## Examples

Using `addEventListener()`:

```js
const para = document.querySelector("p");

para.addEventListener("pointerenter", (event) => {
  console.log("Pointer entered element");
});
```

Using the `onpointerenter` event handler property (but note that this replaces other event listeners added using `onpointerenter`, if any):

```js
const para = document.querySelector("p");

para.onpointerenter = (event) => {
  console.log("Pointer entered element");
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/pointerenter_event. Licence: CC BY-SA 2.5, code examples CC0.
