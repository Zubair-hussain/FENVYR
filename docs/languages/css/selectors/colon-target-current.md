# `:target-current` CSS pseudo-class

> This is experimental.

The **`:target-current`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-class](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-classes) selects the **active** scroll marker — the scroll marker of a `scroll-marker-group` that is currently scrolled to. This [selector](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Selectors) can be used to style the active navigation position within a scroll marker group.

> [!NOTE]
> The `:target-current` pseudo-class is only valid on `::scroll-marker` pseudo-elements and elements that have been designated as scroll markers using the `scroll-target-group` property.

## Syntax

```css
:target-current {
  /* ... */
}
```

## Examples

See [Creating CSS carousels](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Overflow/Carousels) and `::scroll-marker` for complete examples that use the `:target-current` pseudo-class.

### Basic usage

```css
::scroll-marker {
  background-color: white;
}

::scroll-marker:target-current {
  background-color: black;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/:target-current. Licence: CC BY-SA 2.5, code examples CC0.
