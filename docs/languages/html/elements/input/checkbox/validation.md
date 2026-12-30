# `<input type="checkbox">` HTML attribute value: Validation

Checkboxes do support [validation](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Constraint_validation) (offered to all `<input>`s). However, most of the `ValidityState`s will always be `false`. If the checkbox has the [`required`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#required) attribute, but is not checked, then `ValidityState.valueMissing` will be `true`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/checkbox. Licence: CC BY-SA 2.5, code examples CC0.
