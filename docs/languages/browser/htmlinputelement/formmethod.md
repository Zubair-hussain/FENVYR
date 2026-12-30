# HTMLInputElement: formMethod property

The **`formMethod`** property of the `HTMLInputElement` interface is the HTTP method used to submit the `<form>` if the `<input>` element is the control that submits the form. It reflects the value of the `<input>`'s [`formmethod`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#formmethod) attribute.

This property is valid only for [`submit`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/submit) and [`image`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/image) `<input>` elements.

The value overrides the `method` property of the `HTMLFormElement` interface if the form is submitted via the input. This property can be retrieved or set. If set with an empty or invalid value, the invalid default value is `"get"`. If not set at all, the value is the empty string (`""`).

## Value

A string; `"post"`, `"get"`, `"dialog"`, or `""`.

## Examples

```js
inputElement.formMethod = "post";
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/formMethod. Licence: CC BY-SA 2.5, code examples CC0.
