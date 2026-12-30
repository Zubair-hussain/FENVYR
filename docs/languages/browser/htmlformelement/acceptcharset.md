# HTMLFormElement: acceptCharset property

The **`HTMLFormElement.acceptCharset`** property represents the character encoding for the given `<form>` element.

The specification allows a single case-insensitive value of `"UTF-8"`, reflecting the ubiquity of this encoding (historically multiple character encodings could be specified as a comma-separated or space-separated list).

This reflects the value of the form's [`accept-charset`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/form#accept-charset) HTML attribute.

## Value

A string which may be a case-insensitive match for `UTF-8`.

## Examples

```js
let charSet = document.forms["my-form"].acceptCharset;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement/acceptCharset. Licence: CC BY-SA 2.5, code examples CC0.
