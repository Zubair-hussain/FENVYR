# Element: setHTML() method: Description

**`setHTML()`** is an [XSS-safe method](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods) to parse and sanitize a string of HTML into a `DocumentFragment` using the [HTML Sanitizer API](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API) and insert it into the DOM as a subtree of the element.

It implements the same sanitization logic as all the other [XSS-safe HTML setters](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods).

For `<template>` elements, the HTML is inserted into the template contents (the template `DocumentFragment`), rather than as direct children.

`setHTML()` should be used instead of `Element.innerHTML` for inserting untrusted strings of HTML into an element.
It should also be used instead of `Element.setHTMLUnsafe()`, unless there is a specific need to allow unsafe elements and attributes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/setHTML. Licence: CC BY-SA 2.5, code examples CC0.
