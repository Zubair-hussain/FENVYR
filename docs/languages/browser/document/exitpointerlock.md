# Document: exitPointerLock() method

The **`exitPointerLock()`** method of the `Document` interface asynchronously releases a pointer lock previously requested through `Element.requestPointerLock`.

> [!NOTE]
> While the **`exitPointerLock()`** method is called on the document, the **`requestPointerLock()`** method is called on an element.

To track the success or failure of the request, it is necessary to listen for the `pointerlockchange` and `pointerlockerror` events.

## Syntax

```js
exitPointerLock()
```

### Parameters

None.

### Return value

None (`undefined`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/exitPointerLock. Licence: CC BY-SA 2.5, code examples CC0.
