# Introduction to writing mode systems: Block and inline

Before examining the directionality of various writing systems, it's important to understand the terms "block" and "inline". The term **inline** refers to how characters and words flow within a line. The term **block** refers to how lines, or blocks of content, stack up next to one another. The document's writing mode determines a document's block and inline directions. They are not based on physical directions such as left, right, top, and bottom.

### Dimensions and directions

Everything on a web page is laid out in either the **inline** or **block** dimension. The _inline dimension_ is the dimension along which a line of text runs in the current writing mode, whereas the _block dimension_ is the dimension in which blocks — such as paragraphs — display one after the other. The inline dimension is perpendicular to the block dimension.

In an English document, with the text running horizontally left-to-right, or an Arabic document with the text running horizontally right-to-left, the inline dimension is horizontal, while the _inline direction_ is left-to-right and right-to-left, respectively. In both cases, the block dimension is vertical, with the _block direction_ being top-to-bottom. In a vertical writing mode such as Japanese, the inline dimension is vertical, as lines in that writing mode run vertically, while the block dimension is horizontal.

### Inline and block boxes

The _outer display_ type of boxes in a [normal flowing layout](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Visual_formatting_model#normal_flow) determines how the box behaves alongside other elements on the page. _Inline boxes_ wrap each line of text and are laid out along the inline dimension.

_Block boxes_ represent containers on the page that can contain other block and inline elements. They are laid out along the block dimension and will extend in the inline dimension to fill all the space available in their container (provided a specific size is not set in the inline dimension using a property such as `inline-size`). Block boxes are only displayed from the top to the bottom of the page if you are using a writing mode that displays text horizontally, such as English.

The [CSS logical properties and values module](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Logical_properties_and_values#properties) defines flow-relative mappings for many of the physical properties and values in CSS, which is helpful in understanding the [basic concepts of logical properties and values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Logical_properties_and_values/Basic_concepts).

### Inline base and block flow directions

The _inline base direction_ is the primary direction in which content is ordered on a line and defines the "start" and "end" of a line. The `direction` property specifies the inline base direction of a box and, together with the `unicode-bidi` property and the inherent directionality of any text content, determines the ordering of inline-level content within a line.

The _block flow direction_ is the direction in which block-level and line boxes stack within a block container. The `writing-mode` property determines the block flow direction.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Writing_modes/Writing_mode_systems. Licence: CC BY-SA 2.5, code examples CC0.
