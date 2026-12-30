# HTMLInputElement: formTarget property

The **`formTarget`** property of the `HTMLInputElement` interface is the tab, window, or iframe where the response of the submitted `<form>` is to be displayed. It reflects the value of the `<input>` element's [`formtarget`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#formtarget) attribute.

This property is valid only for [`submit`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/submit) and [`image`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/image) `<input>` elements.

Its value overrides the `target` property of the `HTMLFormElement` interface if the form is submitted via the input. This property can be retrieved or set. If not set, the value is the empty string (`""`).

## Value

A string.

## Examples

```js
inputElement.formTarget = "_blank";
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/formTarget. Licence: CC BY-SA 2.5, code examples CC0.
