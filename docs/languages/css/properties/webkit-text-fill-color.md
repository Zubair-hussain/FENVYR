# `-webkit-text-fill-color` CSS property

The **`-webkit-text-fill-color`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property specifies the fill [color](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value) of characters of text. If this property is not set, the value of the `color` property is used.

## Syntax

```css
/* <color> values */
-webkit-text-fill-color: red;
-webkit-text-fill-color: #123456;
-webkit-text-fill-color: rgb(100 200 0);

/* Global values */
-webkit-text-fill-color: inherit;
-webkit-text-fill-color: initial;
-webkit-text-fill-color: revert;
-webkit-text-fill-color: revert-layer;
-webkit-text-fill-color: unset;
```

### Values

This property is specified as one `<color>` value:

- `<color>`
  - : The foreground fill color of the element's text content.

## Formal definition

## Formal syntax

## Examples

### Changing the fill color

#### HTML

```html
<p>This text is green.</p>
```

#### CSS

```css
p {
  margin: 0;
  font-size: 3em;
  -webkit-text-fill-color: green;
}
```

#### Results

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/-webkit-text-fill-color. Licence: CC BY-SA 2.5, code examples CC0.
