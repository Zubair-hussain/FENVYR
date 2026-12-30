# `padding-right` CSS property

The **`padding-right`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets the width of the [padding area](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_model/Introduction#padding_area) on the right of an element.

```css
padding-right: 1.5em;
```

```css
padding-right: 10%;
```

```css
padding-right: 20px;
```

```css
padding-right: 1ch;
```

```css
padding-right: 0;
```

```html
<section id="default-example">
  <div class="transition-all" id="example-element">
    <div class="box">
      Far out in the uncharted backwaters of the unfashionable end of the
      western spiral arm of the Galaxy lies a small unregarded yellow sun.
    </div>
  </div>
</section>
```

```css
#example-element {
  border: 10px solid #ffc129;
  overflow: hidden;
  text-align: left;
}

.box {
  border: dashed 1px;
}
```

An element's padding area is the space between its content and its border.

> [!NOTE]
> The `padding` property can be used to set paddings on all four sides of an element with a single declaration.

## Syntax

```css
/* <length> values */
padding-right: 0.5em;
padding-right: 0;
padding-right: 2cm;

/* <percentage> value */
padding-right: 10%;

/* Global values */
padding-right: inherit;
padding-right: initial;
padding-right: revert;
padding-right: revert-layer;
padding-right: unset;
```

The `padding-right` property is specified as a single value chosen from the list below. Unlike margins, negative values are not allowed for padding.

### Values

- `&lt;length&gt;`
  - : The size of the padding as a fixed value. Must be non-negative.
- `&lt;percentage&gt;`
  - : The size of the padding as a percentage, relative to the inline size (_width_ in a horizontal language, defined by `writing-mode`) of the [containing block](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Containing_block). Must be non-negative.

## Formal definition

## Formal syntax

## Examples

### Setting right padding using pixels and percentages

```css
.content {
  padding-right: 5%;
}
.side-box {
  padding-right: 10px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/padding-right. Licence: CC BY-SA 2.5, code examples CC0.
