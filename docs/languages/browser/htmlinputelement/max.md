# HTMLInputElement: max property

The **`max`** property of the `HTMLInputElement` interface reflects the `<input>` element's [`max`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#max) attribute, which generally defines the maximum valid value for a numeric or date-time input. If the attribute is not explicitly set, the `max` property is an empty string.

## Value

A string representing the element's `max` value or an empty string if no `max` is explicitly set.

## Example

```js
const inputElement = document.querySelector("#time");
console.log(inputElement.max); // the current value of the max attribute
inputElement.max = "18:00:00"; // sets the max value to 6pm
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/max. Licence: CC BY-SA 2.5, code examples CC0.
