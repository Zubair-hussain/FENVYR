# Document: parseHTMLUnsafe() static method

> [!WARNING]
> This method parses its input as HTML, writing the result into the DOM.
> APIs like this are known as [injection sinks](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#concepts_and_usage), and are potentially a vector for [cross-site scripting (XSS)](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS) attacks, if the input originally came from an attacker.
>
> You can mitigate this risk by always passing `TrustedHTML` objects instead of strings and [enforcing trusted types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types).
> See [Security considerations](#security_considerations) for more information.

> [!NOTE]
> `Document.parseHTML()` should almost always be used (where supported) instead of this method as it is always [XSS-safe](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods).

The **`parseHTMLUnsafe()`** static method of the `Document` object is used to parse HTML input, optionally filtering unwanted HTML elements and attributes, in order to create a new `Document` instance.

## Syntax

```js
Document.parseHTMLUnsafe(input)
Document.parseHTMLUnsafe(input, options)
```

### Parameters

- `input`
  - : A `TrustedHTML` instance or a string defining HTML to be parsed.
- `options` (optional)
  - : An options object with the following optional parameters:
    - `sanitizer` (optional)
      - : A `Sanitizer` or `SanitizerConfig` object which defines what elements of the input will be allowed or removed.
        This can also be a string with the value `"default"`, which applies a `Sanitizer` with the (XSS-safe) [default sanitizer configuration](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API/Default_sanitizer_configuration).
        If not specified, no sanitizer is used.

        Note that if you're using the same configuration multiple times, it's expected to be more efficient to use a `Sanitizer` and modify it when you need to.

### Return value

A `Document`.

### Exceptions

- `TypeError`
  - : This is thrown if:
    - `html` is passed a string when [Trusted Types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API) are [enforced by a CSP](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) and no default policy is defined.
    - `options.sanitizer` is passed a:
      - `SanitizerConfig` that isn't [valid](https://developer.mozilla.org/en-US/docs/Web/API/SanitizerConfig#valid_configuration).
        For example, a configuration that includes both `elements` and `removeElements` configuration settings.
      - string that does not have the value `"default"`.
      - value that is not a `Sanitizer`, `SanitizerConfig`, or string.

## Description

The **`parseHTMLUnsafe()`** static method can be used to create a new `Document` instance, optionally filter out unwanted elements and attributes.
The resulting `Document` will have a [content type](https://developer.mozilla.org/en-US/docs/Web/API/Document/contentType) of "text/html", a [character set](https://developer.mozilla.org/en-US/docs/Web/API/Document/characterSet) of UTF-8, and a URL of "about:blank".

The input HTML may include [declarative shadow roots](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#declarative_shadow_dom).
If the string of HTML defines more than one [declarative shadow root](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#declarative_shadow_dom) in a particular shadow host then only the first `ShadowRoot` is created — subsequent declarations are parsed as `<template>` elements within that shadow root.

`parseHTMLUnsafe()` doesn't perform any sanitization by default.
If no sanitizer is passed as a parameter, all HTML entities in the input will be injected.

### Security considerations

The suffix "Unsafe" in the method name indicates that it does not enforce removal of all XSS-unsafe HTML elements and attributes (unlike `Document.parseHTML()`).
While it can do so if used with an appropriate sanitizer, it doesn't have to use an effective sanitizer, or any sanitizer at all!
The method is therefore a possible vector for [cross-site scripting (XSS)](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS) attacks, where potentially unsafe strings provided by a user are injected into the DOM without first being sanitized.

You should mitigate this risk by always passing `TrustedHTML` objects instead of strings, and [enforcing trusted types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) using the [`require-trusted-types-for`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/require-trusted-types-for) CSP directive.
This ensures that the input is passed through a transformation function, which has the chance to [sanitize](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS#sanitization) the input to remove potentially dangerous markup (such as `<script>` elements and event handler attributes), before it is injected.

Using `TrustedHTML` makes it possible to audit and check that sanitization code is effective in just a few places, rather than scattered across all your injection sinks.
You should not need to pass a sanitizer to the method when using `TrustedHTML`.

If for any reason you can't use `TrustedHTML` (or even better, `setHTML()`) then the next safest option is to use `setHTMLUnsafe()` with the XSS-safe [default sanitizer configuration](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API/Default_sanitizer_configuration).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/parseHTMLUnsafe_static. Licence: CC BY-SA 2.5, code examples CC0.
