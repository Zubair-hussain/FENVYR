# HTMLInputElement: willValidate property

The **`willValidate`** read-only property of the `HTMLInputElement` interface indicates whether the `<input>` element is a candidate for [constraint validation](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Constraint_validation). It is `false` if any conditions bar it from constraint validation, including:

- Its `type` is one of `hidden`, `reset` or `button`;
- It has a `<datalist>` ancestor;
- Its `disabled` property is `true`.

## Value

A boolean value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/willValidate. Licence: CC BY-SA 2.5, code examples CC0.
