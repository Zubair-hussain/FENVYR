# CSS positioned layout

The **CSS positioned layout** module defines the coordinate-based positioning and offsetting schemes available in CSS and the properties used to position and stack elements on a web page. The module is best known for defining the basic positioning methods, including relative positioning, sticky positioning, absolute positioning, and fixed positioning. It also defines how positioned elements are painted and layered, clarifying stacking behavior and visual order.

The positioned layout module defines the physical, logical, and shorthand inset properties. The logical properties enable developing with internationalization and responsiveness in mind.

Like all CSS modules, this module impacts and is impacted by other modules. This module describes how positioning interacts with other layout modules such as [CSS flexible box layout](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Flexible_box_layout) and [CSS Grid layout](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout). Other modules, such as [CSS anchor positioning](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Anchor_positioning), build upon this module to enable positioning elements relative to other elements and layers.

## Reference

### Properties

- `bottom`
- `inset`
- `inset-block`
- `inset-block-end`
- `inset-block-start`
- `inset-inline`
- `inset-inline-end`
- `inset-inline-start`
- `left`
- `overlay`
- `position`
- `right`
- `top`

### Selectors

- `::backdrop`

### Glossary terms and definitions

- [Block direction](https://developer.mozilla.org/en-US/docs/Glossary/Flow_relative_values#block_direction)
- [Containing block](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Containing_block)
- Flow relative values
- [Inline direction](https://developer.mozilla.org/en-US/docs/Glossary/Flow_relative_values#inline_direction)
- Inset properties
- [Positioning context](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/CSS_layout/Positioning#positioning_contexts)
- [Relative position](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/position#relative_positioning)
- Stacking context
- [Static positioning](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/CSS_layout/Positioning#static_positioning)
- Top layer

## Guides

- [Understanding z-index](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Positioned_layout/Understanding_z-index)
  - : Presents the notion of stacking context and explains how z-ordering works, with several examples.
- [Stacking without the `z-index` property](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Positioned_layout/Stacking_without_z-index)
  - : The stacking rules that apply when `z-index` is not used.
- [Stacking floating elements](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Positioned_layout/Stacking_floating_elements)
  - : How floating elements are handled with stacking.
- [Using `z-index`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Positioned_layout/Using_z-index)
  - : How to use `z-index` to change default stacking.
- [Stacking context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Positioned_layout/Stacking_context)
  - : CSS stacking context, the CSS features that create new stacking contexts, and nested stacking contexts.
- [Learn: positioning](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/CSS_layout/Positioning)
  - : The different position values and how to use them.

## Related concepts

- `float`
- `clear`
- `transition-property`
- `transition-behavior`
- [Popover API](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API)
- `<dialog>` element

- [CSS anchor positioning](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Anchor_positioning) module
  - `position-anchor`
  - `position-area`
  - `position-try-fallbacks`
  - `position-try-order`
  - `position-try` shorthand
  - `position-visibility`

- [CSS transforms](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transforms) module
  - `transform`
  - `transform-origin`
  - `translate`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Positioned_layout. Licence: CC BY-SA 2.5, code examples CC0.
