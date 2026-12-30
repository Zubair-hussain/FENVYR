# Location: hash property

The **`hash`** property of the `Location` interface is a string containing a `"#"` followed by the fragment identifier of the location URL. If the URL does not have a fragment identifier, this property contains an empty string, `""`.

See `URL.hash` for more information.

## Value

A string.

## Examples

Assuming the user has navigated to `https://example.org#examples`, the following code will log `#examples`:

```js
const result = location.hash;
console.log(result);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Location/hash. Licence: CC BY-SA 2.5, code examples CC0.
