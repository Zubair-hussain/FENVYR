# Shorthand properties: Font properties

Consider the following declarations:

```css
font-style: italic;
font-weight: bold;
font-size: 0.8em;
line-height: 1.2;
font-family: "Arial", sans-serif;
```

These 5 statements can be shortened to the following:

```css
font:
  italic bold 0.8em/1.2 "Arial",
  sans-serif;
```

This shorthand declaration is actually equivalent to the longhand declarations above plus `font-variant: normal`, `font-size-adjust: none`, and `font-stretch: normal`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Cascade/Shorthand_properties. Licence: CC BY-SA 2.5, code examples CC0.
