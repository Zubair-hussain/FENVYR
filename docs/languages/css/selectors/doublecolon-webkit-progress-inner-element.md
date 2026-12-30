# `::-webkit-progress-inner-element` CSS pseudo-element

> This is not standard.

The **`::-webkit-progress-inner-element`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) represents the outermost container of the `<progress>` element. It is the parent of the `::-webkit-progress-bar` pseudo-element.

> [!NOTE]
> In order to let `::-webkit-progress-value` take effect, `appearance` needs to be set to `none` on the `<progress>` element.

## Syntax

```css
::-webkit-progress-inner-element {
  /* ... */
}
```

## Examples

These examples work only on Blink and WebKit.

### Adding a black border around the progress bar

In this example, a 2px black border is added around the progress bar.

#### HTML

```html
<progress value="10" max="50"></progress>
```

#### CSS

```css
progress {
  -webkit-appearance: none;
}

::-webkit-progress-inner-element {
  border: 2px solid black;
}
```

#### Result

#### Result screenshot

If you're not using a Blink or WebKit browser, the above code results in a progress bar looking like this:

![Progressbar is a long green and gray box with a black border. The left 20% of the box is green. The right 80% is gray.](-webkit-progress-inner-element_example.png)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::-webkit-progress-inner-element. Licence: CC BY-SA 2.5, code examples CC0.
