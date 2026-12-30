# `::-moz-color-swatch` CSS pseudo-element

> This is not standard.

The **`::-moz-color-swatch`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) is a [Mozilla extension](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Mozilla_extensions) that represents the color selected in an `<input>` of `type="color"`.

> [!NOTE]
> Using `::-moz-color-swatch` with anything but an `<input type="color">` doesn't match anything and has no effect.

## Syntax

```css
::-moz-color-swatch {
  /* ... */
}
```

## Examples

### HTML

```html
<input type="color" value="#de2020" />
```

### CSS

```css
input[type="color"]::-moz-color-swatch {
  border-radius: 10px;
  border-style: none;
}
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::-moz-color-swatch. Licence: CC BY-SA 2.5, code examples CC0.
