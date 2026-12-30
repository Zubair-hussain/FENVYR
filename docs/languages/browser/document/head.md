# Document: head property

The **`head`** read-only property of
the `Document` interface returns the `<head>` element of
the current document.

## Value

An `HTMLHeadElement`.

## Examples

```html
<!doctype html>
<head id="my-document-head">
  <title>Example: using document.head</title>
</head>
```

```js
const theHead = document.head;

console.log(theHead.id); // "my-document-head";
console.log(theHead === document.querySelector("head")); // true
```

## Notes

`document.head` is read-only. Trying to assign a value to this property will
fail silently or, in [Strict Mode](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Strict_mode), throws a `TypeError`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/head. Licence: CC BY-SA 2.5, code examples CC0.
