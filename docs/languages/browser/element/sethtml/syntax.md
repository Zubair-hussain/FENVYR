# Element: setHTML() method: Syntax

```js
setHTML(input)
setHTML(input, options)
```

### Parameters

- `input`
  - : A string defining HTML to be sanitized and injected into the element.
- `options` (optional)
  - : An options object with the following optional parameters:
    - `sanitizer`
      - : A `Sanitizer` or `SanitizerConfig` object which defines which items in the input will be removed, or the string `"default"` for the [default sanitizer configuration](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API/Default_sanitizer_configuration).

        If this option is omitted, the default sanitizer configuration is used.
        Note that if you're using the same configuration multiple times, it's likely to be more efficient to use a `Sanitizer` than a `SanitizerConfig`.

### Return value

None (`undefined`).

### Exceptions

- `TypeError`
  - : This is thrown if `options.sanitizer` is passed a:
    - `SanitizerConfig` that isn't [valid](https://developer.mozilla.org/en-US/docs/Web/API/SanitizerConfig#valid_configuration).
      For example, a configuration that includes both `elements` and `removeElements` configuration settings.
    - string that does not have the value `"default"`.
    - value that is not a `Sanitizer`, `SanitizerConfig`, or string.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/setHTML. Licence: CC BY-SA 2.5, code examples CC0.
