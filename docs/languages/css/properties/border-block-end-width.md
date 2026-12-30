# `border-block-end-width` CSS property

The **`border-block-end-width`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property defines the width of the logical block-end border of an element, which maps to a physical border width depending on the element's writing mode, directionality, and text orientation. It corresponds to the `border-top-width`, `border-right-width`, `border-bottom-width`, or `border-left-width` property depending on the values defined for `writing-mode`, `direction`, and `text-orientation`.

```css
border-block-end-width: thick;
writing-mode: horizontal-tb;
```

```css
border-block-end-width: thick;
writing-mode: vertical-rl;
```

```css
border-block-end-width: 4px;
writing-mode: horizontal-tb;
```

```css
border-block-end-width: 4px;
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
  background-color: palegreen;
  color: black;
  border: 0 solid crimson;
  padding: 0.75em;
  width: 80%;
  height: 100px;
  unicode-bidi: bidi-override;
}
```

## Syntax

```css
/* <'line-width'> values */
border-block-end-width: 5px;
border-block-end-width: thick;

/* Global values */
border-block-end-width: inherit;
border-block-end-width: initial;
border-block-end-width: revert;
border-block-end-width: revert-layer;
border-block-end-width: unset;
```

Related properties are `border-block-start-width`, `border-inline-start-width`, and `border-inline-end-width`, which define the other border widths of the element.

### Values

- `&lt;line-width&gt;`
  - : Defines the width of the border, either as an explicit non-negative `&lt;length&gt;` or the keywords: `thin`, `medium`, or `thick`. The default is `medium`.

## Formal definition

## Formal syntax

## Examples

### Border width with vertical text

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
  border: 1px solid blue;
  border-block-end-width: 5px;
}
```

#### Results

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/border-block-end-width. Licence: CC BY-SA 2.5, code examples CC0.
