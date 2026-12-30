# `:paused` CSS pseudo-class

The **`:paused`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-class](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-classes) selector represents an element that is playable, such as `<audio>` or `<video>`, when that element is "paused" (i.e., not "playing").

A resource is paused if the user explicitly paused it, or if it is in a non-activated or other non-playing state, like "loaded, hasn't been activated yet".
This is different from `:buffering` or `:stalled`, which are states that occur while the resource is considered "playing".

## Syntax

```css
:paused {
  /* ... */
}
```

## Examples

### CSS

```css
:paused {
  border: 5px solid orange;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/:paused. Licence: CC BY-SA 2.5, code examples CC0.
