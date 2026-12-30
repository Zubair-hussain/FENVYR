# `<input type="radio">` HTML attribute value: Validation

In the case of a radio button with the [`required`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/required) attribute set, or a same-named group of radio buttons in which at least one member has `required` set, a radio button needs to be selected for the control to be considered valid. If no radio button is checked, the [`valueMissing`](https://developer.mozilla.org/en-US/docs/Web/API/ValidityState/valueMissing) property of a `ValidityState` object will return `true` during validation, and the browser will ask the user to select an option.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/radio. Licence: CC BY-SA 2.5, code examples CC0.
