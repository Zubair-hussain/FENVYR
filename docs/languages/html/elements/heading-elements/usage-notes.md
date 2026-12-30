# `<h1>–<h6>` HTML section heading elements: Usage notes

- Heading information can be used by user agents to construct a table of contents for a document automatically.
- Do not use heading elements to resize text. Instead, use the CSS `font-size` property.
- Do not skip heading levels: always start from `<h1>`, followed by `<h2>` and so on.

### Avoid using multiple `<h1>` elements on one page

While using multiple `<h1>` elements on one page is allowed by the HTML standard (as long as they are not [nested](#nesting)), this is not considered a best practice. A page should generally have a single `<h1>` element that describes the content of the page (similar to the document's [`<title>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/title) element).

> [!NOTE]
> Nesting multiple `<h1>` elements in nested [sectioning elements](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements#content_sectioning) was allowed in older versions of the HTML standard. However, this was never considered a best practice and is now non-conforming. Read more in [There Is No Document Outline Algorithm](https://adrianroselli.com/2016/08/there-is-no-document-outline-algorithm.html).

Prefer using only one `<h1>` per page and [nest headings](#nesting) without skipping levels.

### Specifying a uniform font size for `<h1>`

Before May 2025, the [HTML standard](https://html.spec.whatwg.org/multipage/rendering.html#sections-and-headings) specified that `<h1>` elements in a `<section>`, `<article>`, `<aside>`, or `<nav>` element should render as an `<h2>` (smaller `font-size` with an adjusted `margin-block`), or as an `<h3>` if nested another level, and so on. This special context-dependent default style has now been [removed](https://github.com/whatwg/html/issues/7867).

To ensure consistent `<h1>` rendering for browsers that implement the old context-dependent default style, use the following style rule:

```css
h1 {
  margin-block: 0.67em;
  font-size: 2em;
}
```

Alternatively, to avoid overwriting other style rules that target `<h1>` you can use `:where()`, which has zero specificity:

```css
:where(h1) {
  margin-block: 0.67em;
  font-size: 2em;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/Heading_Elements. Licence: CC BY-SA 2.5, code examples CC0.
