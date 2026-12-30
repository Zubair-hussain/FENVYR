# `display` CSS property: Grouped values

The keyword values can be grouped into six value categories.

### Outside

- `&lt;display-outside&gt;`
  - : These keywords specify the element's outer display type, which is essentially its role in flow layout:
    - `block`
      - : The element generates a block box, generating line breaks both before and after the element when in the normal flow.
    - `inline`
      - : The element generates one or more inline boxes that do not generate line breaks before or after themselves. In normal flow, the next element will be on the same line if there is space.

> [!NOTE]
> When a display property is specified with only an **outer** value (e.g., `display: block` or `display: inline`), the inner value defaults to `flow` (e.g., `display: block flow` and `display: inline flow`).

> [!NOTE]
> You may use the single-value syntax as a fallback for multi-keyword syntax, for example `display: inline flex` could have the following fallback
>
> ```css
> .container {
>   display: inline-flex;
>   display: inline flex;
> }
> ```
>
> See [Using the multi-keyword syntax with CSS display](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Multi-keyword_syntax) for more information.

### Inside

- `&lt;display-inside&gt;`
  - : These keywords specify the element's inner display type, which defines the type of formatting context that its contents are laid out in (assuming it is a non-replaced element). When one of these keywords is used by itself as a single value, the element's outer display type defaults to `block` (with the exception of `ruby`, which defaults to `inline`).
    - `flow`
      - : The element lays out its contents using flow layout (block-and-inline layout).

        If its outer display type is `inline`, and it is participating in a block or inline formatting context, then it generates an inline box. Otherwise it generates a block box.

        Depending on the value of other properties (such as `position`, `float`, or `overflow`) and whether it is itself participating in a block or inline formatting context, it either establishes a new [block formatting context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Block_formatting_context) (BFC) for its contents or integrates its contents into its parent formatting context.

    - `flow-root`
      - : The element generates a block box that establishes a new [block formatting context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Block_formatting_context), defining where the formatting root lies.
    - `table`
      - : These elements behave like HTML `<table>` elements. It defines a block-level box.
    - `flex`
      - : The element behaves like a block-level element and lays out its content according to the [flexbox model](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Flexible_box_layout).
    - `grid`
      - : The element behaves like a block-level element and lays out its content according to the [grid model](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout/Basic_concepts).
    - `grid-lanes`
      - : The element behaves like a block-level element and lays out its content using grid lanes layout. Columns are defined by `grid-template-columns` and behave like a strict grid, while items are packed in the block direction to fill gaps between items of different sizes. See [Grid lanes layout](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout/Grid_lanes) for details.
    - `ruby`
      - : The element behaves like an inline-level element and lays out its content according to the ruby formatting model. It behaves like the corresponding HTML `<ruby>` elements.

> [!NOTE]
> When a display property is specified with only an **inner** value (e.g., `display: flex` or `display: grid`), the outer value defaults to `block` (e.g., `display: block flex` and `display: block grid`).

### List Item

- `&lt;display-listitem&gt;`
  - : The element generates a block box for the content and a separate list-item inline box.

A single value of `list-item` will cause the element to behave like a list item.
This can be used together with `list-style-type` and `list-style-position`.

`list-item` can also be combined with any `&lt;display-outside&gt;` keyword and the `flow` or `flow-root` `&lt;display-inside&gt;` keyword.

> [!NOTE]
> If no inner value is specified, it will default to `flow`.
> If no outer value is specified, the principal box will have an outer display type of `block`.

### Internal

- `&lt;display-internal&gt;`
  - : Some layout models such as `table` and `ruby` have a complex internal structure, with several different roles that their children and descendants can fill.
    This section defines those "internal" display values, which only have meaning within that particular layout mode.
    - `table-row-group`
      - : These elements behave like `<tbody>` HTML elements.
    - `table-header-group`
      - : These elements behave like `<thead>` HTML elements.
    - `table-footer-group`
      - : These elements behave like `<tfoot>` HTML elements.
    - `table-row`
      - : These elements behave like `<tr>` HTML elements.
    - `table-cell`
      - : These elements behave like `<td>` HTML elements.
    - `table-column-group`
      - : These elements behave like `<colgroup>` HTML elements.
    - `table-column`
      - : These elements behave like `<col>` HTML elements.
    - `table-caption`
      - : These elements behave like `<caption>` HTML elements.
    - `ruby-base`
      - : These elements behave like `<rb>` HTML elements.
    - `ruby-text`
      - : These elements behave like `<rt>` HTML elements.
    - `ruby-base-container`
      - : These elements are generated as anonymous boxes.
    - `ruby-text-container`
      - : These elements behave like `<rtc>` HTML elements.

### Box

- `&lt;display-box&gt;`
  - : These values define whether an element generates display boxes at all.
    - `contents`
      - : These elements don't produce a specific box by themselves. They are replaced by their pseudo-box and their child boxes. Please note that the CSS Display Level 3 spec defines how the `contents` value should affect "unusual elements" — elements that aren't rendered purely by CSS box concepts such as replaced elements. See [Appendix B: Effects of display: contents on Unusual Elements](https://drafts.csswg.org/css-display/#unbox) for more details.

    - `none`
      - : Turns off the display of an element so that it has no effect on layout (the document is rendered as though the element did not exist). All descendant elements also have their display turned off.
        To have an element take up the space that it would normally take, but without actually rendering anything, use the `visibility` property instead.

### Precomposed

- `&lt;display-legacy&gt;`
  - : CSS 2 used a single-keyword, precomposed syntax for the `display` property, requiring separate keywords for block-level and inline-level variants of the same layout mode.
    - `inline-block`
      - : The element generates a block box that will be flowed with surrounding content as if it were a single inline box (behaving much like a replaced element would).

        It is equivalent to `inline flow-root`.

    - `inline-table`
      - : The `inline-table` value does not have a direct mapping in HTML. It behaves like an HTML `<table>` element, but as an inline box, rather than a block-level box. Inside the table box is a block-level context.

        It is equivalent to `inline table`.

    - `inline-flex`
      - : The element behaves like an inline-level element and lays out its content according to the flexbox model.

        It is equivalent to `inline flex`.

    - `inline-grid`
      - : The element behaves like an inline-level element and lays out its content according to the grid model.

        It is equivalent to `inline grid`.

    - `inline-grid-lanes`
      - : The element behaves like an inline-level element and lays out its content using grid lanes layout. Rows are defined by `grid-template-rows` and behave like a strict grid, while items are packed in the inline direction to fill gaps between items of different sizes. See [Grid lanes layout](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout/Grid_lanes) for details.

        It is equivalent to `inline grid-lanes`.

### Which syntax should you use?

The [CSS display module](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display) describes a multi-keyword syntax for values you can use with the `display` property to explicitly define **outer** and **inner** display.
The single keyword values (precomposed `<display-legacy>` values) are supported for backward-compatibility.

For example, using two values you can specify an inline flex container as follows:

```css
.container {
  display: inline flex;
}
```

This can also be specified using the legacy single value:

```css
.container {
  display: inline-flex;
}
```

For more information on these changes, see the [Using the multi-keyword syntax with CSS display](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Multi-keyword_syntax) guide.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/display. Licence: CC BY-SA 2.5, code examples CC0.
