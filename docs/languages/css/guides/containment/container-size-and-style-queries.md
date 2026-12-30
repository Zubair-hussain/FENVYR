# Using container size and style queries

[Container queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries) enable you to apply styles to elements nested within a specific container based on the features of that container. The query returns true or false depending on whether the query condition is true for the container.

Container queries are similar to [media queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries). The `@media` at-rule enables applying styles to elements based on viewport size or other device characteristics. Similarly, the `@container` at-rule enables applying styles to elements based on a containing element's size or other features, rather than the viewport's. Container queries have the same syntax rules and logical operators as media queries.

```css
@container <container-condition># {
  /* <stylesheet> */
}
```

There are five types of container queries:

- **Container size queries**
  - : Size queries enable applying styles to elements based on the current [size](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#descriptors) of a containing element, including the orientation and aspect ratio. The containing elements need to be explicitly declared as _size query containers_.

- **[Container style queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#container_style_queries)**
  - : Style queries enable applying styles to elements based on a containing element's style features, where any non-empty element can be a style query container. A style feature can be a CSS property, CSS [custom property](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascading_variables/Using_custom_properties), or a valid CSS [declaration](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/Introduction#css_declarations).
    This allows you to apply styles to any container element's descendants based on its style features — such as whether it has a `display: inline` flex declaration set, or the value of a custom property.

- **[Name-only container queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries#name-only_container_queries)**
  - : Name-only container queries enable selectively applying styles to an element based on whether it has a specific `container-name` set.

- **[Container scroll-state queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Conditional_rules/Container_scroll-state_queries)**
  - : Scroll-state queries allow you to selectively apply CSS rules to a container's descendants based on scroll-state conditions, such as whether the queried element is partially scrolled or whether the container is snapped to a scroll snap container. The containing elements need to be explicitly declared as _scroll-state query containers_.

- **[Anchored container queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Anchor_positioning/Anchored_container_queries)**
  - : Anchored container queries enable querying whether the container is [anchor-positioned](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Anchor_positioning) and has a [position-try fallback option](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Anchor_positioning/Try_options_hiding) applied to it.

In this guide, we learn the basics of container queries by looking at:

1. [container size queries](#container_size_queries_2),
2. [naming containers](#naming_containers) to limit their scope, and
3. using the `style()` functional notation within the `@container` at rule's `<container-condition>` to create [style queries with custom properties](#style_queries_for_custom_properties).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Containment/Container_size_and_style_queries. Licence: CC BY-SA 2.5, code examples CC0.
