# `:interest-source` CSS pseudo-class

> This is experimental.

The **`:interest-source`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-class](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-classes) represents an [interest invoker](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using_interest_invokers) element when interest is shown on it.

## Syntax

```css
:interest-source {
  /* ... */
}
```

## Examples

### Selecting an interest invoker element

In this example, we demonstrate how `:interest-source` can be used to apply styles to an interest invoker element when interest is shown on it.

#### HTML

The markup includes a `<button>` and a `<p>`. We specify the `<button>` as an interest invoker by giving it the `interestfor` attribute whose value matches the `id` of the `<p>` element, making the paragraph the target element. The paragraph is turned into a popover by giving it the [`popover`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/popover) attribute, which hides it initially.

```html
<button interestfor="mypopover">Button</button>
<p id="mypopover" popover>A hover tooltip</p>
```

#### CSS

In the CSS, we specify a rule with an `:interest-source` selector to apply a specific combination of `background-color` and `color` to the `<button>` when interest is shown on it. We also apply some other styles to the `<button>`, which are hidden for brevity.

```css
button {
  margin: 10px;
  padding: 5px 10px;
  border: 1px solid #dddddd;
  border-radius: 5px;
  font-size: 1.5em;
  background-color: #eeeeee;

  cursor: pointer;
}
```

```css
button:interest-source {
  background-color: hotpink;
  color: purple;
}
```

#### Result

This renders as follows:

Try showing interest in the button (for example, by hovering or focusing it), and note how the `hotpink` and `purple` color combination is applied only when interest is shown.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/:interest-source. Licence: CC BY-SA 2.5, code examples CC0.
