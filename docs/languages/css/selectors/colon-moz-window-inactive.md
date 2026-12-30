# `:-moz-window-inactive` CSS pseudo-class

> This is not standard.

The **`:-moz-window-inactive`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-class](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-classes) is a [Mozilla extension](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Mozilla_extensions) that matches any element while it's in an inactive window.

`:-moz-window-inactive` works in content HTML documents, too.

> [!NOTE]
> Prior to the addition of this pseudo-class, giving different styles to background windows was achieved by setting an attribute (`active="true"`) on the top-level XUL chrome window. This attribute is no longer used.

## Syntax

```css
:-moz-window-inactive {
  /* ... */
}
```

## Examples

This example alters the appearance of a box's background depending on whether its window is active or not.

### HTML

```html
<div id="my-box">
  <p>This is a box!</p>
</div>
```

### CSS

```css
#my-box {
  background: linear-gradient(to bottom, yellow, cyan);
  width: 200px;
  height: 200px;
}

#my-box:-moz-window-inactive {
  background: cyan;
}
```

### Result

The result of this code is shown below. You can view this as a  as well.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/:-moz-window-inactive. Licence: CC BY-SA 2.5, code examples CC0.
