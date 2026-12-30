# `<header>` HTML header element: Accessibility

The `<header>` element defines a [`banner`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/banner_role) landmark when its context is the `<body>` element.

When placed inside the `<main>` element, a sectioning element such as `<article>`, `<section>`, `<nav>`, or `<aside>`, or an element with the same ARIA role as these elements' implicit ARIA role, the `<header>` element has the [`sectionheader`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/sectionheader_role) role instead, and is no longer considered a landmark. In this case, it can be labeled with [`aria-label`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-label) or [`aria-labelledby`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-labelledby).

Browsers and assistive technologies may not expose the `sectionheader` role of a `<header>` that has no accessible name, isn't focusable, and has no other global ARIA attributes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/header. Licence: CC BY-SA 2.5, code examples CC0.
