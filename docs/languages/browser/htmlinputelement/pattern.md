# HTMLInputElement: pattern property

The **`pattern`** property of the `HTMLInputElement` interface represents a [regular expression](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Regular_expressions) a non-null `<input>` value should match. It reflects the `<input>` element's [`pattern`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/pattern) attribute.

The `pattern` property is valid for `text`, `search`, `url`, `tel`, `email`, and `password` types. It defines a regular expression that the input's `value` must match in order for the value to pass [constraint validation](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Constraint_validation).

If a non-`null` value doesn't conform to the constraints set by the `pattern` value, the `ValidityState` object's read-only `patternMismatch` property will be true.

## Value

A string.

## Examples

```js
const inputElement = document.getElementById("year");
console.log(inputElement.pattern);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/pattern. Licence: CC BY-SA 2.5, code examples CC0.
