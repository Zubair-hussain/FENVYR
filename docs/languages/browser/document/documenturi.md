# Document: documentURI property

The **`documentURI`** read-only property of the
`Document` interface returns the document location as a string.

## Value

A string.

## Examples

### HTML

```html
<p id="urlText">
  URL:<br />
  <span id="url">URL goes here</span>
</p>
```

### JavaScript

```js
document.getElementById("url").textContent = document.documentURI;
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/documentURI. Licence: CC BY-SA 2.5, code examples CC0.
