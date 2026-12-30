# `<object>` HTML external object element: Usage notes

The `<object>` element can display PDFs using the browser's built-in PDF viewer. Its children provide fallback content when the resource cannot be displayed. You can use this to provide a link to the PDF, but also provide a link outside the element so it remains available if the viewer loads but fails to display the PDF.

Unlike `<iframe>`, `<object>` has no attributes that control loading. The embedding page's Content Security Policy controls its sources through `object-src`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/object. Licence: CC BY-SA 2.5, code examples CC0.
