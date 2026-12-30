# `::-moz-progress-bar` CSS pseudo-element

> This is not standard.
> This is experimental.

The **`::-moz-progress-bar`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) is a [Mozilla extension](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Mozilla_extensions) that represents the progress bar inside a `<progress>` element. (The bar represents the amount of progress that has been made.)

If you want to select the unfinished part of `<progress>` in Mozilla, please select the `<progress>` directly.

## Syntax

```css
::-moz-progress-bar {
  /* ... */
}
```

## Examples

### HTML

```html
<progress value="30" max="100">30%</progress>
<progress max="100">Indeterminate</progress>
```

### CSS

```css
::-moz-progress-bar {
  background-color: red;
}

/* Force indeterminate bars to have zero width */
:indeterminate::-moz-progress-bar {
  width: 0;
}
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::-moz-progress-bar. Licence: CC BY-SA 2.5, code examples CC0.
