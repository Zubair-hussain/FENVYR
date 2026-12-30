# `:-moz-user-disabled` CSS pseudo-class

> This is not standard.

The **`:-moz-user-disabled`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-class](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-classes) is a [Mozilla extension](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Mozilla_extensions) that matches elements representing images that were not loaded because images have been entirely disabled by the user's preferences.

> [!NOTE]
> This selector is mainly intended to be used by theme developers.

## Syntax

```css
:-moz-user-disabled {
  /* ... */
}
```

## Examples

### Styling user-disabled elements

```css
:-moz-user-disabled {
  background-color: lightgray;
  padding: 8px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/:-moz-user-disabled. Licence: CC BY-SA 2.5, code examples CC0.
