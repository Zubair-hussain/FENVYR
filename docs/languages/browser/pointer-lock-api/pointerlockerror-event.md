# Pointer Lock API: pointerlockerror event

When there is an error caused by calling `requestPointerLock()` or `exitPointerLock()`, the `pointerlockerror` event is dispatched to the `document`. This is a simple event containing no extra data.

```js
document.addEventListener("pointerlockerror", lockError);

function lockError(e) {
  alert("Pointer lock failed");
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Pointer_Lock_API. Licence: CC BY-SA 2.5, code examples CC0.
