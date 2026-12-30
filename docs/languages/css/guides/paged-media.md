# CSS paged media

The **CSS paged media** module defines the properties that control the presentation of content for print or any other media that splits content into discrete pages. It allows you to set page breaks, control printable areas, and style left and right pages differently.

The CSS paged media module specifies how pages are generated and laid out to hold fragmented content in a paged presentation, including content that is printed or represented as a print preview. The module defines functionality for controlling page margins, size, orientation, and headers and footers. It extends [generated content](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Generated_content) to provide functionality for generating page numbers and running headers and footers.

The process of paginating content into generated pages and controlling breaks inside elements is covered in the [CSS fragmentation module](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Fragmentation).

## Reference

### Properties

- `page`

### At-rules and descriptors

- `@page`
  - `page-orientation` descriptor
  - `size` descriptor
  - [Margin descriptors](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/margin)
- [Margin at-rules](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@page#margin_at-rules)

The CSS paged media module also introduces the `bleeds` and `marks` descriptors of the `@page` at-rule. Currently, no browsers support these features.

### Selectors

- `:blank`
- `:first`
- `:left`
- `:right`

## Guides

- [Printing](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries/Printing)
  - : Tips and techniques for helping improve web content printer output.

## Related concepts

- [CSS fragmentation](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Fragmentation) module
  - `break-after` property
  - `break-before` property
  - `break-inside` property
  - `orphans` property
  - `widows` property

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Paged_media. Licence: CC BY-SA 2.5, code examples CC0.
