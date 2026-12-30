# Element: insertAdjacentHTML() method: Description

The `insertAdjacentHTML()` method does not reparse the element it is being used on, and thus it does not corrupt the existing elements inside that element. This avoids the extra step of serialization, making it much faster than direct `innerHTML` manipulation.

Where `<p>` is the element, we can visualize the possible positions for the inserted content "foo" as follows:

```html
<!-- beforebegin -->
<p>
  <!-- afterbegin -->
  foo
  <!-- beforeend -->
</p>
<!-- afterend -->
```

The method does not include any special handling for `<template>` elements.
In most cases developers should use `insertAdjacentHTML()` on the template's `content` property instead of directly manipulating the child nodes of a template element.

### Security considerations

The method does not perform any sanitization to remove XSS-unsafe elements such as `<script>`, or event handler content attributes.

When inserting HTML into a page using `insertAdjacentHTML()`, you should pass `TrustedHTML` objects instead of strings, and [enforce trusted types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) using the [`require-trusted-types-for`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/require-trusted-types-for) CSP directive.
This ensures that the input is passed through a transformation function, which has the chance to [sanitize](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS#sanitization) the input to remove potentially dangerous markup before it is injected.

The `Element.insertAdjacentText()` method or `Node.textContent` should be used when you know that the user-provided content should be plain text.
This inserts the input as raw text instead of parsing it as HTML.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/insertAdjacentHTML. Licence: CC BY-SA 2.5, code examples CC0.
