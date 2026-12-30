# Navigator: install() method: Syntax

```js
install()
install(options)
```

### Parameters

- `options` (optional)
  - : An options object. If this is omitted, the browser will attempt to install the current document as a PWA. This object can contain the following properties:
    - `manifest`
      - : A string equal to a URL pointing to the [web app manifest](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest) of the PWA to be installed.
    - `manifestId` (optional)
      - : A string equal to a URL representing the ID of the PWA to be installed. This can be omitted if the manifest at `manifest` contains a valid [`id`](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/id) field.

### Return value

A promise that fulfills with an empty object if installation is successful.

### Exceptions

The promise may reject with the following:

- `AbortError` `DOMException`
  - : Installation was aborted by the user or the user agent.
- `DataError` `DOMException`
  - : The installation failed because the provided data was inadequate — for example, the manifest was not well-formed, or a `manifestId` was not provided in the manifest or the method call.
- `TypeError`
  - : Occurs if:

    - The `options` object is specified, but the `manifest` property is omitted.
    - The `manifest` or `manifestId` values are invalid or empty.

The following exceptions can be thrown synchronously:

- `InvalidStateError` `DOMException`
  - : The `install()` method was invoked in an embedded `<iframe>` or during prerendering.
- `NotAllowedError` `DOMException`
  - : The `install()` method was invoked without transient activation.
- `SecurityError` `DOMException`
  - : The `install()` method was disallowed by a Permissions Policy, or by sandbox restrictions.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/install. Licence: CC BY-SA 2.5, code examples CC0.
