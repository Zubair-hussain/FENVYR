# `::-moz-range-thumb` CSS pseudo-element

> This is not standard.

The **`::-moz-range-thumb`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) is a [Mozilla extension](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Mozilla_extensions) that represents the _thumb_ (i.e., virtual knob) of an `<input>` of `type="range"`. The user can move the thumb along the input's track to alter its numerical value.

> [!NOTE]
> Using `::-moz-range-thumb` with anything but an `<input type="range">` doesn't match anything and has no effect.

## Syntax

```css
::-moz-range-thumb {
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
input[type="range"]::-moz-range-thumb {
  background-color: green;
}
```

### Result

A progress bar using this style might look something like this:

![The thumb of the 'input type=right' styled in green](screen_shot_2015-12-04_at_13.30.08.png)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::-moz-range-thumb. Licence: CC BY-SA 2.5, code examples CC0.
