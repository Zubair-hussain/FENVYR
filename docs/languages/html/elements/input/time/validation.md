# `<input type="time">` HTML attribute value: Validation

By default, `<input type="time">` does not apply any validation to entered values, other than the user agent's interface generally not allowing you to enter anything other than a time value. This is helpful, but you can't entirely rely on the value to be a proper time string, since it might be an empty string (`""`), which is allowed. For examples of constraint validation using the `min`, `max`, `step`, and `required` attributes, see the [setting maximum and minimum times](#setting_maximum_and_minimum_times) section.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/time. Licence: CC BY-SA 2.5, code examples CC0.
