# `anchor()` CSS function: Syntax

```css
/* side or percentage */
top: anchor(bottom);
top: anchor(50%);
top: calc(anchor(bottom) + 10px);
inset-block-end: anchor(start);

/* side of named anchor */
top: anchor(--my-anchor bottom);
inset-block-end: anchor(--my-anchor start);

/* side of named anchor with fallback */
top: anchor(--my-anchor bottom, 50%);
inset-block-end: anchor(--my-anchor start, 200px);
left: calc(anchor(--my-anchor right, 0%) + 10px);
```

### Parameters

The `anchor()` function's syntax is as follows:

```plain
anchor(<anchor-name> <anchor-side>, <length-percentage>)
```

The parameters are:

- `<anchor-name>` (optional)
  - : The `anchor-name` property value of an anchor element you want to position the element's side relative to. This is a `<dashed-ident>` value. If omitted, the element's **default anchor**, referenced in its `position-anchor` property, or associated with the element via the [`anchor`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/anchor) HTML attribute, is used.

    > [!NOTE]
    > Specifying an `<anchor-name>` inside an `anchor()` function does not associate an element with an anchor; it only positions the element relative to that anchor. The `position-anchor` CSS property or the [`anchor`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/anchor) HTML attribute is still needed to create the association.

- `<anchor-side>`
  - : Specifies the side of the anchor, or the relative distance from the `start` side, which the element is positioned relative to. If a physical or logical value is used that is not [compatible](#compatibility_of_inset_properties_and_anchor-side_values) with the inset property on which `anchor()` is set, the fallback value is used. Valid values include:
    - `top`
      - : The top of the anchor element.
    - `right`
      - : The right of the anchor element.
    - `bottom`
      - : The bottom of the anchor element.
    - `left`
      - : The left of the anchor element.
    - `inside`
      - : The same side as the inset property.
    - `outside`
      - : The opposite side of the inset property.
    - `start`
      - : The logical start of the anchor element's [containing block](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Containing_block) along the axis of the inset property on which the `anchor()` function is set.
    - `end`
      - : The logical end of the anchor element's containing block along the axis of the inset property on which the `anchor()` function is set.
    - `self-start`
      - : The logical start of the anchor element's content along the axis of the inset property on which the `anchor()` function is set.
    - `self-end`
      - : The logical end of the anchor element's content along the axis of the inset property on which the `anchor()` function is set.
    - `center`
      - : The center of the axis of the inset property on which the `anchor()` function is set.
    - `percentage`
      - : Specifies the distance, as a percentage, from the start of the element's content along the axis of the inset property on which the `anchor()` function is set.

- `length-percentage` (optional)
  - : Specifies a fallback value the function should resolve to if the `anchor()` function would otherwise not be valid.

### Return value

Returns a `length` value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/anchor. Licence: CC BY-SA 2.5, code examples CC0.
