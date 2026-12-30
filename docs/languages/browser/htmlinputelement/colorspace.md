# HTMLInputElement: colorSpace property

The **`colorSpace`** property of the `HTMLInputElement` interface reflects the `<input>` element's [`colorspace`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/color#colorspace) attribute, which indicates whether the color space of the serialized CSS color is `sRGB` (the default) or `display-p3`. It is only relevant to [color](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/color) controls.

## Value

A string containing the value of the [`colorspace`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/color#colorspace) attribute.

## Examples

### Getting and setting color spaces

```html
<input id="color-picker" type="color" colorspace="display-p3" alpha />
```

```js
const colorInput = document.getElementById("color-picker");
console.log(colorInput.colorSpace); // "display-p3"
colorInput.colorSpace = "limited-srgb"; // convert to srgb
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/colorSpace. Licence: CC BY-SA 2.5, code examples CC0.
