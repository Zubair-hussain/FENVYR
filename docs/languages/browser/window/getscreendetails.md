# Window: getScreenDetails() method

> This is experimental.

The **`getScreenDetails()`** method of the
`Window` interface returns a `Promise` that fulfills with a `ScreenDetails` object instance representing the details of all the screens available to the user's device.

## Syntax

```js
getScreenDetails()
```

### Parameters

None.

### Return value

A `Promise` that fulfills with a `ScreenDetails` object instance.

### Exceptions

- `NotAllowedError` `DOMException`
  - : Thrown if a `window-management` [Permissions-Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) is set that blocks use of the [Window Management API](https://developer.mozilla.org/en-US/docs/Web/API/Window_Management_API), or if the user has explicitly denied the browser's permission request to use the API.

## Examples

When `getScreenDetails()` is invoked, the user will be asked for permission to manage windows on all their displays (the status of this permission can be checked using `Permissions.query()` to query `window-management`). Provided they grant permission, the resulting `ScreenDetails` object contains details of all the screens available to the user's system.

The below example opens a full-size window on each available display.

```js
const screenDetails = await window.getScreenDetails();

// Open a full-size window on each screen available to the device
for (const screen of screenDetails.screens) {
  window.open(
    "https://example.com",
    "_blank",
    `left=${screen.availLeft},
    top=${screen.availTop},
    width=${screen.availWidth},
    height=${screen.availHeight}`,
  );
}
```

> [!NOTE]
> See [Multi-window learning environment](https://mdn.github.io/dom-examples/window-management-api/) for a full example (see the [source code](https://github.com/mdn/dom-examples/tree/main/window-management-api) also).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/getScreenDetails. Licence: CC BY-SA 2.5, code examples CC0.
