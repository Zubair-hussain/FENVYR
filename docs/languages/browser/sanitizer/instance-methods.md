# Sanitizer: Instance methods

- `Sanitizer.allowElement()`
  - : Sets an element as allowed by the sanitizer, optionally with an array of attributes that are allowed or disallowed.
- `Sanitizer.allowProcessingInstruction()` (experimental)
  - : Sets a processing instruction that will be allowed by the sanitizer.
- `Sanitizer.get()`
  - : Returns the current `Sanitizer` configuration as a `SanitizerConfig` dictionary instance.
- `Sanitizer.removeElement()`
  - : Sets an element to be removed by the sanitizer.
- `Sanitizer.removeProcessingInstruction()` (experimental)
  - : Removes a processing instruction so it is no longer allowed by the sanitizer.
- `Sanitizer.removeUnsafe()`
  - : Updates the sanitizer configuration so that it will remove any XSS-unsafe HTML.
- `Sanitizer.replaceElementWithChildren()`
  - : Sets an element to be replaced by its child HTML elements.
- `Sanitizer.allowAttribute()`
  - : Sets an attribute as allowed on any element.
- `Sanitizer.removeAttribute()`
  - : Sets an attribute to be removed from any element.
- `Sanitizer.setComments()`
  - : Sets whether comments will be allowed or removed by the sanitizer.
- `Sanitizer.setDataAttributes()`
  - : Sets whether data attributes on elements will be allowed or removed by the sanitizer.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Sanitizer. Licence: CC BY-SA 2.5, code examples CC0.
