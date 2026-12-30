# `block-size` CSS property

The **`block-size`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property defines the size of an element's block along the [block axis](https://developer.mozilla.org/en-US/docs/Glossary/Grid_Axis). If the `writing-mode` is horizontal, it corresponds to the `height`; if the writing mode is vertical, it corresponds to the `width`. A related property is `inline-size`, which defines the other dimension of the element.

```css
block-size: 150px;
writing-mode: horizontal-tb;
```

```css
block-size: 150px;
writing-mode: vertical-rl;
```

```css
block-size: auto;
writing-mode: horizontal-tb;
```

```css
block-size: auto;
writing-mode: vertical-lr;
```

```html
<section class="default-example" id="default-example">
  <div class="transition-all" id="example-element">
    This is a box where you can change the block-size.
  </div>
</section>
```

```css
#example-element {
  display: flex;
  flex-direction: column;
  background-color: #5b6dcd;
  justify-content: center;
  color: white;
}
```

## Syntax

```css
/* <length> values */
block-size: 300px;
block-size: 25em;
block-size: anchor-size(height);
block-size: calc(anchor-size(--my-anchor block) * 0.75);

/* <percentage> values */
block-size: 75%;

/* Keyword values */
block-size: max-content;
block-size: min-content;
block-size: fit-content;
block-size: fit-content(20em);
block-size: auto;

/* Global values */
block-size: inherit;
block-size: initial;
block-size: revert;
block-size: revert-layer;
block-size: unset;
```

### Values

The `block-size` property takes the same values as the `width` and `height` properties.

## Formal definition

## Formal syntax

## Examples

### Block size with vertical text

#### HTML

```html
<p class="exampleText">Example text</p>
```

#### CSS

```css
.exampleText {
  writing-mode: vertical-rl;
  background-color: yellow;
  block-size: 200px;
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/block-size. Licence: CC BY-SA 2.5, code examples CC0.
