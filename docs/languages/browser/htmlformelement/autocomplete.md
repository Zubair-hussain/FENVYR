# HTMLFormElement: autocomplete property

The **`autocomplete`** property of the `HTMLFormElement` interface indicates whether the value of the form's controls can be automatically completed by the browser. It reflects the `<form>` element's [`autocomplete`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/autocomplete) attribute.

## Value

A string; the value `"off"` if explicitly set to `"off"`, and otherwise always `"on"`.

## Examples

```js
const formElement = document.getElementById("name");
console.log(formElement.autocomplete);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement/autocomplete. Licence: CC BY-SA 2.5, code examples CC0.
