# `border-block-end-style` CSS property

The **`border-block-end-style`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property defines the style of the logical block-end border of an element, which maps to a physical border style depending on the element's writing mode, directionality, and text orientation. It corresponds to the `border-top-style`, `border-right-style`, `border-bottom-style`, or `border-left-style` property depending on the values defined for `writing-mode`, `direction`, and `text-orientation`.

```css
border-block-end-style: dotted;
writing-mode: horizontal-tb;
```

```css
border-block-end-style: dotted;
writing-mode: vertical-rl;
```

```css
border-block-end-style: groove;
writing-mode: horizontal-tb;
```

```css
border-block-end-style: dashed;
writing-mode: vertical-lr;
```

```html
<section class="default-example" id="default-example">
  <div class="transition-all" id="example-element">
    This is a box with a border around it.
  </div>
</section>
```

```css
#example-element {
  background-color: #eeeeee;
  color: black;
  border: 0.75em solid;
  padding: 0.75em;
  width: 80%;
  height: 100px;
  unicode-bidi: bidi-override;
}
```

## Syntax

```css
/* Keyword values */
border-block-end-style: dashed;
border-block-end-style: dotted;
border-block-end-style: groove;

/* Global values */
border-block-end-style: inherit;
border-block-end-style: initial;
border-block-end-style: revert;
border-block-end-style: revert-layer;
border-block-end-style: unset;
```

Related properties are `border-block-start-style`, `border-inline-start-style`, and `border-inline-end-style`, which define the other border styles of the element.

### Values

- `&lt;line-style&gt;`
  - : The line style of the border. See `border-style`.

## Formal definition

## Formal syntax

## Examples

### Dashed border with vertical text

#### HTML

```html
<div>
  <p class="exampleText">Example text</p>
</div>
```

#### CSS

```css
div {
  background-color: yellow;
  width: 120px;
  height: 120px;
}

.exampleText {
  writing-mode: vertical-lr;
  border: 5px solid blue;
  border-block-end-style: dashed;
}
```

#### Results

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/border-block-end-style. Licence: CC BY-SA 2.5, code examples CC0.
