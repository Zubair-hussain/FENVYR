# `justify-content` CSS property: Syntax

```css
/* Positional alignment */
justify-content: center;
justify-content: start;
justify-content: end;
justify-content: flex-start;
justify-content: flex-end;
justify-content: left;
justify-content: right;

/* Normal alignment */
justify-content: normal;

/* Distributed alignment */
justify-content: space-between;
justify-content: space-around;
justify-content: space-evenly;
justify-content: stretch;

/* Overflow alignment (for positional alignment only)*/
justify-content: safe center;
justify-content: unsafe center;

/* Global values */
justify-content: inherit;
justify-content: initial;
justify-content: revert;
justify-content: revert-layer;
justify-content: unset;
```

### Values

This property is specified as one of the following keyword values:

- `start`
  - : The items are packed flush to each other toward the start edge of the alignment container in the main axis.

- `end`
  - : The items are packed flush to each other toward the end edge of the alignment container in the main axis.

- `flex-start`
  - : The items are packed flush to each other toward the start edge of the alignment container on the flex container's main-start side.
    This only applies to flex layout items. For items that are not children of a flex container, this value is treated like `start`.

- `flex-end`
  - : The items are packed flush to each other at the end edge of the alignment container on the flex container's main-end side.
    This only applies to flex layout items. For items that are not children of a flex container, this value is treated like `end`.

- `center`
  - : The items are packed flush to each other toward the center of the alignment container along the main axis.

- `left`
  - : The items are packed flush to each other toward the left edge of the alignment container. When the property's horizontal axis is not parallel with the inline axis, such as when [`flex-direction: column;`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/flex-direction) is set, this value behaves like `start`.

- `right`
  - : The items are packed flush to each other toward the right edge of the alignment container in the appropriate axis. If the property's axis is not parallel with the inline axis (in a grid container) or the main-axis (in a flexbox container), this value behaves like `start`.

- `normal`
  - : Behaves as `stretch`, except in the case of multi-column containers with a non-`auto` `column-width`, in which case the columns take their specified `column-width` rather than stretching to fill the container. As `stretch` behaves as `start` in flex containers, `normal` also behaves as `start`.

- `space-between`
  - : The items are evenly distributed within the alignment container along the main axis. The spacing between each pair of adjacent items is the same. The first item is flush with the main-start edge, and the last item is flush with the main-end edge.

- `space-around`
  - : The items are evenly distributed within the alignment container along the main axis. The spacing between each pair of adjacent items is the same. The empty space before the first and after the last item equals half of the space between each pair of adjacent items. If there is only one item, it will be centered.

- `space-evenly`
  - : The items are evenly distributed within the alignment container along the main axis. The spacing between each pair of adjacent items, the main-start edge and the first item, and the main-end edge and the last item, are all exactly the same.

- `stretch`
  - : If the combined size of the items along the main axis is less than the size of the alignment container, any `auto`-sized items have their size increased equally (not proportionally), while still respecting the constraints imposed by `max-height`/`max-width` (or equivalent functionality), so that the combined size exactly fills the alignment container along the main axis.

    > [!NOTE]
    > For [flexboxes](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Flexible_box_layout/Basic_concepts), the `stretch` value behaves as `flex-start` or `start`. This is because, in flexboxes, stretching is controlled using the `flex-grow` property.

- `safe`
  - : If the item overflows the alignment container, then the item is aligned as if the alignment mode is `start`. The desired alignment will not be implemented.

- `unsafe`
  - : Even if the item overflows the alignment container, the desired alignment will be implemented. Unlike `safe`, which will ignore the desired alignment in favor of preventing overflow.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/justify-content. Licence: CC BY-SA 2.5, code examples CC0.
