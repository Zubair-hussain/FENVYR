# Navigator: share() method

The **`share()`** method of the `Navigator` interface invokes the native sharing mechanism of the device to share data such as text, URLs, or files. The available _share targets_ depend on the device, but might include the clipboard, contacts and email applications, websites, Bluetooth, etc.

The method resolves a `Promise` with `undefined`.
On Windows this happens when the share popup is launched, while on Android the promise resolves once the data has successfully been passed to the _share target_.

The [Web Share API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Share_API) is gated by the [web-share](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Permissions-Policy/web-share) permission policy.
The `share()` method will throw exceptions if the permission is supported but has not been granted.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/share. Licence: CC BY-SA 2.5, code examples CC0.
