# Document: links property

The **`links`** read-only property of the `Document` interface returns a collection of all `<area>` elements and `<a>` elements in a document with a value for the [href](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#href) attribute.

## Value

An `HTMLCollection`.

## Examples

```js
for (const link of document.links) {
  const linkHref = document.createTextNode(link.href);
  const lineBreak = document.createElement("br");
  document.body.appendChild(linkHref);
  document.body.appendChild(lineBreak);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/links. Licence: CC BY-SA 2.5, code examples CC0.
