# `<dfn>` HTML definition element

The **`<dfn>`** [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML) element indicates a term to be defined. The `<dfn>` element should be used in a complete definition statement, where the full definition of the term can be one of the following:

- The ancestor paragraph (a block of text, sometimes marked by a `<p>` element)
- The `<dt>`/`<dd>` pairing
- The nearest [section](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Content_categories#sectioning_content) ancestor of the `<dfn>` element,

```html
<p>
  A <dfn id="def-validator">validator</dfn> is a program that checks for syntax
  errors in code or documents.
</p>
```

```css
dfn {
  /* Add your styles here */
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/dfn. Licence: CC BY-SA 2.5, code examples CC0.
