# HTMLScriptElement

HTML `<script>` elements expose the **`HTMLScriptElement`** interface, which provides special properties and methods for manipulating the behavior and execution of `<script>` elements (beyond the inherited `HTMLElement` interface).

JavaScript files should be served with the `text/javascript` [MIME type](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/MIME_types), but browsers are lenient and block them only if the script is served with an image type (`image/*`), video type (`video/*`), audio type (`audio/*`), or `text/csv`. If the script is blocked, its element receives an `error` event; otherwise, it receives a `load` event.

> [!NOTE]
> When inserted using the `Document.write()` method, `<script>` elements execute (typically synchronously), but when inserted using `Element.innerHTML` or `Element.outerHTML`, they do not execute at all.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLScriptElement. Licence: CC BY-SA 2.5, code examples CC0.
