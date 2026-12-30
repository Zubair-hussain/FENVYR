# `::-moz-range-track` CSS pseudo-element

> This is not standard.

The **`::-moz-range-track`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) is a [Mozilla extension](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Mozilla_extensions) that represents the _track_ (i.e., groove) in which the indicator slides in an `<input>` of `type="range"`.

> [!NOTE]
> Using `::-moz-range-track` with anything but an `<input type="range">` doesn't match anything and has no effect.

## Syntax

```css
::-moz-range-track {
  /* ... */
}
```

## Examples

### HTML

```html
<input type="range" min="0" max="100" step="5" value="50" />
```

### CSS

```css
input[type="range"]::-moz-range-track {
  background-color: green;
}
```

### Result

A range slider using this style might look something like this:

![A range with the track green](screen_shot_2015-12-04_at_10.14.34.png)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::-moz-range-track. Licence: CC BY-SA 2.5, code examples CC0.
