# URLSearchParams: toString() method

The **`toString()`** method of the
`URLSearchParams` interface returns a query string suitable for use in a
URL.

> [!NOTE]
> This method returns the query string without the question mark. This is different from [`Location.search`](https://developer.mozilla.org/en-US/docs/Web/API/Location/search), [`HTMLAnchorElement.search`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLAnchorElement/search), and [`URL.search`](https://developer.mozilla.org/en-US/docs/Web/API/URL/search), which all include the question mark.

## Syntax

```js
toString()
```

### Parameters

None.

### Return value

A string, without the question mark. Returns an empty string if no search parameters have been set. Characters in the [`application/x-www-form-urlencoded` percent-encode set](https://url.spec.whatwg.org/#application-x-www-form-urlencoded-percent-encode-set) (which contains all code points except ASCII alphanumeric, `*`, `-`, `.`, and `_`) are [percent-encoded](https://developer.mozilla.org/en-US/docs/Glossary/Percent-encoding), and U+0020 SPACE is encoded as `+`.

## Examples

```js
const url = new URL("https://example.com?foo=1&bar=2");
const params = new URLSearchParams(url.search);

// Add a second foo parameter.
params.append("foo", 4);
console.log(params.toString()); // Prints 'foo=1&bar=2&foo=4'
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/URLSearchParams/toString. Licence: CC BY-SA 2.5, code examples CC0.
