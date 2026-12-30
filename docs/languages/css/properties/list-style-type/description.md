# `list-style-type` CSS property: Description

The `list-style-type` property sets the marker (such as a disc, character, or custom counter style) of a list item element. The marker will be [`currentColor`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value#currentcolor_keyword), the same as the computed [color](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value) of the element it applies to.

Only a few elements (`<li>` and `<summary>`) have a default value of `display: list-item`. However, the `list-style-type` property may be applied to any element whose `display` value is set to `list-item`.

### List style inheritance

Because `list-style-type` is inherited, it can be set on a parent element (commonly `<ol>` or `<ul>`) to make it apply to its list items. However, user-agent stylesheets set `list-style-type` on `<ul>`, `<ol>`, and `<menu>` elements, so nested lists use these default values instead of inheriting the ancestor list's value. To make nested lists inherit this value, set `list-style-type: inherit` on the nested list elements.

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
  list-style-type: square;
}
```

The inner list won't inherit the custom style unless you set it to inherit:

```css
ul ul {
  list-style-type: inherit;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/list-style-type. Licence: CC BY-SA 2.5, code examples CC0.
