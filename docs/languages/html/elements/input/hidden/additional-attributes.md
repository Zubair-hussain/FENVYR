# `<input type="hidden">` HTML attribute value: Additional attributes

In addition to the attributes common to all `<input>` elements, `hidden` inputs offer the following attributes.

### name

This is actually one of the common attributes, but it has a special meaning available for hidden inputs. Normally, the [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#name) attribute functions on hidden inputs just like on any other input. However, when the form is submitted, a hidden input whose `name` is set to `_charset_` will automatically be reported with the value set to the character encoding used to submit the form.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/hidden. Licence: CC BY-SA 2.5, code examples CC0.
