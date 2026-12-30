# `::-webkit-inner-spin-button` CSS pseudo-element

> This is not standard.

The **`::-webkit-inner-spin-button`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) pseudo-element is used to style the inner part of the spinner button of number picker input elements.

## Syntax

```css
::-webkit-inner-spin-button {
  /* ... */
}
```

## Examples

These examples work only in browsers based on WebKit and Blink.

### Changing the cursor in the spin controls

In this example, the CSS `cursor` is changed to `pointer` whenever the cursor is positioned over the inner part of the input's spin controls.

#### HTML

```html
<input type="number" />
```

#### CSS

```css
input[type="number"]::-webkit-inner-spin-button {
  cursor: pointer;
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::-webkit-inner-spin-button. Licence: CC BY-SA 2.5, code examples CC0.
