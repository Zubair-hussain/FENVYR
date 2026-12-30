# `flex-wrap` CSS property: Syntax

```css
/* Keyword values */
flex-wrap: nowrap;
flex-wrap: wrap;
flex-wrap: wrap-reverse;
flex-wrap: balance;
flex-wrap: wrap balance;
flex-wrap: balance wrap-reverse;

/* Global values */
flex-wrap: inherit;
flex-wrap: initial;
flex-wrap: revert;
flex-wrap: revert-layer;
flex-wrap: unset;
```

### Values

This property is specified as a single value from the following list or as two space-separated values when using `balance`:

- `nowrap`
  - : The flex items are laid out in a single line which may cause the flex container to overflow. This is the initial value.
- `wrap`
  - : The flex items can break into multiple lines.
- `wrap-reverse`
  - : Behaves the same as `wrap`, but with the lines laid out in reverse order.
- `balance`
  - : Specifies that flex items broken across multiple lines are distributed so that the line lengths are as similar as possible. If `balance` is specified as the only keyword, the other keyword defaults to `wrap`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/flex-wrap. Licence: CC BY-SA 2.5, code examples CC0.
