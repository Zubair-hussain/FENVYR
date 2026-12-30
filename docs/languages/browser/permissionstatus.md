# PermissionStatus

The **`PermissionStatus`** interface of the [Permissions API](https://developer.mozilla.org/en-US/docs/Web/API/Permissions_API) provides the state of an object and an event handler for monitoring changes to said state.

## Instance properties

- `PermissionStatus.name` (read-only)
  - : Returns the name of a requested permission, identical to the `name` passed to `Permissions.query`.
- `PermissionStatus.state` (read-only)
  - : Returns the state of a requested permission; one of `'granted'`, `'denied'`, or `'prompt'`.

### Events

- `change`
  - : Invoked upon changes to `PermissionStatus.state`.

## Example

```js
navigator.permissions
  .query({ name: "geolocation" })
  .then((permissionStatus) => {
    console.log(`geolocation permission status is ${permissionStatus.state}`);
    permissionStatus.onchange = () => {
      console.log(
        `geolocation permission status has changed to ${permissionStatus.state}`,
      );
    };
  });
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PermissionStatus. Licence: CC BY-SA 2.5, code examples CC0.
