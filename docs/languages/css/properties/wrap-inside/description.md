# `wrap-inside` CSS property: Description

The `wrap-inside` property lets you keep the content of an inline box, such as a `<span>`, together on one line where possible. This is useful for short phrases that read better when they aren't split across lines, such as names, dates, addresses, or product names.

When an inline box has `wrap-inside: avoid` set, the browser prefers to break the line before or after the box instead of inside it. If the box fits on the next line, the whole box moves to that line. If the box is too long to fit on any line without breaking, the browser still breaks inside it, first placing it on a new line, then at the same places it would otherwise with `auto`.

This is different from setting `white-space: nowrap` (or `text-wrap-mode: nowrap`) on the box, which prevents line breaks inside the box entirely, even if the content then overflows its container.

If boxes with `wrap-inside: avoid` are nested and the browser has to break inside them, it uses a break point in the outer box before it uses a break point in an inner box.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/wrap-inside. Licence: CC BY-SA 2.5, code examples CC0.
