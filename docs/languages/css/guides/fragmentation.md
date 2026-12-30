# CSS fragmentation

The **CSS fragmentation** module defines how content is displayed when it is broken (fragmented) and flows across multiple [pages](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Paged_media), regions, or [columns](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Multicol_layout). This module defines features for pagination, breaking variable fragment size and orientation, widows and orphans.

This module explains how content breaks across fragmentation containers and how such breaks can be controlled by the author. The generic term for breaking content across containers is _fragmentation_. Fragmentation occurs when an inline box wraps onto multiple lines. This can happen when using layout features such as [CSS multi-column layout](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Multicol_layout): For example, when a block spans more than one column inside a column layout container, or spans a page break when printed. Each piece of the rendering for the element is called a _fragment_.

When content is physically printed or displayed as a print preview, there are page breaks. In this paged media, as opposed to continuous media, document content can be split between one or more pages, or fragments. To avoid awkward breaks, such as halfway through a line of text or with a lone word on its own page, browsers can move content that would otherwise fall across the page break in a process is called _pagination_.

## Reference

### Properties

- `box-decoration-break`
- `break-after`
- `break-before`
- `break-inside`
- `orphans`
- `widows`

### Glossary terms

- Fragmentainer

## Guides

- [Handling content breaks in multi-column layout](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Multicol_layout/Handling_content_breaks)
  - : Introduction to the fragmentation specification and how to control where column content breaks.

## Related concepts

- `overflow`
- `height`, `max-height`, and `block-size` CSS properties
- `width`, `max-width`, and `inline-size` CSS properties
- [Block formatting context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Block_formatting_context)

[CSS paged media](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Paged_media) module

- `page`
- `@page`

[CSS display](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display) module

- [Principal box](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Visual_formatting_model#the_principal_box) term
- [Block formatting context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Block_formatting_context) guide

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Fragmentation. Licence: CC BY-SA 2.5, code examples CC0.
