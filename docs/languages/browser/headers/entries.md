# Headers: entries() method

The **`Headers.entries()`** method returns an
`iterator` allowing you to go through all key/value pairs
contained in this object. Both the key and value of each pair are
`String` objects.

## Syntax

```js
entries()
```

### Parameters

None.

### Return value

Returns an `iterator`.

## Examples

```js
// Create a test Headers object
const myHeaders = new Headers();
myHeaders.append("Content-Type", "text/xml");
myHeaders.append("Vary", "Accept-Language");

// Display the key/value pairs
for (const pair of myHeaders.entries()) {
  console.log(`${pair[0]}: ${pair[1]}`);
}
```

The result is:

```plain
content-type: text/xml
vary: Accept-Language
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Headers/entries. Licence: CC BY-SA 2.5, code examples CC0.
