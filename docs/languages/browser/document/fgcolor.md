# Document: fgColor property

**`fgColor`** gets/sets the foreground color, or text color, of
the current document.

## Value

A string representing the color as a word (e.g., `"red"`) or hexadecimal value (e.g., `"#ff0000"`).

## Examples

```js
document.fgColor = "white";
document.bgColor = "darkblue";
```

## Notes

The default value for this property in Mozilla Firefox is black (`#000000`
in hexadecimal).

`document.fgColor` is deprecated in [the HTML specification](https://html.spec.whatwg.org/multipage/obsolete.html#dom-document-fgcolor). The recommended alternative is the CSS property `color`
(e.g., `document.body.style.color = "red"`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/fgColor. Licence: CC BY-SA 2.5, code examples CC0.
