# `container-type` CSS property: Syntax

```css
/* Keyword values */
container-type: normal;
container-type: size;
container-type: inline-size;
container-type: scroll-state;
container-type: anchored;

/* Two values */
container-type: size scroll-state;

/* Global Values */
container-type: inherit;
container-type: initial;
container-type: revert;
container-type: revert-layer;
container-type: unset;
```

### Values

This property is specified as one or two keyword values from the following list. In the two-value case, one must be `scroll-state` and the other must be `inline-size` or `size`:

- `anchored`
  - : Establishes a query container for anchored container queries on the container. In this case, the size of the element is not computed in isolation; no [containment](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Using) is applied.
- `inline-size`
  - : Establishes a query container for dimensional queries on the [inline axis](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Logical_properties_and_values/Basic_concepts#block_and_inline_dimensions) of the container.
    Applies [style](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/contain#style) and [inline-size](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/contain#inline-size) containment to the element. The inline size of the element can be [computed in isolation](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Using#size_containment), ignoring the child elements (see [Using CSS containment](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Using)).

- `normal`
  - : Default value. The element is not a query container for any container size, scroll-state, or anchored queries, but can be used as a query container for [container style queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#container_style_queries) and [name-only container queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries#name-only_container_queries).

- `scroll-state`
  - : Establishes a query container for scroll-state queries on the container. In this case, the size of the element is not computed in isolation; no containment is applied.

- `size`
  - : Establishes a query container for container size queries in both the [inline and block](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Logical_properties_and_values/Basic_concepts#block_and_inline_dimensions) dimensions.
    Applies [style](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/contain#style) and [size](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/contain#size) containment to the element. Size containment is applied to the element in both the inline and block directions. The size of the element can be computed in isolation, ignoring the child elements.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/container-type. Licence: CC BY-SA 2.5, code examples CC0.
