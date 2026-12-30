# HTML Sanitizer API: Interfaces

- `Sanitizer`
  - : A reusable sanitizer configuration object that defines which elements and attributes should be allowed/removed when sanitizing untrusted strings of HTML.
    This is used in the methods that insert strings of HTML into the DOM or Document.
- `SanitizerConfig`
  - : A dictionary that defines a sanitizer configuration.
    This can be used in the same places as `Sanitizer` but is likely to be less efficient to use and reuse.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTML_Sanitizer_API. Licence: CC BY-SA 2.5, code examples CC0.
