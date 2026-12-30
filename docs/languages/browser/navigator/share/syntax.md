# Navigator: share() method: Syntax

```js
share(data)
```

### Parameters

- `data` (optional)
  - : An object containing data to share.

    Properties that are unknown to the user agent are ignored; share data is only assessed on properties understood by the user agent.
    All properties are optional but at least one known data property must be specified.

    Possible values are:
    - `url` (optional)
      - : A string representing a URL to be shared. An empty string (`""`) refers to the current page URL.
    - `text` (optional)
      - : A string representing text to be shared.
    - `title` (optional)
      - : A string representing a title to be shared. May be ignored by the target.
    - `files` (optional)
      - : An array of `File` objects representing files to be shared. See [below](#shareable_file_types) for shareable file types.

### Return value

A `Promise` that resolves with `undefined`, or rejected with one of the [Exceptions](#exceptions) given below.

### Exceptions

The `Promise` may be rejected with one of the following `DOMException` values:

- `InvalidStateError` `DOMException`
  - : The document is not fully active, or other sharing operations are in progress.
- `NotAllowedError` `DOMException`
  - : A `web-share` [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) has been used to block the use of this feature, the window does not have transient activation, or a file share is being blocked due to security considerations.
- `TypeError`
  - : The specified share data cannot be validated. Possible reasons include:
    - The `data` parameter was omitted completely or only contains properties with unknown values. Note that any properties that are not recognized by the user agent are ignored.
    - A URL is badly formatted.
    - Files are specified but the implementation does not support file sharing.
    - Sharing the specified data would be considered a "hostile share" by the user-agent.

- `AbortError` `DOMException`
  - : The user canceled the share operation or there are no share targets available.
- `DataError` `DOMException`
  - : There was a problem starting the share target or transmitting the data.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/share. Licence: CC BY-SA 2.5, code examples CC0.
