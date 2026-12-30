# `-moz-float-edge` CSS property

> This is not standard.

The non-standard **`-moz-float-edge`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property specifies whether the height and width properties of the element include the margin, border, or padding thickness.

## Syntax

```css
/* Keyword values */
-moz-float-edge: content-box;
-moz-float-edge: margin-box;

/* Global values */
-moz-float-edge: inherit;
-moz-float-edge: initial;
-moz-float-edge: revert;
-moz-float-edge: revert-layer;
-moz-float-edge: unset;
```

### Values

This property is specified as one of the following keyword values:

- `content-box`
  - : The height and width properties include the content, but not the padding, border or margin.
- `margin-box`
  - : The height and width properties include the content, padding, border and margin.

## Formal definition

## Formal syntax

## Examples

### HTML

```html
<div class="box">
  <p>Lorem ipsum dolor sit amet, consectetur adipiscing elit.</p>
</div>
```

### CSS

```css
.box {
  display: block;
  height: 5px;
  margin: 0.5em auto;
  color: gray;
  -moz-float-edge: margin-box;
  box-sizing: border-box;
}
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/-moz-float-edge. Licence: CC BY-SA 2.5, code examples CC0.
