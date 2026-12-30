# CSS container queries: Using container size queries

While container queries apply styles based on the container name or type, container size queries apply styles specifically based on the container's dimensions. To use container size queries, you need to declare a [containment context](#naming_containment_contexts) on an element so that the browser knows you might want to query the dimensions of this container later.
To do this, use the `container-type` property with a value of `size`, `inline-size`, or `normal`.

These values have the following effects:

- `size`
  - : The query will be based on the [inline and block](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Logical_properties_and_values/Basic_concepts#block_and_inline_dimensions) dimensions of the container.
    Applies layout, style, and size [containment](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Using) to the container.
- `inline-size`
  - : The query will be based on the [inline](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Logical_properties_and_values/Basic_concepts#block_and_inline_dimensions) dimensions of the container.
    Applies layout, style, and inline-size containment to the element.
- `normal`
  - : The default value. The element is not a query container for any container size queries, but can still be used as a query container for [name-only container queries](#name-only_container_queries) or container style queries.

Consider the following example of a card component for a blog post with a title and some text:

```html
<div class="post">
  <div class="card">
    <h2>Card title</h2>
    <p>Card content</p>
  </div>
</div>
```

You can create a containment context using the `container-type` property:

```css
.post {
  container-type: inline-size;
}
```

Next, use the `@container` at-rule to define a container query.
The query in the following example will apply styles to elements based on the size of the nearest ancestor with a containment context.
Specifically, this query will apply a larger font size for the card title if the container is wider than `700px`:

```css
/* Default heading styles for the card title */
.card h2 {
  font-size: 1em;
}

/* If the container is larger than 700px */
@container (width > 700px) {
  .card h2 {
    font-size: 2em;
  }
}
```

Using container queries, the card can be reused in multiple areas of a page without needing to know specifically where it will be placed each time.
If the container with the card is narrower than `700px`, the font of the card title will be small, and if the card is in a container that's wider than `700px`, the font of the card title will be bigger.

For more information on the syntax of container queries, see the `@container` page.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Containment/Container_queries. Licence: CC BY-SA 2.5, code examples CC0.
