# `padding-top` CSS property

The **`padding-top`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets the height of the [padding area](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_model/Introduction#padding_area) on the top of an element.

```css
padding-top: 1em;
```

```css
padding-top: 10%;
```

```css
padding-top: 20px;
```

```css
padding-top: 1ch;
```

```css
padding-top: 0;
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

![The effect of the CSS padding-top property on the element box](padding-top.svg)

> [!NOTE]
> The `padding` property can be used to set paddings on all four sides of an element with a single declaration.

## Syntax

```css
/* <length> values */
padding-top: 0.5em;
padding-top: 0;
padding-top: 2cm;

/* <percentage> value */
padding-top: 10%;

/* Global values */
padding-top: inherit;
padding-top: initial;
padding-top: revert;
padding-top: revert-layer;
padding-top: unset;
```

The `padding-top` property is specified as a single value chosen from the list below. Unlike margins, negative values are not allowed for padding.

### Values

- `&lt;length&gt;`
  - : The size of the padding as a fixed value. Must be non-negative.
- `&lt;percentage&gt;`
  - : The size of the padding as a percentage, relative to the inline size (_width_ in a horizontal language, defined by `writing-mode`) of the [containing block](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Containing_block). Must be non-negative.

## Formal definition

## Formal syntax

## Examples

### Setting top padding using pixels and percentages

```css
.content {
  padding-top: 5%;
}
.side-box {
  padding-top: 10px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/padding-top. Licence: CC BY-SA 2.5, code examples CC0.
