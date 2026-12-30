# `position-try-fallbacks` CSS property: Syntax

```css
/* Default value: no try fallback options */
position-try-fallbacks: none;

/* Single try option */
position-try-fallbacks: flip-block;
position-try-fallbacks: top;
position-try-fallbacks: --custom-try-option;

/* Multiple value combination option */
position-try-fallbacks: flip-block flip-inline;

/* Multiple values */
position-try-fallbacks: flip-block, flip-inline;
position-try-fallbacks: top, right, bottom;
position-try-fallbacks: --custom-try-option1, --custom-try-option2;
position-try-fallbacks:
  flip-block,
  flip-inline,
  flip-block flip-inline;
position-try-fallbacks:
  flip-block,
  --custom-try-option,
  --custom-try-option flip-inline,
  right;

/* Global values */
position-try-fallbacks: inherit;
position-try-fallbacks: initial;
position-try-fallbacks: revert;
position-try-fallbacks: revert-layer;
position-try-fallbacks: unset;
```

The `position-try-fallbacks` property may be specified as either the keyword value `none` or as a comma-separated list of one or more space-separated custom position option names or `<try-tactic>`s or a `position-area` value.

### Values

This property is specified as the keyword `none` or a comma-separated list of the following values:

- `none`
  - : The default value. There are no position try fallback options set.
- `<try-tactic>`
  - : Predefined fallback options move the positioned element by taking its computed position and transforming it across a particular axis of the anchor, mirroring any margin offsets. Possible values are:
    - `flip-block`
      - : Flips the element's position along the block axis.
    - `flip-inline`
      - : Flips the element's position along the inline axis.
    - `flip-start`
      - : Flips both the inline and block axis values, swapping the `start` properties with each other, and the `end` properties with each other.
- `position-area` value
  - : Positions the element relative to the edges of its associated anchor element by placing the positioned element on one or more tiles of an implicit 3x3 [position area grid](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/position-area#description) based on the specified `&lt;position-area>` value; the effect is the same as a custom `@position-try` fallback option containing only a `position-area` descriptor.
- `dashed-ident`
  - : Adds a custom `@position-try` option to the fallback options list, the identifying name of which matches the specified `dashed-ident`. If no custom position option exists with that name, the option is ignored.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/position-try-fallbacks. Licence: CC BY-SA 2.5, code examples CC0.
