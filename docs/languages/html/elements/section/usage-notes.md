# `<section>` HTML generic section element: Usage notes

As mentioned above, `<section>` is a generic sectioning element, and should only be used if there isn't a more specific element to represent it. As an example, a navigation menu should be wrapped in a `<nav>` element, but a list of search results or a map display and its controls don't have specific elements, and could be put inside a `<section>`.

Also consider these cases:

- If the contents of the element represent a standalone, atomic unit of content that makes sense syndicated as a standalone piece (e.g., a blog post or blog comment, or a newspaper article), the `<article>` element would be a better choice.
- If the contents represent useful tangential information that works alongside the main content, but is not directly part of it (like related links, or an author bio), use an `<aside>`.
- If the contents represent the main content area of a document, use `<main>`.
- If you are only using the element as a styling wrapper, use a `<div>` instead.

To reiterate, each `<section>` should be identified, typically by including a heading (`<h1>` - `<h6>` element) as a child of the `<section>` element, wherever possible. See below for examples of where you might see a `<section>` without a heading.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/section. Licence: CC BY-SA 2.5, code examples CC0.
