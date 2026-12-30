# HTMLInputElement: formEnctype property

The **`formEnctype`** property of the `HTMLInputElement` interface is the MIME type of the content sent to the server when the `<input>` with the `formEnctype` is the method of form submission. It reflects the value of the `<input>`'s [`formenctype`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#formenctype) attribute.

This property is valid only for [`submit`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/submit) and [`image`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/image) `<input>` elements.

Its value overrides the `enctype` property of the `HTMLFormElement` interface if the form is submitted via the input. This property can be retrieved or set. If not set, the value is the empty string (`""`).

## Value

A string.

## Examples

```js
inputElement.formEnctype = "application/x-www-form-urlencoded";
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/formEnctype. Licence: CC BY-SA 2.5, code examples CC0.
