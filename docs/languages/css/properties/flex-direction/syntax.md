# `flex-direction` CSS property: Syntax

```css
/* Keyword values */
flex-direction: row;
flex-direction: row-reverse;
flex-direction: column;
flex-direction: column-reverse;

/* Global values */
flex-direction: inherit;
flex-direction: initial;
flex-direction: revert;
flex-direction: revert-layer;
flex-direction: unset;
```

### Values

This property is specified as one of the following keyword values:

- `row`
  - : Specifies the flex container's main-axis to be the same as the text direction. This is the default value.
- `row-reverse`
  - : Behaves the same as `row` but specifies the content direction to be inverted, with the first item placed at the inline-end edge.
- `column`
  - : Specifies the flex container's main-axis to be the same as the block-axis.
- `column-reverse`
  - : Behaves the same as `column` but specifies the content direction to be inverted, with the first item placed at the block-end edge.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/flex-direction. Licence: CC BY-SA 2.5, code examples CC0.
