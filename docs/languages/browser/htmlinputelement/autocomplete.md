# HTMLInputElement: autocomplete property

The **`autocomplete`** property of the `HTMLInputElement` interface indicates whether the value of the control can be automatically completed by the browser. It reflects the `<input>` element's [`autocomplete`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/autocomplete) attribute.

## Value

A string; the value of the `autocomplete` attribute (`"on"`, `"off"`, a [`<token-list>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/autocomplete#token_list_tokens)), or the empty string `""` if unspecified.

## Examples

```js
const inputElement = document.getElementById("name");
console.log(inputElement.autocomplete);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/autocomplete. Licence: CC BY-SA 2.5, code examples CC0.
