# `<input type="text">` HTML attribute value: Value

The [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#value) attribute is a string that contains the current value of the text entered into the text field. You can retrieve this using the `HTMLInputElement` `value` property in JavaScript.

```js
let theText = myTextInput.value;
```

If no validation constraints are in place for the input (see [Validation](#validation) for more details), the value may be an empty string (`""`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/text. Licence: CC BY-SA 2.5, code examples CC0.
