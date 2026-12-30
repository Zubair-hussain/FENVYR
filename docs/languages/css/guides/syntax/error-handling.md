# CSS error handling

When an error exists in CSS, such as an invalid value or a missing semicolon, instead of [throwing an error like in JavaScript](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Errors), the browser (or other user agent) will gracefully recover. Browsers don't provide CSS-related alerts or otherwise indicate errors have occurred in styles. They just discard invalid content and parse subsequent valid styles. This is a feature of CSS, not a bug.

This guide discusses how CSS parsers discard invalid CSS.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Syntax/Error_handling. Licence: CC BY-SA 2.5, code examples CC0.
