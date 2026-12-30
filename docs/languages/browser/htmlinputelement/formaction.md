# HTMLInputElement: formAction property

The **`formAction`** property of the `HTMLInputElement` interface is the URL of the program that is executed on the server when the form that owns this control is submitted. It reflects the value of the `<input>`'s [`formaction`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#formaction) attribute.

This property is valid only for [`submit`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/submit) and [`image`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/image) `<input>` elements.

Its value overrides the `action` property of the `HTMLFormElement` interface if the form is submitted via the input. This property can be retrieved or set.

## Value

A string. The URL for form submission.

## Examples

```js
inputElement.formAction = "/cgi-bin/publish";
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/formAction. Licence: CC BY-SA 2.5, code examples CC0.
