# PerformanceElementTiming: Description

The aim of the Element Timing API is to give web developers or analytics tools the ability to measure rendering timestamps of critical elements on a page.

The API supports timing information on the following elements:

- `<img>` elements,
- `<image>` elements inside an `<svg>`,
- [poster](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video#poster) images of `<video>` elements,
- elements which have a contentful `background-image` property with a URL value for a resource that is actually available, and
- groups of text nodes, such as a `<p>`.

The author flags an element for observation by adding the [`elementtiming`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/elementtiming) attribute on the element.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PerformanceElementTiming. Licence: CC BY-SA 2.5, code examples CC0.
