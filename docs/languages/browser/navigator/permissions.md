# Navigator: permissions property

The **`permissions`** read-only property of the `Navigator` interface returns a
`Permissions` object that can be used to query and update permission
status of APIs covered by the [Permissions API](https://developer.mozilla.org/en-US/docs/Web/API/Permissions_API).

## Value

A `Permissions` object.

## Examples

```js
navigator.permissions.query({ name: "geolocation" }).then((result) => {
  if (result.state === "granted") {
    showMap();
  } else if (result.state === "prompt") {
    showButtonToEnableMap();
  }
  // Don't do anything if the permission was denied.
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/permissions. Licence: CC BY-SA 2.5, code examples CC0.
