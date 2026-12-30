# Response: formData() method

The **`formData()`** method of the `Response` interface
takes a `Response` stream and reads it to completion. It returns a promise
that resolves with a `FormData` object.

> [!NOTE]
> This is mainly relevant to [service workers](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API). If a user submits
> a form and a service worker intercepts the request, you could for example call
> `formData()` on it to obtain a key-value map, modify some fields, then send
> the form onwards to the server (or use it locally).

## Syntax

```js
formData()
```

### Parameters

None.

### Return value

A `Promise` that resolves with a `FormData` object.

### Exceptions

- `AbortError` `DOMException`
  - : The request was [aborted](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API/Using_Fetch#canceling_a_request).
- `TypeError`
  - : Thrown for one of the following reasons:
    - The response body is [disturbed or locked](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API/Using_Fetch#locked_and_disturbed_streams).
    - There was an error decoding the body content (for example, because the `Content-Encoding` header is incorrect).
    - The MIME type of the body cannot be determined from the `Content-Type` headers included in the response, or is not `application/x-www-form-urlencoded` or `multipart/form-data`.
    - The body cannot be parsed as a `FormData` object.

## Examples

TBD.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Response/formData. Licence: CC BY-SA 2.5, code examples CC0.
