# CSS containment

The **CSS containment** module defines containment and container queries.

Containment enables the isolation of page subtrees from the rest of the DOM. The browser can then improve performance by optimizing the rendering of these independent parts.

Container queries are similar to dimension [media queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries), except that the queries are based on the dimensions of a specific container element defined as a [containment context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries#naming_containment_contexts), rather than on the dimensions of the viewport. Container queries enable querying a container's size, properties, property values, or even just its assigned `container-name` to conditionally apply CSS styles. When applying these conditional styles, you can use container query length units, which specify lengths relative to the dimensions of the query container. Additional properties are defined to enable establishing a specific element as a query container and giving it a specific name.

## Reference

### Properties

- `contain`
- `content-visibility`

### Events

- `contentvisibilityautostatechange`

### Interfaces

- `ContentVisibilityAutoStateChangeEvent`
  - `skipped` property
- `CSSContainerRule`
  - `CSSContainerRule.containerName`
  - `CSSContainerRule.containerQuery`

## Guides

- [CSS container queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries)
  - : A guide to using container queries with `@container`, including naming containment contexts.

- [Using CSS containment](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Using)
  - : Describes the basic aims of CSS containment and how to leverage `contain` and `content-visibility` for a better user experience.

- [Using container size and style queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_size_and_style_queries)
  - : A guide to writing container size and style queries with `@container`, including style queries for custom properties, query syntax and names, and nesting container queries.

## Related concepts

- [Layout and the containing block](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Containing_block)
- [Block formatting context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Block_formatting_context)

- [CSS conditional rules](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Conditional_rules) module
  - `@container` at-rule
  - `container` property
  - `container-name` property
  - `container-type` property

- [CSS media queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries) module
  - `@media` at-rule
  - [CSS logical operators](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#logical_operators) (`not`, `or`, and `and`)

- [CSS transitions](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions) module
  - `@starting-style` at-rule
  - `transition-behavior` property

- [CSS box sizing](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_sizing) module
  - `aspect-ratio` property
  - `contain-intrinsic-size` shorthand property
  - `contain-intrinsic-inline-size` property
  - `contain-intrinsic-block-size` property
  - `contain-intrinsic-width` property
  - `contain-intrinsic-height` property

- [CSS counter styles](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Counter_styles) module
  - [Using CSS counters](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Counter_styles/Using_counters) guide

- [CSS nesting](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Nesting) module
  - [CSS nesting at-rules](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Nesting/At-rules) guide

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Containment. Licence: CC BY-SA 2.5, code examples CC0.
