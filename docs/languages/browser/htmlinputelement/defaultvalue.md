# HTMLInputElement: defaultValue property

The **`defaultValue`** property of the `HTMLInputElement` interface indicates the original (or default) value of the `<input>` element. It reflects the element's [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#value) attribute.

## Value

A string representing the default, or original, value of the `<input>` element.

## Example

Given the following HTML:

```html
<label for="planet">Which planet were you born on?</label>
<input id="planet" type="text" value="Azarath" />
```

The following will provide the same results, no matter what the user enters into the text input.

```js
const inputElement = document.querySelector("#planet");
console.log(`Original value: ${inputElement.defaultValue}`); // "Original value: Azarath"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/defaultValue. Licence: CC BY-SA 2.5, code examples CC0.
