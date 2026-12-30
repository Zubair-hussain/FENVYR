# `border-inline-start` CSS property

The **`border-inline-start`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [shorthand](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Shorthand_properties) property sets the individual logical inline-start border property values in a single place in the style sheet.

```css
border-inline-start: solid;
writing-mode: horizontal-tb;
```

```css
border-inline-start: dashed red;
writing-mode: vertical-rl;
```

```css
border-inline-start: 1rem solid;
writing-mode: horizontal-tb;
direction: rtl;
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
  color: darkmagenta;
  padding: 0.75em;
  width: 80%;
  height: 100px;
  unicode-bidi: bidi-override;
}
```

## Constituent properties

This property is a shorthand for the following CSS properties:

- `border-inline-start-color`
- `border-inline-start-style`
- `border-inline-start-width`

## Syntax

```css
border-inline-start: 1px;
border-inline-start: 2px dotted;
border-inline-start: medium dashed green;

/* Global values */
border-inline-start: inherit;
border-inline-start: initial;
border-inline-start: revert;
border-inline-start: revert-layer;
border-inline-start: unset;
```

The physical border to which `border-inline-start` maps depends on the element's writing mode, directionality, and text orientation. It corresponds to the `border-top`, `border-right`, `border-bottom`, or `border-left` property depending on the values defined for `writing-mode`, `direction`, and `text-orientation`.

Related properties are `border-block-start`, `border-block-end`, and `border-inline-end`, which define the other borders of the element.

### Values

The `border-inline-start` is specified with one or more of the following, in any order:

- `&lt;line-width&gt;`
  - : The width of the border. See `border-width`.
- `&lt;line-style&gt;`
  - : The line style of the border. See `border-style`.
- `&lt;color&gt;`
  - : The color of the border.

## Formal definition

## Formal syntax

## Examples

### HTML

```html
<div>
  <p class="exampleText">Example text</p>
</div>
```

### CSS

```css
div {
  background-color: yellow;
  width: 120px;
  height: 120px;
}

.exampleText {
  writing-mode: vertical-rl;
  border-inline-start: 5px dashed blue;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/border-inline-start. Licence: CC BY-SA 2.5, code examples CC0.
