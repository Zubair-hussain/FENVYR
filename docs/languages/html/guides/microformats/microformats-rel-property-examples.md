# Using microformats in HTML: Microformats rel property examples

There are some microformats that are applied to a page by using a special `rel=` property. These microformats describe a relation between a current document and a linked document. For a full list of these, see the [rel property](https://microformats.org/wiki/rel-values) on the microformats wiki.

### rel=author

This attribute states that the linked document represents the author of the current page.

```html
<a rel="author" href="https://jamesg.blog">James Gallagher</a>
```

### rel=license

This attribute states that the linked document contains the license under which the current page is published.

```html
<a rel="license" href="https://mit-license.org/">MIT License</a>
```

### rel=nofollow

This attribute states that the linked document should not be given any weight by search engine ranking algorithms that may derive from the current page. This is useful to prevent link graph algorithms from weighing a page higher than it otherwise would after seeing a link to a document.

```html
<a rel="nofollow" href="https://jamesg.blog">James Gallagher</a>
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Microformats. Licence: CC BY-SA 2.5, code examples CC0.
