# URL: toString() method

The **`toString()`** method of the `URL` interface returns a string containing the whole URL, which is the same value as `URL.href`.

## Syntax

```js
toString()
```

### Parameters

None.

### Return value

A string.

## Examples

```js
const url = new URL(
  "https://developer.mozilla.org/en-US/docs/Web/API/URL/toString",
);
url.toString(); // should return the URL as a string
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/URL/toString. Licence: CC BY-SA 2.5, code examples CC0.
