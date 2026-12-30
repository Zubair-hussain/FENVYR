# HTMLElement: offsetTop property

The **`offsetTop`** read-only property of the `HTMLElement` interface returns the distance from the outer border of the current element (including its margin) to the top padding edge of the `offsetParent`, the _closest positioned_ ancestor element.

## Value

A number.

## Examples

```js
const d = document.getElementById("div1");
const topPos = d.offsetTop;

if (topPos > 10) {
  // object offset is more
  // than 10 pixels from its parent
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement/offsetTop. Licence: CC BY-SA 2.5, code examples CC0.
