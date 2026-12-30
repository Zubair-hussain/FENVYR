# `::-webkit-progress-value` CSS pseudo-element

> This is not standard.

The **`::-webkit-progress-value`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) represents the filled-in portion of the bar of a `<progress>` element. It is a child of the `::-webkit-progress-bar` pseudo-element.

> [!NOTE]
> In order to let `::-webkit-progress-value` take effect, `appearance` needs to be set to `none` on the `<progress>` element.

## Syntax

```css
::-webkit-progress-value {
  /* ... */
}
```

## Examples

This example will only work in browsers based on Blink or WebKit.

### HTML

```html
<progress value="10" max="50"></progress>
```

### CSS

```css
progress {
  -webkit-appearance: none;
}

::-webkit-progress-value {
  background-color: orange;
}
```

### Result

### Result screenshot

A progress bar using the style above would look like this:

![A long orange and gray box. The left 20% is orange. The right 80% is gray.](progress-value.png)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::-webkit-progress-value. Licence: CC BY-SA 2.5, code examples CC0.
