# Worker: Worker() constructor: Syntax

```js
new Worker(url)
new Worker(url, options)
```

### Parameters

- `url`
  - : A `TrustedScriptURL` object or a string representing the URL of the script or module that the worker will execute.

    This must be same-origin with the caller's document, or a `blob:` or `data:` URL.
    The URL is resolved relative to the current HTML page's location.

- `options` (optional)
  - : An object containing option properties that can be set when creating the object instance.
    Available properties are as follows:
    - `credentials`
      - : A string specifying whether the browser sends credentials when importing modules into a module worker.
        The allowed values are the same as can be passed to the [`fetch()` request](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#credentials): `omit`, `same-origin`, or `include`.
        The default is `same-origin` (only include credentials for same-origin requests).

        This is ignored for classic workers.

    - `name`
      - : A string specifying an identifying name for the `DedicatedWorkerGlobalScope` representing the scope of the worker, which is mainly useful for debugging purposes.
    - `type`
      - : A string specifying the type of worker to create.
        The value can be `classic` or `module`.
        The default is `classic`.

### Exceptions

- `NetworkError` `DOMException`
  - : Thrown if the MIME type of the worker script is incorrect.
    It _should_ always be `text/javascript` (for historical reasons [other JavaScript MIME types](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/MIME_types#legacy_javascript_mime_types) may be accepted).
- `SecurityError` `DOMException`
  - : Thrown if the document is not allowed to start workers, e.g., if the URL has an invalid syntax or if the same-origin policy is violated.
- `SyntaxError` `DOMException`
  - : Thrown if `url` cannot be parsed.
- `TypeError`
  - : Thrown if the `url` parameter is a string when [Trusted Types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API) are [enforced by a CSP](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) and no default policy is defined.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Worker/Worker. Licence: CC BY-SA 2.5, code examples CC0.
