# HTMLInputElement: defaultChecked property

The **`defaultChecked`** property of the `HTMLInputElement` interface specifies the default checkedness state of the element. This property reflects the `<input>` element's [`checked`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#checked) attribute.

The boolean [`checked`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#checked) attribute is valid for the `radio` ([`<input type="radio">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/radio)) and `checkbox` ([`<input type="checkbox">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/checkbox)) input types. The presence of the attribute sets the `defaultChecked` property to `true`.

## Value

A boolean.

## Examples

```js
const inputElement = document.getElementById("contactMail");
console.log(inputElement.defaultChecked);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/defaultChecked. Licence: CC BY-SA 2.5, code examples CC0.
