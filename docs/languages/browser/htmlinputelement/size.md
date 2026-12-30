# HTMLInputElement: size property

The **`size`** property of the `HTMLInputElement` interface defines the number of visible characters displayed. It reflects the `<input>` element's [`size`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#size) attribute.

The `size` property is relevant to the [`text`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/text), [`search`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/search), [`tel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/tel), [`email`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/email), [`url`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/url), and [`password`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/password) input type only. The value is a non-negative integer greater than zero. If omitted or invalid, the value is `20`.

## Value

An integer.

## Examples

```js
const inputElement = document.getElementById("password");
console.log(inputElement.size);
inputElement.size = 12;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/size. Licence: CC BY-SA 2.5, code examples CC0.
