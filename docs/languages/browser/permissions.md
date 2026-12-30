# Permissions

The **`Permissions`** interface of the [Permissions API](https://developer.mozilla.org/en-US/docs/Web/API/Permissions_API) provides the core Permission API functionality, such as methods for querying and revoking permissions

## Instance methods

- `Permissions.query()`
  - : Returns the user permission status for a given API.
- `Permissions.revoke()` (deprecated)
  - : Revokes the permission currently set on a given API.

## Example

```js
navigator.permissions.query({ name: "geolocation" }).then((result) => {
  if (result.state === "granted") {
    showLocalNewsWithGeolocation();
  } else if (result.state === "prompt") {
    showButtonToEnableLocalNews();
  }
  // Don't do anything if the permission was denied.
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Permissions. Licence: CC BY-SA 2.5, code examples CC0.
