# Document: hasUnpartitionedCookieAccess() method

The **`hasUnpartitionedCookieAccess()`** method of the `Document` interface returns a `Promise` that resolves with a boolean value indicating whether the document has access to [third-party](https://developer.mozilla.org/en-US/docs/Web/Privacy/Guides/Third-party_cookies), [unpartitioned](https://developer.mozilla.org/en-US/docs/Web/API/Storage_Access_API#unpartitioned_versus_partitioned_cookies) cookies.

This method is part of the [Storage Access API](https://developer.mozilla.org/en-US/docs/Web/API/Storage_Access_API).

This method is a new name for `Document.hasStorageAccess()`.

## Syntax

```js
hasUnpartitionedCookieAccess()
```

### Parameters

None.

### Return value

A `Promise` that resolves with a boolean value indicating whether the document has access to third-party cookies — `true` if it does, and `false` if not.

See `Document.hasStorageAccess()` for more details.

### Exceptions

- `InvalidStateError` `DOMException`
  - : Thrown if the current `Document` is not yet active.

## Examples

```js
document.hasUnpartitionedCookieAccess().then((hasAccess) => {
  if (hasAccess) {
    // storage access has been granted already.
    console.log("cookie access granted");
  } else {
    // storage access hasn't been granted already;
    // you may want to call requestStorageAccess().
    console.log("cookie access denied");
  }
});
```

> [!NOTE]
> See [Using the Storage Access API](https://developer.mozilla.org/en-US/docs/Web/API/Storage_Access_API/Using) for a more complete example.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/hasUnpartitionedCookieAccess. Licence: CC BY-SA 2.5, code examples CC0.
