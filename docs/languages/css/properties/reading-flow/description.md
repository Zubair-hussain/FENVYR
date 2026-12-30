# `reading-flow` CSS property: Description

The `reading-flow` property modifies the reading order of elements within a [block](https://developer.mozilla.org/en-US/docs/Glossary/Block/CSS), [flex](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Flexible_box_layout), or [grid](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout) container when set to a value other than `normal`. Such a container is referred to as a [reading flow container](https://developer.mozilla.org/en-US/docs/Glossary/Reading_order#reading_flow_container).

By default, web content is read out in DOM source order. Generally, the source order should express a sensible reading order for the content, and this should also be reflected by the visual order in the content layout. However, sometimes the visual order or tab order differs from the source order. For example, when applying multiple flexbox or grid layouts to a document via [media queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries/Using) to suit different device or user requirements, the content order may differ based on the viewport width. In such a case, the `reading-flow` can be used to ensure the reading and tabbing order reflect the visual order.

In some cases you may wish to further fine-tune the reading order within a reading flow container. You can use `reading-order` property values on the container's children, putting them into ordinal groups which are then read out in numerical order.

### Interaction with `tabindex`

If a set of reading flow container child elements that are not normally focusable are made focusable with [`tabindex="0"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/tabindex) attributes, their reading order will be modified as expected by the `reading-flow` and `reading-order` properties, in just the same way as interactive elements such as `<a>` or `<button>`.

However, any attempt to modify the tabbing order of a reading flow container's content using positive `tabindex` values will be ignored — overridden by the effects of `reading-flow` and `reading-order`. You generally shouldn't be using these anyway; see [Don't Use Tabindex Greater than 0](https://adrianroselli.com/2014/11/dont-use-tabindex-greater-than-0.html). The `reading-flow` and `reading-order` properties provide a much better way to modify tabbing order if required.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/reading-flow. Licence: CC BY-SA 2.5, code examples CC0.
