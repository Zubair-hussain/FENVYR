# `mask-composite` CSS property: Syntax

```css
/* Keyword values */
mask-composite: add;
mask-composite: subtract;
mask-composite: intersect;
mask-composite: exclude;

/* Global values */
mask-composite: inherit;
mask-composite: initial;
mask-composite: revert;
mask-composite: revert-layer;
mask-composite: unset;
```

### Values

The property accepts a comma-separated list of `<compositing-operator>` keyword values, each representing a Porter-Duff compositing operator which defines the compositing operation used on the current mask layer with the mask layers below it, including:

- `add`
  - : The associated mask image is placed over all mask layers below it (with the corresponding compositing operators applied). This is the default value.
- `subtract`
  - : The associated mask image is placed, where it falls outside of all mask layers below it (with the corresponding compositing operators applied).
- `intersect`
  - : The parts of the associated mask image that overlap all composited mask layers below it replace those previously composited layers.
- `exclude`
  - : The non-overlapping regions of the associated mask image and the mask layers below it, with their corresponding compositing operators applied, are combined.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/mask-composite. Licence: CC BY-SA 2.5, code examples CC0.
