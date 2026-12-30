# Window: clearImmediate() method

> This is not standard.

This method clears the action specified by `window.setImmediate`.

## Syntax

```js
clearImmediate(immediateID)
```

### Parameters

- `immediateID`
  - : The ID returned by `window.setImmediate`.

### Return value

None (`undefined`).

## Examples

```js
let immediateID = setImmediate(() => {
  // Run some code
});

document.getElementById("button").addEventListener(() => {
  clearImmediate(immediateID);
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/clearImmediate. Licence: CC BY-SA 2.5, code examples CC0.
