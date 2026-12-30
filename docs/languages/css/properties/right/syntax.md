# `right` CSS property: Syntax

```css
/* <length> values */
right: 3px;
right: 2.4em;
right: anchor(--my-anchor 50%);
right: anchor-size(--my-anchor height, 65px);

/* <percentage>s of the width of the containing block */
right: 10%;

/* Keyword value */
right: auto;

/* Global values */
right: inherit;
right: initial;
right: revert;
right: revert-layer;
right: unset;
```

### Values

- `&lt;length&gt;`
  - : A negative, null, or positive `&lt;length&gt;`:
    - for _absolutely positioned elements_, it represents the distance to the right edge of the containing block.
    - for _anchor-positioned elements_, the `anchor()` function resolves to a `&lt;length&gt;` value relative to the position of the associated _anchor element_'s left or right edge (see [Using inset properties with `anchor()` function values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Anchor_positioning/Using#using_inset_properties_with_anchor_function_values)), and the `anchor-size()` function resolves to a `&lt;length&gt;` value relative to the associated anchor element's width or height (see [Setting element position based on anchor size](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Anchor_positioning/Using#setting_element_position_based_on_anchor_size)).
    - for _relatively positioned elements_, it represents the distance that the element is moved to the left of its normal position.

- `&lt;percentage&gt;`
  - : A `&lt;percentage&gt;` of the containing block's width.
- `auto`
  - : Specifies that:
    - for _absolutely positioned elements_, the position of the element is based on the `left` property, while `width: auto` is treated as a width based on the content; or if `left` is also `auto`, the element is positioned where it should horizontally be positioned if it were a static element.
    - for _relatively positioned elements_, the distance of the element from its normal position is based on the `left` property; or if `left` is also `auto`, the element is not moved horizontally at all.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/right. Licence: CC BY-SA 2.5, code examples CC0.
