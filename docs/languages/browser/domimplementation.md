# DOMImplementation

The **`DOMImplementation`** interface represents an object providing methods which are not dependent on any particular document. Such an object is returned by the `Document.implementation` property.

## Property

_This interface has no specific property and doesn't inherit any._

## Instance methods

_No inherited method._

- `DOMImplementation.createDocument()`
  - : Creates and returns an `XMLDocument`.
- `DOMImplementation.createDocumentType()`
  - : Creates and returns a `DocumentType`.
- `DOMImplementation.createHTMLDocument()`
  - : Creates and returns an HTML `Document`.
- `DOMImplementation.hasFeature()` (deprecated)
  - : Returns a boolean value indicating if a given feature is supported or not. This function is unreliable and kept for compatibility purpose alone: except for SVG-related queries, it always returns `true`. Old browsers are very inconsistent in their behavior.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DOMImplementation. Licence: CC BY-SA 2.5, code examples CC0.
