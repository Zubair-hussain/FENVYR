# URL: href property

The **`href`** property of the `URL` interface is
a string containing the whole URL.

## Value

A string.

## Examples

### Full URL with path

```js
const url = new URL(
  "https://developer.mozilla.org/en-US/docs/Web/API/URL/href",
);
console.log(url.href); // https://developer.mozilla.org/en-US/docs/Web/API/URL/href
```

### Origin-only URL

For [hierarchical schemes](https://www.rfc-editor.org/info/rfc3986/#section-1.2.3) such as `https:`, the pathname must always be non-empty. When the URL has no path (for example, only an origin), the URL parser sets the pathname to `"/"`, so `href` includes a trailing slash. See the `pathname` property for more details.

```js
const url = new URL("https://developer.mozilla.org");
console.log(url.href); // https://developer.mozilla.org/
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/URL/href. Licence: CC BY-SA 2.5, code examples CC0.
