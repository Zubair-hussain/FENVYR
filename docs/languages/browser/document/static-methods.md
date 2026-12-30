# Document: Static methods

_This interface also inherits from the `Node` and `EventTarget` interfaces._

- `Document.parseHTML()`
  - : Creates a new `Document` object from a string of HTML in an XSS-safe manner with sanitization.
- `Document.parseHTMLUnsafe()`
  - : Creates a new `Document` object from a string of HTML without performing sanitization.
    The string may contain declarative shadow roots.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document. Licence: CC BY-SA 2.5, code examples CC0.
