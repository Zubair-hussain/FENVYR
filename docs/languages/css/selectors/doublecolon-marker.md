# `::marker` CSS pseudo-element

The **`::marker`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) selects the marker box of a list item, which typically contains a bullet or number. It works on any element or pseudo-element set to [`display: list-item`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/display), such as the `<li>` and `<summary>` elements.

```css
li::marker {
  content: "✝ ";
  font-size: 1.2em;
}
```

```html
<p>Group known as Mercury Seven:</p>
<ul>
  <li>Malcolm Scott Carpenter</li>
  <li>Leroy Gordon (Gordo) Cooper Jr.</li>
  <li>John Herschel Glenn Jr.</li>
  <li>Virgil Ivan (Gus) Grissom</li>
  <li>Walter Marty (Wally) Schirra Jr.</li>
  <li>Alan Bartlett Shepard Jr.</li>
  <li>Donald Kent (Deke) Slayton</li>
</ul>
```

## Allowable properties

The `::marker` pseudo-element supports a limited number of CSS properties, including:

- All [animation](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations#properties) and [transition](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions#properties) properties
- All [font properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Fonts)
- `color`
- `content`
- `counter-increment`, `counter-reset`, and `counter-set`
- `quotes`
- `text-combine-upright`, `unicode-bidi`, and `direction`
- `white-space`

> [!NOTE]
> The specification states that additional CSS properties may be supported in the future.

## Syntax

```css
::marker {
  /* ... */
}
```

## Examples

### HTML

```html
<ul>
  <li>Peaches</li>
  <li>Apples</li>
  <li>Plums</li>
</ul>
```

### CSS

```css
ul li::marker {
  color: red;
  font-size: 1.5em;
}
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::marker. Licence: CC BY-SA 2.5, code examples CC0.
