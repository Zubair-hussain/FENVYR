# `background` CSS property: Syntax

```css
/* Using a <background-color> */
background: green;

/* Using a <bg-image> and <repeat-style> */
background: url("test.jpg") repeat-y;

/* Using a <visual-box> and <'background-color'> */
background: border-box red;

/* A single image, centered and scaled */
background: no-repeat center/80% url("../img/image.png");

/* Global values */
background: inherit;
background: initial;
background: revert;
background: revert-layer;
background: unset;
```

### Values

- `<attachment>`
  - : See `background-attachment`. Default: `scroll`.
- `<visual-box>`
  - : See `background-clip` and `background-origin`. Default: `border-box` and `padding-box` respectively.
- `<'background-color'>`
  - : See `background-color`. Default: `transparent`.
- `<bg-image>`
  - : See `background-image`. Default: `none`.
- `<bg-position>`
  - : See `background-position`. Default: `0% 0%`.
- `<repeat-style>`
  - : See `background-repeat`. Default: `repeat`.
- `<bg-size>`
  - : See `background-size`. Default: `auto`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/background. Licence: CC BY-SA 2.5, code examples CC0.
