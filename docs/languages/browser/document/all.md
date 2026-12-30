# Document: all property

The `Document` interface's read-only **`all`** property returns an `HTMLAllCollection` rooted at the document node.

Rather than using `document.all` to return an `HTMLAllCollection` of all the document's elements in document order, you can use `Document.querySelectorAll` to return a `NodeList` of all the document's elements in document order:

```js
const allElements = document.querySelectorAll("*");
```

## Value

An `HTMLAllCollection` which contains every element in the document.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/all. Licence: CC BY-SA 2.5, code examples CC0.
