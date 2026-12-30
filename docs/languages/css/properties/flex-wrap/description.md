# `flex-wrap` CSS property: Description

The `flex-wrap` property is used to specify whether the flex container's child flex items may wrap onto multiple flex lines or not and, if set to wrap, whether the children should be evenly distributed across flex lines.

The initial value of `nowrap` specifies that all items should be laid out on a single flex line, which means they may overflow the container. The `wrap` and `wrap-reverse` keywords prevent overflow by specifying that flex items can flow, or wrap, across multiple lines.

With `wrap`, cross-start is the equivalent of [inline-start or block-start](https://developer.mozilla.org/en-US/docs/Glossary/Flow_relative_values), depending on the `flex-direction` value and the current [writing mode](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Writing_modes). With `wrap-reverse`, cross-start is the equivalent of inline-end or block-end.

### Balancing flex item distribution

By default, when `wrap` or `wrap-reverse` is specified, each flex line is filled with flex items before items are wrapped onto the next line. This can result in an uneven distribution of items, with the last flex line composed of fewer items. If those items' `flex-grow` values are non-zero, the extra available space is distributed across these fewer items, making them much larger than the items on filled flex lines.

The `balance` keyword can be used to distribute the items across lines in a more even manner. Optionally, the `flex-line-count` property can be used to define the minimum number of lines across which the balanced items should be distributed.

If `balance` is the only keyword specified, the other keyword defaults to `wrap`.

A balanced wrapping flex container can have a `flex-line-count` value applied to specify the minimum number of lines the flex items should be distributed over. The `flex-line-count` property has no effect if `balance` is not specified inside `flex-wrap`.

If `balance` is specified alongside `nowrap`, the property is invalid.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/flex-wrap. Licence: CC BY-SA 2.5, code examples CC0.
