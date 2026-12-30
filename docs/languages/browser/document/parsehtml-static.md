# Document: parseHTML() static method

The **`parseHTML()`** static method of the `Document` object is an [XSS-safe method](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods) to parse and sanitize a string of HTML using the [HTML Sanitizer API](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API) in order to create a new `Document` instance.

## Syntax

```js
Document.parseHTML(input)
Document.parseHTML(input, options)
```

### Parameters

- `input`
  - : A string defining HTML to be sanitized and injected into the shadow root.
- `options` (optional)
  - : An options object with the following optional parameters:
    - `sanitizer`
      - : A `Sanitizer` or `SanitizerConfig` object which defines what elements of the input will be allowed or removed, or the string `"default"` for the [default sanitizer configuration](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API/Default_sanitizer_configuration).
        The method will remove any XSS-unsafe elements and attributes, even if allowed by the sanitizer.
        If not specified, the default `Sanitizer` configuration is used.

        Note that if you're using the same configuration multiple times, it's expected to be more efficient to use a `Sanitizer` and modify it when you need to.

### Return value

A `Document`.

### Exceptions

- `TypeError`
  - : This is thrown if `options.sanitizer` is passed a:
    - `SanitizerConfig` that isn't [valid](https://developer.mozilla.org/en-US/docs/Web/API/SanitizerConfig#valid_configuration).
      For example, a configuration that includes both `elements` and `removeElements` configuration settings.
    - string that does not have the value `"default"`.
    - value that is not a `Sanitizer`, `SanitizerConfig`, or string.

## Description

The **`parseHTML()`** method parses and sanitizes a string of HTML using the [HTML Sanitizer API](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API) in order to create a new `Document` instance that is XSS-safe.

The resulting `Document` will have a [content type](https://developer.mozilla.org/en-US/docs/Web/API/Document/contentType) of "text/html", a [character set](https://developer.mozilla.org/en-US/docs/Web/API/Document/characterSet) of UTF-8, and a URL of "about:blank".

It implements the same sanitization logic as all the other [XSS-safe HTML setters](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods).

The input HTML may include [declarative shadow roots](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#declarative_shadow_dom). If the string of HTML defines more than one [declarative shadow root](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#declarative_shadow_dom) in a particular shadow host then only the first `ShadowRoot` is created — subsequent declarations are parsed as `<template>` elements within that shadow root.

`parseHTML()` should be used instead of `Document.parseHTMLUnsafe()`, unless there is a specific need to allow unsafe elements and attributes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/parseHTML_static. Licence: CC BY-SA 2.5, code examples CC0.
