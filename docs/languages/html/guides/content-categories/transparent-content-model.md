# Content categories: Transparent content model

In addition to the listed content categories, an element's content model may also be defined as "transparent". If an element X's permitted content is "transparent", then we look at the parent of X. We intersect the permitted content of X's parent with the content categories of X, and the result is what "transparent" means in this context. If the parent of X also has a transparent content model, then we continue up the tree until we find a non-transparent content model. When there's no such parent, "transparent" means "flow content".

For example, a `<ruby>` element accepts phrasing content. The `<ins>` element is of category phrasing content when it contains only phrasing content. Therefore, an `<ins>` element can be placed inside a `<ruby>` element. The `<ins>` element's permitted content is "transparent", which when nested in `<ruby>` means "phrasing content". However, `<rt>` elements are not phrasing content. Therefore, an `<rt>` element cannot be nested inside this `<ins>` element, even though both `<rt>` and `<ins>` can be inside `<ruby>`, and `<ins>` is "transparent".

```html
<ruby>
  Text before
  <ins>
    <!-- Invalid: rt cannot be placed inside ins here -->
    <rt>Pronunciation</rt>
  </ins>
</ruby>
```

```html
<ruby>
  Text before
  <!-- Valid: ins can be inside ruby, and rt can be inside ruby -->
  <ins>Inserted text</ins>
  <rt>Pronunciation</rt>
</ruby>
```

```html
<ruby>
  Text before
  <!-- Valid: rt can be inside ruby, and ins can be inside rt -->
  <rt><ins>Pronunciation</ins></rt>
</ruby>
```

Transparent is a _content model_, not a _content category_, so it only defines what an element can contain, not where the element can be placed. That is, when determining an element's children's licitness, you cannot "see through" transparent children. For example, a `<ul>` element accepts only `<li>` elements and script-supporting elements, and does not allow `<del>` or `<ins>`, even if the `<del>` only contains `<li>` elements.

```html
<ul>
  <del>
    <li>Oranges</li>
    <li>Toilet paper</li>
  </del>
  <li>Toothpaste</li>
</ul>
```

```html
<ul>
  <li><del>Oranges</del></li>
  <li><del>Toilet paper</del></li>
  <li>Toothpaste</li>
</ul>
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Content_categories. Licence: CC BY-SA 2.5, code examples CC0.
