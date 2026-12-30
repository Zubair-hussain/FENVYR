# `border-top-color` CSS property

The **`border-top-color`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets the color of an element's top [border](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/border). It can also be set with the shorthand CSS properties `border-color` or `border-top`.

```css
border-top-color: red;
```

```css
border-top-color: #32a1ce;
```

```css
border-top-color: rgb(170 50 220 / 0.6);
```

```css
border-top-color: hsl(60 90% 50% / 0.8);
```

```css
border-top-color: transparent;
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
border-top-color: red;
border-top-color: #ffbb00;
border-top-color: rgb(255 0 0);
border-top-color: hsl(100deg 50% 25% / 75%);
border-top-color: currentColor;
border-top-color: transparent;

/* Global values */
border-top-color: inherit;
border-top-color: initial;
border-top-color: revert;
border-top-color: revert-layer;
border-top-color: unset;
```

### Values

This property is specified as one `<color>` value:

- `&lt;color&gt;`
  - : The color of the top border.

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
  border-top-color: red;
  width: auto;
}

.red-text {
  color: red;
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/border-top-color. Licence: CC BY-SA 2.5, code examples CC0.
