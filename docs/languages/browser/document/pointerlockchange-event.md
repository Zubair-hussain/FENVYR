# Document: pointerlockchange event

The **`pointerlockchange`** event is fired when the pointer is locked/unlocked.

The event handler can use `Document.pointerLockElement` to determine whether the pointer is locked, and if so, to which element it is locked.

This event is not cancelable and does not bubble.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("pointerlockchange", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onpointerlockchange = (event) => { }
```

## Event type

A generic `Event`.

## Examples

Using `addEventListener()`:

```js
document.addEventListener("pointerlockchange", (event) => {
  if (document.pointerLockElement)
    console.log("The pointer is locked to: ", document.pointerLockElement);
  else {
    console.log("The pointer is not locked");
  }
});
```

Using the `onpointerlockchange` event handler property (but note that this replaces other event listeners added using `onpointerlockchange`, if any):

```js
document.onpointerlockchange = (event) => {
  if (document.pointerLockElement)
    console.log("The pointer is locked to: ", document.pointerLockElement);
  else {
    console.log("The pointer is not locked");
  }
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/pointerlockchange_event. Licence: CC BY-SA 2.5, code examples CC0.
