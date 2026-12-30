# HTMLFormElement: noValidate property

The **`noValidate`** property of the `HTMLFormElement` interface is a boolean value indicating if the `<form>` will bypass [constraint validation](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Constraint_validation) when submitted. It reflects the `<form>` element's [`novalidate`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/form#novalidate) attribute; if the attribute present, the value is `true`.

If this attribute is not set or the value is set to `false`, the form is validated. This can be overridden by setting the `HTMLInputElement.formNoValidate` or `HTMLButtonElement.formNoValidate` property to `true`, either via JavaScript or the HTML `formnovalidate` attribute, for the control used to submit the form.

This property can be retrieved or set.

## Value

A boolean.

## Examples

```js
const element = document.getElementById("myForm");
console.log(element.noValidate);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement/noValidate. Licence: CC BY-SA 2.5, code examples CC0.
