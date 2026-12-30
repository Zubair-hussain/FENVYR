# Document: pointerlockerror event

The **`pointerlockerror`** event is fired when locking the pointer failed (for technical reasons or because the permission was denied).

This event is not cancelable and does not bubble.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("pointerlockerror", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onpointerlockerror = (event) => { }
```

## Event type

A generic `Event`.

## Examples

Using `addEventListener()`:

```js
const para = document.querySelector("p");

document.addEventListener("pointerlockerror", (event) => {
  console.log("Error locking pointer");
});
```

Using the `onpointerlockerror` event handler property (but note that this replaces other event listeners added using `onpointerlockerror`, if any):

```js
document.onpointerlockerror = (event) => {
  console.log("Error locking pointer");
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/pointerlockerror_event. Licence: CC BY-SA 2.5, code examples CC0.
