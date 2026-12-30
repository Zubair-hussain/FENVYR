# ShadowRoot: Instance methods

- `ShadowRoot.getAnimations()`
  - : Returns an array of all `Animation` objects currently in effect, whose target elements are descendants of the shadow tree.
- `ShadowRoot.getSelection()` (not standard)
  - : Returns a `Selection` object representing the range of text selected by the user, or the current position of the caret.
- `ShadowRoot.elementFromPoint()` (not standard)
  - : Returns the topmost element at the specified coordinates.
- `ShadowRoot.elementsFromPoint()` (not standard)
  - : Returns an array of all elements at the specified coordinates.
- `ShadowRoot.appendHTML()` (experimental)
  - : [XSS-safe method](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods) to parse and sanitize a string of HTML into a `DocumentFragment`, which then places it into the existing tree in the shadow DOM after the last child of the `ShadowRoot`.
- `ShadowRoot.appendHTMLUnsafe()` (experimental)
  - : Parses a string of HTML into a document fragment, without sanitization, which then places it into the existing tree in the shadow DOM after the last child of the `ShadowRoot`.. The HTML string may include declarative shadow roots, which would be parsed as template elements the HTML was set using [`ShadowRoot.innerHTML`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot/innerHTML).
- `ShadowRoot.prependHTML()` (experimental)
  - : [XSS-safe method](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods) to parse and sanitize a string of HTML into a `DocumentFragment`, which then places it into the existing tree in the shadow DOM before the first child of the `ShadowRoot`.
- `ShadowRoot.prependHTMLUnsafe()` (experimental)
  - : Parses a string of HTML into a document fragment, without sanitization, which then places it into the existing tree in the shadow DOM before the first child of the `ShadowRoot`. The HTML string may include declarative shadow roots, which would be parsed as template elements the HTML was set using [`ShadowRoot.innerHTML`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot/innerHTML).
- `ShadowRoot.setHTML()`
  - : [XSS-safe method](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods) to parse and sanitize a string of HTML into a `DocumentFragment`, which then replaces the existing tree in the shadow DOM.
- `ShadowRoot.setHTMLUnsafe()`
  - : Parses a string of HTML into a document fragment, without sanitization, which then replaces the shadowroot's original subtree. The HTML string may include declarative shadow roots, which would be parsed as template elements the HTML was set using [`ShadowRoot.innerHTML`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot/innerHTML).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ShadowRoot. Licence: CC BY-SA 2.5, code examples CC0.
