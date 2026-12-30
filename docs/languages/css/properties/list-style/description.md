# `list-style` CSS property: Description

The `list-style` property lets you customize the appearance of list items. The values of this property are applied to list items, including `<li>` elements and elements with ``display`: list-item;`.

### List style inheritance

Because the `list-style-type` longhand property is inherited, `list-style` can be set on a parent element (normally `<ol>` or `<ul>`) to make the same list styling apply to its list items. However, user-agent stylesheets set `list-style-type` on `<ul>`, `<ol>`, and `<menu>` elements, so nested lists use these default values instead of inheriting the ancestor list's `list-style`. The `list-style-position` and `list-style-image` values normally inherit into nested lists. To make nested lists inherit the marker type as well, set `list-style` or `list-style-type` to `inherit` on the nested list elements.

For example, in cases like this:

```html
<ul>
  <li>One</li>
  <li>Two</li>
  <li>
    Three
    <ul>
      <li>Four</li>
      <li>Five</li>
      <li>Six</li>
    </ul>
  </li>
</ul>
```

Where a custom style is set on the outer list:

```css
body > ul {
  list-style: square;
}
```

The inner list won't inherit the custom style unless you set it to inherit:

```css
ul ul {
  list-style: inherit;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/list-style. Licence: CC BY-SA 2.5, code examples CC0.
