# URLSearchParams: get() method

The **`get()`** method of the `URLSearchParams`
interface returns the first value associated to the given search parameter.

## Syntax

```js
get(name)
```

### Parameters

- `name`
  - : The name of the parameter to return.

### Return value

A string if the given search parameter is found; otherwise,
**`null`**.

## Examples

If the URL of your page is `https://example.com/?name=Jonathan&age=18`
you could parse out the 'name' and 'age' parameters using:

```js
let params = new URLSearchParams(document.location.search);
let name = params.get("name"); // is the string "Jonathan"
let age = parseInt(params.get("age"), 10); // is the number 18
```

Requesting a parameter that isn't present in the query string will return
**`null`**:

```js
let address = params.get("address"); // null
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/URLSearchParams/get. Licence: CC BY-SA 2.5, code examples CC0.
