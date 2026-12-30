# HTMLInputElement: alt property

The **`alt`** property of the `HTMLInputElement` interface defines the textual label for the button for users and user agents who cannot use the image. It reflects the `<input>` element's [`alt`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#alt) attribute.

The `alt` property is valid for the [`image`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/image) type only. It should be a non-empty string giving the label that would be appropriate for an equivalent button if the image was unavailable.

## Value

A string.

## Examples

```js
const inputElement = document.getElementById("imageButton");
console.log(inputElement.alt);
inputElement.alt = "A much better description";
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/alt. Licence: CC BY-SA 2.5, code examples CC0.
