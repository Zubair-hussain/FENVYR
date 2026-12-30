# Headers: keys() method

The **`Headers.keys()`** method returns an
`iterator` allowing you to go through all keys contained
in this object. The keys are `String` objects.

## Syntax

```js
keys()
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

// Display the keys
for (const key of myHeaders.keys()) {
  console.log(key);
}
```

The result is:

```plain
content-type
vary
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Headers/keys. Licence: CC BY-SA 2.5, code examples CC0.
