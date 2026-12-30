# HTMLInputElement: alpha property

> This is experimental.

The **`alpha`** property of the `HTMLInputElement` interface reflects the `<input>` element's [`alpha`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/color#alpha) attribute, which indicates whether the CSS color's alpha component can be manipulated by the end user and does not have to be fully opaque. It is only relevant to [color](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/color) controls.

## Value

A boolean value.

## Examples

```html
<input id="color-picker" type="color" alpha />
```

```js
const colorInput = document.getElementById("color-picker");

if (colorInput.alpha) {
  // Color values contain an alpha component
} else {
  // We have fully opaque color values
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/alpha. Licence: CC BY-SA 2.5, code examples CC0.
