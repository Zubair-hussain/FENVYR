# `random-item()` CSS function: Syntax

```css
/* Basic usage */
random-item(auto, red, green, blue)
random-item(auto, 1px, 5px, 10px)
random-item(auto, 1px solid black, 3px dashed red)

/* With a custom <random-key> */
random-item(--my-key, red, green, blue)
random-item(fixed 0.5, red, green, blue)

/* With scoping */
random-item(element-scoped, red, green, blue)
random-item(property-scoped, red, green, blue)
random-item(property-index-scoped, red, green, blue)
random-item(--my-key element-scoped, red, green, blue)

/* With items that contain commas */
random-item(--my-key, {Times, serif}, sans-serif, monospace)
random-item(--my-key, {Times, serif}, {Arial, sans-serif})
```

### Parameters

The `random-item(<random-key>, <items>)` function accepts the following parameters:

- `random-key`
  - : Controls which functions in the document should share a random base value. Specified as `auto`, a `dashed-ident`, one of the scope keywords `element-scoped`, `property-scoped`, or `property-index-scoped`, optionally combined with a `<dashed-ident>`, or `fixed <number>`.
- `<items>`
  - : A comma-separated list of one or more values to choose from. Each item should be a valid value for the place where the function is used.

  > [!NOTE]
  > If an item contains a comma (`,`), wrap it in curly braces to keep it as one item. For example, `{Times, serif}` is one item with the value `Times, serif`, not two items, `Times` and `serif`.

### Return value

One item, randomly chosen from the list of items.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/random-item. Licence: CC BY-SA 2.5, code examples CC0.
