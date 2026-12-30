# Headers: values() method

The **`Headers.values()`** method returns an
`iterator` allowing you to go through all values contained
in this object. The values are `String` objects.

## Syntax

```js
values()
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

// Display the values
for (const value of myHeaders.values()) {
  console.log(value);
}
```

The result is:

```plain
text/xml
Accept-Language
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Headers/values. Licence: CC BY-SA 2.5, code examples CC0.
