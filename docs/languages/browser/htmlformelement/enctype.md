# HTMLFormElement: enctype property

The **`HTMLFormElement.enctype`** property is the MIME type of content that is used
to submit the form to the server. Possible values are:

- `application/x-www-form-urlencoded`: The initial default type.
- `multipart/form-data`: The type that allows file `<input>`
  element(s) to upload file data.
- `text/plain`: Ambiguous format, human-readable content not reliably interpretable by computer.

This value can be overridden by a [`formenctype`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#formenctype) attribute
on a `<button>` or `<input>` element.

## Value

A string.

## Examples

```js
form.enctype = "application/x-www-form-urlencoded";
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement/enctype. Licence: CC BY-SA 2.5, code examples CC0.
