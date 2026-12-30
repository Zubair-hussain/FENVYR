# `anchor-size()` CSS function: Syntax

```css
/* without parameters */
anchor-size()

/* anchor size parameter */
anchor-size(width);
anchor-size(block);
anchor-size(self-inline);

/* anchor-name and anchor-side */
width: anchor-size(--my-anchor width);
block-size: anchor-size(--my-anchor block);

/* sizing relative to named anchor's side with fallback */
width: anchor-size(--my-anchor width, 50%);
block-size: anchor-size(--my-anchor block, 200px);

/* positioning relative to anchor side */
left: anchor-size(width);
inset-inline-end: anchor-size(--my-anchor height, 100px);

/* setting margin relative to anchor side */
margin-left: calc(anchor-size(width) / 4);
margin-block-start: anchor-size(--my-anchor self-block, 20px);
```

### Parameters

The `anchor-size()` function's syntax is as follows:

```plain
anchor-size(<anchor-name> <anchor-size>, <length-percentage>)
```

The parameters are:

- `<anchor-name>` (optional)
  - : The `anchor-name` property value of an anchor element you want to set the element's size, position, or margins relative to. This is a `<dashed-ident>` value. If omitted, the element's default anchor is used.

    > [!NOTE]
    > Specifying an `<anchor-name>` inside an `anchor-size()` function neither associates nor tethers an element to an anchor; it only defines which anchor the element's property values should be set relative to.

- `<anchor-size>` (optional)
  - : Specifies the dimension of the anchor element that the positioned element's property values will be set relative to. Valid values include:
    - `width`
      - : The width of the anchor element.

    - `height`
      - : The height of the anchor element.

    - `block`
      - : The length of the anchor element's [containing block](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Containing_block) in the block direction.

    - `inline`
      - : The length of the anchor element's containing block in the inline direction.

    - `self-block`
      - : The length of the anchor element in the block direction.

    - `self-inline`
      - : The length of the anchor element in the inline direction.

    > [!NOTE]
    > If this parameter is omitted, the dimension defaults to the `<anchor-size>` keyterm that matches the axis of the property in which the function is included. For example, `width: anchor-size();` is equivalent to `width: anchor-size(width);`.

- `length-percentage` (optional)
  - : Specifies the size to use as a fallback value if the element is not absolutely or fixed positioned, or the anchor element doesn't exist. If this parameter is omitted in a case when the fallback would otherwise be used, the declaration is invalid.

> [!NOTE]
> The anchor dimension you set the positioned element's property values relative to does not have to be along the same axis as the sizing value being set. For example, `width: anchor-size(height)` is valid.

### Return value

Returns a `length` value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/anchor-size. Licence: CC BY-SA 2.5, code examples CC0.
