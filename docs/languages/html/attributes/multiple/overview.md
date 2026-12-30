# `multiple` HTML attribute: Overview

Depending on the type, the form control may have a different appearance if the `multiple` attribute is set. For the file input type, the native messaging the browser provides differs. In Firefox, the file input reads "No files selected" when the attribute is present and "No file selected" when it is not. Most browsers display a scrolling list box for a `<select>` control with the `multiple` attribute set and a single line dropdown when the attribute is omitted. The `<email>` input displays the same whether or not the `multiple` attribute is included, but will match the `:invalid` pseudo-class if more than one comma-separated email address is included if the attribute is not present.

When `multiple` is set on the `<email>` input type, the user can include zero (if not also [`required`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/required)), one or more comma-separated email addresses.

```html
<input type="email" multiple name="emails" id="emails" />
```

If and only if the `multiple` attribute is specified, the value can be a list of properly-formed comma-separated email addresses. Any trailing and leading whitespace is removed from each address in the list.

When `multiple` is set on the `<file>` input type, the user can select one or more files. The user can choose multiple files from the file picker in any way that their chosen platform allows (e.g., by holding down <kbd>Shift</kbd> or <kbd>Control</kbd>, and then clicking).

```html
<input type="file" multiple name="uploads" id="uploads" />
```

When the attribute is omitted, the user can only select a single file per `<input>`.

The `multiple` attribute on the `<select>` element represents a control for selecting zero or more options from the list of options. Otherwise, the `<select>` element represents a control for selecting a single `<option>` from the list of options.

```html
<select multiple name="dwarfs" id="dwarfs">
  <option>Grumpy</option>
  <option>Happy</option>
  <option>Sleepy</option>
  <option>Bashful</option>
  <option>Sneezy</option>
  <option>Dopey</option>
  <option>Doc</option>
</select>
```

When `multiple` is specified, most browsers will show a scrolling list box instead of a single line dropdown.

Multiple selected options are submitted using the `URLSearchParams` array convention, i.e., `name=value1&name=value2`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Attributes/multiple. Licence: CC BY-SA 2.5, code examples CC0.
