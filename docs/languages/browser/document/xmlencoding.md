# Document: xmlEncoding property

The **`xmlEncoding`** read-only property of the `Document` interface returns the encoding as determined by the XML declaration. Should be `null` if unspecified or unknown.

> [!WARNING]
> Do not use this attribute; it has been removed from the DOM Level 4 specification and is no longer supported in Firefox 10.0.

Consider the following XML Declaration:

```xml
<?xml version="1.0" encoding="UTF-16"?>
```

Then, the result should be "UTF-16".

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/xmlEncoding. Licence: CC BY-SA 2.5, code examples CC0.
