# Element: replaceWithHTMLUnsafe() method: Syntax

```js
replaceWithHTMLUnsafe(input)
replaceWithHTMLUnsafe(input, options)
```

### Parameters

- `input` (experimental)
  - : A `TrustedHTML` instance or string defining HTML to be parsed.
- `options` (optional) (experimental)
  - : An options object with the following optional parameters:
    - `sanitizer` (optional) (experimental)
      - : A `Sanitizer` or `SanitizerConfig` object that defines which elements, attributes, comments, and processing instructions of the input will be allowed or removed.
        This can also be a string with the value `"default"`, which applies a `Sanitizer` with the (XSS-safe) [default sanitizer configuration](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API/Default_sanitizer_configuration).
        If not specified, no sanitizer is used.

        Note that if you're using the same configuration multiple times, it's expected to be more efficient to use a `Sanitizer` and modify it when you need to.
    - `runScripts` (optional) (experimental)
      - : A boolean value indicating whether any scripts included in the newly inserted HTML should run after inserting. The default is `false`.

### Return value

None (`undefined`).

### Exceptions

- `TypeError` (experimental)
  - : This is thrown if:
    - `input` is passed a string when [Trusted Types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API) are [enforced by a CSP](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) and no default policy is defined.
    - `options.sanitizer` is passed a:
      - `SanitizerConfig` that isn't [valid](https://developer.mozilla.org/en-US/docs/Web/API/SanitizerConfig#valid_configuration).
        For example, a configuration that includes both `elements` and `removeElements` configuration settings.
      - string that does not have the value `"default"`.
      - value that is not a `Sanitizer`, `SanitizerConfig`, or string.
    - `options.runScripts` is `true` or `options.sanitizer` is specified when Trusted Types are enforced and no default policy defines `createParserOptions` — even if input is a `TrustedHTML`. (Passing a `TrustedHTMLParserOptions` as options avoids this.)

- `HierarchyRequestError` `DOMException`
  - : Thrown when the parent node is a `Document`, an `<html>` element, a `<template>` element, or a hostless `DocumentFragment`. Note this differs from `Element.insertAdjacentHTML` which throws `NoModificationAllowedError` for a `Document` parent.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/replaceWithHTMLUnsafe. Licence: CC BY-SA 2.5, code examples CC0.
