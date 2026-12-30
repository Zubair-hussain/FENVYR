# Location: toString() method

The **`toString()`** stringifier method of the `Location` interface returns a string containing the whole URL, which is the same value as `Location.href`.

## Syntax

```js
toString()
```

### Parameters

None.

### Return value

A string representing the object's URL.

## Examples

```js
// Let's imagine this code is executed on https://example.com/path?search#hash
const result = window.location.toString(); // Returns: 'https://example.com/path?search#hash'
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Location/toString. Licence: CC BY-SA 2.5, code examples CC0.
