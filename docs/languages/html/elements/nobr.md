# `<nobr>` HTML non-breaking text element

The **`<nobr>`** [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML) element prevents the text it contains from automatically wrapping across multiple lines, potentially resulting in the user having to scroll horizontally to see the entire width of the text.

> [!WARNING]
> Although this element is widely supported, it was _never_ standard HTML, so you shouldn't use it. Instead, use the CSS property `white-space` like this:

```html
<span class="nobr">Long line with no breaks</span>
```

```css
.nobr {
  white-space: nowrap;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/nobr. Licence: CC BY-SA 2.5, code examples CC0.
