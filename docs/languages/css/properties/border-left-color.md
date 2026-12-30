# `border-left-color` CSS property

The **`border-left-color`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets the color of an element's left [border](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/border). It can also be set with the shorthand CSS properties `border-color` or `border-left`.

```css
border-left-color: red;
```

```css
border-left-color: #32a1ce;
```

```css
border-left-color: rgb(170 50 220 / 0.6);
```

```css
border-left-color: hsl(60 90% 50% / 0.8);
```

```css
border-left-color: transparent;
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
}
```

## Syntax

```css
/* <color> values */
border-left-color: red;
border-left-color: #ffbb00;
border-left-color: rgb(255 0 0);
border-left-color: hsl(100deg 50% 25% / 75%);
border-left-color: currentColor;
border-left-color: transparent;

/* Global values */
border-left-color: inherit;
border-left-color: initial;
border-left-color: revert;
border-left-color: revert-layer;
border-left-color: unset;
```

### Values

This property is specified as one value:

- `&lt;color&gt;`
  - : The color of the left border.

## Formal definition

## Formal syntax

## Examples

### A div with a border

#### HTML

```html
<div class="my-box">
  <p>
    This is a box with a border around it. Note which side of the box is
    <span class="red-text">red</span>.
  </p>
</div>
```

#### CSS

```css
.my-box {
  border: solid 0.3em gold;
  border-left-color: red;
  width: auto;
}

.red-text {
  color: red;
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/border-left-color. Licence: CC BY-SA 2.5, code examples CC0.
