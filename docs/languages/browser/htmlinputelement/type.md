# HTMLInputElement: type property

The **`type`** property of the `HTMLInputElement` interface indicates the kind of data allowed in the `<input>` element, for example a number, a date, or an email. Browsers will select the appropriate widget and behavior to help users to enter a valid value.

It reflects the [`type`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#type) attribute of the `<input>` element.

## Value

A string representing the type.

Its possible values are listed in the attribute's [input types](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#input_types) section.

## Example

### HTML

```html
<input id="input1" type="date" />
```

### JavaScript

```js
const inputElement = document.querySelector("#input1");
console.log(inputElement.type); // Output: "date"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/type. Licence: CC BY-SA 2.5, code examples CC0.
