# FormData: get() method

The **`get()`** method of the `FormData` interface
returns the first value associated with a given key from within a `FormData`
object. If you expect multiple values and want all of them, use the
`getAll()` method instead.

## Syntax

```js
get(name)
```

### Parameters

- `name`
  - : A string representing the name of the key you want to retrieve.

### Return value

A value whose key matches the specified `name`. Otherwise, [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null).

## Examples

If we add two `username` values to a `FormData` using `append()`:

```js
formData.append("username", "Chris");
formData.append("username", "Bob");
```

The following `get()` method will only return the first `username` value:

```js
formData.get("username"); // Returns "Chris"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FormData/get. Licence: CC BY-SA 2.5, code examples CC0.
