# HTMLFormElement: rel property

The **`rel`** property of the `HTMLFormElement` interface reflects the [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel) attribute. It is a string containing what kinds of links the HTML `<form>` element creates, as a space-separated list of enumerated values.

To retrieve the value as an array of tokens, use `HTMLFormElement.relList`.

## Value

A string.

## Examples

```js
const form = document.querySelector("form");
console.log(form.rel);

form.rel = "noopener noreferrer";
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement/rel. Licence: CC BY-SA 2.5, code examples CC0.
