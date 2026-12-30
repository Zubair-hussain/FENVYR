# `::-webkit-progress-bar` CSS pseudo-element

> This is not standard.

The **`::-webkit-progress-bar`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) represents the entire bar of a `<progress>` element. Normally it's only visible as the unfilled portion of the bar, since by default it's rendered below the `::-webkit-progress-value` pseudo-element. It is a child of the `::-webkit-progress-inner-element` pseudo-element and the parent of the `::-webkit-progress-value` pseudo-element.

> [!NOTE]
> For `::-webkit-progress-value` to take effect, `appearance` needs to be set to `none` on the `<progress>` element.

## Syntax

```css
::-webkit-progress-bar {
  /* ... */
}
```

## Examples

### HTML

```html
<progress value="10" max="50"></progress>
```

### CSS

```css
progress {
  -webkit-appearance: none;
}

::-webkit-progress-bar {
  background-color: orange;
}
```

### Result

The code above results in a progress bar that looks like this when using a WebKit or Blink browser:

![The progress bar is a horizontal bar about the height of a letter. The left 20% is green. The right 80% is orange.](progress-bar.png)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::-webkit-progress-bar. Licence: CC BY-SA 2.5, code examples CC0.
