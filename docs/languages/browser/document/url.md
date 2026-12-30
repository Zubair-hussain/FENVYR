# Document: URL property

The **`URL`** read-only property of the `Document`
interface returns the document location as a string.

## Value

A string containing the URL of the document.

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
document.getElementById("url").textContent = document.URL;
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/URL. Licence: CC BY-SA 2.5, code examples CC0.
