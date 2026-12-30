# HTMLInputElement: formNoValidate property

The **`formNoValidate`** property of the `HTMLInputElement` interface is a boolean value indicating if the `<form>` will bypass [constraint validation](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Constraint_validation) when submitted via the `<input>`. It reflects the `<input>` element's [`formnovalidate`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#formnovalidate) attribute.

This property is valid only for [`submit`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/submit) and [`image`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/image) `<input>` elements.

Its value overrides the `noValidate` property of the `HTMLFormElement` interface if the form is submitted via the input. This property can be retrieved or set.

## Value

A boolean.

## Examples

```js
const inputElement = document.getElementById("myInput");
console.log(inputElement.formNoValidate);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/formNoValidate. Licence: CC BY-SA 2.5, code examples CC0.
