# Element: setHTML() method

The **`setHTML()`** method of the `Element` interface is an [XSS-safe method](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods) to parse and sanitize a string of HTML into a `DocumentFragment` using the [HTML Sanitizer API](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API) and insert it into the DOM as a subtree of the element.

It is recommended (if supported) as a drop-in replacement for `Element.innerHTML` when setting a user-provided string of HTML.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/setHTML. Licence: CC BY-SA 2.5, code examples CC0.
