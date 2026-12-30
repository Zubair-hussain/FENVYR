# Window: fetch() method: Syntax

```js
fetch(resource)
fetch(resource, options)
```

### Parameters

- `resource`
  - : This defines the resource that you wish to fetch. This can either be:
    - A string or any other object with a stringifier — including a `URL` object — that provides the URL of the resource you want to fetch. The URL may be relative to the base URL, which is the document's `baseURI` in a window context, or `WorkerGlobalScope.location` in a worker context.
    - A `Request` object.

- `options` (optional)
  - : A `RequestInit` object containing any custom settings that you want to apply to the request.

### Return value

A `Promise` that resolves to a `Response` object.

### Exceptions

- `AbortError` `DOMException`
  - : The request was aborted due to a call to the `AbortController` `abort()` method.
- `NotAllowedError` `DOMException`
  - : Use of the [Private State Token API](https://developer.mozilla.org/en-US/docs/Web/API/Private_State_Token_API) operations is specifically disallowed by a `private-state-token-issuance` or `private-state-token-redemption` [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy), and the `privateToken` option is specified, including a disallowed `privateToken.operation` type.
- `TimeoutError` `DOMException`
  - : The request was aborted because the timeout of a signal created using `AbortSignal.timeout()` elapsed.
- `TypeError`
  - : Can occur for the following reasons:
    - The requested URL is invalid.
    - The requested URL includes credentials (username and password).
    - The `RequestInit` object passed as the value of `options` included properties with invalid values.
    - The request is blocked, for example by a [Content Security Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP) or because it's [mixed content](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Mixed_content).
    - There is a network error (for example, because the device does not have connectivity).
    - The method is `GET` or `HEAD`, and the request has a body (either the `body` option is set to a value other than `null`, or `resource` is a `Request` that has a `body`).
    - The `body` option is a `ReadableStream`, and any of the following are true:
      - The `duplex` option isn't set.
      - The `mode` option is `no-cors`.
      - The `keepalive` option is `true`.
      - The stream is [locked or disturbed](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API/Using_Fetch#locked_and_disturbed_streams).
      - The connection to the server uses HTTP/1.x.
      - The server responds with a redirect other than `303`, and the [`redirect`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#redirect) option is `follow` (the default).
      - The stream produces a chunk that isn't a `Uint8Array`.
      - The stream errors while the request is being sent.
    - The `privateToken` option is specified, including a `privateToken.operation` type of `send-redemption-record`, and the `privateToken.issuers` array is empty or not set, or one or more of the specified `issuers` aren't trustworthy HTTPS URLs.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/fetch. Licence: CC BY-SA 2.5, code examples CC0.
