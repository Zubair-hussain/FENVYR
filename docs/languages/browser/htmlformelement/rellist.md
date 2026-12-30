# HTMLFormElement: relList property

The read-only **`relList`** property of the `HTMLFormElement` returns a live `DOMTokenList` object containing the set of link types indicating the relationship between the resource represented by the `<form>` element and the current document. It reflects the `<form>` element's [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel) content attribute.

## Value

A live `DOMTokenList` object.

Although the `relList` property itself is read-only in the sense that you can't replace the `DOMTokenList` object, you can still assign to the `relList` property directly, which is equivalent to assigning to its `value` property. You can also modify the `DOMTokenList` object using the `add()`, `remove()`, `replace()`, and `toggle()` methods.

## Examples

```js
const form = document.querySelector("form");
form.relList.forEach((relEntry) => {
  console.log(relEntry);
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement/relList. Licence: CC BY-SA 2.5, code examples CC0.
