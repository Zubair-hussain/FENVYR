# Sanitizer: Description

A `Sanitizer` is a reusable configuration object that specifies what elements, attributes, comments, and processing instructions are allowed or should be removed when inserting strings of HTML into an `Element` or `ShadowRoot`, or when parsing an HTML string into a `Document`.

It can be used with the [sanitization methods](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#sanitization_methods) defined by the HTML Sanitizer API.

A `Sanitizer` instance can be constructed from a `SanitizerConfig`, and is effectively a wrapper around that object. A `Sanitizer` and a `SanitizerConfig` can be used with the same methods, but if you're using the same configuration multiple times, it's expected to be more efficient to use a `Sanitizer` and modify it when you need to.
If no `SanitizerConfig` is passed to the constructor, the sanitizer is created with the [default sanitizer configuration](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API/Default_sanitizer_configuration), which removes XSS-unsafe elements and attributes, along with other elements and attributes that can potentially be used in other attacks, such as clickjacking and spoofing.

Note that any `Sanitizer` can be made XSS-safe by calling `Sanitizer.removeUnsafe()`, but other potentially dangerous elements and attributes — which are removed by the default configuration — may still be present.

### Using `Sanitizer` with the sanitization methods

The default `Sanitizer` configuration is automatically used if no `Sanitizer` is passed to `Element.setHTML` or the other safe sanitization methods.
This is a reasonable default as it restricts the attack surface while still allowing the majority of use cases.

If a custom sanitizer is passed to these methods, any XSS-unsafe elements and attributes allowed by the sanitizer would also be removed.
Note that although this removes the same elements as `Sanitizer.removeUnsafe()`, the passed `Sanitizer` is not actually changed by the operation: it would be "unsafe" if used in an unsafe method.

The unsafe sanitization methods perform no sanitization by default.
However, as noted, you can call `Sanitizer.removeUnsafe()` to remove any XSS-unsafe elements (if you want to use the default configuration, you should use the safe methods).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Sanitizer. Licence: CC BY-SA 2.5, code examples CC0.
