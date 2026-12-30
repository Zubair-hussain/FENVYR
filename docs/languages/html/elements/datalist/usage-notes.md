# `<datalist>` HTML data list element: Usage notes

To bind the `<datalist>` element to the control, we give it a unique identifier in the [`id`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/id) attribute, and then add the [`list`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#list) attribute to the `<input>` element with the same identifier as value.
Only certain types of `<input>` support this behavior, and it can also vary from browser to browser.

Each `<option>` element should have a `value` attribute, which represents a suggestion to be entered into the input. It can also have a `label` attribute, or, missing that, some text content, which may be displayed by the browser instead of `value` (Firefox), or in addition to `value` (Chrome and Safari, as supplemental text). The exact content of the drop-down menu depends on the browser, but when clicked, content entered into control field will always come from the `value` attribute.

> [!NOTE]
> `<datalist>` is not a replacement for `<select>`. A `<datalist>` does not represent an input itself; it is a list of suggested values for an associated control. The control can still accept any value that passes validation, even if it is not in this suggestion list.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/datalist. Licence: CC BY-SA 2.5, code examples CC0.
