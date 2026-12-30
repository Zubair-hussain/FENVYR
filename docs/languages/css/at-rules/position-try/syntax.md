# `@position-try` CSS at-rule: Syntax

```css
@position-try --try-option-name {
  descriptor-list
}
```

> [!NOTE]
> The `--try-option-name` is a `dashed-ident` specifying an identifying name for the custom position option, which can then be used to add that fallback option to the `position-try-fallbacks` list.

### Descriptors

The descriptors specify property values that define the behavior of the custom position option, i.e., where it will result in the positioned element being placed.

- `position-anchor`
  - : Specifies a `position-anchor` property value that defines the anchor element that the positioned element is tethered to, by specifying a `dashed-ident` value equal to the anchor element's `anchor-name` property value.
- `position-area`
  - : Specifies a `position-area` property value that defines the position of the anchor-positioned element relative to the anchor.
- [Inset property](https://developer.mozilla.org/en-US/docs/Glossary/Inset_properties) descriptors
  - : Specify [`anchor()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/anchor) function values that define the position of the anchor-positioned element's edges relative to the anchor element's edge. Inset property descriptors can be set that represent the following properties:
    - `top`
    - `left`
    - `bottom`
    - `right`.
    - `inset-block-start`
    - `inset-block-end`
    - `inset-inline-start`
    - `inset-inline-end`
    - `inset-block`
    - `inset-inline`
    - `inset`
- Margin property descriptors
  - : Specify the margin set on the anchor-positioned element. Margin property descriptors can be set that represent the following properties:
    - `margin-top`
    - `margin-left`
    - `margin-bottom`
    - `margin-right`
    - `margin-block-start`
    - `margin-block-end`
    - `margin-inline-start`
    - `margin-inline-end`
    - `margin`
    - `margin-block`
    - `margin-inline`
- Sizing property descriptors
  - : Specify [`anchor-size()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/anchor-size) function values that define the size of the anchor-positioned element relative to the anchor element size. Sizing property descriptors can be set that represent the following properties:
    - `width`
    - `height`
    - `min-width`
    - `min-height`
    - `max-width`
    - `max-height`
    - `block-size`
    - `inline-size`
    - `min-block-size`
    - `min-inline-size`
    - `max-block-size`
    - `max-inline-size`
- Self-alignment property descriptors
  - : Specify the [`anchor-center`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Anchor_positioning/Using#centering_on_the_anchor_using_anchor-center) value to align the anchor-positioned element relative to the anchor element's center, in the block or inline direction. `align-self` and `justify-self` property descriptors can take the `anchor-center` value.

> [!NOTE]
> When a custom position option is applied to an element, the property values defined in the `@position-try` at-rule descriptor takes precedence over the values set on the element via standard CSS properties.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@position-try. Licence: CC BY-SA 2.5, code examples CC0.
