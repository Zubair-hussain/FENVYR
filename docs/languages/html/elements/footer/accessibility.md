# `<footer>` HTML footer element: Accessibility

The `<footer>` element defines a [`contentinfo`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/contentinfo_role) landmark when its context is the `<body>` element.

When placed inside the `<main>` element, a sectioning element such as `<article>`, `<section>`, `<nav>`, or `<aside>`, or an element with the same ARIA role as these elements' implicit ARIA role, the `<footer>` element has the [`sectionfooter`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/sectionfooter_role) role instead, and is no longer considered a landmark. In this case, it can be labeled with [`aria-label`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-label) or [`aria-labelledby`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-labelledby).

Browsers and assistive technologies may not expose the `sectionfooter` role of a `<footer>` that has no accessible name, isn't focusable, and has no other global ARIA attributes.

Prior to the release of Safari 13, the `contentinfo` [landmark role](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Accessibility/WAI-ARIA_basics#signpostslandmarks) was not properly exposed by [VoiceOver](https://help.apple.com/voiceover/info/guide/). If needing to support legacy Safari browsers, add `role="contentinfo"` to the `footer` element to ensure the landmark will be properly exposed.

- Related: [WebKit Bugzilla: 146930 – AX: HTML native elements (header, footer, main, aside, nav) should work the same as ARIA landmarks, sometimes they don't](https://webkit.org/b/146930)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/footer. Licence: CC BY-SA 2.5, code examples CC0.
